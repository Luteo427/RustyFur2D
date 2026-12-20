# Записи 570001–571000

[По модулям](README.md) · [Предыдущий том](symbols-0570.md) · [Следующий том](symbols-0572.md)

<a id="sym-570001"></a>

## FPCGMetadataAttributeBase::SetValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1368 · function

```
void FPCGMetadataAttributeBase::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,PCGMetadataEntryKey InEntryKey)
```

AST · строки 1368–1437

```
1370 Объявляет — using namespace PCG::Private;
1372 Если (!InAttribute || !InAttribute->GetAttributeDesc().IsSameType(CachedDesc))
1374   Завершает вызов без значения
1377 Объявляет — TOptional<FScriptArrayHelper> ThisHelper = MakeArrayHelper();
1378 Если (!ThisHelper.IsSet())
1380   Завершает вызов без значения
1383 Вызывает check(ItemKey != PCGInvalidEntryKey)
1385 Объявляет — const void* SrcPtr = InAttribute->GetReadAddressFromEntryKey_Unsafe(InEntryKey);
1386 Если (!SrcPtr)
1388   Завершает вызов без значения
1391 Объявляет — PCGMetadataValueKey ValueKeyToAdd = PCGNotFoundValueKey;
1393 Если (UnderlyingProperty->CompressData())
1395   Объявляет — bool bValueKeyFound = false;
1396   Если (CachedDesc.IsArray())
1399     Объявляет — const void* DataPtr = static_cast<const FScriptArray*>(SrcPtr)->GetData();
1400     Объявляет — const int32 NumElements = static_cast<const FScriptArray*>(SrcPtr)->Num();
1401     Объявляет — TTuple<const void*, int32> DataTuple(DataPtr, NumElements);
1402     Записывает в bValueKeyFound значение FindValues(MakeArrayView(&ValueKeyToAdd, 1), FInValues{TInPlaceType<FInValuesAsArray>{}, MakeArrayView(&DataTuple, 1)}, 1)
1404   Иначе
1406     Записывает в bValueKeyFound значение FindValues(MakeArrayView(&ValueKeyToAdd, 1), FInValues{TInPlaceType<FInValuesByValue>{}, SrcPtr, 1}, 1)
1408   Вызывает check(!bValueKeyFound || ValueKeyToAdd != PCGNotFoundValueKey)
1412 Если (ValueKeyToAdd == PCGNotFoundValueKey)
1414   Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock);
1417   Объявляет — const int32 NewValueIndex = ThisHelper->AddValue();
1420   Если (InAttribute == this)
1422     Записывает в SrcPtr значение InAttribute->GetReadAddressFromEntryKey_Unsafe(InEntryKey)
1425   Вызывает check(SrcPtr)
1427   Записывает в ValueKeyToAdd значение ValueKeyOffset + NewValueIndex
1428   Объявляет — void* DestPtr = ThisHelper->GetRawPtr(NewValueIndex);
1429   Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr)
1432 Если (ensure(ValueKeyToAdd != PCGNotFoundValueKey))
1434   Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1435   Вызывает EntryToValueKeyMap.Emplace(ItemKey, ValueKeyToAdd)
```

<a id="sym-570002"></a>

## FPCGMetadataAttributeBase::SetZeroValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1439 · function

```
void FPCGMetadataAttributeBase::SetZeroValue(PCGMetadataEntryKey ItemKey)
```

AST · строки 1439–1442

```
1440 Пустое тело функции.
```

<a id="sym-570003"></a>

## FPCGMetadataAttributeBase::AccumulateValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1444 · function

```
void FPCGMetadataAttributeBase::AccumulateValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,float Weight)
```

AST · строки 1444–1448

```
1446 Пустое тело функции.
```

<a id="sym-570004"></a>

## FPCGMetadataAttributeBase::SetWeightedValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1450 · function

```
void FPCGMetadataAttributeBase::SetWeightedValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttribute,const TArrayView<const TPair<PCGMetadataEntryKey,float>> & InWeightedKeys)
```

AST · строки 1450–1454

```
1452 Пустое тело функции.
```

<a id="sym-570005"></a>

## FPCGMetadataAttributeBase::SetValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1456 · function

```
void FPCGMetadataAttributeBase::SetValue(PCGMetadataEntryKey ItemKey,const FPCGMetadataAttributeBase * InAttributeA,PCGMetadataEntryKey InEntryKeyA,const FPCGMetadataAttributeBase * InAttributeB,PCGMetadataEntryKey InEntryKeyB,EPCGMetadataOp Op)
```

AST · строки 1456–1460

```
1458 Пустое тело функции.
```

<a id="sym-570006"></a>

## FPCGMetadataAttributeBase::IsEqualToDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1462 · function

```
bool FPCGMetadataAttributeBase::IsEqualToDefaultValue(PCGMetadataValueKey ValueKey) const
```

AST · строки 1462–1477

```
1464 Если (ValueKey == PCGDefaultValueKey)
1466   Возвращает true
1469 Если (ensure(UnderlyingProperty) && UnderlyingProperty->CompressData())
1471   Возвращает false
1473 Иначе
1475   Возвращает AreValuesEqual(ValueKey, PCGDefaultValueKey)
```

<a id="sym-570007"></a>

## FPCGMetadataAttributeBase::SetDefaultValueToFirstEntry

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1479 · function

```
void FPCGMetadataAttributeBase::SetDefaultValueToFirstEntry()
```

AST · строки 1479–1500

```
1481 Если (Values.Num() == 0 || Values.Num() > 1 || !ensure(UnderlyingProperty) || !DefaultValue.IsValid())
1483   Завершает вызов без значения
1487 Объявляет — PCG::TUniqueScopeLock WriteLock(ValueLock);
1490 Объявляет — const void* SrcPtr = GetReadAddressForValueKey_Unsafe(ValueKeyOffset);
1491 Если (!SrcPtr)
1493   Завершает вызов без значения
1496 Объявляет — void* DestPtr = DefaultValue.GetRawPtr();
1498 Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr)
```

<a id="sym-570008"></a>

## FPCGMetadataAttributeBase::UsesValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1502 · function

```
bool FPCGMetadataAttributeBase::UsesValueKeys() const
```

AST · строки 1502–1505

```
1504 Возвращает ensure(UnderlyingProperty) ? UnderlyingProperty->CompressData() : false
```

<a id="sym-570009"></a>

## FPCGMetadataAttributeBase::AreValuesEqualForEntryKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1507 · function

```
bool FPCGMetadataAttributeBase::AreValuesEqualForEntryKeys(PCGMetadataEntryKey EntryKey1,PCGMetadataEntryKey EntryKey2) const
```

AST · строки 1507–1510

```
1509 Возвращает AreValuesEqual(GetValueKey(EntryKey1), GetValueKey(EntryKey2))
```

<a id="sym-570010"></a>

## FPCGMetadataAttributeBase::AreValuesEqual

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1512 · function

```
bool FPCGMetadataAttributeBase::AreValuesEqual(PCGMetadataValueKey ValueKey1,PCGMetadataValueKey ValueKey2) const
```

AST · строки 1512–1537

```
1514 Если (!ensure(UnderlyingProperty))
1516   Возвращает false
1519 Если (ValueKey1 == ValueKey2)
1521   Возвращает true
1525 Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
1527 Объявляет — const void* Value1 = GetReadAddressForValueKey_Unsafe(ValueKey1);
1528 Объявляет — const void* Value2 = GetReadAddressForValueKey_Unsafe(ValueKey2);
1530 Если (Value1 == nullptr || Value2 == nullptr)
1532   Возвращает false
1535 Возвращает UnderlyingProperty->GetProperty()->Inner->Identical(Value1, Value2)
```

<a id="sym-570011"></a>

## FPCGMetadataAttributeBase::GetValues_Internal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1556 · function

```
void FPCGMetadataAttributeBase::GetValues_Internal(const TArrayView<const PCGMetadataValueKey> ValueKeys,PCG::Private::FOutValues OutValues,TBitArray<> & UnretrievedValues) const
```

AST · строки 1556–1753

```
1558 Объявляет — using namespace PCG::Private;
1560 Объявляет — bool bFoundAllKeys = true;
1561 Объявляет — TConstSetBitIterator<> It(UnretrievedValues);
1562 Если (!It)
1564   Завершает вызов без значения
1567 Объявляет — const FPCGMetadataAttributeBase* ThisParent = static_cast<const FPCGMetadataAttributeBase*>(GetParent());
1568 Объявляет — TOptional<FScriptArrayHelper> Helper = MakeArrayHelper();
1569 Если (!Helper)
1571   Завершает вызов без значения
1575 Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
1577 Операция — struct FContinuousRange { void Reset() { StartIndex = INDEX_NONE; StartValueKey = INDEX_NONE; Count = 0; } void Init(int32 InStartIndex, int64 InStartValueKey) { StartIndex = InStartIndex; StartValueKey = InStartValueKey; Count = 1; } int32 StartIndex = INDEX_NONE; int64 StartValueKey = INDEX_NONE; int32 Count = 0; }
1598 Объявляет — FContinuousRange ContinuousRange{};
1600 Объявляет — auto RetrieveValues = [this, &OutValues, &Helper](FContinuousRange& Range) { const uint8* SrcPtr = nullptr; if (Range.StartValueKey == PCG::Private::ExistingIndexForDefaultValue) { check(Range.Count == 1); SrcPtr = static_cast<const uint8*>(DefaultValue.GetRawPtr()); } else { SrcPtr = Helper->GetRawPtr(Range.StartValueKey); } check(SrcPtr); // Since the values are stored in an array, they are all contiguous in memory so we can just do pointer arithmetic using the // element size. auto ApplyOnLoop = [this, &Range, SrcPtr](auto Func) { for (int32 i = 0; i < Range.Count; ++i) { Func(static_cast<const uint8*>(UnderlyingProperty->GetPtrInArray(SrcPtr, i)), Range.StartIndex + i); } }; Visit([this, &ApplyOnLoop, SrcPtr, &Range](auto&& OutValue) { using T = std::decay_t<decltype(OutValue)>; if constexpr (std::is_same_v<T, FOutValuesAsArray>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { FScriptArrayHelper OtherHelper(static_cast<FArrayProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); OutValue.OutValues[Index].template Get<0>() = OtherHelper.GetRawPtr(); OutValue.OutValues[Index].template Get<1>() = OtherHelper.Num(); }); } else if constexpr (std::is_same_v<T, FOutValuesAsSet>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptSetHelper(static_cast<FSetProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); }); } else if constexpr (std::is_same_v<T, FOutValuesAsMap>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptMapHelper(static_cast<FMapProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); }); } else if constexpr (std::is_same_v<T, FOutValuesByPtr>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { OutValue.OutValues[Index] = SrcPtr; }); } else if constexpr (std::is_same_v<T, FOutValuesByValue>) { void* DestPtr = const_cast<void*>(UnderlyingProperty->GetPtrInArray(OutValue.OutValues, Range.StartIndex)); UnderlyingProperty->Copy(DestPtr, SrcPtr, Range.Count); } else { static_assert(!std::is_same_v<T, T>, "Missing variant case for GetValues_Internal"); } }, OutValues); };
1670 Цикл — for (; It; ++It)
1672   Объявляет — const int32 Index = It.GetIndex();
1673   Объявляет — const PCGMetadataValueKey ValueKey = ValueKeys[Index];
1675   Объявляет — int32 ValueKeyIndex = INDEX_NONE;
1677   Если (ValueKey == PCGDefaultValueKey)
1679     Записывает в ValueKeyIndex значение PCG::Private::ExistingIndexForDefaultValue
1681   Иначе
1681     Если (ValueKey >= ValueKeyOffset)
1683       Объявляет — int32 ValueIndex = ValueKey - ValueKeyOffset;
1684       Записывает в ValueKeyIndex значение ValueIndex < Values.Num() ? ValueIndex : PCG::Private::ExistingIndexForDefaultValue
1686     Иначе
1686       Если (!ThisParent)
1688         Записывает в ValueKeyIndex значение PCG::Private::ExistingIndexForDefaultValue
1690       Иначе
1692         Записывает в bFoundAllKeys значение false
1695   Если (ValueKeyIndex < 0)
1698     Если (ContinuousRange.StartIndex != INDEX_NONE)
1700       Вызывает RetrieveValues(ContinuousRange)
1701       Вызывает ContinuousRange.Reset()
1705     Если (ValueKeyIndex == PCG::Private::ExistingIndexForDefaultValue)
1707       Вызывает ContinuousRange.Init(Index, PCG::Private::ExistingIndexForDefaultValue)
1708       Вызывает RetrieveValues(ContinuousRange)
1709       Вызывает ContinuousRange.Reset()
1712   Иначе
1715     Если (ContinuousRange.StartIndex != INDEX_NONE && ContinuousRange.StartIndex + ContinuousRange.Count == Index && ContinuousRange.StartValueKey + ContinuousRange.Count == ValueKeyIndex)
1717       Операция — ContinuousRange.Count++
1718       Записывает в UnretrievedValues[Index] значение false
1719       Переходит к следующей итерации — continue;
1721     Иначе
1721       Если (ContinuousRange.StartIndex != INDEX_NONE)
1724         Вызывает RetrieveValues(ContinuousRange)
1725         Вызывает ContinuousRange.Reset()
1728     Вызывает ContinuousRange.Init(Index, ValueKeyIndex)
1732   Если (ValueKeyIndex != INDEX_NONE)
1734     Записывает в UnretrievedValues[Index] значение false
1739 Если (ContinuousRange.StartIndex != INDEX_NONE)
1742   Вызывает RetrieveValues(ContinuousRange)
1743   Вызывает ContinuousRange.Reset()
1747 Вызывает ensure(ThisParent || bFoundAllKeys)
1749 Если (ThisParent && !bFoundAllKeys)
1751   Вызывает ThisParent->GetValues_Internal(ValueKeys, OutValues, UnretrievedValues)
```

<a id="sym-570012"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::FContinuousRange::Reset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1579 · function

```
void FPCGMetadataAttributeBase::GetValues_Internal::FContinuousRange::Reset()
```

AST · строки 1579–1584

```
1581 Записывает в StartIndex значение INDEX_NONE
1582 Записывает в StartValueKey значение INDEX_NONE
1583 Записывает в Count значение 0
```

<a id="sym-570013"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::FContinuousRange::Init

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1586 · function

```
void FPCGMetadataAttributeBase::GetValues_Internal::FContinuousRange::Init(int32 InStartIndex,int64 InStartValueKey)
```

AST · строки 1586–1591

```
1588 Записывает в StartIndex значение InStartIndex
1589 Записывает в StartValueKey значение InStartValueKey
1590 Записывает в Count значение 1
```

<a id="sym-570014"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1601 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02(FContinuousRange& Range)
```

Лямбда AST · строки 1601–1668

```
1600 Захват лямбды — [this, &OutValues, &Helper]
1602 Объявляет — const uint8* SrcPtr = nullptr;
1603 Если (Range.StartValueKey == PCG::Private::ExistingIndexForDefaultValue)
1605   Вызывает check(Range.Count == 1)
1606   Записывает в SrcPtr значение static_cast<const uint8*>(DefaultValue.GetRawPtr())
1608 Иначе
1610   Записывает в SrcPtr значение Helper->GetRawPtr(Range.StartValueKey)
1613 Вызывает check(SrcPtr)
1617 Объявляет — auto ApplyOnLoop = [this, &Range, SrcPtr](auto Func) { for (int32 i = 0; i < Range.Count; ++i) { Func(static_cast<const uint8*>(UnderlyingProperty->GetPtrInArray(SrcPtr, i)), Range.StartIndex + i); } };
1625 Вызывает Visit([this, &ApplyOnLoop, SrcPtr, &Range](auto&& OutValue) { using T = std::decay_t<decltype(OutValue)>; if constexpr (std::is_same_v<T, FOutValuesAsArray>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { FScriptArrayHelper OtherHelper(static_cast<FArrayProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); OutValue.OutValues[Index].template Get<0>() = OtherHelper.GetRawPtr(); OutValue.OutValues[Index].template Get<1>() = OtherHelper.Num(); }); } else if constexpr (std::is_same_v<T, FOutValuesAsSet>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptSetHelper(static_cast<FSetProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); }); } else if constexpr (std::is_same_v<T, FOutValuesAsMap>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptMapHelper(static_cast<FMapProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); }); } else if constexpr (std::is_same_v<T, FOutValuesByPtr>) { ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { OutValue.OutValues[Index] = SrcPtr; }); } else if constexpr (std::is_same_v<T, FOutValuesByValue>) { void* DestPtr = const_cast<void*>(UnderlyingProperty->GetPtrInArray(OutValue.OutValues, Range.StartIndex)); UnderlyingProperty->Copy(DestPtr, SrcPtr, Range.Count); } else { static_assert(!std::is_same_v<T, T>, "Missing variant case for GetValues_Internal"); } }, OutValues)
```

<a id="sym-570015"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820d02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1618 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820d02(auto Func)
```

Лямбда AST · строки 1618–1623

```
1617 Захват лямбды — [this, &Range, SrcPtr]
1619 Цикл — for (int32 i = 0; i < Range.Count; ++i)
1621   Вызывает Func(static_cast<const uint8*>(UnderlyingProperty->GetPtrInArray(SrcPtr, i)), Range.StartIndex + i)
```

<a id="sym-570016"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1626 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02(auto&& OutValue)
```

Лямбда AST · строки 1626–1667

```
1625 Захват лямбды — [this, &ApplyOnLoop, SrcPtr, &Range]
1627 Операция — using T = std::decay_t<decltype(OutValue)>;
1628 Если (std::is_same_v<T, FOutValuesAsArray>)
1630   Вызывает ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { FScriptArrayHelper OtherHelper(static_cast<FArrayProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); OutValue.OutValues[Index].template Get<0>() = OtherHelper.GetRawPtr(); OutValue.OutValues[Index].template Get<1>() = OtherHelper.Num(); })
1637 Иначе
1637   Если (std::is_same_v<T, FOutValuesAsSet>)
1639     Вызывает ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptSetHelper(static_cast<FSetProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); })
1644   Иначе
1644     Если (std::is_same_v<T, FOutValuesAsMap>)
1646       Вызывает ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { new (OutValue.OutValues[Index]) FScriptMapHelper(static_cast<FMapProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr); })
1651     Иначе
1651       Если (std::is_same_v<T, FOutValuesByPtr>)
1653         Вызывает ApplyOnLoop([this, &OutValue](const uint8* SrcPtr, int32 Index) { OutValue.OutValues[Index] = SrcPtr; })
1658       Иначе
1658         Если (std::is_same_v<T, FOutValuesByValue>)
1660           Объявляет — void* DestPtr = const_cast<void*>(UnderlyingProperty->GetPtrInArray(OutValue.OutValues, Range.StartIndex));
1661           Вызывает UnderlyingProperty->Copy(DestPtr, SrcPtr, Range.Count)
1663         Иначе
1665           Операция — static_assert(!std::is_same_v<T, T>, "Missing variant case for GetValues_Internal");
```

<a id="sym-570017"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944820f02

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1631 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944820f02(const uint8* SrcPtr, int32 Index)
```

Лямбда AST · строки 1631–1635

```
1630 Захват лямбды — [this, &OutValue]
1632 Объявляет — FScriptArrayHelper OtherHelper(static_cast<FArrayProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr);
1633 Записывает в OutValue.OutValues[Index].template Get<0>() значение OtherHelper.GetRawPtr()
1634 Записывает в OutValue.OutValues[Index].template Get<1>() значение OtherHelper.Num()
```

<a id="sym-570018"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821002

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1640 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821002(const uint8* SrcPtr, int32 Index)
```

Лямбда AST · строки 1640–1642

```
1639 Захват лямбды — [this, &OutValue]
1641 Операция — new (OutValue.OutValues[Index]) FScriptSetHelper(static_cast<FSetProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr)
```

<a id="sym-570019"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1647 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821102(const uint8* SrcPtr, int32 Index)
```

Лямбда AST · строки 1647–1649

```
1646 Захват лямбды — [this, &OutValue]
1648 Операция — new (OutValue.OutValues[Index]) FScriptMapHelper(static_cast<FMapProperty*>(UnderlyingProperty->GetProperty()->Inner), SrcPtr)
```

<a id="sym-570020"></a>

## FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1654 · function

```
FPCGMetadataAttributeBase::GetValues_Internal::__anon067944820c02::__anon067944820e02::__anon067944821202(const uint8* SrcPtr, int32 Index)
```

Лямбда AST · строки 1654–1656

```
1653 Захват лямбды — [this, &OutValue]
1655 Записывает в OutValue.OutValues[Index] значение SrcPtr
```

<a id="sym-570021"></a>

## FPCGMetadataAttributeBase::BuildStructForDebug

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1755 · function

```
FInstancedPropertyBag FPCGMetadataAttributeBase::BuildStructForDebug(PCGMetadataEntryKey EntryKey) const
```

AST · строки 1755–1783

```
1757 Если (!ensure(UnderlyingProperty))
1759   Возвращает {}
1762 Объявляет — FInstancedPropertyBag Result;
1765 Объявляет — FPropertyBagPropertyDesc Desc{Name == NAME_None ? "_None_" : Name, UnderlyingProperty->GetProperty()->Inner};
1767 Объявляет — const UPropertyBag* PropertyBag = UPropertyBag::GetOrCreateFromDescs(MakeConstArrayView(&Desc, 1));
1768 Вызывает Result.InitializeFromBagStruct(PropertyBag)
1770 Объявляет — const FProperty* ResultProperty = PropertyBag->GetPropertyDescs()[0].CachedProperty;
1772 Объявляет — void* DestPtr = ResultProperty->ContainerPtrToValuePtr<void>(Result.GetMutableValue().GetMemory());
1775 Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
1776 Если (const void* SrcPtr = GetReadAddressFromEntryKey_Unsafe(EntryKey))
1778   Вызывает ResultProperty->CopyCompleteValue(DestPtr, SrcPtr)
1782 Возвращает Result
```

<a id="sym-570022"></a>

## FPCGMetadataAttributeBase::MakeArrayHelper

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1785 · function

```
TOptional<FScriptArrayHelper> FPCGMetadataAttributeBase::MakeArrayHelper() const
```

AST · строки 1785–1793

```
1787 Если (!ensure(UnderlyingProperty) || !UnderlyingProperty->GetProperty())
1789   Возвращает {}
1792 Возвращает FScriptArrayHelper(UnderlyingProperty->GetProperty(), &Values)
```

<a id="sym-570023"></a>

## FPCGMetadataAttributeBase::GetReadAddressForValueKey_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1795 · function

```
const void * FPCGMetadataAttributeBase::GetReadAddressForValueKey_Unsafe(const PCGMetadataValueKey InValueKey) const
```

AST · строки 1795–1817

```
1797 Если (InValueKey == PCGDefaultValueKey)
1799   Вызывает check(DefaultValue.IsValid())
1800   Возвращает DefaultValue.GetRawPtr()
1803 Если (InValueKey < ValueKeyOffset)
1805   Возвращает ensure(Parent) ? Parent->GetReadAddressForValueKey_Unsafe(InValueKey) : nullptr
1808 Объявляет — const int32 ValueIndex = InValueKey - ValueKeyOffset;
1810 Объявляет — TOptional<FScriptArrayHelper> Helper = MakeArrayHelper();
1811 Если (!Helper || ValueIndex >= Values.Num())
1813   Возвращает nullptr
1816 Возвращает Helper->GetRawPtr(ValueIndex)
```

<a id="sym-570024"></a>

## FPCGMetadataAttributeBase::GetReadAddressFromEntryKey_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1819 · function

```
const void * FPCGMetadataAttributeBase::GetReadAddressFromEntryKey_Unsafe(const PCGMetadataEntryKey InEntryKey) const
```

AST · строки 1819–1822

```
1821 Возвращает GetReadAddressForValueKey_Unsafe(GetValueKey(InEntryKey))
```

<a id="sym-570025"></a>

## FPCGMetadataAttributeBase::SetValueFromProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1824 · function

```
void FPCGMetadataAttributeBase::SetValueFromProperty(PCGMetadataEntryKey ItemKey,const void * SrcPtr,const FProperty * Property)
```

AST · строки 1824–1872

```
1826 Объявляет — using namespace PCG::Private;
1828 Если (!SrcPtr || !Property)
1830   Завершает вызов без значения
1833 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); Helper.IsSet())
1835   Если (!UnderlyingProperty->GetProperty()->Inner->SameType(Property))
1837     Завершает вызов без значения
1840   Объявляет — const int32 ExistingIndex = ItemKey == PCGInvalidEntryKey && ensure(DefaultValue.IsValid()) ? PCG::Private::ExistingIndexForDefaultValue : INDEX_NONE;
1842   Объявляет — PCGMetadataValueKey ValueKeyToAdd = PCGNotFoundValueKey;
1844   Если (UnderlyingProperty->CompressData() && ItemKey != PCGInvalidEntryKey)
1846     Объявляет — bool bValueKeyFound = false;
1847     Если (CachedDesc.IsSingleValue())
1849       Записывает в bValueKeyFound значение FindValues(MakeArrayView(&ValueKeyToAdd, 1), FInValues{TInPlaceType<FInValuesByValue>{}, SrcPtr, 1}, 1)
1851     Иначе
1851       Если (CachedDesc.IsArray())
1853         Объявляет — const FArrayProperty* InnerProperty = CastFieldChecked<FArrayProperty>(UnderlyingProperty->GetProperty()->Inner);
1854         Объявляет — FScriptArrayHelper ArrayHelper(InnerProperty, SrcPtr);
1855         Объявляет — TTuple<const void*, int32> ArrayData[1] = {MakeTuple(ArrayHelper.GetElementPtr(), ArrayHelper.Num())};
1857         Записывает в bValueKeyFound значение FindValues(MakeArrayView(&ValueKeyToAdd, 1), FInValues{TInPlaceType<FInValuesAsArray>{}, ArrayData}, 1)
1860     Вызывает check(!bValueKeyFound || ValueKeyToAdd != PCGNotFoundValueKey)
1863   Если (ValueKeyToAdd == PCGNotFoundValueKey)
1865     Вызывает SetValuesFromValueKeys({ItemKey}, AddValues_Internal(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, SrcPtr, 1}, 1, ExistingIndex), /*bResetDefaultValueOnDefaultValueKey=*/ItemKey==PCGInvalidEntryKey)
1867   Иначе
1869     Вызывает SetValueFromValueKey(ItemKey, ValueKeyToAdd)
```

<a id="sym-570026"></a>

## FPCGMetadataAttributeBase::PreallocateValues

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1874 · function

```
int32 FPCGMetadataAttributeBase::PreallocateValues(TArrayView<PCGMetadataEntryKey * > EntryKeys,bool bLockless)
```

AST · строки 1874–1904

```
1876 Объявляет — int32 StartIndex = INDEX_NONE;
1878 Если (!ensure(UnderlyingProperty))
1880   Возвращает StartIndex
1883 Если (!UnderlyingProperty->CompressData())
1885   Объявляет — PCG::TUniqueScopeLock WriteValueLock(ValueLock, /*bShouldLock=*/!bLockless);
1886   Записывает в StartIndex значение AllocateValues_Unsafe(EntryKeys.Num())
1890 Объявляет — PCG::TUniqueScopeLock WriteEntryMapLock(EntryMapLock, /*bShouldLock=*/!bLockless);
1891 Вызывает EntryToValueKeyMap.Reserve(EntryToValueKeyMap.Num() + EntryKeys.Num())
1893 Если (!UnderlyingProperty->CompressData() && StartIndex != INDEX_NONE)
1895   Цикл — for (int32 i = 0; i < EntryKeys.Num(); ++i)
1897     Объявляет — const PCGMetadataValueKey ValueKey = StartIndex + i + ValueKeyOffset;
1898     Вызывает EntryToValueKeyMap.Emplace(*EntryKeys[i], ValueKey)
1903 Возвращает StartIndex
```

<a id="sym-570027"></a>

## FPCGMetadataAttributeBase::Prepare

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1906 · function

```
void FPCGMetadataAttributeBase::Prepare(int32 Count)
```

AST · строки 1906–1910

```
1908 Объявляет — PCG::TUniqueScopeLock Lock(EntryMapLock);
1909 Вызывает EntryToValueKeyMap.Reserve(EntryToValueKeyMap.Num() + Count)
```

<a id="sym-570028"></a>

## FPCGMetadataAttributeBase::AllocateValues_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1912 · function

```
int32 FPCGMetadataAttributeBase::AllocateValues_Unsafe(int32 Count)
```

AST · строки 1912–1933

```
1914 Если (TOptional<FScriptArrayHelper> Helper = MakeArrayHelper(); Helper.IsSet())
1916   Объявляет — const int32 StartIndex = Helper->Num();
1918   Если (UnderlyingProperty->IsPlainOldData())
1920     Вызывает Helper->AddUninitializedValues(Count)
1922   Иначе
1924     Вызывает Helper->AddValues(Count)
1927   Возвращает StartIndex
1929 Иначе
1931   Возвращает INDEX_NONE
```

<a id="sym-570029"></a>

## FPCGMetadataAttributeBase::GetMetadata

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1935 · function

```
const UPCGMetadata * FPCGMetadataAttributeBase::GetMetadata() const
```

AST · строки 1935–1938

```
1937 Возвращает Metadata ? Metadata->GetTopMetadata() : nullptr
```

<a id="sym-570030"></a>

## FPCGMetadataAttributeBase::SetValueFromValueKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1940 · function

```
void FPCGMetadataAttributeBase::SetValueFromValueKey(PCGMetadataEntryKey EntryKey,PCGMetadataValueKey ValueKey,bool bResetValueOnDefaultValueKey)
```

AST · строки 1940–1944

```
1942 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1943 Вызывает SetValueFromValueKey_Unsafe(EntryKey, ValueKey, bResetValueOnDefaultValueKey)
```

<a id="sym-570031"></a>

## FPCGMetadataAttributeBase::SetValueFromValueKey_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1946 · function

```
void FPCGMetadataAttributeBase::SetValueFromValueKey_Unsafe(PCGMetadataEntryKey EntryKey,PCGMetadataValueKey ValueKey,bool bResetValueOnDefaultValueKey,bool bAllowInvalidEntries)
```

AST · строки 1946–1962

```
1948 Если (EntryKey == PCGInvalidEntryKey)
1950   Вызывает check(bAllowInvalidEntries)
1951   Завершает вызов без значения
1954 Если (ValueKey == PCGDefaultValueKey && bResetValueOnDefaultValueKey)
1956   Вызывает EntryToValueKeyMap.Remove(EntryKey)
1958 Иначе
1960   Записывает в EntryToValueKeyMap.FindOrAdd(EntryKey) значение ValueKey
```

<a id="sym-570032"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1964 · function

```
void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const TTuple<PCGMetadataEntryKey,PCGMetadataValueKey>> & EntryValuePairs,bool bResetValueOnDefaultValueKey)
```

AST · строки 1964–1976

```
1966 Если (EntryValuePairs.IsEmpty())
1968   Завершает вызов без значения
1971 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1972 Перебор — for (const TTuple<PCGMetadataEntryKey, PCGMetadataValueKey>& EntryValuePair : EntryValuePairs)
1974   Вызывает SetValueFromValueKey_Unsafe(EntryValuePair.Key, EntryValuePair.Value, bResetValueOnDefaultValueKey, /*bAllowInvalidEntries=*/true)
```

<a id="sym-570033"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1978 · function

```
void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const PCGMetadataEntryKey> & EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey)
```

AST · строки 1978–1981

```
1980 Вызывает SetValuesFromValueKeys(PCGValueRangeHelpers::MakeConstValueRange(EntryKeys), ValueKeys, bResetValueOnDefaultValueKey)
```

<a id="sym-570034"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1983 · function

```
void FPCGMetadataAttributeBase::SetValuesFromValueKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey)
```

AST · строки 1983–1995

```
1985 Если (EntryKeys.IsEmpty() || EntryKeys.Num() != ValueKeys.Num())
1987   Завершает вызов без значения
1990 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
1991 Цикл — for (int32 i = 0; i < EntryKeys.Num(); ++i)
1993   Вызывает SetValueFromValueKey_Unsafe(EntryKeys[i], ValueKeys[i], bResetValueOnDefaultValueKey, /*bAllowInvalidEntries=*/true)
```

<a id="sym-570035"></a>

## FPCGMetadataAttributeBase::SetValuesFromValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 1997 · function

```
void FPCGMetadataAttributeBase::SetValuesFromValueKeys(const TArrayView<const PCGMetadataEntryKey * const> & EntryKeys,const TArrayView<const PCGMetadataValueKey> & ValueKeys,bool bResetValueOnDefaultValueKey)
```

AST · строки 1997–2009

```
1999 Если (EntryKeys.IsEmpty() || EntryKeys.Num() != ValueKeys.Num())
2001   Завершает вызов без значения
2004 Объявляет — PCG::TUniqueScopeLock WriteLock(EntryMapLock);
2005 Цикл — for (int32 i = 0; i < EntryKeys.Num(); ++i)
2007   Вызывает SetValueFromValueKey_Unsafe(*EntryKeys[i], ValueKeys[i], bResetValueOnDefaultValueKey, /*bAllowInvalidEntries=*/true)
```

<a id="sym-570036"></a>

## FPCGMetadataAttributeBase::AttributePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2012 · function

```
TArray<BucketType> FPCGMetadataAttributeBase::AttributePartition(TConstArrayView<PCGMetadataEntryKey> EntryKeys) const
```

AST · строки 2012–2104

```
2014 Объявляет — using namespace PCG::Private;
2016 Если (!UnderlyingProperty || !UnderlyingProperty->IsValid() || EntryKeys.IsEmpty())
2018   Возвращает {}
2021 Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
2022 Вызывает GetValueKeys(EntryKeys, ValueKeys)
2023 Вызывает check(EntryKeys.Num() == ValueKeys.Num())
2025 Если (UnderlyingProperty->CompressData())
2028   Объявляет — TMap<PCGMetadataValueKey, int32> MappingUniqueValueKeyToIndex;
2029   Объявляет — TArray<BucketType> Result;
2030   Объявляет — const int32 NumEntries = EntryKeys.Num();
2032   Цикл — for (int32 i = 0; i < NumEntries; ++i)
2034     Объявляет — int32* Index = MappingUniqueValueKeyToIndex.Find(ValueKeys[i]);
2035     Если (!Index)
2037       Записывает в Index значение &MappingUniqueValueKeyToIndex.Add(ValueKeys[i], MappingUniqueValueKeyToIndex.Num())
2038       Если (std::is_same_v<BucketType, TBitArray<>>)
2040         Вызывает Result.Emplace_GetRef().Init(false, NumEntries)
2042       Иначе
2044         Вызывает Result.Emplace()
2048     Если (std::is_same_v<BucketType, TBitArray<>>)
2050       Записывает в Result[*Index][i] значение true
2052     Иначе
2054       Вызывает Result[*Index].Add(i)
2058   Возвращает Result
2060 Иначе
2060   Если (CachedDesc.IsSet() || CachedDesc.IsMap())
2063     Возвращает {}
2065   Иначе
2067     Объявляет — const FProperty* InnerProperty = UnderlyingProperty->GetProperty()->Inner;
2069     Объявляет — const bool bIsArray = CachedDesc.IsArray();
2070     Записывает в InnerProperty значение bIsArray ? CastFieldChecked<FArrayProperty>(InnerProperty)->Inner : InnerProperty
2072     Вызывает check(InnerProperty)
2075     Объявляет — PCG::TSharedScopeLock ReadLock(ValueLock);
2077     Объявляет — TArray<TTuple<const void*, int32>> ValuesToCompare;
2078     Вызывает ValuesToCompare.Reserve(ValueKeys.Num())
2080     Цикл — for (int32 i = 0; i < ValueKeys.Num(); ++i)
2082       Объявляет — const void* ValuePtr = GetReadAddressForValueKey_Unsafe(ValueKeys[i]);
2083       Если (bIsArray)
2085         Если (const FScriptArray* ArrayPtr = static_cast<const FScriptArray*>(ValuePtr))
2087           Вызывает ValuesToCompare.Emplace(ArrayPtr->GetData(), ArrayPtr->Num())
2089         Иначе
2092           Вызывает ValuesToCompare.Emplace(nullptr, 0)
2095       Иначе
2097         Вызывает ValuesToCompare.Emplace(ValuePtr, 1)
2101     Возвращает MakePartition<std::conditional_t<std::is_same_v<BucketType, TBitArray<>>, FPartitionResultBucketBitArray, FPartitionResultBucketIndices>>(ValuesToCompare, InnerProperty).Result
```

<a id="sym-570037"></a>

## FPCGMetadataAttributeBase::AttributePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2106 · prototype

```
TArray FPCGMetadataAttributeBase::AttributePartition(TConstArrayView<PCGMetadataEntryKey> EntryKeys) const
```

Реализация для этой записи пока не установлена.

<a id="sym-570038"></a>

## FPCGMetadataAttributeBase::GetValueKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2109 · function

```
TArray PCGMetadataValueKey FPCGMetadataAttributeBase::GetValueKey(PCGMetadataEntryKey EntryKey) const
```

AST · строки 2109–2136

```
2111 Если (EntryKey == PCGInvalidEntryKey)
2113   Возвращает PCGDefaultValueKey
2116 Объявляет — PCGMetadataValueKey ValueKey = PCGDefaultValueKey;
2117 Объявляет — bool bFoundKey = false;
2120 Объявляет — PCG::TSharedScopeLock ReadLock(EntryMapLock);
2121 Если (const PCGMetadataValueKey* FoundLocalKey = EntryToValueKeyMap.Find(EntryKey))
2123   Записывает в ValueKey значение *FoundLocalKey
2124   Записывает в bFoundKey значение true
2128 Если (!bFoundKey && Parent)
2130   Возвращает Parent->GetValueKey(Metadata->GetParentKey(EntryKey))
2132 Иначе
2134   Возвращает ValueKey
```

<a id="sym-570039"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2138 · function

```
void FPCGMetadataAttributeBase::GetValueKeys(const TArrayView<const PCGMetadataEntryKey> & EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

AST · строки 2138–2141

```
2140 Вызывает GetValueKeys(PCGValueRangeHelpers::MakeConstValueRange<PCGMetadataEntryKey>(EntryKeys), OutValueKeys)
```

<a id="sym-570040"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2143 · function

```
void FPCGMetadataAttributeBase::GetValueKeys(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

AST · строки 2143–2155

```
2145 Если (EntryKeys.IsEmpty())
2147   Завершает вызов без значения
2150 Вызывает OutValueKeys.SetNumUninitialized(EntryKeys.Num())
2152 Объявляет — TBitArray<> UnsetValues(true, EntryKeys.Num());
2154 Вызывает GetValueKeys_Internal(EntryKeys, OutValueKeys, UnsetValues, /*bOwnerOfEntryKeysView=*/false)
```

<a id="sym-570041"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2157 · function

```
void FPCGMetadataAttributeBase::GetValueKeys(TArrayView<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

AST · строки 2157–2160

```
2159 Вызывает GetValueKeys(PCGValueRangeHelpers::MakeValueRange<PCGMetadataEntryKey>(EntryKeys), OutValueKeys)
```

<a id="sym-570042"></a>

## FPCGMetadataAttributeBase::GetValueKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2162 · function

```
void FPCGMetadataAttributeBase::GetValueKeys(TPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArray<PCGMetadataValueKey> & OutValueKeys) const
```

AST · строки 2162–2174

```
2164 Если (EntryKeys.IsEmpty())
2166   Завершает вызов без значения
2169 Вызывает OutValueKeys.SetNumUninitialized(EntryKeys.Num())
2171 Объявляет — TBitArray<> UnsetValues(true, EntryKeys.Num());
2173 Вызывает GetValueKeys_Internal(PCGValueRangeHelpers::MakeConstValueRange(EntryKeys), OutValueKeys, UnsetValues, /*bOwnerOfEntryKeysView=*/true)
```

<a id="sym-570043"></a>

## FPCGMetadataAttributeBase::GetValueKeys_Internal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2176 · function

```
void FPCGMetadataAttributeBase::GetValueKeys_Internal(TConstPCGValueRange<PCGMetadataEntryKey> EntryKeys,TArrayView<PCGMetadataValueKey> OutValueKeys,TBitArray<> & UnsetValues,bool bOwnerOfEntryKeysView) const
```

AST · строки 2176–2246

```
2178 Вызывает check(EntryKeys.Num() == OutValueKeys.Num() && OutValueKeys.Num() == UnsetValues.Num())
2180 Объявляет — bool bFoundAllKeys = true;
2181 Объявляет — TConstSetBitIterator<> It(UnsetValues);
2182 Если (!It)
2184   Завершает вызов без значения
2188 Объявляет — PCG::TSharedScopeLock ReadLock(EntryMapLock);
2190 Цикл — for (; It; ++It)
2192   Объявляет — const int32 Index = It.GetIndex();
2193   Объявляет — const PCGMetadataEntryKey EntryKey = EntryKeys[Index];
2195   Объявляет — auto SetValueKey = [Index, &OutValueKeys, &UnsetValues](PCGMetadataValueKey ValueKey) { OutValueKeys[Index] = ValueKey; UnsetValues[Index] = false; };
2201   Если (EntryKey == PCGInvalidEntryKey)
2203     Вызывает SetValueKey(PCGDefaultValueKey)
2205   Иначе
2205     Если (const PCGMetadataValueKey* FoundLocalKey = EntryToValueKeyMap.Find(EntryKey))
2207       Вызывает SetValueKey(*FoundLocalKey)
2209     Иначе
2209       Если (!Parent)
2211         Вызывает SetValueKey(PCGDefaultValueKey)
2213       Иначе
2215         Записывает в bFoundAllKeys значение false
2220 Вызывает ensure(Parent || bFoundAllKeys)
2222 Если (Parent && !bFoundAllKeys)
2224   Объявляет — auto ParentCall = [this, &OutValueKeys, &UnsetValues](TConstPCGValueRange<PCGMetadataEntryKey> CurrentEntryKeys) { // Before querying the parent, we need to update all our entry keys to get them in the parent referential. // At that point, we are owner of our memory, so it is safe to cast Metadata->GetParentKeysWithRange(PCGValueRangeHelpers::MakeValueRange_Unsafe(CurrentEntryKeys), &UnsetValues); Parent->GetValueKeys_Internal(CurrentEntryKeys, OutValueKeys, UnsetValues, /*bOwnerOfEntryKeysView=*/true); };
2234   Если (!bOwnerOfEntryKeysView)
2236     Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> CopiedKeys;
2237     Вызывает CopiedKeys.Reserve(EntryKeys.Num())
2238     Вызывает Algo::Transform(EntryKeys, CopiedKeys, [](const PCGMetadataEntryKey& It) { return It; })
2239     Вызывает ParentCall(PCGValueRangeHelpers::MakeConstValueRange(CopiedKeys))
2241   Иначе
2243     Вызывает ParentCall(EntryKeys)
```

<a id="sym-570044"></a>

## FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2196 · function

```
FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821302(PCGMetadataValueKey ValueKey)
```

Лямбда AST · строки 2196–2199

```
2195 Захват лямбды — [Index, &OutValueKeys, &UnsetValues]
2197 Записывает в OutValueKeys[Index] значение ValueKey
2198 Записывает в UnsetValues[Index] значение false
```

<a id="sym-570045"></a>

## FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2225 · function

```
FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821402(TConstPCGValueRange<PCGMetadataEntryKey> CurrentEntryKeys)
```

Лямбда AST · строки 2225–2230

```
2224 Захват лямбды — [this, &OutValueKeys, &UnsetValues]
2228 Вызывает Metadata->GetParentKeysWithRange(PCGValueRangeHelpers::MakeValueRange_Unsafe(CurrentEntryKeys), &UnsetValues)
2229 Вызывает Parent->GetValueKeys_Internal(CurrentEntryKeys, OutValueKeys, UnsetValues, /*bOwnerOfEntryKeysView=*/true)
```

<a id="sym-570046"></a>

## FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2238 · function

```
FPCGMetadataAttributeBase::GetValueKeys_Internal::__anon067944821502(const PCGMetadataEntryKey& It)
```

Лямбда AST · строки 2238–2238

```
2238 Захват лямбды — []
2238 Возвращает It
```

<a id="sym-570047"></a>

## FPCGMetadataAttributeBase::HasNonDefaultValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2248 · function

```
bool FPCGMetadataAttributeBase::HasNonDefaultValue(PCGMetadataEntryKey EntryKey) const
```

AST · строки 2248–2251

```
2250 Возвращает GetValueKey(EntryKey) != PCGDefaultValueKey
```

<a id="sym-570048"></a>

## FPCGMetadataAttributeBase::ClearEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2253 · function

```
void FPCGMetadataAttributeBase::ClearEntries()
```

Передаёт управление EntryToValueKeyMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2253–2256

```
2255 Вызывает EntryToValueKeyMap.Reset()
```

<a id="sym-570049"></a>

## FPCGMetadataAttributeBase::IsValidName

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2258 · function

```
bool FPCGMetadataAttributeBase::IsValidName(const FString & Name)
```

AST · строки 2258–2269

```
2260 Цикл — for (int32 i = 0; i < Name.Len(); ++i)
2262   Если (!PCGMetadataAttributeBase::IsValidNameCharacter(Name[i]))
2264     Возвращает false
2268 Возвращает true
```

<a id="sym-570050"></a>

## FPCGMetadataAttributeBase::IsValidName

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2271 · function

```
bool FPCGMetadataAttributeBase::IsValidName(const FName & Name)
```

AST · строки 2271–2275

```
2274 Возвращает (Name == NAME_None) || IsValidName(Name.ToString())
```

<a id="sym-570051"></a>

## FPCGMetadataAttributeBase::SanitizeName

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttribute.cpp, строка 2277 · function

```
bool FPCGMetadataAttributeBase::SanitizeName(FString & InOutName)
```

AST · строки 2277–2291

```
2279 Объявляет — bool bAnyCharactersSanitized = false;
2281 Цикл — for (int32 i = 0; i < InOutName.Len(); ++i)
2283   Если (!PCGMetadataAttributeBase::IsValidNameCharacter(InOutName[i]))
2285     Записывает в InOutName[i] значение '_'
2286     Записывает в bAnyCharactersSanitized значение true
2290 Возвращает bAnyCharactersSanitized
```

<a id="sym-570052"></a>

## PCG::Private::LogNotLoadedObjectNotOnGameThread

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataAttributeTraits.cpp, строка 7 · function

```
void PCG::Private::LogNotLoadedObjectNotOnGameThread(const FSoftObjectPath & InObjectPath)
```

Границы Ctags · строки 7–14

```
9 Ветка препроцессора — #if !NO_LOGGING
10   Вызывает PCGLog::LogErrorOnGraph(FText::Format( NSLOCTEXT("PCGMetadataAttributeTraits", "NotGameThread", "Tried to write '{0}' into an Object property, but it wasn't loaded and it is not on the game thread. We can't load objects outside of the game thread."), FText::FromString(InObjectPath.ToString())))
```

<a id="sym-570053"></a>

## PCG::Private::FNullArchive::operator <<

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 18 · function

```
FArchive & PCG::Private::FNullArchive::operator <<(struct FObjectPtr & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 18–21

```
20 Возвращает *this
```

<a id="sym-570054"></a>

## PCG::Private::CreatePropertyFromDesc

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 25 · function

```
FProperty * PCG::Private::CreatePropertyFromDesc(const FPCGMetadataAttributeDesc & Desc,const FFieldVariant PropertyScope)
```

AST · строки 25–225

```
28 Если (Desc.ContainerTypes.Num() > 0)
30   Объявляет — FProperty* Prop = nullptr;
33   Объявляет — FFieldVariant PropertyOwner = PropertyScope;
34   Объявляет — FProperty** ValuePropertyPtr = &Prop;
37   Перебор — for (EPCGMetadataAttributeContainerTypes BagContainerType : Desc.ContainerTypes)
39     Выбор ветви — switch(BagContainerType)
41       Ветка EPCGMetadataAttributeContainerTypes::Array
44         Объявляет — FArrayProperty* ArrayProperty = new FArrayProperty(PropertyOwner, Desc.Name);
45         Записывает в *ValuePropertyPtr значение ArrayProperty
46         Записывает в ValuePropertyPtr значение &ArrayProperty->Inner
47         Записывает в PropertyOwner значение ArrayProperty
48         Выходит из ближайшего цикла или switch — break;
50       Ветка EPCGMetadataAttributeContainerTypes::Set
53         Объявляет — FSetProperty* SetProperty = new FSetProperty(PropertyOwner, Desc.Name);
54         Записывает в *ValuePropertyPtr значение SetProperty
55         Записывает в ValuePropertyPtr значение &SetProperty->ElementProp
56         Записывает в PropertyOwner значение SetProperty
57         Выходит из ближайшего цикла или switch — break;
59       Ветка EPCGMetadataAttributeContainerTypes::Map
62         Объявляет — FMapProperty* MapProperty = new FMapProperty(PropertyOwner, Desc.Name);
63         Записывает в *ValuePropertyPtr значение MapProperty
64         Записывает в ValuePropertyPtr значение &MapProperty->ValueProp
65         Записывает в PropertyOwner значение MapProperty
68         Объявляет — FPCGMetadataAttributeDesc KeyDesc;
69         Записывает в KeyDesc.ValueType значение Desc.KeyType
70         Записывает в KeyDesc.ValueTypeObject значение Desc.KeyTypeObject
71         Записывает в KeyDesc.Name значение Desc.Name
72         Объявляет — FProperty* KeyProp = CreatePropertyFromDesc(KeyDesc, PropertyOwner);
73         Если (!KeyProp)
75           Операция — delete MapProperty
76           Возвращает nullptr
79         Записывает в MapProperty->KeyProp значение KeyProp
80         Выходит из ближайшего цикла или switch — break;
82       Ветка default
83         Вызывает ensureMsgf(false, TEXT("Unsupported container type %s"), *UEnum::GetValueAsString(BagContainerType))
84         Выходит из ближайшего цикла или switch — break;
89   Объявляет — FPCGMetadataAttributeDesc InnerDesc = Desc;
90   Вызывает InnerDesc.ContainerTypes.Reset()
91   Записывает в *ValuePropertyPtr значение CreatePropertyFromDesc(InnerDesc, PropertyOwner)
93   Если (*ValuePropertyPtr == nullptr)
95     Операция — delete Prop
96     Возвращает nullptr
98   Иначе
100     Возвращает Prop
104 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
106 Выбор ветви — switch (Desc.ValueType)
108   Ветка EPCGMetadataTypes::Boolean
110     Объявляет — FBoolProperty* Prop = new FBoolProperty(PropertyScope, Desc.Name);
111     Вызывает Prop->SetBoolSize(sizeof(bool), true)
112     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
113     Возвращает Prop
115   Ветка EPCGMetadataTypes::Byte
117     Объявляет — FByteProperty* Prop = new FByteProperty(PropertyScope, Desc.Name);
118     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
119     Возвращает Prop
121   Ветка EPCGMetadataTypes::Integer32
123     Объявляет — FIntProperty* Prop = new FIntProperty(PropertyScope, Desc.Name);
124     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
125     Возвращает Prop
127   Ветка EPCGMetadataTypes::Integer64
129     Объявляет — FInt64Property* Prop = new FInt64Property(PropertyScope, Desc.Name);
130     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
131     Возвращает Prop
133   Ветка EPCGMetadataTypes::Float
135     Объявляет — FFloatProperty* Prop = new FFloatProperty(PropertyScope, Desc.Name);
136     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
137     Возвращает Prop
139   Ветка EPCGMetadataTypes::Double
141     Объявляет — FDoubleProperty* Prop = new FDoubleProperty(PropertyScope, Desc.Name);
142     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
143     Возвращает Prop
145   Ветка EPCGMetadataTypes::Name
147     Объявляет — FNameProperty* Prop = new FNameProperty(PropertyScope, Desc.Name);
148     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
149     Возвращает Prop
151   Ветка EPCGMetadataTypes::String
153     Объявляет — FStrProperty* Prop = new FStrProperty(PropertyScope, Desc.Name);
154     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
155     Возвращает Prop
157   Ветка EPCGMetadataTypes::Text
159     Объявляет — FTextProperty* Prop = new FTextProperty(PropertyScope, Desc.Name);
160     Возвращает Prop
162   Ветка EPCGMetadataTypes::Enum
163     Если (const UEnum* Enum = Cast<UEnum>(Desc.ValueTypeObject))
165       Объявляет — FEnumProperty* Prop = new FEnumProperty(PropertyScope, Desc.Name);
166       Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
167       Объявляет — FNumericProperty* UnderlyingProp = new FByteProperty(Prop, "UnderlyingType");
168       Вызывает UnderlyingProp->SetPropertyFlags(CPF_HasGetValueTypeHash | CPF_IsPlainOldData)
169       Вызывает Prop->SetEnum(const_cast<UEnum*>(Enum))
170       Вызывает Prop->AddCppProperty(UnderlyingProp)
171       Возвращает Prop
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EPCGMetadataTypes::SoftObjectPath
175     Записывает в ScriptStruct значение TBaseStructure<FSoftObjectPath>::Get()
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EPCGMetadataTypes::SoftClassPath
178     Записывает в ScriptStruct значение TBaseStructure<FSoftClassPath>::Get()
179     Выходит из ближайшего цикла или switch — break;
180   Ветка EPCGMetadataTypes::Vector2
181     Записывает в ScriptStruct значение TBaseStructure<FVector2D>::Get()
182     Выходит из ближайшего цикла или switch — break;
183   Ветка EPCGMetadataTypes::Vector
184     Записывает в ScriptStruct значение TBaseStructure<FVector>::Get()
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EPCGMetadataTypes::Vector4
187     Записывает в ScriptStruct значение TBaseStructure<FVector4>::Get()
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EPCGMetadataTypes::Quaternion
190     Записывает в ScriptStruct значение TBaseStructure<FQuat>::Get()
191     Выходит из ближайшего цикла или switch — break;
192   Ветка EPCGMetadataTypes::Rotator
193     Записывает в ScriptStruct значение TBaseStructure<FRotator>::Get()
194     Выходит из ближайшего цикла или switch — break;
195   Ветка EPCGMetadataTypes::Transform
196     Записывает в ScriptStruct значение TBaseStructure<FTransform>::Get()
197     Выходит из ближайшего цикла или switch — break;
198   Ветка EPCGMetadataTypes::Struct
199     Записывает в ScriptStruct значение Cast<UScriptStruct>(Desc.ValueTypeObject)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка default
202     Вызывает ensureMsgf(false, TEXT("Unhandled type %s"), *UEnum::GetValueAsString(Desc.ValueType))
205 Если (ScriptStruct)
207   Объявляет — FStructProperty* Prop = new FStructProperty(PropertyScope, Desc.Name);
209   Записывает в Prop->Struct значение const_cast<UScriptStruct*>(ScriptStruct)
211   Если (ScriptStruct->GetCppStructOps() && ScriptStruct->GetCppStructOps()->HasGetTypeHash())
213     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
216   Если (ScriptStruct->StructFlags & STRUCT_HasInstancedReference)
218     Вызывает Prop->SetPropertyFlags(CPF_ContainsInstancedReference)
221   Возвращает Prop
224 Возвращает nullptr
```

<a id="sym-570055"></a>

## PCG::Private::CopyArray

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 232 · function

```
void PCG::Private::CopyArray(const FArrayProperty * InProperty,void * DestPtr,const void * SrcPtr,int32 Count)
```

AST с фрагментами · строки 232–290

```
234 Объявляет — const FProperty* Inner = InProperty ? InProperty->Inner : nullptr;
236 Если (!Inner || Count <= 0 || !DestPtr || !SrcPtr)
238   Завершает вызов без значения
241 Объявляет — size_t Size = Inner->GetElementSize();
242 Объявляет — const uint8* SrcData = (uint8*)SrcPtr;
243 Объявляет — uint8* DestData = (uint8*)DestPtr;
244 Если (!(Inner->PropertyFlags & CPF_IsPlainOldData))
250   Если (AutoRTFM::IsClosed() && (Inner->GetClass() == FObjectProperty::StaticClass()))
252     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
256       Объявляет — UE::RemoteExecutor::FSpeculationExecutionScope AvoidMigrationsInTheOpen;
264     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { // This optimization assumes that `FObjectProperty` is just backed by a `TObjectPtr` which when copying // does not do any heap allocations, just pulls over the pointer to the underlying `UObject` and then // marks it as reachable for incremental reachability analysis. Lets check that this is still the case // here so that if anyone ever changes that in future this line will shout at them! static_assert(std::is_same_v<decltype(FObjectProperty::GetDefaultPropertyValue()), TObjectPtr<UObject>>)
272     Цикл — for (int32 i = 0; i < Count; i++)
274       Вызывает Inner->CopyCompleteValue(DestData + i * Size, SrcData + i * Size)
276   Операция — ;
278 Иначе
280   Цикл — for (int32 i = 0; i < Count; i++)
282     Вызывает Inner->CopyCompleteValue(DestData + i * Size, SrcData + i * Size)
```

<a id="sym-570056"></a>

## PCG::Private::ComputeHash

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 292 · function

```
TOptional<int32> PCG::Private::ComputeHash(const FProperty * InProperty,const void * InValuePtr,const int32 InCount)
```

AST · строки 292–315

```
294 Вызывает check(InProperty)
297 Если (InCount == 0)
299   Возвращает 0
302 Если (!InValuePtr)
304   Возвращает {}
307 Объявляет — const int32 ElementSize = InProperty->GetElementSize();
308 Объявляет — int32 Result = InProperty->GetValueTypeHash(InValuePtr);
309 Цикл — for (int32 i = 1; i < InCount; i++)
311   Записывает в Result значение HashCombine(Result, InProperty->GetValueTypeHash(static_cast<const uint8*>(InValuePtr) + i * ElementSize))
314 Возвращает Result
```

<a id="sym-570057"></a>

## PCG::Private::CompareArrays

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 317 · function

```
bool PCG::Private::CompareArrays(const FProperty * InProperty,const void * LHSPtr,const int32 LHSCount,const void * RHSPtr,const int32 RHSCount)
```

AST · строки 317–351

```
319 Вызывает check(InProperty)
321 Если (LHSCount != RHSCount)
323   Возвращает false
327 Если (LHSCount == 0)
329   Возвращает true
333 Если (!LHSPtr || !RHSPtr)
335   Возвращает false
338 Объявляет — const int32 ElementSize = InProperty->GetElementSize();
339 Цикл — for (int32 i = 0; i < LHSCount; i++)
341   Объявляет — const void* LHSValue = static_cast<const uint8*>(LHSPtr) + i * ElementSize;
342   Объявляет — const void* RHSValue = static_cast<const uint8*>(RHSPtr) + i * ElementSize;
344   Если (!InProperty->Identical(LHSValue, RHSValue))
346     Возвращает false
350 Возвращает true
```

<a id="sym-570058"></a>

## PCGMetadataAttributeDesc::IsObjectType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 356 · function

```
bool PCGMetadataAttributeDesc::IsObjectType(const EPCGMetadataTypes InType)
```

AST · строки 356–360

```
358 Возвращает InType == EPCGMetadataTypes::SoftObject || InType == EPCGMetadataTypes::Object || InType == EPCGMetadataTypes::SoftClass || InType == EPCGMetadataTypes::Class
```

<a id="sym-570059"></a>

## PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 362 · function

```
bool PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject(const EPCGMetadataTypes InType)
```

AST · строки 362–365

```
364 Возвращает InType == EPCGMetadataTypes::Struct || InType == EPCGMetadataTypes::Enum || IsObjectType(InType)
```

<a id="sym-570060"></a>

## FPCGMetadataAttributeDesc::IsSameType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 376 · function

```
bool FPCGMetadataAttributeDesc::IsSameType(const FPCGMetadataAttributeDesc & Other) const
```

AST · строки 376–383

```
378 Возвращает ValueType == Other.ValueType && ContainerTypes == Other.ContainerTypes && ValueTypeObject == Other.ValueTypeObject && KeyType == Other.KeyType && KeyTypeObject == Other.KeyTypeObject
```

<a id="sym-570061"></a>

## FPCGMetadataAttributeDesc::IsCompatible

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 385 · function

```
bool FPCGMetadataAttributeDesc::IsCompatible(const FPCGMetadataAttributeDesc & Other) const
```

AST · строки 385–408

```
387 Если (ContainerTypes != Other.ContainerTypes)
389   Возвращает false
392 Объявляет — auto ClassCompatible = [](EPCGMetadataTypes InType, const TObjectPtr<const UObject>& InTypeObject, EPCGMetadataTypes OtherType, const TObjectPtr<const UObject>& OtherTypeObject) { if (PCGMetadataAttributeDesc::IsObjectType(InType) && PCGMetadataAttributeDesc::IsObjectType(OtherType)) { const UClass* InTypeClass = Cast<const UClass>(InTypeObject); const UClass* OtherTypeClass = Cast<const UClass>(OtherTypeObject); return InTypeClass && OtherTypeClass && InTypeClass->IsChildOf(OtherTypeClass); } else { return InType == OtherType && InTypeObject == OtherTypeObject; } };
406 Возвращает ClassCompatible(ValueType, ValueTypeObject, Other.ValueType, Other.ValueTypeObject) && (!IsMap() || ClassCompatible(KeyType, KeyTypeObject, Other.KeyType, Other.KeyTypeObject))
```

<a id="sym-570062"></a>

## FPCGMetadataAttributeDesc::IsCompatible::__anon776a18770102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 393 · function

```
FPCGMetadataAttributeDesc::IsCompatible::__anon776a18770102(EPCGMetadataTypes InType, const TObjectPtr<const UObject>& InTypeObject, EPCGMetadataTypes OtherType, const TObjectPtr<const UObject>& OtherTypeObject)
```

Лямбда AST · строки 393–404

```
392 Захват лямбды — []
394 Если (PCGMetadataAttributeDesc::IsObjectType(InType) && PCGMetadataAttributeDesc::IsObjectType(OtherType))
396   Объявляет — const UClass* InTypeClass = Cast<const UClass>(InTypeObject);
397   Объявляет — const UClass* OtherTypeClass = Cast<const UClass>(OtherTypeObject);
398   Возвращает InTypeClass && OtherTypeClass && InTypeClass->IsChildOf(OtherTypeClass)
400 Иначе
402   Возвращает InType == OtherType && InTypeObject == OtherTypeObject
```

<a id="sym-570063"></a>

## FPCGMetadataAttributeDesc::IsValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 410 · function

```
bool FPCGMetadataAttributeDesc::IsValid() const
```

AST · строки 410–438

```
412 Объявляет — auto ValidType = [](EPCGMetadataTypes InType, const TObjectPtr<const UObject>& InTypeObject) { if (InType >= EPCGMetadataTypes::Count) { return false; } return !PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject(InType) || InTypeObject != nullptr; };
422 Если (ContainerTypes.Num() >= 2)
424   Возвращает false
427 Если (!ValidType(ValueType, ValueTypeObject))
429   Возвращает false
432 Если (!ContainerTypes.IsEmpty() && ContainerTypes[0] == EPCGMetadataAttributeContainerTypes::Map && !ValidType(KeyType, KeyTypeObject))
434   Возвращает false
437 Возвращает true
```

<a id="sym-570064"></a>

## FPCGMetadataAttributeDesc::IsValid::__anon776a18770202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 413 · function

```
FPCGMetadataAttributeDesc::IsValid::__anon776a18770202(EPCGMetadataTypes InType, const TObjectPtr<const UObject>& InTypeObject)
```

Лямбда AST · строки 413–420

```
412 Захват лямбды — []
414 Если (InType >= EPCGMetadataTypes::Count)
416   Возвращает false
419 Возвращает !PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject(InType) || InTypeObject != nullptr
```

<a id="sym-570065"></a>

## FPCGMetadataAttributeDesc::operator ==

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 440 · function

```
bool FPCGMetadataAttributeDesc::operator ==(const FPCGMetadataAttributeDesc & Other) const
```

AST · строки 440–443

```
442 Возвращает Name == Other.Name && IsSameType(Other)
```

<a id="sym-570066"></a>

## FPCGMetadataAttributeDesc::FixLegacyTypeId

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 445 · function

```
void FPCGMetadataAttributeDesc::FixLegacyTypeId()
```

AST · строки 445–494

```
447 Объявляет — auto FixType = [](EPCGMetadataTypes& InOutType, TObjectPtr<const UObject>& InOutTypeObject) { if (InOutType == EPCGMetadataTypes::Struct) { auto AssignType = [&InOutType, &InOutTypeObject](EPCGMetadataTypes NewType) { InOutType = NewType; InOutTypeObject = nullptr; }; if (InOutTypeObject == TBaseStructure<FVector2D>::Get()) { AssignType(EPCGMetadataTypes::Vector2); } else if (InOutTypeObject == TBaseStructure<FVector>::Get()) { AssignType(EPCGMetadataTypes::Vector); } else if (InOutTypeObject == TBaseStructure<FVector4>::Get()) { AssignType(EPCGMetadataTypes::Vector4); } else if (InOutTypeObject == TBaseStructure<FRotator>::Get()) { AssignType(EPCGMetadataTypes::Rotator); } else if (InOutTypeObject == TBaseStructure<FQuat>::Get()) { AssignType(EPCGMetadataTypes::Quaternion); } else if (InOutTypeObject == TBaseStructure<FTransform>::Get()) { AssignType(EPCGMetadataTypes::Transform); } else if (InOutTypeObject == TBaseStructure<FSoftObjectPath>::Get()) { AssignType(EPCGMetadataTypes::SoftObjectPath); } else if (InOutTypeObject == TBaseStructure<FSoftClassPath>::Get()) { AssignType(EPCGMetadataTypes::SoftClassPath); } } };
492 Вызывает FixType(ValueType, ValueTypeObject)
493 Вызывает FixType(KeyType, KeyTypeObject)
```

<a id="sym-570067"></a>

## FPCGMetadataAttributeDesc::FixLegacyTypeId::__anon776a18770302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 448 · function

```
FPCGMetadataAttributeDesc::FixLegacyTypeId::__anon776a18770302(EPCGMetadataTypes& InOutType, TObjectPtr<const UObject>& InOutTypeObject)
```

Лямбда AST · строки 448–490

```
447 Захват лямбды — []
449 Если (InOutType == EPCGMetadataTypes::Struct)
451   Объявляет — auto AssignType = [&InOutType, &InOutTypeObject](EPCGMetadataTypes NewType) { InOutType = NewType; InOutTypeObject = nullptr; };
457   Если (InOutTypeObject == TBaseStructure<FVector2D>::Get())
459     Вызывает AssignType(EPCGMetadataTypes::Vector2)
461   Иначе
461     Если (InOutTypeObject == TBaseStructure<FVector>::Get())
463       Вызывает AssignType(EPCGMetadataTypes::Vector)
465     Иначе
465       Если (InOutTypeObject == TBaseStructure<FVector4>::Get())
467         Вызывает AssignType(EPCGMetadataTypes::Vector4)
469       Иначе
469         Если (InOutTypeObject == TBaseStructure<FRotator>::Get())
471           Вызывает AssignType(EPCGMetadataTypes::Rotator)
473         Иначе
473           Если (InOutTypeObject == TBaseStructure<FQuat>::Get())
475             Вызывает AssignType(EPCGMetadataTypes::Quaternion)
477           Иначе
477             Если (InOutTypeObject == TBaseStructure<FTransform>::Get())
479               Вызывает AssignType(EPCGMetadataTypes::Transform)
481             Иначе
481               Если (InOutTypeObject == TBaseStructure<FSoftObjectPath>::Get())
483                 Вызывает AssignType(EPCGMetadataTypes::SoftObjectPath)
485               Иначе
485                 Если (InOutTypeObject == TBaseStructure<FSoftClassPath>::Get())
487                   Вызывает AssignType(EPCGMetadataTypes::SoftClassPath)
```

<a id="sym-570068"></a>

## FPCGMetadataAttributeDesc::FixLegacyTypeId::__anon776a18770302::__anon776a18770402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 452 · function

```
FPCGMetadataAttributeDesc::FixLegacyTypeId::__anon776a18770302::__anon776a18770402(EPCGMetadataTypes NewType)
```

Лямбда AST · строки 452–455

```
451 Захват лямбды — [&InOutType, &InOutTypeObject]
453 Записывает в InOutType значение NewType
454 Записывает в InOutTypeObject значение nullptr
```

<a id="sym-570069"></a>

## FPCGMetadataAttributeDesc::IsSingleValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 496 · function

```
bool FPCGMetadataAttributeDesc::IsSingleValue() const
```

AST · строки 496–499

```
498 Возвращает ContainerTypes.IsEmpty() || ContainerTypes[0] == EPCGMetadataAttributeContainerTypes::None
```

<a id="sym-570070"></a>

## FPCGMetadataAttributeDesc::IsArray

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 501 · function

```
bool FPCGMetadataAttributeDesc::IsArray() const
```

AST · строки 501–504

```
503 Возвращает !ContainerTypes.IsEmpty() && ContainerTypes[0] == EPCGMetadataAttributeContainerTypes::Array
```

<a id="sym-570071"></a>

## FPCGMetadataAttributeDesc::IsSet

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 506 · function

```
bool FPCGMetadataAttributeDesc::IsSet() const
```

AST · строки 506–509

```
508 Возвращает !ContainerTypes.IsEmpty() && ContainerTypes[0] == EPCGMetadataAttributeContainerTypes::Set
```

<a id="sym-570072"></a>

## FPCGMetadataAttributeDesc::IsMap

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 511 · function

```
bool FPCGMetadataAttributeDesc::IsMap() const
```

AST · строки 511–514

```
513 Возвращает !ContainerTypes.IsEmpty() && ContainerTypes[0] == EPCGMetadataAttributeContainerTypes::Map
```

<a id="sym-570073"></a>

## FPCGMetadataAttributeDesc::ContainsObject

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 516 · function

```
bool FPCGMetadataAttributeDesc::ContainsObject() const
```

AST · строки 516–519

```
518 Возвращает PCGMetadataAttributeDesc::IsObjectType(ValueType) || (IsMap() && PCGMetadataAttributeDesc::IsObjectType(KeyType))
```

<a id="sym-570074"></a>

## FPCGMetadataAttributeDesc::GetTypeString

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 521 · function

```
FString FPCGMetadataAttributeDesc::GetTypeString() const
```

AST · строки 521–570

```
523 Объявляет — const UEnum* TypeEnum = StaticEnum<EPCGMetadataTypes>();
524 Вызывает check(TypeEnum)
526 Объявляет — TStringBuilder<256> Builder;
528 Объявляет — auto FillTypeStr = [TypeEnum, &Builder](EPCGMetadataTypes InType, const UObject* InTypeObject) { Builder += TypeEnum->GetNameStringByValue(static_cast<int64>(InType)); if (PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject(InType)) { Builder += TEXT("<"); Builder += InTypeObject ? InTypeObject->GetName() : TEXT("UNKNOWN"); Builder += TEXT(">"); } };
540 Если (IsSingleValue())
542   Вызывает FillTypeStr(ValueType, ValueTypeObject)
544 Иначе
544   Если (IsArray())
546     Обновляет Builder операцией += с TEXT("Array<")
547     Вызывает FillTypeStr(ValueType, ValueTypeObject)
548     Обновляет Builder операцией += с TEXT(">")
550   Иначе
550     Если (IsSet())
552       Обновляет Builder операцией += с TEXT("Set<")
553       Вызывает FillTypeStr(ValueType, ValueTypeObject)
554       Обновляет Builder операцией += с TEXT(">")
556     Иначе
556       Если (IsMap())
558         Обновляет Builder операцией += с TEXT("Map<")
559         Вызывает FillTypeStr(KeyType, KeyTypeObject)
560         Обновляет Builder операцией += с TEXT(",")
561         Вызывает FillTypeStr(ValueType, ValueTypeObject)
562         Обновляет Builder операцией += с TEXT(">")
564       Иначе
566         Вызывает checkNoEntry()
569 Возвращает Builder.ToString()
```

<a id="sym-570075"></a>

## FPCGMetadataAttributeDesc::GetTypeString::__anon776a18770502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 529 · function

```
FPCGMetadataAttributeDesc::GetTypeString::__anon776a18770502(EPCGMetadataTypes InType, const UObject* InTypeObject)
```

Лямбда AST · строки 529–538

```
528 Захват лямбды — [TypeEnum, &Builder]
530 Обновляет Builder операцией += с TypeEnum->GetNameStringByValue(static_cast<int64>(InType))
532 Если (PCGMetadataAttributeDesc::ShouldTypeRequireTypeObject(InType))
534   Обновляет Builder операцией += с TEXT("<")
535   Обновляет Builder операцией += с InTypeObject ? InTypeObject->GetName() : TEXT("UNKNOWN")
536   Обновляет Builder операцией += с TEXT(">")
```

<a id="sym-570076"></a>

## FPCGMetadataAttributeDesc::ConvertToArray

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 572 · function

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::ConvertToArray() const
```

AST · строки 572–583

```
574 Объявляет — FPCGMetadataAttributeDesc Result = *this;
575 Если (!IsArray())
577   Записывает в Result.ContainerTypes значение {EPCGMetadataAttributeContainerTypes::Array}
578   Записывает в Result.KeyType значение EPCGMetadataTypes::Unknown
579   Записывает в Result.KeyTypeObject значение nullptr
582 Возвращает Result
```

<a id="sym-570077"></a>

## FPCGMetadataAttributeDesc::ConvertToSingleValue

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 585 · function

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::ConvertToSingleValue() const
```

AST · строки 585–596

```
587 Объявляет — FPCGMetadataAttributeDesc Result = *this;
588 Если (!IsSingleValue())
590   Вызывает Result.ContainerTypes.Empty()
591   Записывает в Result.KeyType значение EPCGMetadataTypes::Unknown
592   Записывает в Result.KeyTypeObject значение nullptr
595 Возвращает Result
```

<a id="sym-570078"></a>

## FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 598 · function

```
void FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath()
```

AST · строки 598–617

```
601 Объявляет — auto FixDesc = [](EPCGMetadataTypes& InType, TObjectPtr<const UObject>& InTypeObject) { if (InType == EPCGMetadataTypes::Object || InType == EPCGMetadataTypes::SoftObject) { InType = EPCGMetadataTypes::SoftObjectPath; InTypeObject = nullptr; } else if (InType == EPCGMetadataTypes::Class || InType == EPCGMetadataTypes::SoftClass) { InType = EPCGMetadataTypes::SoftClassPath; InTypeObject = nullptr; } };
615 Вызывает FixDesc(ValueType, ValueTypeObject)
616 Вызывает FixDesc(KeyType, KeyTypeObject)
```

<a id="sym-570079"></a>

## FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath::__anon776a18770602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 602 · function

```
FPCGMetadataAttributeDesc::ConvertObjectsToSoftPath::__anon776a18770602(EPCGMetadataTypes& InType, TObjectPtr<const UObject>& InTypeObject)
```

Лямбда AST · строки 602–613

```
601 Захват лямбды — []
603 Если (InType == EPCGMetadataTypes::Object || InType == EPCGMetadataTypes::SoftObject)
605   Записывает в InType значение EPCGMetadataTypes::SoftObjectPath
606   Записывает в InTypeObject значение nullptr
608 Иначе
608   Если (InType == EPCGMetadataTypes::Class || InType == EPCGMetadataTypes::SoftClass)
610     Записывает в InType значение EPCGMetadataTypes::SoftClassPath
611     Записывает в InTypeObject значение nullptr
```

<a id="sym-570080"></a>

## FPCGMetadataAttributeDesc::CreateFromProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 619 · function

```
FPCGMetadataAttributeDesc FPCGMetadataAttributeDesc::CreateFromProperty(const FProperty * InProperty)
```

AST · строки 619–792

```
621 Если (!InProperty)
623   Возвращает {}
626 Объявляет — auto SetupProperty = [](const FProperty* InProperty, EPCGMetadataTypes& OutType, TObjectPtr<const UObject>& OutTypeObject) -> bool { if (!InProperty) { return false; } bool bValid = true; if (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty)) { if (NumericProperty->IsA<FDoubleProperty>()) { OutType = EPCGMetadataTypes::Double; } else if (NumericProperty->IsA<FFloatProperty>()) { OutType = EPCGMetadataTypes::Float; } else if (NumericProperty->IsA<FInt64Property>() || NumericProperty->IsA<FUInt64Property>()) { OutType = EPCGMetadataTypes::Integer64; } else if (NumericProperty->IsA<FIntProperty>() || NumericProperty->IsA<FUInt32Property>()) { OutType = EPCGMetadataTypes::Integer32; } else { // @todo_pcg: In case of int16/int8 it doesn't work. bValid = false; } } else if (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty)) { // For Bool properties we have to be extra careful if they match packed properties, as it will not be readable as a bool exactly. // @todo_pcg: Support those down the line if (BoolProperty->IsNativeBool()) { OutType = EPCGMetadataTypes::Boolean; } else { bValid = false; } } else if (const FStrProperty* StringProperty = CastField<FStrProperty>(InProperty)) { OutType = EPCGMetadataTypes::String; } else if (const FNameProperty* NameProperty = CastField<FNameProperty>(InProperty)) { OutType = EPCGMetadataTypes::Name; } else if (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty)) { OutType = EPCGMetadataTypes::Enum; OutTypeObject = EnumProperty->GetEnum(); } else if (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InProperty)) { OutType = EPCGMetadataTypes::SoftClass; OutTypeObject = SoftClassProperty->MetaClass; } else if (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty)) { OutType = EPCGMetadataTypes::SoftObject; OutTypeObject = SoftObjectProperty->PropertyClass; } else if (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty)) { OutType = EPCGMetadataTypes::Class; OutTypeObject = ClassProperty->MetaClass; } else if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty)) { OutType = EPCGMetadataTypes::Object; OutTypeObject = ObjectProperty->PropertyClass; } else if (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty)) { if (StructProperty->Struct == TBaseStructure<FVector>::Get()) { OutType = EPCGMetadataTypes::Vector; } else if (StructProperty->Struct == TBaseStructure<FVector4>::Get()) { OutType = EPCGMetadataTypes::Vector4; } else if (StructProperty->Struct == TBaseStructure<FQuat>::Get()) { OutType = EPCGMetadataTypes::Quaternion; } else if (StructProperty->Struct == TBaseStructure<FTransform>::Get()) { OutType = EPCGMetadataTypes::Transform; } else if (StructProperty->Struct == TBaseStructure<FRotator>::Get()) { OutType = EPCGMetadataTypes::Rotator; } else if (StructProperty->Struct == TBaseStructure<FVector2D>::Get()) { OutType = EPCGMetadataTypes::Vector2; } else if (StructProperty->Struct == TBaseStructure<FSoftObjectPath>::Get()) { OutType = EPCGMetadataTypes::SoftObjectPath; } else if (StructProperty->Struct == TBaseStructure<FSoftClassPath>::Get()) { OutType = EPCGMetadataTypes::SoftClassPath; } else { OutType = EPCGMetadataTypes::Struct; OutTypeObject = StructProperty->Struct; } } else { bValid = false; } return bValid; };
753 Объявляет — FPCGMetadataAttributeDesc Result{};
755 Объявляет — const UStruct* PropertyOuter = InProperty->GetOwnerStruct();
756 Объявляет — const FName PropertyName = PropertyOuter ? *PropertyOuter->GetAuthoredNameForField(InProperty) : InProperty->GetFName();
757 Записывает в Result.Name значение PropertyName
759 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
761   Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Array)
762   Если (!SetupProperty(ArrayProperty->Inner, Result.ValueType, Result.ValueTypeObject))
764     Возвращает {}
767 Иначе
767   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InProperty))
769     Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Set)
770     Если (!SetupProperty(SetProperty->ElementProp, Result.ValueType, Result.ValueTypeObject))
772       Возвращает {}
775   Иначе
775     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InProperty))
777       Вызывает Result.ContainerTypes.Add(EPCGMetadataAttributeContainerTypes::Map)
778       Если (!SetupProperty(MapProperty->ValueProp, Result.ValueType, Result.ValueTypeObject) || !SetupProperty(MapProperty->KeyProp, Result.KeyType, Result.KeyTypeObject))
780         Возвращает {}
783     Иначе
783       Если (InProperty)
785         Если (!SetupProperty(InProperty, Result.ValueType, Result.ValueTypeObject))
787           Возвращает {}
791 Возвращает Result
```

<a id="sym-570081"></a>

## FPCGMetadataAttributeDesc::CreateFromProperty::__anon776a18770702

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 627 · function

```
bool FPCGMetadataAttributeDesc::CreateFromProperty::__anon776a18770702(const FProperty* InProperty, EPCGMetadataTypes& OutType, TObjectPtr<const UObject>& OutTypeObject)
```

Лямбда AST · строки 627–751

```
626 Захват лямбды — []
628 Если (!InProperty)
630   Возвращает false
633 Объявляет — bool bValid = true;
635 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
637   Если (NumericProperty->IsA<FDoubleProperty>())
639     Записывает в OutType значение EPCGMetadataTypes::Double
641   Иначе
641     Если (NumericProperty->IsA<FFloatProperty>())
643       Записывает в OutType значение EPCGMetadataTypes::Float
645     Иначе
645       Если (NumericProperty->IsA<FInt64Property>() || NumericProperty->IsA<FUInt64Property>())
647         Записывает в OutType значение EPCGMetadataTypes::Integer64
649       Иначе
649         Если (NumericProperty->IsA<FIntProperty>() || NumericProperty->IsA<FUInt32Property>())
651           Записывает в OutType значение EPCGMetadataTypes::Integer32
653         Иначе
656           Записывает в bValid значение false
659 Иначе
659   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
663     Если (BoolProperty->IsNativeBool())
665       Записывает в OutType значение EPCGMetadataTypes::Boolean
667     Иначе
669       Записывает в bValid значение false
672   Иначе
672     Если (const FStrProperty* StringProperty = CastField<FStrProperty>(InProperty))
674       Записывает в OutType значение EPCGMetadataTypes::String
676     Иначе
676       Если (const FNameProperty* NameProperty = CastField<FNameProperty>(InProperty))
678         Записывает в OutType значение EPCGMetadataTypes::Name
680       Иначе
680         Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
682           Записывает в OutType значение EPCGMetadataTypes::Enum
683           Записывает в OutTypeObject значение EnumProperty->GetEnum()
685         Иначе
685           Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InProperty))
687             Записывает в OutType значение EPCGMetadataTypes::SoftClass
688             Записывает в OutTypeObject значение SoftClassProperty->MetaClass
690           Иначе
690             Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty))
692               Записывает в OutType значение EPCGMetadataTypes::SoftObject
693               Записывает в OutTypeObject значение SoftObjectProperty->PropertyClass
695             Иначе
695               Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty))
697                 Записывает в OutType значение EPCGMetadataTypes::Class
698                 Записывает в OutTypeObject значение ClassProperty->MetaClass
700               Иначе
700                 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
702                   Записывает в OutType значение EPCGMetadataTypes::Object
703                   Записывает в OutTypeObject значение ObjectProperty->PropertyClass
705                 Иначе
705                   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
707                     Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
709                       Записывает в OutType значение EPCGMetadataTypes::Vector
711                     Иначе
711                       Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
713                         Записывает в OutType значение EPCGMetadataTypes::Vector4
715                       Иначе
715                         Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
717                           Записывает в OutType значение EPCGMetadataTypes::Quaternion
719                         Иначе
719                           Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
721                             Записывает в OutType значение EPCGMetadataTypes::Transform
723                           Иначе
723                             Если (StructProperty->Struct == TBaseStructure<FRotator>::Get())
725                               Записывает в OutType значение EPCGMetadataTypes::Rotator
727                             Иначе
727                               Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
729                                 Записывает в OutType значение EPCGMetadataTypes::Vector2
731                               Иначе
731                                 Если (StructProperty->Struct == TBaseStructure<FSoftObjectPath>::Get())
733                                   Записывает в OutType значение EPCGMetadataTypes::SoftObjectPath
735                                 Иначе
735                                   Если (StructProperty->Struct == TBaseStructure<FSoftClassPath>::Get())
737                                     Записывает в OutType значение EPCGMetadataTypes::SoftClassPath
739                                   Иначе
741                                     Записывает в OutType значение EPCGMetadataTypes::Struct
742                                     Записывает в OutTypeObject значение StructProperty->Struct
745                   Иначе
747                     Записывает в bValid значение false
750 Возвращает bValid
```

<a id="sym-570082"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 794 · function

```
int32 GetTypeHash(const FPCGMetadataAttributeDesc & Desc)
```

AST · строки 794–803

```
796 Объявляет — int32 Hash = GetTypeHash(Desc.Name);
797 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ValueType))
798 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ContainerTypes))
799 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.ValueTypeObject))
800 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.KeyType))
801 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.KeyTypeObject))
802 Возвращает Hash
```

<a id="sym-570083"></a>

## FPCGAttributeProperty::FPCGAttributeProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 809 · function

```
FPCGAttributeProperty::FPCGAttributeProperty(const FPCGMetadataAttributeDesc & InAttributeDesc)
```

AST · строки 809–844

```
815 Записывает в Property значение MakeUnique<FArrayProperty>(FFieldVariant{nullptr}, NAME_None)
816 Объявляет — FProperty* NewProperty = PCG::Private::CreatePropertyFromDesc(InAttributeDesc, Property.Get());
818 Если (!NewProperty)
820   Вызывает Property.Reset()
821   Завершает вызов без значения
824 Вызывает Property->AddCppProperty(NewProperty)
827 Объявляет — PCG::Private::FNullArchive ArDummy;
828 Вызывает Property->Link(ArDummy)
831 Записывает в bIsPlainOldData значение !!(NewProperty->PropertyFlags & CPF_IsPlainOldData)
834 Записывает в bCompressData значение (InAttributeDesc.IsSingleValue() || InAttributeDesc.IsArray()) && (InAttributeDesc.ValueType == EPCGMetadataTypes::String || InAttributeDesc.ValueType == EPCGMetadataTypes::Text || InAttributeDesc.ValueType == EPCGMetadataTypes::SoftObjectPath || InAttributeDesc.ValueType == EPCGMetadataTypes::SoftClassPath || InAttributeDesc.ValueTypeObject == TBaseStructure<FSoftObjectPath>().Get() || InAttributeDesc.ValueTypeObject == TBaseStructure<FSoftClassPath>().Get() || InAttributeDesc.ValueType == EPCGMetadataTypes::Struct)
843 Записывает в InnerElementCachedSize значение NewProperty->GetElementSize()
```

<a id="sym-570084"></a>

## FPCGAttributeProperty::~FPCGAttributeProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 846 · prototype

```
FPCGAttributeProperty::~FPCGAttributeProperty()
```

Явное объявление · строки 846–846

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-570085"></a>

## FPCGAttributeProperty::Copy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 848 · function

```
void FPCGAttributeProperty::Copy(void * DestPtr,const void * SrcPtr,int32 Count) const
```

AST · строки 848–851

```
850 Вызывает PCG::Private::CopyArray(Property.Get(), DestPtr, SrcPtr, Count)
```

<a id="sym-570086"></a>

## FPCGAttributeProperty::IsValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 853 · function

```
bool FPCGAttributeProperty::IsValid() const
```

AST · строки 853–856

```
855 Возвращает Property.IsValid() && Property->Inner != nullptr
```

<a id="sym-570087"></a>

## FPCGAttributeProperty::GetPtrInArray

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataCommon.cpp, строка 858 · function

```
const void * FPCGAttributeProperty::GetPtrInArray(const void * InArrayStart,int32 Index) const
```

AST · строки 858–862

```
860 Вызывает check(InnerElementCachedSize > 0)
861 Возвращает static_cast<const uint8*>(InArrayStart) + Index * InnerElementCachedSize
```

<a id="sym-570088"></a>

## PCG::FPCGAccessorBuffer::FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 9 · function

```
PCG::FPCGAccessorBuffer::FPCGAccessorBuffer(const FPCGAccessorBuffer & Other)
```

Границы Ctags · строки 9–14

```
11 Записывает в Internals значение Other.Internals
12 Вызывает Other.CopyMemoryTo(OwnMemory)
13 Записывает в bOwnMemory значение !OwnMemory.IsEmpty()
```

<a id="sym-570089"></a>

## PCG::FPCGAccessorBuffer::operator =

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 16 · function

```
PCG::FPCGAccessorBuffer & PCG::FPCGAccessorBuffer::operator =(const FPCGAccessorBuffer & Other)
```

Границы Ctags · строки 16–33

```
18 Если (this == &Other)
21   Возвращает *this
25 Вызывает Reset()
27 Записывает в Internals значение Other.Internals
29 Вызывает Other.CopyMemoryTo(OwnMemory)
30 Записывает в bOwnMemory значение !OwnMemory.IsEmpty()
32 Возвращает *this
```

<a id="sym-570090"></a>

## PCG::FPCGAccessorBuffer::FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 35 · function

```
PCG::FPCGAccessorBuffer::FPCGAccessorBuffer(FPCGAccessorBuffer && Other)
```

Границы Ctags · строки 35–40

```
37 Вызывает Other.MoveMemoryTo(OwnMemory)
38 Записывает в bOwnMemory значение !OwnMemory.IsEmpty()
39 Записывает в Internals значение MoveTemp(Other.Internals)
```

<a id="sym-570091"></a>

## PCG::FPCGAccessorBuffer::operator =

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 42 · function

```
PCG::FPCGAccessorBuffer & PCG::FPCGAccessorBuffer::operator =(FPCGAccessorBuffer && Other)
```

Границы Ctags · строки 42–58

```
44 Если (this == &Other)
47   Возвращает *this
51 Вызывает Reset()
53 Вызывает Other.MoveMemoryTo(OwnMemory)
54 Записывает в bOwnMemory значение !OwnMemory.IsEmpty()
55 Записывает в Internals значение MoveTemp(Other.Internals)
57 Возвращает *this
```

<a id="sym-570092"></a>

## PCG::FPCGAccessorBuffer::~FPCGAccessorBuffer

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 60 · function

```
PCG::FPCGAccessorBuffer::~FPCGAccessorBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 60–63

```
62 Вызывает Reset()
```

<a id="sym-570093"></a>

## PCG::FPCGAccessorBuffer::Reset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 65 · function

```
void PCG::FPCGAccessorBuffer::Reset(int32 Slack)
```

Границы Ctags · строки 65–83

```
67 Если (bOwnMemory)
69   Вызывает check(Internals.ElementSize > 0)
70   Если (Internals.DestructFunc)
72     Вызывает Internals.DestructFunc(OwnMemory.GetData(), OwnMemory.Num())
74   Иначе
74     Если (Internals.ComplexDestructFunc)
76       Вызывает Internals.ComplexDestructFunc(OwnMemory.GetData(), OwnMemory.Num())
79   Вызывает OwnMemory.Empty(Slack, Internals.ElementSize, Internals.AlignmentSize)
82 Записывает в bOwnMemory значение false
```

<a id="sym-570094"></a>

## PCG::FPCGAccessorBuffer::GetOwnedMemoryPtr

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 85 · function

```
void * PCG::FPCGAccessorBuffer::GetOwnedMemoryPtr()
```

Границы Ctags · строки 85–88

```
87 Возвращает bOwnMemory ? OwnMemory.GetData() : nullptr
```

<a id="sym-570095"></a>

## PCG::FPCGAccessorBuffer::Num

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 90 · function

```
int32 PCG::FPCGAccessorBuffer::Num() const
```

Границы Ctags · строки 90–93

```
92 Возвращает bOwnMemory ? OwnMemory.Num() : 0
```

<a id="sym-570096"></a>

## PCG::FPCGAccessorBuffer::IsOwningMemory

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 95 · function

```
bool PCG::FPCGAccessorBuffer::IsOwningMemory() const
```

Границы Ctags · строки 95–98

```
97 Возвращает bOwnMemory
```

<a id="sym-570097"></a>

## PCG::FPCGAccessorBuffer::GetUnderlyingDesc

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 100 · function

```
const FPCGMetadataAttributeDesc & PCG::FPCGAccessorBuffer::GetUnderlyingDesc() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Internals.UnderlyingDesc
```

<a id="sym-570098"></a>

## PCG::FPCGAccessorBuffer::CopyFromPointers

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 105 · function

```
bool PCG::FPCGAccessorBuffer::CopyFromPointers(TConstArrayView<const void * > InValuesPtr,const FPCGMetadataAttributeDesc & InType)
```

Границы Ctags · строки 105–135

```
107 Если (!InType.IsSameType(Internals.UnderlyingDesc) || !IsOwningMemory() || InValuesPtr.Num() != Num())
109   Вызывает SetupAndAllocate(InValuesPtr.Num(), InType)
112 Если (Num() != InValuesPtr.Num())
114   Возвращает false
117 Цикл — for (int32 i = 0; i < Num(); ++i)
119   Объявляет — uint8* WritePtr = static_cast<uint8*>(GetOwnedMemoryPtr()) + Internals.ElementSize * i;
120   Если (Internals.CopyFunc)
122     Вызывает Internals.CopyFunc(WritePtr, InValuesPtr[i], 1)
124   Иначе
124     Если (Internals.ComplexCopyFunc)
126       Вызывает Internals.ComplexCopyFunc(WritePtr, InValuesPtr[i], 1)
128     Иначе
130       Вызывает FMemory::Memcpy(WritePtr, InValuesPtr[i], Internals.ElementSize)
134 Возвращает true
```

<a id="sym-570099"></a>

## PCG::FPCGAccessorBuffer::MoveMemoryTo

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 137 · function

```
void PCG::FPCGAccessorBuffer::MoveMemoryTo(FScriptArray & Other,const FPCGMetadataAttributeDesc & InType)
```

Границы Ctags · строки 137–146

```
139 Если (!Internals.UnderlyingDesc.IsSameType(InType))
141   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("MismatchedTypes", "Try to move memory from the setter to another array of the wrong type."))
142   Завершает вызов без значения
145 Вызывает MoveMemoryTo(Other)
```

<a id="sym-570100"></a>

## PCG::FPCGAccessorBuffer::MoveMemoryTo

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 148 · function

```
void PCG::FPCGAccessorBuffer::MoveMemoryTo(FScriptArray & Other)
```

Границы Ctags · строки 148–157

```
150 Если (bOwnMemory)
152   Вызывает check(Internals.ElementSize > 0 && Internals.AlignmentSize > 0)
153   Вызывает Other.MoveAssign(OwnMemory, Internals.ElementSize, Internals.AlignmentSize)
156 Записывает в bOwnMemory значение false
```

<a id="sym-570101"></a>

## PCG::FPCGAccessorBuffer::CopyMemoryTo

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 159 · function

```
void PCG::FPCGAccessorBuffer::CopyMemoryTo(FScriptArray & Other) const
```

Границы Ctags · строки 159–188

```
161 Если (!bOwnMemory)
163   Завершает вызов без значения
166 Вызывает check(Internals.ElementSize > 0 && Internals.AlignmentSize > 0)
169 Вызывает check(Other.IsEmpty())
170 Вызывает Other.Add(OwnMemory.Num(), Internals.ElementSize, Internals.AlignmentSize)
171 Если (Internals.ConstructFunc)
173   Вызывает Internals.ConstructFunc(Other.GetData(), Other.Num())
176 Если (Internals.CopyFunc)
178   Вызывает Internals.CopyFunc(Other.GetData(), OwnMemory.GetData(), Other.Num())
180 Иначе
180   Если (Internals.ComplexCopyFunc)
182     Вызывает Internals.ComplexCopyFunc(Other.GetData(), OwnMemory.GetData(), Other.Num())
184   Иначе
186     Вызывает FMemory::Memcpy(Other.GetData(), OwnMemory.GetData(), Other.Num() * Internals.ElementSize)
```

<a id="sym-570102"></a>

## PCG::FPCGAccessorBuffer::Allocate

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 190 · function

```
void PCG::FPCGAccessorBuffer::Allocate(int32 Count)
```

Границы Ctags · строки 190–206

```
192 Вызывает check(Internals.ElementSize > 0 && Internals.AlignmentSize > 0)
194 Вызывает Reset(/*Slack=*/Count)
195 Вызывает OwnMemory.Add(Count, Internals.ElementSize, Internals.AlignmentSize)
196 Если (Internals.ConstructFunc)
198   Вызывает Internals.ConstructFunc(OwnMemory.GetData(), OwnMemory.Num())
200 Иначе
200   Если (Internals.ComplexConstructFunc)
202     Вызывает Internals.ComplexConstructFunc(OwnMemory.GetData(), OwnMemory.Num())
205 Записывает в bOwnMemory значение true
```

<a id="sym-570103"></a>

## PCG::FPCGAccessorBuffer::ResetInternals

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 208 · function

```
void PCG::FPCGAccessorBuffer::ResetInternals()
```

Границы Ctags · строки 208–224

```
210 Вызывает Reset()
212 Записывает в Internals.UnderlyingDesc значение FPCGMetadataAttributeDesc{}
214 Записывает в Internals.ElementSize значение -1
215 Записывает в Internals.AlignmentSize значение -1
216 Записывает в Internals.ConstructFunc значение nullptr
217 Записывает в Internals.DestructFunc значение nullptr
218 Записывает в Internals.CopyFunc значение nullptr
220 Вызывает Internals.UnderlyingProperty.Reset()
221 Вызывает Internals.ComplexConstructFunc.Reset()
222 Вызывает Internals.ComplexDestructFunc.Reset()
223 Вызывает Internals.ComplexCopyFunc.Reset()
```

<a id="sym-570104"></a>

## PCG::FPCGAccessorBuffer::SetupAndAllocate

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 226 · function

```
void PCG::FPCGAccessorBuffer::SetupAndAllocate(int32 Count,const FPCGMetadataAttributeDesc & InType)
```

Границы Ctags · строки 226–288

```
228 Вызывает ResetInternals()
230 Если (!InType.IsSingleValue() || !InType.IsValid())
232   Завершает вызов без значения
235 Записывает в Internals.UnderlyingDesc значение InType
238 Объявляет — const uint16 PCGType = static_cast<uint16>(InType.ValueType);
239 Если (PCG::Private::GetElementSize(PCGType) > 0)
241   Записывает в Internals.ElementSize значение PCG::Private::GetElementSize(PCGType)
242   Записывает в Internals.AlignmentSize значение PCG::Private::GetAlignmentSize(PCGType)
243   Записывает в Internals.ConstructFunc значение PCG::Private::GetConstructMemoryFunc(PCGType)
244   Записывает в Internals.DestructFunc значение PCG::Private::GetDestroyMemoryFunc(PCGType)
245   Если (!PCG::Private::CanBeMemcpy(PCGType))
247     Записывает в Internals.CopyFunc значение PCG::Private::GetConstructibleTransformFunc(PCGType, PCGType)
250 Иначе
252   Записывает в Internals.UnderlyingProperty значение MakeShared<FPCGAttributeProperty>(Internals.UnderlyingDesc)
253   Записывает в Internals.ElementSize значение Internals.UnderlyingProperty->GetProperty()->Inner->GetElementSize()
254   Записывает в Internals.AlignmentSize значение Internals.UnderlyingProperty->GetProperty()->Inner->GetMinAlignment()
255   Записывает в Internals.ComplexConstructFunc значение [Property = Internals.UnderlyingProperty->GetProperty()->Inner](void* DestPtr, int32 Count) { if (Property->HasAnyPropertyFlags(CPF_ZeroConstructor)) { FMemory::Memzero(DestPtr, Count * Property->GetElementSize()); } else { for (int32 i = 0; i < Count; ++i) { Property->InitializeValue(static_cast<uint8*>(DestPtr) + i * Property->GetElementSize()); } } }
270   Записывает в Internals.ComplexDestructFunc значение [Property = Internals.UnderlyingProperty->GetProperty()->Inner](void* DestPtr, int32 Count) { if (!Property->HasAnyPropertyFlags(CPF_NoDestructor)) { for (int32 i = 0; i < Count; ++i) { Property->DestroyValue(static_cast<uint8*>(DestPtr) + i * Property->GetElementSize()); } } }
281   Записывает в Internals.ComplexCopyFunc значение [ArrayProperty = Internals.UnderlyingProperty->GetProperty()](void* DestPtr, const void* SrcPtr, int32 Count) { PCG::Private::CopyArray(ArrayProperty, DestPtr, SrcPtr, Count); }
287 Вызывает Allocate(Count)
```

<a id="sym-570105"></a>

## PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 256 · function

```
PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60102(void* DestPtr, int32 Count)
```

Лямбда AST · строки 256–268

```
255 Захват лямбды — [Property = Internals.UnderlyingProperty->GetProperty()->Inner]
257 Если (Property->HasAnyPropertyFlags(CPF_ZeroConstructor))
259   Вызывает FMemory::Memzero(DestPtr, Count * Property->GetElementSize())
261 Иначе
263   Цикл — for (int32 i = 0; i < Count; ++i)
265     Вызывает Property->InitializeValue(static_cast<uint8*>(DestPtr) + i * Property->GetElementSize())
```

<a id="sym-570106"></a>

## PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 271 · function

```
PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60202(void* DestPtr, int32 Count)
```

Лямбда AST · строки 271–279

```
270 Захват лямбды — [Property = Internals.UnderlyingProperty->GetProperty()->Inner]
272 Если (!Property->HasAnyPropertyFlags(CPF_NoDestructor))
274   Цикл — for (int32 i = 0; i < Count; ++i)
276     Вызывает Property->DestroyValue(static_cast<uint8*>(DestPtr) + i * Property->GetElementSize())
```

<a id="sym-570107"></a>

## PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataContainerTypes.cpp, строка 282 · function

```
PCG::FPCGAccessorBuffer::SetupAndAllocate::__anona91c21e60302(void* DestPtr, const void* SrcPtr, int32 Count)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [ArrayProperty = Internals.UnderlyingProperty->GetProperty()]
283 Вызывает PCG::Private::CopyArray(ArrayProperty, DestPtr, SrcPtr, Count)
```

<a id="sym-570108"></a>

## PCGMetadata::CreateAttributeFromPropertyHelper

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 21 · function

```
bool PCGMetadata::CreateAttributeFromPropertyHelper(FPCGMetadataDomain * Metadata,FName AttributeName,const DataType * DataPtr,const FProperty * InProperty)
```

AST · строки 21–36

```
23 Если (!InProperty || !DataPtr || !Metadata)
25   Возвращает false
28 Объявляет — auto CreateAttribute = [AttributeName, Metadata]<typename T>(T PropertyValue) -> bool { FPCGMetadataAttributeBase* BaseAttribute = Metadata->FindOrCreateAttribute<T>(AttributeName, PropertyValue, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false, /*bOverwriteIfTypeMismatch=*/true); return (BaseAttribute != nullptr); };
35 Возвращает PCGPropertyHelpers::GetPropertyValueWithCallback(DataPtr, InProperty, CreateAttribute)
```

<a id="sym-570109"></a>

## PCGMetadata::SetAttributeFromPropertyHelper

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 39 · function

```
bool PCGMetadata::SetAttributeFromPropertyHelper(FPCGMetadataDomain * Metadata,FName AttributeName,PCGMetadataEntryKey & EntryKey,const DataType * DataPtr,const FProperty * InProperty,bool bCreate)
```

AST · строки 39–96

```
41 Если (!InProperty || !DataPtr || !Metadata)
43   Возвращает false
47 Если (!bCreate && !Metadata->HasAttribute(AttributeName))
49   Возвращает false
52 Объявляет — auto CreateAttributeAndSet = [AttributeName, Metadata, bCreate, &EntryKey]<typename PropertyType>(PropertyType PropertyValue) -> bool { FPCGMetadataAttributeBase* BaseAttribute = Metadata->GetMutableAttribute(AttributeName); if (!BaseAttribute && bCreate) { // Interpolation is disabled and no parent override. BaseAttribute = Metadata->CreateAttribute<PropertyType>(AttributeName, PropertyValue, false, false); } if (!BaseAttribute) { return false; } // @todo_pcg To be modified to use accessors. // Allow to set the value if both type matches or if we can construct AttributeType from PropertyType. return PCGMetadataAttribute::CallbackWithRightType(BaseAttribute->GetTypeId(), [&EntryKey, &PropertyValue, BaseAttribute, Metadata]<typename AttributeType>(AttributeType AttributeValue) -> bool { FPCGMetadataAttribute<AttributeType>* Attribute = static_cast<FPCGMetadataAttribute<AttributeType>*>(BaseAttribute); // Special cased because FSoftObjectPath currently has a deprecated constructor from FName which generates compile warnings. constexpr bool bAssigningNameToSoftObjectPath = std::is_same_v<AttributeType, FSoftObjectPath> && std::is_same_v<PropertyType, FName>; if constexpr (std::is_same_v<AttributeType, PropertyType>) { Metadata->InitializeOnSet(EntryKey); Attribute->SetValue(EntryKey, PropertyValue); return true; } else if constexpr (std::is_constructible_v<AttributeType, PropertyType> && !bAssigningNameToSoftObjectPath) { Metadata->InitializeOnSet(EntryKey); Attribute->SetValue(EntryKey, AttributeType(PropertyValue)); return true; } else { return false; } }); };
95 Возвращает PCGPropertyHelpers::GetPropertyValueWithCallback(DataPtr, InProperty, CreateAttributeAndSet)
```

<a id="sym-570110"></a>

## PCGMetadata::FPCGMetadataAttributeNameFilter::FPCGMetadataAttributeNameFilter

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 101 · function

```
PCGMetadata::FPCGMetadataAttributeNameFilter::FPCGMetadataAttributeNameFilter(const FPCGMetadataDomainInitializeParams & InParams)
```

AST · строки 101–108

```
102 Инициализирует — : Params(InParams)
104 Если (Params.MatchOperator != EPCGStringMatchingOperator::Equal && Params.FilteredAttributes)
106   Вызывает Algo::Transform(*Params.FilteredAttributes, NameStrings, [](const FName& InFilteredAttribute) {return InFilteredAttribute.ToString(); })
```

<a id="sym-570111"></a>

## PCGMetadata::FPCGMetadataAttributeNameFilter::FPCGMetadataAttributeNameFilter::__anond1badcc60102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 106 · function

```
PCGMetadata::FPCGMetadataAttributeNameFilter::FPCGMetadataAttributeNameFilter::__anond1badcc60102(const FName& InFilteredAttribute)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает InFilteredAttribute.ToString()
```

<a id="sym-570112"></a>

## PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 111 · function

```
bool PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()(const FName InName)
```

AST · строки 111–138

```
113 Объявляет — bool Result = false;
115 Если (Params.MatchOperator == EPCGStringMatchingOperator::Equal)
117   Записывает в Result значение Params.FilteredAttributes && Params.FilteredAttributes->Contains(InName)
119 Иначе
121   Объявляет — const FString OtherAttributeString = InName.ToString();
122   Если (Params.MatchOperator == EPCGStringMatchingOperator::Substring)
124     Записывает в Result значение Algo::AnyOf(NameStrings, [&OtherAttributeString](const FString& InAttribute) { return OtherAttributeString.Contains(InAttribute); })
126   Иначе
126     Если (Params.MatchOperator == EPCGStringMatchingOperator::Matches)
128       Записывает в Result значение Algo::AnyOf(NameStrings, [&OtherAttributeString](const FString& InAttribute) { return OtherAttributeString.MatchesWildcard(InAttribute); })
130     Иначе
132       Вызывает checkNoEntry()
133       Возвращает false
137 Возвращает Params.FilterMode == EPCGMetadataFilterMode::ExcludeAttributes ? Result : !Result
```

<a id="sym-570113"></a>

## PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()::__anond1badcc60202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 124 · function

```
PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()::__anond1badcc60202(const FString& InAttribute)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [&OtherAttributeString]
124 Возвращает OtherAttributeString.Contains(InAttribute)
```

<a id="sym-570114"></a>

## PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()::__anond1badcc60302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 128 · function

```
PCGMetadata::FPCGMetadataAttributeNameFilter::operator ()::__anond1badcc60302(const FString& InAttribute)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [&OtherAttributeString]
128 Возвращает OtherAttributeString.MatchesWildcard(InAttribute)
```

<a id="sym-570115"></a>

## FPCGMetadataDomain::Serialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 152 · function

```
void FPCGMetadataDomain::Serialize(FArchive & InArchive)
```

AST · строки 152–222

```
154 Вызывает LLM_SCOPE_BYTAG(PCG)
156 Вызывает InArchive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
159 Объявляет — static const FPCGMetadataAttributeDesc DefaultDesc{};
161 Объявляет — int32 NumAttributes = (InArchive.IsLoading() ? 0 : Attributes.Num());
163 Объявляет — int64 MaxAttributeId = -1;
165 Операция — InArchive << NumAttributes
167 Если (InArchive.IsLoading())
169   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
171     Объявляет — FName AttributeName = NAME_None;
172     Операция — InArchive << AttributeName
174     Объявляет — FPCGMetadataAttributeBase* SerializedAttribute = nullptr;
175     Объявляет — FPCGMetadataAttributeDesc AttributeDesc;
176     Записывает в AttributeDesc.Name значение AttributeName
178     Если (InArchive.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MergePCGMetadataAttributeBaseAndGeneric)
180       Объявляет — int32 AttributeTypeId = 0;
181       Операция — InArchive << AttributeTypeId
183       Записывает в AttributeDesc.ValueType значение static_cast<EPCGMetadataTypes>(AttributeTypeId)
185     Иначе
187       Вызывает FPCGMetadataAttributeDesc::StaticStruct()->SerializeItem(InArchive, &AttributeDesc, /*Defaults=*/&DefaultDesc)
190     Записывает в SerializedAttribute значение AllocateAttributeFromDesc(AttributeDesc)
191     Вызывает check(SerializedAttribute)
193     Записывает в SerializedAttribute->Name значение AttributeName
194     Вызывает SerializedAttribute->Serialize(this, InArchive)
195     Вызывает Attributes.Add(AttributeName, SerializedAttribute)
196     Записывает в MaxAttributeId значение FMath::Max(SerializedAttribute->AttributeId, MaxAttributeId)
199 Иначе
201   Перебор — for (auto& [Name, Attribute] : Attributes)
203     Операция — InArchive << Name
205     Вызывает FPCGMetadataAttributeDesc::StaticStruct()->SerializeItem(InArchive, &Attribute->CachedDesc, /*Defaults=*/&DefaultDesc)
207     Вызывает Attribute->Serialize(this, InArchive)
211 Операция — InArchive << ParentKeys
214 Если (InArchive.IsLoading())
218   Записывает в NextAttributeId значение MaxAttributeId + 1
219   Вызывает check(NextAttributeId >= Attributes.Num())
220   Записывает в ItemKeyOffset значение (Parent ? Parent->GetItemCountForChild() : 0)
```

<a id="sym-570116"></a>

## FPCGMetadataDomain::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 224 · function

```
void FPCGMetadataDomain::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 224–243

```
228 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
229 Перебор — for (const auto& [AttributeName, AttributePtr] : Attributes)
231   Если (AttributePtr)
233     Вызывает AttributePtr->GetResourceSizeEx(CumulativeResourceSize)
240 Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
241 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ParentKeys.GetAllocatedSize())
```

<a id="sym-570117"></a>

## FPCGMetadataDomain::AddToCrc

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 245 · function

```
void FPCGMetadataDomain::AddToCrc(FArchiveCrc32 & Ar,const UPCGData * Data,bool bFullDataCrc) const
```

AST · строки 245–347

```
247 Вызывает check(Data)
249 Объявляет — TArray<const FPCGMetadataAttributeBase*> AllAttributes;
252 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
253 Вызывает AllAttributes.Reserve(Attributes.Num())
255 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& Attribute : Attributes)
257   Если (!ensure(Attribute.Value))
259     Переходит к следующей итерации — continue;
262   Вызывает AllAttributes.Add(Attribute.Value)
266 Если (AllAttributes.IsEmpty())
268   Завершает вызов без значения
272 Вызывает Algo::Sort(AllAttributes, [this](const FPCGMetadataAttributeBase* A, const FPCGMetadataAttributeBase* B) { return A->Name.LexicalLess(B->Name); })
275 Объявляет — FPCGAttributePropertyInputSelector InputSource;
276 Вызывает Data->SetDomainFromDomainID(DomainID, InputSource)
277 Вызывает InputSource.SetAttributeName(AllAttributes[0]->Name)
279 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys = PCGAttributeAccessorHelpers::CreateConstKeys(Data, InputSource);
280 Если (!ensure(InputKeys.IsValid()))
282   Завершает вызов без значения
285 Объявляет — TArray<const PCGMetadataEntryKey*> EntryKeysPtr;
286 Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
289 Перебор — for (const FPCGMetadataAttributeBase* Attribute : AllAttributes)
291   Операция — Ar << const_cast<FName&>(Attribute->Name)
295   Если (Attribute->GetAttributeDesc().IsSingleValue() && Attribute->GetAttributeDesc().ValueType < EPCGMetadataTypes::EndLegacyTypes)
297     Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(Attribute, this);
298     Если (!InputAccessor.IsValid())
300       Переходит к следующей итерации — continue;
303     Объявляет — auto Callback = [&InputAccessor, &InputKeys, &Ar]<typename T>(T) { // Pull non-trivial types as pointers. constexpr bool bUsePointers = !std::is_trivially_copyable_v<T>; using AttributeType = std::conditional_t<bUsePointers, const T*, T>; TArray<AttributeType> Values; Values.SetNumUninitialized(InputKeys->GetNum()); InputAccessor->GetRange<AttributeType>(Values, 0, *InputKeys); for (const AttributeType& Value : Values) { // Add value to Crc if constexpr (bUsePointers) { PCG::Private::Serialize<const T&>(Ar, *Value); } else { PCG::Private::Serialize<const T&>(Ar, Value); } } };
327     Вызывает PCGMetadataAttribute::CallbackWithRightType(InputAccessor->GetUnderlyingType(), Callback)
329   Иначе
332     Если (EntryKeys.IsEmpty())
334       Вызывает EntryKeysPtr.SetNumUninitialized(InputKeys->GetNum())
335       Если (!InputKeys->GetKeys<PCGMetadataEntryKey>(0, EntryKeysPtr))
337         Переходит к следующей итерации — continue;
340       Вызывает EntryKeys.Reserve(EntryKeysPtr.Num())
341       Вызывает Algo::Transform(EntryKeysPtr, EntryKeys, [](const PCGMetadataEntryKey* EntryKey) { return EntryKey ? *EntryKey : PCGInvalidEntryKey; })
344     Вызывает Attribute->SerializeValuesForEntryKeys(EntryKeys, Ar)
```

<a id="sym-570118"></a>

## FPCGMetadataDomain::AddToCrc::__anond1badcc60402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 272 · function

```
FPCGMetadataDomain::AddToCrc::__anond1badcc60402(const FPCGMetadataAttributeBase* A, const FPCGMetadataAttributeBase* B)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [this]
272 Возвращает A->Name.LexicalLess(B->Name)
```

<a id="sym-570119"></a>

## FPCGMetadataDomain::AddToCrc::__anond1badcc60502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 341 · function

```
FPCGMetadataDomain::AddToCrc::__anond1badcc60502(const PCGMetadataEntryKey* EntryKey)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — []
341 Возвращает EntryKey ? *EntryKey : PCGInvalidEntryKey
```

<a id="sym-570120"></a>

## FPCGMetadataDomain::FPCGMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 349 · function

```
FPCGMetadataDomain::FPCGMetadataDomain(UPCGMetadata * InTopMetadata,FPCGMetadataDomainID InMetadataDomainID)
```

AST · строки 349–355

```
350 Инициализирует — : TopMetadata(InTopMetadata) , DomainID(InMetadataDomainID) , bSupportMultiEntries(InTopMetadata && InTopMetadata->MetadataDomainSupportsMultiEntries(DomainID))
354 Вызывает check(InTopMetadata)
```

<a id="sym-570121"></a>

## FPCGMetadataDomain::~FPCGMetadataDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 357 · function

```
FPCGMetadataDomain::~FPCGMetadataDomain()
```

AST · строки 357–366

```
359 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
360 Перебор — for (TPair<FName, FPCGMetadataAttributeBase*>& AttributeEntry : Attributes)
362   Операция — delete AttributeEntry.Value
363   Записывает в AttributeEntry.Value значение nullptr
365 Вызывает Attributes.Reset()
```

<a id="sym-570122"></a>

## FPCGMetadataDomain::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 368 · function

```
void FPCGMetadataDomain::Initialize(const FPCGMetadataDomain * InParent)
```

AST · строки 368–371

```
370 Вызывает Initialize(FPCGMetadataDomainInitializeParams(InParent))
```

<a id="sym-570123"></a>

## FPCGMetadataDomain::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 373 · function

```
void FPCGMetadataDomain::Initialize(const FPCGMetadataDomainInitializeParams & InParams)
```

AST · строки 373–414

```
375 Если (Parent || Attributes.Num() != 0)
378   Завершает вызов без значения
382 Если (!ensure(TopMetadata) || !TopMetadata->MetadataDomainSupportsParenting(DomainID))
385   Если (InParams.OptionalEntriesToCopy)
387     Объявляет — FPCGMetadataDomainInitializeParams CopyParams = InParams;
388     Вызывает CopyParams.OptionalEntriesToCopy.Reset()
389     Вызывает InitializeAsCopy(CopyParams)
391   Иначе
393     Вызывает InitializeAsCopy(InParams)
396   Завершает вызов без значения
400 Если (TopMetadata->Parent == nullptr && InParams.Parent)
402   Записывает в TopMetadata->Parent значение InParams.Parent->TopMetadata
405 Записывает в Parent значение ((InParams.Parent != this) ? InParams.Parent : nullptr)
406 Записывает в ItemKeyOffset значение Parent ? Parent->GetItemCountForChild() : 0
409 Объявляет — const bool bSkipAddingAttributesFromParent = (InParams.FilterMode == EPCGMetadataFilterMode::IncludeAttributes) && (!InParams.FilteredAttributes || InParams.FilteredAttributes->IsEmpty());
410 Если (!bSkipAddingAttributesFromParent)
412   Вызывает AddAttributes(InParams)
```

<a id="sym-570124"></a>

## FPCGMetadataDomain::InitializeAsCopy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 416 · function

```
void FPCGMetadataDomain::InitializeAsCopy(const FPCGMetadataDomain * InMetadataToCopy)
```

AST · строки 416–419

```
418 Вызывает InitializeAsCopy(FPCGMetadataDomainInitializeParams(InMetadataToCopy))
```

<a id="sym-570125"></a>

## FPCGMetadataDomain::InitializeAsCopy

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 421 · function

```
void FPCGMetadataDomain::InitializeAsCopy(const FPCGMetadataDomainInitializeParams & InParams)
```

AST · строки 421–477

```
423 Если (!InParams.Parent)
425   Завершает вызов без значения
428 Если (Parent || Attributes.Num() != 0)
430   Вызывает UE_LOGF(LogPCG, Error, "Metadata has already been initialized or already contains attributes")
431   Завершает вызов без значения
434 Объявляет — PCGMetadata::FPCGMetadataAttributeNameFilter ShouldSkipAttribute(InParams);
438 Объявляет — const bool bPartialCopy = InParams.OptionalEntriesToCopy.IsSet();
439 Объявляет — TArray<PCGMetadataEntryKey> NewEntryKeys;
440 Объявляет — TArray<PCGMetadataValueKey> NewValueKeys;
441 Если (bPartialCopy)
443   Объявляет — const int32 Count = InParams.OptionalEntriesToCopy->Num();
444   Вызывает NewEntryKeys.SetNumUninitialized(Count)
445   Вызывает NewValueKeys.SetNumUninitialized(Count)
446   Вызывает ParentKeys.SetNumUninitialized(Count)
447   Цикл — for (int32 j = 0; j < Count; ++j)
449     Записывает в NewEntryKeys[j] значение PCGMetadataEntryKey(j)
450     Записывает в ParentKeys[j] значение -1
453   Записывает в ItemKeyOffset значение 0
455 Иначе
457   Записывает в ParentKeys значение InParams.Parent->ParentKeys
458   Записывает в ItemKeyOffset значение InParams.Parent->ItemKeyOffset
459   Записывает в Parent значение InParams.Parent->Parent
463 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& OtherAttribute : InParams.Parent->Attributes)
465   Если (!ShouldSkipAttribute(OtherAttribute.Key))
468     Объявляет — FPCGMetadataAttributeBase* Attribute = CopyAttribute(OtherAttribute.Value, OtherAttribute.Key, /*bKeepParent=*/false, /*bCopyEntries=*/!bPartialCopy, /*bCopyValues=*/true);
470     Если (bPartialCopy && OtherAttribute.Value && Attribute)
472       Вызывает OtherAttribute.Value->GetValueKeys(*InParams.OptionalEntriesToCopy, NewValueKeys)
473       Вызывает Attribute->SetValuesFromValueKeys(NewEntryKeys, NewValueKeys)
```

<a id="sym-570126"></a>

## FPCGMetadataDomain::AddAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 479 · function

```
bool FPCGMetadataDomain::AddAttributes(const FPCGMetadataDomain * InOther)
```

AST · строки 479–483

```
481 Объявляет — FPCGMetadataDomainInitializeParams Params{InOther};
482 Возвращает AddAttributes(Params)
```

<a id="sym-570127"></a>

## FPCGMetadataDomain::AddAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 485 · function

```
bool FPCGMetadataDomain::AddAttributes(const FPCGMetadataDomainInitializeParams & InParams)
```

AST · строки 485–527

```
487 Если (!InParams.Parent)
489   Возвращает false
492 Объявляет — PCGMetadata::FPCGMetadataAttributeNameFilter ShouldSkipAttribute(InParams);
494 Объявляет — bool bAttributeAdded = false;
496 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& OtherAttribute : InParams.Parent->Attributes)
498   Если (ShouldSkipAttribute(OtherAttribute.Key) || !OtherAttribute.Value)
500     Переходит к следующей итерации — continue;
502   Иначе
502     Если (HasAttribute(OtherAttribute.Key))
507       Объявляет — const FPCGMetadataAttributeBase* Attribute = GetConstAttribute(OtherAttribute.Key);
508       Вызывает check(Attribute)
510       Объявляет — const FPCGMetadataAttributeDesc& AttributeDesc = Attribute->GetAttributeDesc();
511       Объявляет — const FPCGMetadataAttributeDesc& OtherAttributeDesc = OtherAttribute.Value->GetAttributeDesc();
513       Если (!AttributeDesc.IsSameType(OtherAttributeDesc) && !PCG::Private::IsBroadcastable(OtherAttributeDesc, AttributeDesc) && PCG::Private::IsBroadcastable(AttributeDesc, OtherAttributeDesc))
517         Вызывает ChangeAttributeType(OtherAttribute.Key, OtherAttributeDesc)
520     Иначе
520       Если (CopyAttribute(OtherAttribute.Value, OtherAttribute.Key, /*bKeepParent=*/InParams.Parent == Parent, /*bCopyEntries=*/false, /*bCopyValues=*/false))
522         Записывает в bAttributeAdded значение true
526 Возвращает bAttributeAdded
```

<a id="sym-570128"></a>

## FPCGMetadataDomain::AddAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 529 · function

```
bool FPCGMetadataDomain::AddAttribute(const FPCGMetadataDomain * InOther,FName AttributeName)
```

AST · строки 529–537

```
531 Если (!InOther || !InOther->HasAttribute(AttributeName) || HasAttribute(AttributeName))
533   Возвращает false
536 Возвращает CopyAttribute(InOther->GetConstAttribute(AttributeName), AttributeName, /*bKeepParent=*/InOther == Parent, /*bCopyEntries=*/false, /*bCopyValues=*/false) != nullptr
```

<a id="sym-570129"></a>

## FPCGMetadataDomain::CopyAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 539 · function

```
void FPCGMetadataDomain::CopyAttributes(const FPCGMetadataDomain * InOther)
```

AST · строки 539–563

```
541 Если (!InOther || InOther == Parent)
543   Завершает вызов без значения
546 Если (GetItemCountForChild() != InOther->GetItemCountForChild())
548   Вызывает UE_LOGF(LogPCG, Error, "Mismatch in copy attributes since the entries do not match")
549   Завершает вызов без значения
552 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*> OtherAttribute : InOther->Attributes)
554   Если (HasAttribute(OtherAttribute.Key))
556     Переходит к следующей итерации — continue;
558   Иначе
560     Вызывает CopyAttribute(OtherAttribute.Value, OtherAttribute.Key, /*bKeepParent=*/false, /*bCopyEntries=*/true, /*bCopyValues=*/true)
```

<a id="sym-570130"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 565 · function

```
void FPCGMetadataDomain::CopyAttribute(const FPCGMetadataDomain * InOther,FName AttributeToCopy,FName NewAttributeName)
```

AST · строки 565–588

```
567 Если (!InOther)
569   Завершает вызов без значения
571 Иначе
571   Если (HasAttribute(NewAttributeName) || !InOther->HasAttribute(AttributeToCopy))
573     Завершает вызов без значения
575   Иначе
575     Если (InOther == Parent)
577       Вызывает CopyExistingAttribute(AttributeToCopy, NewAttributeName)
578       Завершает вызов без значения
581 Если (GetItemCountForChild() != InOther->GetItemCountForChild())
583   Вызывает UE_LOGF(LogPCG, Error, "Mismatch in copy attributes since the entries do not match")
584   Завершает вызов без значения
587 Вызывает CopyAttribute(InOther->GetConstAttribute(AttributeToCopy), NewAttributeName, /*bKeepParent=*/false, /*bCopyEntries=*/true, /*bCopyValues=*/true)
```

<a id="sym-570131"></a>

## FPCGMetadataDomain::GetRoot

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 590 · function

```
const FPCGMetadataDomain * FPCGMetadataDomain::GetRoot() const
```

AST · строки 590–600

```
592 Если (Parent)
594   Возвращает Parent->GetRoot()
596 Иначе
598   Возвращает this
```

<a id="sym-570132"></a>

## FPCGMetadataDomain::HasParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 602 · function

```
bool FPCGMetadataDomain::HasParent(const FPCGMetadataDomain * InTentativeParent) const
```

AST · строки 602–616

```
604 Если (!InTentativeParent)
606   Возвращает false
609 Объявляет — const FPCGMetadataDomain* HierarchicalParent = Parent;
610 Цикл с условием — while (HierarchicalParent && HierarchicalParent != InTentativeParent)
612   Записывает в HierarchicalParent значение HierarchicalParent->Parent
615 Возвращает HierarchicalParent == InTentativeParent
```

<a id="sym-570133"></a>

## FPCGMetadataDomain::FlattenImpl

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 618 · function

```
void FPCGMetadataDomain::FlattenImpl()
```

AST · строки 618–655

```
620 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubMetadata::FlattenImpl)
622 Объявляет — const int32 NumEntries = GetItemCountForChild();
625 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
626 Перебор — for (auto& AttributePair : Attributes)
628   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
629   Вызывает check(Attribute)
635   Цикл — for (int64 EntryKey = 0; EntryKey < NumEntries; ++EntryKey)
638     Объявляет — PCGMetadataValueKey ValueKey = Attribute->GetValueKey(EntryKey);
639     Если (ValueKey != PCGDefaultValueKey)
642       Вызывает Attribute->SetValueFromValueKey(EntryKey, ValueKey)
647   Вызывает Attribute->Flatten()
651 Записывает в Parent значение nullptr
652 Вызывает ParentKeys.Reset()
653 Вызывает ParentKeys.Init(PCGInvalidEntryKey, NumEntries)
654 Записывает в ItemKeyOffset значение 0
```

<a id="sym-570134"></a>

## FPCGMetadataDomain::FlattenAndCompress

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 657 · function

```
bool FPCGMetadataDomain::FlattenAndCompress(const TArrayView<const PCGMetadataEntryKey> & InEntryKeysToKeep)
```

AST · строки 657–695

```
659 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubMetadata::FlattenAndCompress)
662 Объявляет — int32 NumEntryToKeep = InEntryKeysToKeep.Num();
663 Если (!Attributes.IsEmpty())
665   Объявляет — TArrayView<const PCGMetadataEntryKey> EntryKeysToKeep = InEntryKeysToKeep;
667   Если (InEntryKeysToKeep.Num() > 1 && !SupportsMultiEntries())
669     Записывает в EntryKeysToKeep значение InEntryKeysToKeep.Left(1)
670     Вызывает UE_LOGF(LogPCG, Warning, "Tried to flatten and compress a domain '%ls', which doesn't support multiple entries, with %d entries to keep. Will only keep the first one.", *DomainID.DebugName.ToString(), InEntryKeysToKeep.Num())
674   Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
675   Перебор — for (auto& AttributePair : Attributes)
677     Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
678     Вызывает check(Attribute)
680     Вызывает Attribute->FlattenAndCompress(EntryKeysToKeep)
684 Иначе
686   Записывает в NumEntryToKeep значение 0
689 Записывает в Parent значение nullptr
690 Вызывает ParentKeys.Reset()
691 Вызывает ParentKeys.Init(PCGInvalidEntryKey, NumEntryToKeep)
692 Записывает в ItemKeyOffset значение 0
694 Возвращает true
```

<a id="sym-570135"></a>

## FPCGMetadataDomain::AddAttributeInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 697 · function

```
void FPCGMetadataDomain::AddAttributeInternal(FName AttributeName,FPCGMetadataAttributeBase * Attribute)
```

Передаёт управление Attributes.Add с аргументами AttributeName, Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 697–701

```
700 Вызывает Attributes.Add(AttributeName, Attribute)
```

<a id="sym-570136"></a>

## FPCGMetadataDomain::RemoveAttributeInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 703 · function

```
void FPCGMetadataDomain::RemoveAttributeInternal(FName AttributeName)
```

Передаёт управление Attributes.Remove с аргументами AttributeName. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает Attributes.Remove(AttributeName)
```

<a id="sym-570137"></a>

## FPCGMetadataDomain::SetLastCachedSelectorOnOwner

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 708 · function

```
void FPCGMetadataDomain::SetLastCachedSelectorOnOwner(FName AttributeName)
```

Передаёт управление TopMetadata->SetLastCachedSelectorOnOwner с аргументами AttributeName, DomainID. Сам вызов записан как отдельная инструкция.

AST · строки 708–711

```
710 Вызывает TopMetadata->SetLastCachedSelectorOnOwner(AttributeName, DomainID)
```

<a id="sym-570138"></a>

## FPCGMetadataDomain::AllocateAttributeFromDesc

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 713 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::AllocateAttributeFromDesc(const FPCGMetadataAttributeDesc & InDesc,const FPCGMetadataAttributeBase * InAttributeParent)
```

AST с фрагментами · строки 713–746

```
716 Объявляет — FPCGMetadataAttributeBase* Result = nullptr;
717 Если (InDesc.IsSingleValue())
719   Записывает в Result значение PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(InDesc.ValueType), [this, &InDesc, InAttributeParent]<typename T>(T&&) -> FPCGMetadataAttributeBase* { // Making sure we do not change those types. static_assert(PCG::Private::TIsBasicType<T>::Value); return new FPCGMetadataAttribute<T>(typename FPCGMetadataAttribute<T>::FProtectedToken(), this, InDesc.Name, InAttributeParent, T{}, /*bInAllowsInterpolation=*/false); })
727 Если (!Result)
729   Если (InDesc.ContainsObject())
731     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("ValueTypeObjectIsUObject", "Tried to create an Object typed attribute ({0}: {1}). This is not supported, use SoftObjectPath/SoftClassPath"), FText::FromName(InDesc.Name), InDesc.GetTypeText()))
732     Возвращает nullptr
735   Записывает в Result значение new FPCGMetadataAttributeBase(InDesc, InAttributeParent, this, /*bInAllowsInterpolation=*/false)
738 Если (Result && !Result->UnderlyingProperty)
741   Операция — delete Result
742   Записывает в Result значение nullptr
745 Возвращает Result
```

<a id="sym-570139"></a>

## FPCGMetadataDomain::GetMutableAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 748 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::GetMutableAttribute(FName AttributeName)
```

AST · строки 748–752

```
750 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
751 Возвращает GetMutableAttribute_Unsafe(AttributeName)
```

<a id="sym-570140"></a>

## FPCGMetadataDomain::GetMutableAttribute_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 754 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::GetMutableAttribute_Unsafe(FName AttributeName)
```

AST · строки 754–766

```
756 Объявляет — FPCGMetadataAttributeBase* Attribute = nullptr;
757 Если (FPCGMetadataAttributeBase** FoundAttribute = Attributes.Find(AttributeName))
759   Записывает в Attribute значение *FoundAttribute
762   Вызывает SetLastCachedSelectorOnOwner(AttributeName)
765 Возвращает Attribute
```

<a id="sym-570141"></a>

## FPCGMetadataDomain::GetConstAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 768 · function

```
const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttribute(FName AttributeName) const
```

AST · строки 768–772

```
770 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
771 Возвращает GetConstAttribute_Unsafe(AttributeName)
```

<a id="sym-570142"></a>

## FPCGMetadataDomain::GetConstAttribute_Unsafe

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 774 · function

```
const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttribute_Unsafe(FName AttributeName) const
```

AST · строки 774–783

```
776 Объявляет — const FPCGMetadataAttributeBase* Attribute = nullptr;
777 Если (const FPCGMetadataAttributeBase* const* FoundAttribute = Attributes.Find(AttributeName))
779   Записывает в Attribute значение *FoundAttribute
782 Возвращает Attribute
```

<a id="sym-570143"></a>

## FPCGMetadataDomain::GetConstAttributeById

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 785 · function

```
const FPCGMetadataAttributeBase * FPCGMetadataDomain::GetConstAttributeById(int32 InAttributeId) const
```

AST · строки 785–802

```
787 Объявляет — const FPCGMetadataAttributeBase* Attribute = nullptr;
790 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
791 Перебор — for (const auto& AttributePair : Attributes)
793   Если (AttributePair.Value && AttributePair.Value->AttributeId == InAttributeId)
795     Записывает в Attribute значение AttributePair.Value
796     Выходит из ближайшего цикла или switch — break;
801 Возвращает Attribute
```

<a id="sym-570144"></a>

## FPCGMetadataDomain::HasAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 804 · function

```
bool FPCGMetadataDomain::HasAttribute(FName AttributeName) const
```

AST · строки 804–808

```
806 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
807 Возвращает Attributes.Contains(AttributeName)
```

<a id="sym-570145"></a>

## FPCGMetadataDomain::HasCommonAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 810 · function

```
bool FPCGMetadataDomain::HasCommonAttributes(const FPCGMetadataDomain * InMetadata) const
```

AST · строки 810–832

```
812 Если (!InMetadata)
814   Возвращает false
817 Объявляет — bool bHasCommonAttribute = false;
820 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
821 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
823   Если (InMetadata->HasAttribute(AttributePair.Key))
825     Записывает в bHasCommonAttribute значение true
826     Выходит из ближайшего цикла или switch — break;
831 Возвращает bHasCommonAttribute
```

<a id="sym-570146"></a>

## FPCGMetadataDomain::GetAttributeCount

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 834 · function

```
int32 FPCGMetadataDomain::GetAttributeCount() const
```

AST · строки 834–838

```
836 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
837 Возвращает Attributes.Num()
```

<a id="sym-570147"></a>

## FPCGMetadataDomain::GetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 840 · function

```
void FPCGMetadataDomain::GetAttributes(TArray<FName> & AttributeNames,TArray<EPCGMetadataTypes> & AttributeTypes) const
```

AST · строки 840–860

```
842 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
843 Вызывает AttributeNames.Reserve(AttributeNames.Num() + Attributes.Num())
844 Вызывает AttributeTypes.Reserve(AttributeTypes.Num() + Attributes.Num())
845 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& Attribute : Attributes)
847   Вызывает check(Attribute.Value && Attribute.Value->Name == Attribute.Key)
848   Вызывает AttributeNames.Add(Attribute.Key)
851   Если (Attribute.Value->GetTypeId() < static_cast<uint16>(EPCGMetadataTypes::Unknown))
853     Вызывает AttributeTypes.Add(static_cast<EPCGMetadataTypes>(Attribute.Value->GetTypeId()))
855   Иначе
857     Вызывает AttributeTypes.Add(EPCGMetadataTypes::Unknown)
```

<a id="sym-570148"></a>

## FPCGMetadataDomain::GetLatestAttributeNameOrNone

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 862 · function

```
FName FPCGMetadataDomain::GetLatestAttributeNameOrNone() const
```

AST · строки 862–880

```
864 Объявляет — FName LatestAttributeName = NAME_None;
865 Объявляет — int64 MaxAttributeId = -1;
868 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
869 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& It : Attributes)
871   Если (It.Value && (It.Value->AttributeId > MaxAttributeId))
873     Записывает в MaxAttributeId значение It.Value->AttributeId
874     Записывает в LatestAttributeName значение It.Key
879 Возвращает LatestAttributeName
```

<a id="sym-570149"></a>

## FPCGMetadataDomain::ParentHasAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 882 · function

```
bool FPCGMetadataDomain::ParentHasAttribute(FName AttributeName) const
```

AST · строки 882–885

```
884 Возвращает Parent && Parent->HasAttribute(AttributeName)
```

<a id="sym-570150"></a>

## FPCGMetadataDomain::CreateAttributeFromProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 887 · function

```
bool FPCGMetadataDomain::CreateAttributeFromProperty(FName AttributeName,const UObject * Object,const FProperty * InProperty)
```

AST · строки 887–890

```
889 Возвращает PCGMetadata::CreateAttributeFromPropertyHelper<UObject>(this, AttributeName, Object, InProperty)
```

<a id="sym-570151"></a>

## FPCGMetadataDomain::CreateAttributeFromDataProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 892 · function

```
bool FPCGMetadataDomain::CreateAttributeFromDataProperty(FName AttributeName,const void * Data,const FProperty * InProperty)
```

AST · строки 892–895

```
894 Возвращает PCGMetadata::CreateAttributeFromPropertyHelper<void>(this, AttributeName, Data, InProperty)
```

<a id="sym-570152"></a>

## FPCGMetadataDomain::SetAttributeFromProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 897 · function

```
bool FPCGMetadataDomain::SetAttributeFromProperty(FName AttributeName,PCGMetadataEntryKey & EntryKey,const UObject * Object,const FProperty * InProperty,bool bCreate)
```

AST · строки 897–900

```
899 Возвращает PCGMetadata::SetAttributeFromPropertyHelper<UObject>(this, AttributeName, EntryKey, Object, InProperty, bCreate)
```

<a id="sym-570153"></a>

## FPCGMetadataDomain::SetAttributeFromDataProperty

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 902 · function

```
bool FPCGMetadataDomain::SetAttributeFromDataProperty(FName AttributeName,PCGMetadataEntryKey & EntryKey,const void * Data,const FProperty * InProperty,bool bCreate)
```

AST · строки 902–905

```
904 Возвращает PCGMetadata::SetAttributeFromPropertyHelper<void>(this, AttributeName, EntryKey, Data, InProperty, bCreate)
```

<a id="sym-570154"></a>

## FPCGMetadataDomain::CopyExistingAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 907 · function

```
bool FPCGMetadataDomain::CopyExistingAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent)
```

AST · строки 907–910

```
909 Возвращает CopyAttribute(AttributeToCopy, NewAttributeName, bKeepParent, /*bCopyEntries=*/true, /*bCopyValues=*/true) != nullptr
```

<a id="sym-570155"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 912 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::CopyAttribute(FName AttributeToCopy,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

AST · строки 912–936

```
914 Объявляет — const FPCGMetadataAttributeBase* OriginalAttribute = nullptr;
917 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
918 Если (FPCGMetadataAttributeBase** AttributeFound = Attributes.Find(AttributeToCopy))
920   Записывает в OriginalAttribute значение *AttributeFound
924 Если (!OriginalAttribute && Parent)
926   Записывает в OriginalAttribute значение Parent->GetConstAttribute(AttributeToCopy)
929 Если (!OriginalAttribute)
931   Вызывает UE_LOGF(LogPCG, Warning, "Attribute %ls does not exist, therefore cannot be copied", *AttributeToCopy.ToString())
932   Возвращает nullptr
935 Возвращает CopyAttribute(OriginalAttribute, NewAttributeName, bKeepParent, bCopyEntries, bCopyValues)
```

<a id="sym-570156"></a>

## FPCGMetadataDomain::CopyAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 938 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::CopyAttribute(const FPCGMetadataAttributeBase * OriginalAttribute,FName NewAttributeName,bool bKeepParent,bool bCopyEntries,bool bCopyValues)
```

AST · строки 938–955

```
940 Вызывает check(OriginalAttribute)
941 Вызывает checkSlow(OriginalAttribute->GetMetadataDomain()->GetRoot() == GetRoot() || !bKeepParent)
942 Объявляет — FPCGMetadataAttributeBase* NewAttribute = OriginalAttribute->Copy(NewAttributeName, this, bKeepParent, bCopyEntries, bCopyValues);
944 Если (NewAttribute)
946   Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
947   Записывает в NewAttribute->AttributeId значение NextAttributeId++
948   Вызывает AddAttributeInternal(NewAttributeName, NewAttribute)
951   Вызывает SetLastCachedSelectorOnOwner(NewAttributeName)
954 Возвращает NewAttribute
```

<a id="sym-570157"></a>

## FPCGMetadataDomain::RenameAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 957 · function

```
bool FPCGMetadataDomain::RenameAttribute(FName AttributeToRename,FName NewAttributeName)
```

AST · строки 957–988

```
959 Если (!FPCGMetadataAttributeBase::IsValidName(NewAttributeName))
961   Вызывает UE_LOGF(LogPCG, Error, "New attribute name %ls is not valid", *NewAttributeName.ToString())
962   Возвращает false
965 Объявляет — bool bRenamed = false;
967 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
968 Если (FPCGMetadataAttributeBase** AttributeFound = Attributes.Find(AttributeToRename))
970   Объявляет — FPCGMetadataAttributeBase* Attribute = *AttributeFound;
971   Вызывает RemoveAttributeInternal(AttributeToRename)
972   Записывает в Attribute->Name значение NewAttributeName
973   Вызывает AddAttributeInternal(NewAttributeName, Attribute)
976   Вызывает SetLastCachedSelectorOnOwner(NewAttributeName)
978   Записывает в bRenamed значение true
982 Если (!bRenamed)
984   Вызывает UE_LOGF(LogPCG, Warning, "Attribute %ls does not exist and therefore cannot be renamed", *AttributeToRename.ToString())
987 Возвращает bRenamed
```

<a id="sym-570158"></a>

## FPCGMetadataDomain::ClearAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 990 · function

```
void FPCGMetadataDomain::ClearAttribute(FName AttributeToClear)
```

AST · строки 990–1008

```
992 Объявляет — FPCGMetadataAttributeBase* Attribute = nullptr;
995 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
996 Если (FPCGMetadataAttributeBase** AttributeFound = Attributes.Find(AttributeToClear))
998   Записывает в Attribute значение *AttributeFound
1004 Если (Attribute)
1006   Вызывает Attribute->ClearEntries()
```

<a id="sym-570159"></a>

## FPCGMetadataDomain::DeleteAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1010 · function

```
void FPCGMetadataDomain::DeleteAttribute(FName AttributeToDelete)
```

AST · строки 1010–1032

```
1012 Объявляет — FPCGMetadataAttributeBase* Attribute = nullptr;
1016 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
1017 Если (FPCGMetadataAttributeBase** AttributeFound = Attributes.Find(AttributeToDelete))
1019   Записывает в Attribute значение *AttributeFound
1020   Вызывает RemoveAttributeInternal(AttributeToDelete)
1024 Если (Attribute)
1026   Операция — delete Attribute
1028 Иначе
1030   Вызывает UE_LOGF(LogPCG, Verbose, "Attribute %ls does not exist and therefore cannot be deleted", *AttributeToDelete.ToString())
```

<a id="sym-570160"></a>

## FPCGMetadataDomain::ChangeAttributeType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1034 · function

```
bool FPCGMetadataDomain::ChangeAttributeType(FName AttributeName,int16 AttributeNewType)
```

AST · строки 1034–1041

```
1036 Объявляет — FPCGMetadataAttributeDesc NewDesc{};
1037 Записывает в NewDesc.Name значение AttributeName
1038 Записывает в NewDesc.ValueType значение static_cast<EPCGMetadataTypes>(AttributeNewType)
1040 Возвращает ChangeAttributeType(AttributeName, NewDesc)
```

<a id="sym-570161"></a>

## FPCGMetadataDomain::ChangeAttributeType

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1043 · function

```
bool FPCGMetadataDomain::ChangeAttributeType(FName AttributeName,const FPCGMetadataAttributeDesc & AttributeNewDesc)
```

AST · строки 1043–1080

```
1045 Объявляет — FPCGMetadataAttributeBase* Attribute = GetMutableAttribute(AttributeName);
1047 Если (!Attribute)
1049   Вызывает UE_LOGF(LogPCG, Error, "Attribute '%ls' does not exist and therefore cannot change its type", *AttributeName.ToString())
1050   Возвращает false
1053 Если (Attribute->GetAttributeDesc().IsSameType(AttributeNewDesc))
1056   Возвращает true
1059 Если (!Attribute->GetAttributeDesc().IsSingleValue() || !AttributeNewDesc.IsSingleValue())
1062   Возвращает false
1065 Если (FPCGMetadataAttributeBase* NewAttribute = Attribute->CopyToAnotherType(static_cast<int16>(AttributeNewDesc.ValueType)))
1067   Записывает в NewAttribute->AttributeId значение Attribute->AttributeId
1070   Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
1071   Вызывает RemoveAttributeInternal(AttributeName)
1072   Вызывает AddAttributeInternal(AttributeName, NewAttribute)
1075   Операция — delete Attribute
1076   Записывает в Attribute значение nullptr
1079 Возвращает true
```

<a id="sym-570162"></a>

## FPCGMetadataDomain::GetItemCountForChild

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1082 · function

```
int64 FPCGMetadataDomain::GetItemCountForChild() const
```

AST · строки 1082–1086

```
1084 Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
1085 Возвращает ParentKeys.Num() + ItemKeyOffset
```

<a id="sym-570163"></a>

## FPCGMetadataDomain::GetLocalItemCount

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1088 · function

```
int64 FPCGMetadataDomain::GetLocalItemCount() const
```

AST · строки 1088–1092

```
1090 Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
1091 Возвращает ParentKeys.Num()
```

<a id="sym-570164"></a>

## FPCGMetadataDomain::AddEntry

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1094 · function

```
int64 FPCGMetadataDomain::AddEntry(int64 ParentEntry)
```

AST · строки 1094–1114

```
1096 Объявляет — PCG::TUniqueScopeLock WriteLock(ItemLock);
1097 Если (bSupportMultiEntries)
1099   Возвращает ParentKeys.Add(ParentEntry) + ItemKeyOffset
1101 Иначе
1103   Если (ParentKeys.IsEmpty() && ItemKeyOffset == 0)
1105     Вызывает ParentKeys.Add(ParentEntry)
1107   Иначе
1109     Вызывает UE_LOGF(LogPCG, Warning, "Try to add an entry to a domain (%ls) that doesn't support multi entries. Will always return 0.", *DomainID.DebugName.ToString())
1112   Возвращает 0
```

<a id="sym-570165"></a>

## FPCGMetadataDomain::AddEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1116 · function

```
TArray<int64> FPCGMetadataDomain::AddEntries(TArrayView<const int64> ParentEntryKeys)
```

AST · строки 1116–1152

```
1118 Если (ParentEntryKeys.IsEmpty())
1120   Возвращает {}
1123 Объявляет — TArray<int64> Result;
1124 Вызывает Result.Reserve(ParentEntryKeys.Num())
1126 Объявляет — PCG::TUniqueScopeLock WriteLock(ItemLock);
1127 Если (bSupportMultiEntries)
1129   Вызывает ParentKeys.Reserve(ParentKeys.Num() + ParentEntryKeys.Num())
1130   Перебор — for (const int64 ParentEntry : ParentEntryKeys)
1132     Вызывает Result.Add(ParentKeys.Add(ParentEntry) + ItemKeyOffset)
1135 Иначе
1137   Если (ParentEntryKeys.Num() > 1 || !ParentKeys.IsEmpty() || ItemKeyOffset != 0)
1139     Вызывает UE_LOGF(LogPCG, Warning, "Try to add multiple entries to a metadata domain that don't support it (%ls). Will always return 0.", *DomainID.DebugName.ToString())
1142   Если (ParentKeys.IsEmpty() && ItemKeyOffset == 0)
1144     Вызывает ParentKeys.Add(ParentEntryKeys[0])
1148   Вызывает Result.SetNumZeroed(ParentEntryKeys.Num())
1151 Возвращает Result
```

<a id="sym-570166"></a>

## FPCGMetadataDomain::AddEntriesInPlace

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1154 · function

```
void FPCGMetadataDomain::AddEntriesInPlace(TArrayView<int64 * > ParentEntryKeys)
```

AST · строки 1154–1188

```
1156 Если (ParentEntryKeys.IsEmpty())
1158   Завершает вызов без значения
1161 Объявляет — PCG::TUniqueScopeLock WriteLock(ItemLock);
1162 Если (bSupportMultiEntries)
1164   Вызывает ParentKeys.Reserve(ParentKeys.Num() + ParentEntryKeys.Num())
1165   Перебор — for (int64* ParentEntry : ParentEntryKeys)
1167     Записывает в *ParentEntry значение ParentKeys.Add(*ParentEntry) + ItemKeyOffset
1170 Иначе
1172   Если (ParentEntryKeys.Num() > 1 || !ParentKeys.IsEmpty() || ItemKeyOffset != 0)
1174     Вызывает UE_LOGF(LogPCG, Warning, "Try to add multiple entries to a metadata domain that don't support it (%ls). Will always return 0.", *DomainID.DebugName.ToString())
1177   Если (ParentKeys.IsEmpty() && ItemKeyOffset == 0)
1179     Вызывает ParentKeys.Add(*ParentEntryKeys[0])
1183   Перебор — for (int64* ParentEntry : ParentEntryKeys)
1185     Записывает в *ParentEntry значение 0
```

<a id="sym-570167"></a>

## FPCGMetadataDomain::AddEntryPlaceholder

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1190 · function

```
int64 FPCGMetadataDomain::AddEntryPlaceholder()
```

AST · строки 1190–1207

```
1192 Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
1193 Если (bSupportMultiEntries)
1195   Возвращает ParentKeys.Num() + DelayedEntriesIndex.IncrementExchange() + ItemKeyOffset
1197 Иначе
1199   Объявляет — const int64 DelayedEntry = DelayedEntriesIndex.IncrementExchange();
1200   Если (DelayedEntry != 0 || !ParentKeys.IsEmpty() || ItemKeyOffset != 0)
1202     Вызывает UE_LOGF(LogPCG, Warning, "Try to add an entry to a domain (%ls) that doesn't support multi entries. Will always return 0.", *DomainID.DebugName.ToString())
1205   Возвращает 0
```

<a id="sym-570168"></a>

## FPCGMetadataDomain::AddDelayedEntries

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1209 · function

```
void FPCGMetadataDomain::AddDelayedEntries(const TArray<TTuple<int64,int64>> & AllEntries)
```

AST · строки 1209–1242

```
1211 Если (AllEntries.IsEmpty())
1213   Завершает вызов без значения
1216 Объявляет — PCG::TUniqueScopeLock WriteLock(ItemLock);
1218 Если (bSupportMultiEntries)
1220   Вызывает ParentKeys.AddUninitialized(AllEntries.Num())
1221   Перебор — for (const TTuple<int64, int64>& Entry : AllEntries)
1223     Объявляет — int64 Index = Entry.Get<0>() - ItemKeyOffset;
1224     Вызывает check(Index < ParentKeys.Num())
1225     Записывает в ParentKeys[Index] значение Entry.Get<1>()
1228 Иначе
1230   Если (AllEntries.Num() > 1 || !ParentKeys.IsEmpty() || ItemKeyOffset != 0)
1232     Вызывает UE_LOGF(LogPCG, Warning, "Try to add multiple entries to a metadata domain that don't support it (%ls). Will always return 0.", *DomainID.DebugName.ToString())
1235   Если (ParentKeys.IsEmpty() && ItemKeyOffset == 0)
1237     Вызывает ParentKeys.Add(AllEntries[0].Get<1>())
1241 Вызывает DelayedEntriesIndex.Exchange(0)
```

<a id="sym-570169"></a>

## FPCGMetadataDomain::InitializeOnSet

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1244 · function

```
bool FPCGMetadataDomain::InitializeOnSet(PCGMetadataEntryKey & InOutKey,PCGMetadataEntryKey InParentKeyA,const FPCGMetadataDomain * InParentMetadataA,PCGMetadataEntryKey InParentKeyB,const FPCGMetadataDomain * InParentMetadataB)
```

AST · строки 1244–1273

```
1246 Если (InOutKey == PCGInvalidEntryKey)
1248   Если (InParentKeyA != PCGInvalidEntryKey && Parent == InParentMetadataA)
1250     Записывает в InOutKey значение AddEntry(InParentKeyA)
1251     Возвращает true
1253   Иначе
1253     Если (InParentKeyB != PCGInvalidEntryKey && Parent == InParentMetadataB)
1255       Записывает в InOutKey значение AddEntry(InParentKeyB)
1256       Возвращает true
1258     Иначе
1260       Записывает в InOutKey значение AddEntry()
1261       Возвращает false
1264 Иначе
1264   Если (InOutKey < ItemKeyOffset)
1266     Записывает в InOutKey значение AddEntry(InOutKey)
1267     Возвращает false
1269   Иначе
1271     Возвращает false
```

<a id="sym-570170"></a>

## FPCGMetadataDomain::GetParentKey

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1275 · function

```
PCGMetadataEntryKey FPCGMetadataDomain::GetParentKey(PCGMetadataEntryKey LocalItemKey) const
```

AST · строки 1275–1295

```
1277 Если (LocalItemKey < ItemKeyOffset)
1280   Возвращает LocalItemKey
1282 Иначе
1284   Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
1285   Если (LocalItemKey - ItemKeyOffset < ParentKeys.Num())
1287     Возвращает ParentKeys[LocalItemKey - ItemKeyOffset]
1289   Иначе
1291     Вызывает UE_LOGF(LogPCG, Warning, "Invalid metadata key - check for entry key not properly initialized")
1292     Возвращает PCGInvalidEntryKey
```

<a id="sym-570171"></a>

## FPCGMetadataDomain::GetParentKeys

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1297 · function

```
void FPCGMetadataDomain::GetParentKeys(TArrayView<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask) const
```

AST · строки 1297–1300

```
1299 Вызывает GetParentKeysWithRange(PCGValueRangeHelpers::MakeValueRange(LocalItemKeys), Mask)
```

<a id="sym-570172"></a>

## FPCGMetadataDomain::GetParentKeysWithRange

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1302 · function

```
void FPCGMetadataDomain::GetParentKeysWithRange(TPCGValueRange<PCGMetadataEntryKey> LocalItemKeys,const TBitArray<> * Mask) const
```

AST · строки 1302–1337

```
1304 Объявляет — auto GetParentKey_Unsafe = [this](PCGMetadataEntryKey& LocalItemKey) -> void { if (LocalItemKey < ItemKeyOffset) { // Key is already in parent referential return; } else if (LocalItemKey - ItemKeyOffset < ParentKeys.Num()) { LocalItemKey = ParentKeys[LocalItemKey - ItemKeyOffset]; } else { UE_LOGF(LogPCG, Warning, "Invalid metadata key - check for entry key not properly initialized"); LocalItemKey = PCGInvalidEntryKey; } };
1322 Объявляет — PCG::TSharedScopeLock ReadLock(ItemLock);
1323 Если (Mask && ensure(LocalItemKeys.Num() == Mask->Num()))
1325   Цикл — for (TConstSetBitIterator<> It(*Mask); It; ++It)
1327     Вызывает GetParentKey_Unsafe(LocalItemKeys[It.GetIndex()])
1330 Иначе
1332   Перебор — for (PCGMetadataEntryKey& LocalItemKey : LocalItemKeys)
1334     Вызывает GetParentKey_Unsafe(LocalItemKey)
```

<a id="sym-570173"></a>

## FPCGMetadataDomain::GetParentKeysWithRange::__anond1badcc60602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1305 · function

```
void FPCGMetadataDomain::GetParentKeysWithRange::__anond1badcc60602(PCGMetadataEntryKey& LocalItemKey)
```

Лямбда AST · строки 1305–1320

```
1304 Захват лямбды — [this]
1306 Если (LocalItemKey < ItemKeyOffset)
1309   Завершает вызов без значения
1311 Иначе
1311   Если (LocalItemKey - ItemKeyOffset < ParentKeys.Num())
1313     Записывает в LocalItemKey значение ParentKeys[LocalItemKey - ItemKeyOffset]
1315   Иначе
1317     Вызывает UE_LOGF(LogPCG, Warning, "Invalid metadata key - check for entry key not properly initialized")
1318     Записывает в LocalItemKey значение PCGInvalidEntryKey
```

<a id="sym-570174"></a>

## FPCGMetadataDomain::MergeAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1339 · function

```
void FPCGMetadataDomain::MergeAttributes(PCGMetadataEntryKey InKeyA,const FPCGMetadataDomain * InMetadataA,PCGMetadataEntryKey InKeyB,const FPCGMetadataDomain * InMetadataB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

Передаёт управление MergeAttributesSubset с аргументами InKeyA, InMetadataA, InMetadataA, InKeyB, InMetadataB, InMetadataB, OutKey, Op. Сам вызов записан как отдельная инструкция.

AST · строки 1339–1342

```
1341 Вызывает MergeAttributesSubset(InKeyA, InMetadataA, InMetadataA, InKeyB, InMetadataB, InMetadataB, OutKey, Op)
```

<a id="sym-570175"></a>

## FPCGMetadataDomain::MergeAttributesSubset

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1344 · function

```
void FPCGMetadataDomain::MergeAttributesSubset(PCGMetadataEntryKey InKeyA,const FPCGMetadataDomain * InMetadataA,const FPCGMetadataDomain * InMetadataSubsetA,PCGMetadataEntryKey InKeyB,const FPCGMetadataDomain * InMetadataB,const FPCGMetadataDomain * InMetadataSubsetB,PCGMetadataEntryKey & OutKey,EPCGMetadataOp Op)
```

AST · строки 1344–1393

```
1348 Если (!InMetadataA && !InMetadataB)
1350   Завершает вызов без значения
1354 Вызывает InitializeOnSet(OutKey, InKeyA, InMetadataA, InKeyB, InMetadataB)
1356 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1357 Перебор — for(const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
1359   Объявляет — const FName& AttributeName = AttributePair.Key;
1360   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
1363   Объявляет — const FPCGMetadataAttributeBase* AttributeA = nullptr;
1364   Если (InMetadataA && ((InMetadataA == InMetadataSubsetA) || (InMetadataSubsetA && InMetadataSubsetA->HasAttribute(AttributeName))))
1366     Записывает в AttributeA значение InMetadataA->GetConstAttribute(AttributeName)
1369   Если (AttributeA && !AttributeA->GetAttributeDesc().IsSameType(Attribute->GetAttributeDesc()))
1371     Вызывает UE_LOGF(LogPCG, Error, "Metadata type mismatch with attribute %ls", *AttributeName.ToString())
1372     Записывает в AttributeA значение nullptr
1376   Объявляет — const FPCGMetadataAttributeBase* AttributeB = nullptr;
1377   Если (InMetadataB && ((InMetadataB == InMetadataSubsetB) || (InMetadataSubsetB && InMetadataSubsetB->HasAttribute(AttributeName))))
1379     Записывает в AttributeB значение InMetadataB->GetConstAttribute(AttributeName)
1382   Если (AttributeB && !AttributeB->GetAttributeDesc().IsSameType(Attribute->GetAttributeDesc()))
1384     Вызывает UE_LOGF(LogPCG, Error, "Metadata type mismatch with attribute %ls", *AttributeName.ToString())
1385     Записывает в AttributeB значение nullptr
1388   Если (AttributeA || AttributeB)
1390     Вызывает Attribute->SetValue(OutKey, AttributeA, InKeyA, AttributeB, InKeyB, Op)
```

<a id="sym-570176"></a>

## FPCGMetadataDomain::ResetWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1395 · function

```
void FPCGMetadataDomain::ResetWeightedAttributes(PCGMetadataEntryKey & OutKey)
```

AST · строки 1395–1409

```
1397 Вызывает InitializeOnSet(OutKey)
1399 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1400 Перебор — for(const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
1402   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
1404   Если (Attribute && Attribute->AllowsInterpolation())
1406     Вызывает Attribute->SetZeroValue(OutKey)
```

<a id="sym-570177"></a>

## FPCGMetadataDomain::AccumulateWeightedAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1411 · function

```
void FPCGMetadataDomain::AccumulateWeightedAttributes(PCGMetadataEntryKey InKey,const FPCGMetadataDomain * InMetadata,float Weight,bool bSetNonInterpolableAttributes,PCGMetadataEntryKey & OutKey)
```

AST · строки 1411–1446

```
1413 Если (!InMetadata)
1415   Завершает вызов без значения
1418 Объявляет — bool bHasSetParent = InitializeOnSet(OutKey, InKey, InMetadata);
1420 Объявляет — const bool bShouldSetNonInterpolableAttributes = bSetNonInterpolableAttributes && !bHasSetParent;
1422 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1423 Перебор — for(const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
1425   Объявляет — const FName& AttributeName = AttributePair.Key;
1426   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
1428   Если (const FPCGMetadataAttributeBase* OtherAttribute = InMetadata->GetConstAttribute(AttributeName))
1430     Если (!OtherAttribute->GetAttributeDesc().IsSameType(Attribute->GetAttributeDesc()))
1432       Вызывает UE_LOGF(LogPCG, Error, "Metadata type mismatch with attribute %ls", *AttributeName.ToString())
1433       Переходит к следующей итерации — continue;
1436     Если (Attribute->AllowsInterpolation())
1438       Вызывает Attribute->AccumulateValue(OutKey, OtherAttribute, InKey, Weight)
1440     Иначе
1440       Если (bShouldSetNonInterpolableAttributes)
1442         Вызывает Attribute->SetValue(OutKey, OtherAttribute, InKey)
```

<a id="sym-570178"></a>

## FPCGMetadataDomain::ComputeWeightedAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1448 · function

```
void FPCGMetadataDomain::ComputeWeightedAttribute(PCGMetadataEntryKey & OutKey,const TArrayView<TPair<PCGMetadataEntryKey,float>> & InWeightedKeys,const FPCGMetadataDomain * InMetadata)
```

AST · строки 1448–1478

```
1450 Если (!InMetadata || InWeightedKeys.IsEmpty())
1452   Завершает вызов без значения
1456 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1457 Перебор — for (const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
1459   Объявляет — const FName& AttributeName = AttributePair.Key;
1460   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
1462   Если (!Attribute->AllowsInterpolation())
1464     Переходит к следующей итерации — continue;
1467   Если (const FPCGMetadataAttributeBase* OtherAttribute = InMetadata->GetConstAttribute(AttributeName))
1469     Если (!OtherAttribute->GetAttributeDesc().IsSameType(Attribute->GetAttributeDesc()))
1471       Вызывает UE_LOGF(LogPCG, Error, "Metadata type mismatch with attribute %ls", *AttributeName.ToString())
1472       Переходит к следующей итерации — continue;
1475     Вызывает Attribute->SetWeightedValue(OutKey, OtherAttribute, InWeightedKeys)
```

<a id="sym-570179"></a>

## FPCGMetadataDomain::GetItemKeyCountForParent

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1480 · function

```
int64 FPCGMetadataDomain::GetItemKeyCountForParent() const
```

AST · строки 1480–1483

```
1482 Возвращает ItemKeyOffset
```

<a id="sym-570180"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1485 · function

```
void FPCGMetadataDomain::SetAttributes(PCGMetadataEntryKey InKey,const FPCGMetadataDomain * InMetadata,PCGMetadataEntryKey & OutKey)
```

AST · строки 1485–1515

```
1487 Если (!InMetadata)
1489   Завершает вызов без значения
1492 Если (InitializeOnSet(OutKey, InKey, InMetadata))
1495   Завершает вызов без значения
1498 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1499 Перебор — for(const TPair<FName, FPCGMetadataAttributeBase*>& AttributePair : Attributes)
1501   Объявляет — const FName& AttributeName = AttributePair.Key;
1502   Объявляет — FPCGMetadataAttributeBase* Attribute = AttributePair.Value;
1504   Если (const FPCGMetadataAttributeBase* OtherAttribute = InMetadata->GetConstAttribute(AttributeName))
1506     Если (!OtherAttribute->GetAttributeDesc().IsSameType(Attribute->GetAttributeDesc()))
1508       Вызывает UE_LOGF(LogPCG, Error, "Metadata type mismatch with attribute %ls", *AttributeName.ToString())
1509       Переходит к следующей итерации — continue;
1512     Вызывает Attribute->SetValue(OutKey, OtherAttribute, InKey)
```

<a id="sym-570181"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1517 · function

```
void FPCGMetadataDomain::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InOriginalKeys,const FPCGMetadataDomain * InMetadata,const TArrayView<PCGMetadataEntryKey> * InOutOptionalKeys,FPCGContext * OptionalContext)
```

AST · строки 1517–1644

```
1519 Если (!InMetadata || InMetadata->GetAttributeCount() == 0 || GetAttributeCount() == 0 || InOriginalKeys.IsEmpty())
1521   Завершает вызов без значения
1524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubMetadata::SetAttributes)
1526 Вызывает check(!InOutOptionalKeys || (InOriginalKeys.Num() == InOutOptionalKeys->Num()))
1530 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> InKeys;
1531 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> OutKeys;
1533 Если (InOutOptionalKeys)
1535   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubMetadata::SetAttributes::CreateDeduplicatedKeys)
1536   Объявляет — TMap<TPair<PCGMetadataEntryKey, PCGMetadataEntryKey>, int> PairMapping;
1538   Цикл — for (int KeyIndex = 0; KeyIndex < InOriginalKeys.Num(); ++KeyIndex)
1540     Объявляет — PCGMetadataEntryKey InKey = InOriginalKeys[KeyIndex];
1541     Объявляет — PCGMetadataEntryKey& OutKey = (*InOutOptionalKeys)[KeyIndex];
1543     Если (int* MatchingPairIndex = PairMapping.Find(TPair<PCGMetadataEntryKey, PCGMetadataEntryKey>(InKey, OutKey)))
1545       Записывает в OutKey значение *MatchingPairIndex
1547     Иначе
1549       Объявляет — int NewIndex = InKeys.Add(InKey);
1551       Вызывает PairMapping.Emplace(TPair<PCGMetadataEntryKey, PCGMetadataEntryKey>(InKey, OutKey), NewIndex)
1552       Вызывает OutKeys.Add(OutKey)
1553       Записывает в OutKey значение NewIndex
1557 Иначе
1559   Вызывает InKeys.Append(InOriginalKeys)
1560   Вызывает OutKeys.Init(PCGInvalidEntryKey, InOriginalKeys.Num())
1564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubMetadata::SetAttributes::InitializeOnSet)
1566 Цикл — for (int32 KeyIndex = 0; KeyIndex < InKeys.Num(); ++KeyIndex)
1568   Вызывает InitializeOnSet(OutKeys[KeyIndex], InKeys[KeyIndex], InMetadata)
1573 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1574 Объявляет — int32 AttributeOffset = 0;
1575 Объявляет — const int32 DefaultAttributesPerDispatch = 64;
1576 Объявляет — int32 AttributesPerDispatch = OptionalContext ? DefaultAttributesPerDispatch : 1;
1577 Если (OptionalContext && OptionalContext->AsyncState.NumAvailableTasks > 0)
1579   Записывает в AttributesPerDispatch значение FMath::Min(OptionalContext->AsyncState.NumAvailableTasks, AttributesPerDispatch)
1582 Цикл с условием — while (AttributeOffset < Attributes.Num())
1584   Объявляет — TArray<FName> AttributeNames;
1585   Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
1586   Вызывает GetAttributes(AttributeNames, AttributeTypes)
1588   Объявляет — const int32 AttributeCountInCurrentDispatch = FMath::Min(AttributesPerDispatch, Attributes.Num() - AttributeOffset);
1589   Вызывает ParallelFor(AttributeCountInCurrentDispatch, [this, OptionalContext, AttributeOffset, InMetadata, &AttributeNames, &InKeys, &OutKeys](int32 WorkerIndex) { LLM_SCOPE_BYTAG(PCG); const FName AttributeName = AttributeNames[AttributeOffset + WorkerIndex]; FPCGMetadataAttributeBase* Attribute = Attributes[AttributeName]; if (const FPCGMetadataAttributeBase* OtherAttribute = InMetadata->GetConstAttribute(AttributeName)) { if (!PCG::Private::IsBroadcastableOrConstructible(OtherAttribute->GetAttributeDesc(), Attribute->GetAttributeDesc())) { PCGE_LOG_C(Error, GraphAndLog, OptionalContext, FText::Format(NSLOCTEXT("PCGMetadata", "TypeMismatch", "Metadata type mismatch with attribute '{0}'"), FText::FromName(AttributeName))); return; } if (Attribute == OtherAttribute) { TArray<PCGMetadataValueKey> ValueKeys; Attribute->GetValueKeys(TArrayView<const PCGMetadataEntryKey>(InKeys), ValueKeys); Attribute->SetValuesFromValueKeys(OutKeys, ValueKeys); } else { // Create accessors TUniquePtr<const IPCGAttributeAccessor> OtherAttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(OtherAttribute, InMetadata); TUniquePtr<IPCGAttributeAccessor> ThisAttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessor(Attribute, this); TConstArrayView<PCGMetadataEntryKey> InKeysView(InKeys); FPCGAttributeAccessorKeysEntries OtherAttributeKeys(InKeysView); TArrayView<PCGMetadataEntryKey> OutKeysView(OutKeys); FPCGAttributeAccessorKeysEntries ThisAttributeKeys(OutKeysView); if (!OtherAttributeAccessor || !ThisAttributeAccessor) { return; } OtherAttributeAccessor->CopyTo(OtherAttributeKeys, *ThisAttributeAccessor, ThisAttributeKeys, /*Index=*/0, /*Count=*/InKeysView.Num(), EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); } } })
1632   Обновляет AttributeOffset операцией += с AttributeCountInCurrentDispatch
1636 Если (InOutOptionalKeys)
1639   Перебор — for (PCGMetadataEntryKey& OutKey : *InOutOptionalKeys)
1641     Записывает в OutKey значение OutKeys[OutKey]
```

<a id="sym-570182"></a>

## FPCGMetadataDomain::SetAttributes::__anond1badcc60702

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1590 · function

```
FPCGMetadataDomain::SetAttributes::__anond1badcc60702(int32 WorkerIndex)
```

Лямбда AST · строки 1590–1630

```
1589 Захват лямбды — [this, OptionalContext, AttributeOffset, InMetadata, &AttributeNames, &InKeys, &OutKeys]
1591 Вызывает LLM_SCOPE_BYTAG(PCG)
1593 Объявляет — const FName AttributeName = AttributeNames[AttributeOffset + WorkerIndex];
1594 Объявляет — FPCGMetadataAttributeBase* Attribute = Attributes[AttributeName];
1596 Если (const FPCGMetadataAttributeBase* OtherAttribute = InMetadata->GetConstAttribute(AttributeName))
1598   Если (!PCG::Private::IsBroadcastableOrConstructible(OtherAttribute->GetAttributeDesc(), Attribute->GetAttributeDesc()))
1600     Вызывает PCGE_LOG_C(Error, GraphAndLog, OptionalContext, FText::Format(NSLOCTEXT("PCGMetadata", "TypeMismatch", "Metadata type mismatch with attribute '{0}'"), FText::FromName(AttributeName)))
1601     Завершает вызов без значения
1604   Если (Attribute == OtherAttribute)
1606     Объявляет — TArray<PCGMetadataValueKey> ValueKeys;
1607     Вызывает Attribute->GetValueKeys(TArrayView<const PCGMetadataEntryKey>(InKeys), ValueKeys)
1608     Вызывает Attribute->SetValuesFromValueKeys(OutKeys, ValueKeys)
1610   Иначе
1613     Объявляет — TUniquePtr<const IPCGAttributeAccessor> OtherAttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(OtherAttribute, InMetadata);
1614     Объявляет — TUniquePtr<IPCGAttributeAccessor> ThisAttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessor(Attribute, this);
1616     Объявляет — TConstArrayView<PCGMetadataEntryKey> InKeysView(InKeys);
1617     Объявляет — FPCGAttributeAccessorKeysEntries OtherAttributeKeys(InKeysView);
1619     Объявляет — TArrayView<PCGMetadataEntryKey> OutKeysView(OutKeys);
1620     Объявляет — FPCGAttributeAccessorKeysEntries ThisAttributeKeys(OutKeysView);
1622     Если (!OtherAttributeAccessor || !ThisAttributeAccessor)
1624       Завершает вызов без значения
1627     Вызывает OtherAttributeAccessor->CopyTo(OtherAttributeKeys, *ThisAttributeAccessor, ThisAttributeKeys, /*Index=*/0, /*Count=*/InKeysView.Num(), EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

<a id="sym-570183"></a>

## FPCGMetadataDomain::SetAttributes

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1646 · function

```
void FPCGMetadataDomain::SetAttributes(const TArrayView<const PCGMetadataEntryKey> & InKeys,const FPCGMetadataDomain * InMetadata,const TArrayView<PCGMetadataEntryKey> & OutKeys,FPCGContext * OptionalContext)
```

Передаёт управление SetAttributes с аргументами InKeys, InMetadata, &OutKeys, OptionalContext. Сам вызов записан как отдельная инструкция.

AST · строки 1646–1649

```
1648 Вызывает SetAttributes(InKeys, InMetadata, &OutKeys, OptionalContext)
```

<a id="sym-570184"></a>

## FPCGMetadataDomain::CreateAttribute

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1651 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttribute(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent)
```

AST · строки 1651–1654

```
1653 Возвращает CreateAttributeInternal(AttributeDesc, bAllowsInterpolation, bOverrideParent, [](FPCGMetadataAttributeBase*){})
```

<a id="sym-570185"></a>

## FPCGMetadataDomain::CreateAttribute::__anond1badcc60802

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1653 · function

```
FPCGMetadataDomain::CreateAttribute::__anond1badcc60802(FPCGMetadataAttributeBase*)
```

Лямбда AST · строки 1653–1653

```
1653 Захват лямбды — []
1653 Пустое тело функции.
```

<a id="sym-570186"></a>

## FPCGMetadataDomain::CreateAttributeInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1656 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::CreateAttributeInternal(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent,TFunctionRef<void (FPCGMetadataAttributeBase *)> SetupDefaultValue,bool bAlreadyLocked)
```

AST · строки 1656–1715

```
1658 Объявляет — const FName AttributeName(AttributeDesc.Name);
1659 Если (!FPCGMetadataAttributeBase::IsValidName(AttributeName))
1661   Вызывает UE_LOGF(LogPCG, Error, "Attribute name '%ls' is invalid", *AttributeName.ToString())
1662   Возвращает nullptr
1665 Объявляет — const FPCGMetadataAttributeBase* ParentAttribute = nullptr;
1667 Если (bOverrideParent && Parent)
1669   Записывает в ParentAttribute значение Parent->GetConstAttribute(AttributeName)
1672 Если (ParentAttribute && (!ParentAttribute->GetAttributeDesc().IsSameType(AttributeDesc)))
1675   Записывает в ParentAttribute значение nullptr
1678 Объявляет — FPCGMetadataAttributeBase* NewAttribute = AllocateAttributeFromDesc(AttributeDesc, ParentAttribute);
1679 Если (!NewAttribute)
1681   Возвращает nullptr
1684 Записывает в NewAttribute->bAllowsInterpolation значение bAllowsInterpolation
1685 Вызывает SetupDefaultValue(NewAttribute)
1688 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock, !bAlreadyLocked);
1690 Если (FPCGMetadataAttributeBase** ExistingAttribute = Attributes.Find(AttributeName))
1692   Операция — delete NewAttribute
1693   Если (!(*ExistingAttribute)->GetAttributeDesc().IsSameType(AttributeDesc))
1695     Вызывает UE_LOGF(LogPCG, Error, "Attribute %ls already exists but is not the right type. Abort.", *AttributeName.ToString())
1696     Возвращает nullptr
1698   Иначе
1700     Вызывает UE_LOGF(LogPCG, Warning, "Attribute %ls already exists", *AttributeName.ToString())
1701     Записывает в NewAttribute значение *ExistingAttribute
1704 Иначе
1706   Записывает в NewAttribute->AttributeId значение NextAttributeId++
1707   Вызывает AddAttributeInternal(AttributeName, NewAttribute)
1710   Вызывает SetLastCachedSelectorOnOwner(AttributeName)
1714 Возвращает NewAttribute
```

<a id="sym-570187"></a>

## FPCGMetadataDomain::FindOrCreateAttributeInternal

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1717 · function

```
FPCGMetadataAttributeBase * FPCGMetadataDomain::FindOrCreateAttributeInternal(const FPCGMetadataAttributeDesc & AttributeDesc,bool bAllowsInterpolation,bool bOverrideParent,bool bOverwriteIfTypeMismatch,TFunctionRef<void (FPCGMetadataAttributeBase *)> SetupDefaultValue)
```

AST · строки 1717–1751

```
1719 Объявляет — const FName AttributeName = AttributeDesc.Name;
1722 Объявляет — PCG::TSharedScopeLock ReadLock(AttributeLock);
1723 Если (FPCGMetadataAttributeBase* Attribute = GetMutableAttribute_Unsafe(AttributeName); Attribute && Attribute->GetAttributeDesc().IsSameType(AttributeDesc))
1725   Возвращает Attribute
1729 Объявляет — PCG::TUniqueScopeLock WriteLock(AttributeLock);
1730 Если (FPCGMetadataAttributeBase* Attribute = GetMutableAttribute_Unsafe(AttributeName); Attribute && Attribute->GetAttributeDesc().IsSameType(AttributeDesc))
1732   Возвращает Attribute
1736 Если (FPCGMetadataAttributeBase** FoundAttribute = Attributes.Find(AttributeName))
1738   Если (bOverwriteIfTypeMismatch)
1740     Операция — delete *FoundAttribute
1741     Вызывает RemoveAttributeInternal(AttributeName)
1743   Иначе
1745     Возвращает nullptr
1750 Возвращает CreateAttributeInternal(AttributeDesc, bAllowsInterpolation, bOverrideParent, SetupDefaultValue, /*bAlreadyLocked=*/true)
```

<a id="sym-570188"></a>

## FPCGMetadataDomainHandle::GetConstDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1753 · function

```
const FPCGMetadataDomain * FPCGMetadataDomainHandle::GetConstDomain() const
```

AST · строки 1753–1756

```
1755 Возвращает DomainHandle.Pin().Get()
```

<a id="sym-570189"></a>

## FPCGMetadataDomainHandle::GetMutableDomain

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1758 · function

```
FPCGMetadataDomain * FPCGMetadataDomainHandle::GetMutableDomain()
```

AST · строки 1758–1761

```
1760 Возвращает !bConst ? DomainHandle.Pin().Get() : nullptr
```

<a id="sym-570190"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataDomain.cpp, строка 1763 · function

```
DEFINE_FUNCTION(UPCGMetadataDomainLibrary::execCreateAttributeFromValue)
```

AST с фрагментами · строки 1763–1842

```
1765 Вызывает P_GET_STRUCT_REF(FPCGMetadataDomainHandle, DomainHandle)
1766 Записывает в P_GET_PROPERTY(FNameProperty, Name) // Read wildcard value input. Stack.MostRecentPropertyContainer значение nullptr
1770 Записывает в Stack.MostRecentProperty значение nullptr
1771 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
1773 Объявляет — const FProperty* TargetProperty = Stack.MostRecentProperty;
1774 Объявляет — void* TargetPtr = Stack.MostRecentPropertyContainer;
1776 Вызывает P_GET_PROPERTY(FBoolProperty, bAllowsInterpolation)
1780 Операция — P_NATIVE_BEGIN
1782 Записывает в *static_cast<bool*>(RESULT_PARAM) значение false
1784 Объявляет — FPCGMetadataDomain* Domain = DomainHandle.GetMutableDomain();
1785 Если (!Domain)
1787   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("InvalidDomain", "Invalid domain or const."))
1788   Завершает вызов без значения
1791 Вызывает check(Domain->GetTopMetadata())
1792 Объявляет — UPCGData* OutData = Cast<UPCGData>(Domain->GetTopMetadata()->GetOuter());
1793 Если (!OutData)
1795   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("InvalidData", "Outer of the metadata is not a valid data."))
1796   Завершает вызов без значения
1799 Если (Domain->HasAttribute(Name))
1801   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("ExistingAttribute", "Attribute already exists."))
1802   Завершает вызов без значения
1806 Объявляет — TUniquePtr<const IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(TargetProperty, /*bUseGenericAccessors=*/false);
1807 Если (!PropertyAccessor)
1809   Записывает в PropertyAccessor значение PCGAttributeAccessorHelpers::CreatePropertyAccessor(TargetProperty, /*bUseGenericAccessors=*/true)
1812 Если (!PropertyAccessor)
1814   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("InvalidValue", "Provided value is not supported by PCG Metadata."))
1815   Завершает вызов без значения
1818 Объявляет — const void* PropertyPtrs[1] = {TargetPtr};
1819 Объявляет — FPCGAttributeAccessorKeysGenericPtrs PropertyKeys(PropertyPtrs);
1821 Объявляет — FPCGAttributePropertyInputSelector AttributeSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(Name);
1822 Вызывает OutData->SetDomainFromDomainID(Domain->GetDomainID(), AttributeSelector)
1824 Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams Params = { .InData = OutData, .InSelector = &AttributeSelector, .InMatchingAccessor = PropertyAccessor.Get(), .InMatchingKeysForDefaultValue = &PropertyKeys };
1832 Если (!PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(Params))
1834   Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FText::Format(LOCTEXT("FailToCreateAttribute", "Failed to create attribute {0} of type {1}"), FText::FromName(Name), FText::FromString(PropertyAccessor->GetUnderlyingDesc().GetTypeString())))
1836 Иначе
1838   Записывает в *static_cast<bool*>(RESULT_PARAM) значение true
1841 Операция — P_NATIVE_END
```

<a id="sym-570191"></a>

## PCGMetadataPartitionCommon::AttributePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 50 · function

```
TArray<PartitionType> PCGMetadataPartitionCommon::AttributePartition(const FPCGMetadataAttributeBase * InAttribute,const IPCGAttributeAccessorKeys & InKeys,FPCGContext * InOptionalContext)
```

AST · строки 50–120

```
52 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributePartition)
53 Вызывает check(InAttribute)
55 Объявляет — const int32 NumberOfEntries = InKeys.GetNum();
57 Если (NumberOfEntries <= 0)
59   Возвращает {}
62 Объявляет — TArray<const PCGMetadataEntryKey*, TInlineAllocator<256>> TempEntriesPtr;
63 Вызывает TempEntriesPtr.SetNum(NumberOfEntries)
64 Если (!InKeys.GetKeys(0, TArrayView(TempEntriesPtr.GetData(), NumberOfEntries)))
66   Возвращает {}
69 Объявляет — TArray<PCGMetadataEntryKey, TInlineAllocator<256>> TempEntries;
70 Вызывает TempEntries.Reserve(NumberOfEntries)
71 Вызывает Algo::Transform(TempEntriesPtr, TempEntries, [](const PCGMetadataEntryKey* EntryKey) { return *EntryKey; })
73 Объявляет — TArray<PartitionType> PartitionedData = InAttribute->AttributePartition<PartitionType>(TempEntries);
74 Если (PartitionedData.IsEmpty())
76   Возвращает {}
81 Если (IsBitArray<PartitionType>)
83   Вызывает Algo::Sort(PartitionedData, [](const TBitArray<>& LHS, const TBitArray<>& RHS) -> bool { const int32 FirstBitSetLHS = LHS.Find(true); if (FirstBitSetLHS == INDEX_NONE) { return true; } const int32 FirstBitSetRHS = RHS.Find(true); if (FirstBitSetRHS == INDEX_NONE) { return false; } return FirstBitSetLHS < FirstBitSetRHS; })
100 Иначе
102   Вызывает PartitionedData.Sort([](const PartitionType& LHS, const PartitionType& RHS) -> bool { if (LHS.IsEmpty()) { return true; } else if (RHS.IsEmpty()) { return false; } else { return LHS[0] < RHS[0]; } })
119 Возвращает PartitionedData
```

<a id="sym-570192"></a>

## PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510102

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 71 · function

```
PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510102(const PCGMetadataEntryKey* EntryKey)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает *EntryKey
```

<a id="sym-570193"></a>

## PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510202

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 84 · function

```
bool PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510202(const TBitArray<>& LHS, const TBitArray<>& RHS)
```

Лямбда AST · строки 84–98

```
83 Захват лямбды — []
85 Объявляет — const int32 FirstBitSetLHS = LHS.Find(true);
86 Если (FirstBitSetLHS == INDEX_NONE)
88   Возвращает true
91 Объявляет — const int32 FirstBitSetRHS = RHS.Find(true);
92 Если (FirstBitSetRHS == INDEX_NONE)
94   Возвращает false
97 Возвращает FirstBitSetLHS < FirstBitSetRHS
```

<a id="sym-570194"></a>

## PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510302

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 103 · function

```
bool PCGMetadataPartitionCommon::AttributePartition::__anonc7ab54510302(const PartitionType& LHS, const PartitionType& RHS)
```

Лямбда AST · строки 103–116

```
102 Захват лямбды — []
104 Если (LHS.IsEmpty())
106   Возвращает true
108 Иначе
108   Если (RHS.IsEmpty())
110     Возвращает false
112   Иначе
114     Возвращает LHS[0] < RHS[0]
```

<a id="sym-570195"></a>

## PCGMetadataPartitionCommon::ValuePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 127 · function

```
TArray<PartitionType> PCGMetadataPartitionCommon::ValuePartition(const IPCGAttributeAccessor & InAccessor,const IPCGAttributeAccessorKeys & InKeys,FPCGContext * InOptionalContext)
```

AST · строки 127–163

```
129 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::ValuePartition)
130 Объявляет — TArray<T> UniqueValues;
131 Объявляет — TArray<PartitionType> PartitionedData;
133 Вызывает PCGMetadataElementCommon::ApplyOnAccessor<T>(InKeys, InAccessor, [&PartitionedData, &UniqueValues, NumberOfEntries = InKeys.GetNum()](const T& InValue, int32 InIndex) { // TODO: Might want to upgrade to something better since it can be quadratic and grow quickly. int32 UniqueValueIndex = UniqueValues.IndexOfByPredicate([&InValue](const T& OtherValue) { // For consistency with the attribute part, use MetadataTraits::Equal return PCG::Private::MetadataTraits<T>::Equal(InValue, OtherValue); }); if (UniqueValueIndex == INDEX_NONE) { UniqueValueIndex = UniqueValues.Add(InValue); PartitionType& Partition = PartitionedData.Emplace_GetRef(); if constexpr (IsBitArray<PartitionType>) { Partition.Init(false, NumberOfEntries); } } if constexpr (IsBitArray<PartitionType>) { PartitionedData[UniqueValueIndex][InIndex] = true; } else { PartitionedData[UniqueValueIndex].Add(InIndex); } })
162 Возвращает PartitionedData
```

<a id="sym-570196"></a>

## PCGMetadataPartitionCommon::ValuePartition::__anonc7ab54510402

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 134 · function

```
PCGMetadataPartitionCommon::ValuePartition::__anonc7ab54510402(const T& InValue, int32 InIndex)
```

Лямбда AST · строки 134–160

```
133 Захват лямбды — [&PartitionedData, &UniqueValues, NumberOfEntries = InKeys.GetNum()]
136 Объявляет — int32 UniqueValueIndex = UniqueValues.IndexOfByPredicate([&InValue](const T& OtherValue) { // For consistency with the attribute part, use MetadataTraits::Equal return PCG::Private::MetadataTraits<T>::Equal(InValue, OtherValue); });
142 Если (UniqueValueIndex == INDEX_NONE)
144   Записывает в UniqueValueIndex значение UniqueValues.Add(InValue)
145   Объявляет — PartitionType& Partition = PartitionedData.Emplace_GetRef();
146   Если (IsBitArray<PartitionType>)
148     Вызывает Partition.Init(false, NumberOfEntries)
152 Если (IsBitArray<PartitionType>)
154   Записывает в PartitionedData[UniqueValueIndex][InIndex] значение true
156 Иначе
158   Вызывает PartitionedData[UniqueValueIndex].Add(InIndex)
```

<a id="sym-570197"></a>

## PCGMetadataPartitionCommon::ValuePartition::__anonc7ab54510402::__anonc7ab54510502

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 137 · function

```
PCGMetadataPartitionCommon::ValuePartition::__anonc7ab54510402::__anonc7ab54510502(const T& OtherValue)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [&InValue]
139 Возвращает PCG::Private::MetadataTraits<T>::Equal(InValue, OtherValue)
```

<a id="sym-570198"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 169 · function

```
TArray<PartitionType> PCGMetadataPartitionCommon::AttributeGenericPartition(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 169–259

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::SingleSelector)
172 Если (!InData)
174   Возвращает {}
177 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InData, InSelector);
178 Если (!Keys.IsValid())
180   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidKeys", "Could not create keys for the input data with selector {0}"), InSelector.GetDisplayText()), InOptionalContext)
181   Возвращает {}
187 Объявляет — bool bUseAttributePartition = false;
188 Объявляет — const FPCGMetadataAttributeBase* Attribute = nullptr;
190 Если (InSelector.IsBasicAttribute())
192   Объявляет — const UPCGMetadata* Metadata = InData->ConstMetadata();
193   Если (!Metadata)
195     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidMetadata", "Input data does not have metadata, while requesting an attribute {0}"), InSelector.GetDisplayText()), InOptionalContext)
196     Возвращает {}
199   Записывает в Attribute значение Metadata->GetConstAttribute(InSelector.GetName())
200   Если (!Attribute)
202     Если (!bSilenceMissingAttributeErrors)
204       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidAttribute", "Attribute {0} not found"), InSelector.GetDisplayText()), InOptionalContext)
207     Возвращает {}
210   Записывает в bUseAttributePartition значение Attribute->UsesValueKeys()
211   Если (!bUseAttributePartition)
215     Если (!Attribute->GetAttributeDesc().IsSingleValue() || !PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(Attribute->GetAttributeDesc().ValueType), [](auto) -> bool { return true; }))
217       Записывает в bUseAttributePartition значение true
222 Если (bUseAttributePartition)
224   Вызывает check(Attribute)
225   Возвращает AttributePartition<PartitionType>(Attribute, *Keys, InOptionalContext)
227 Иначе
229   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InData, InSelector);
230   Если (!Accessor.IsValid())
232     Если (!bSilenceMissingAttributeErrors)
234       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidAccessor", "Attribute {0} not found"), InSelector.GetDisplayText()), InOptionalContext)
237     Возвращает {}
240   Объявляет — auto Operation = [&Accessor, &Keys, &InSelector, InOptionalContext](auto Dummy) -> TArray<PartitionType> { // Rotators don't have a hash, convert them to Quat
				using AttributeType = std::conditional_t<std::is_same_v<decltype(Dummy), FRotator>, FQuat, decltype(Dummy)>;

				// Can't partition on a transform. if constexpr (std::is_same_v<AttributeType, FTransform>) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidType", "Attribute {0} is a transform, partition on transforms is not supported"), InSelector.GetDisplayText()), InOptionalContext); return {}; } else { return ValuePartition<PartitionType, AttributeType>(*Accessor, *Keys, InOptionalContext); } };
257   Возвращает PCGMetadataAttribute::CallbackWithRightType(Accessor->GetUnderlyingType(), Operation)
```

<a id="sym-570199"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition::__anonc7ab54510602

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 215 · function

```
bool PCGMetadataPartitionCommon::AttributeGenericPartition::__anonc7ab54510602(auto)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — []
215 Возвращает true
```

<a id="sym-570200"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition::__anonc7ab54510702

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 241 · function

```
TArray<PartitionType> PCGMetadataPartitionCommon::AttributeGenericPartition::__anonc7ab54510702(auto Dummy)
```

Лямбда AST · строки 241–255

```
240 Захват лямбды — [&Accessor, &Keys, &InSelector, InOptionalContext]
243 Операция — using AttributeType = std::conditional_t<std::is_same_v<decltype(Dummy), FRotator>, FQuat, decltype(Dummy)>;
246 Если (std::is_same_v<AttributeType, FTransform>)
248   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidType", "Attribute {0} is a transform, partition on transforms is not supported"), InSelector.GetDisplayText()), InOptionalContext)
249   Возвращает {}
251 Иначе
253   Возвращает ValuePartition<PartitionType, AttributeType>(*Accessor, *Keys, InOptionalContext)
```

<a id="sym-570201"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 264 · function

```
TArray<TArray<int32>> PCGMetadataPartitionCommon::AttributeGenericPartition(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 264–267

```
266 Возвращает AttributeGenericPartition<TArray<int32>>(InData, InSelector, InOptionalContext, bSilenceMissingAttributeErrors)
```

<a id="sym-570202"></a>

## PCGMetadataPartitionCommon::MixedRadixCompositeKeyPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 270 · function

```
IndexPartition PCGMetadataPartitionCommon::MixedRadixCompositeKeyPartition(const TArray<IndexPartition> & PerAttributePartitions,const int32 NumElements,const int32 NumAttributes)
```

AST · строки 270–332

```
272 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector::CompositeKeyGrouping)
273 Объявляет — IndexPartition FinalPartition;
275 Объявляет — TArray<int32> PartitionCounts;
276 Вызывает PartitionCounts.SetNum(NumAttributes)
278 Объявляет — TArray<TArray<int32>> PointToPartitionIndex;
279 Вызывает PointToPartitionIndex.SetNum(NumAttributes)
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector::ReverseMapping)
284 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
286   Объявляет — const IndexPartition& AttributePartition = PerAttributePartitions[AttributeIndex];
287   Записывает в PartitionCounts[AttributeIndex] значение AttributePartition.Num()
289   Объявляет — TArray<int32>& PointToPartitionMap = PointToPartitionIndex[AttributeIndex];
291   Вызывает PointToPartitionMap.Init(INDEX_NONE, NumElements)
293   Цикл — for (int32 PartitionIndex = 0; PartitionIndex < AttributePartition.Num(); ++PartitionIndex)
295     Перебор — for (const int32 PointIndex : AttributePartition[PartitionIndex])
297       Записывает в PointToPartitionMap[PointIndex] значение PartitionIndex
304 Объявляет — TMap<uint64, int32> CompositeKeyToPartition;
306 Цикл — for (int32 PointIndex = 0; PointIndex < NumElements; ++PointIndex)
309   Объявляет — uint64 CompositeKey = 0;
313   Объявляет — uint64 Multiplier = 1;
314   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
316     Обновляет CompositeKey операцией += с Multiplier * PointToPartitionIndex[AttributeIndex][PointIndex]
317     Обновляет Multiplier операцией *= с PartitionCounts[AttributeIndex]
321   Объявляет — const int32* FinalIndex = CompositeKeyToPartition.Find(CompositeKey);
322   Если (!FinalIndex)
324     Записывает в FinalIndex значение &CompositeKeyToPartition.Add(CompositeKey, FinalPartition.Num())
325     Вызывает FinalPartition.Emplace()
328   Вызывает FinalPartition[*FinalIndex].Add(PointIndex)
331 Возвращает FinalPartition
```

<a id="sym-570203"></a>

## PCGMetadataPartitionCommon::BitwiseIntersectionPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 335 · function

```
IndexPartition PCGMetadataPartitionCommon::BitwiseIntersectionPartition(const TArray<IndexPartition> & PerAttributePartitions,int32 NumElements)
```

AST · строки 335–403

```
337 Операция — using BitPartition = TArray<TBitArray<>>;
339 Объявляет — TArray<BitPartition> BitPartitions;
340 Объявляет — const int32 NumAttributes = PerAttributePartitions.Num();
341 Вызывает BitPartitions.SetNum(NumAttributes)
344 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector::PartitionOnBitArray)
345 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
347   Объявляет — BitPartition& Partition = BitPartitions[AttributeIndex];
348   Вызывает Partition.SetNum(PerAttributePartitions[AttributeIndex].Num())
349   Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PerAttributePartitions[AttributeIndex].Num(); ++PartitionIndex)
351     Вызывает Partition[PartitionIndex].Init(false, NumElements)
352     Перебор — for (const int32 ElementIndex : PerAttributePartitions[AttributeIndex][PartitionIndex])
354       Записывает в Partition[PartitionIndex][ElementIndex] значение true
360 Объявляет — BitPartition IterativePartition = BitPartitions[0];
363 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::Intersection)
365 Цикл — for (int32 PartitionIndex = 1; PartitionIndex < BitPartitions.Num(); ++PartitionIndex)
367   Объявляет — BitPartition CurrentBitPartition = IterativePartition;
368   Объявляет — BitPartition& NextBitPartition = BitPartitions[PartitionIndex];
370   Вызывает IterativePartition.Empty()
372   Перебор — for (const TBitArray<>& FirstBitArray : CurrentBitPartition)
374     Перебор — for (const TBitArray<>& SecondBitArray : NextBitPartition)
376       Объявляет — TBitArray<> Result = TBitArray<>::BitwiseAND(FirstBitArray, SecondBitArray, EBitwiseOperatorFlags::MaxSize);
378       Если (TConstSetBitIterator(Result))
380         Вызывает IterativePartition.Emplace(std::move(Result))
387 Объявляет — IndexPartition FinalPartition;
390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector::ConversionToIndices)
392 Перебор — for (const TBitArray<>& BitArray : IterativePartition)
394   Объявляет — TArray<int>& Indices = FinalPartition.Emplace_GetRef();
395   Цикл — for (TConstSetBitIterator It(BitArray); It; ++It)
397     Вызывает Indices.Emplace(It.GetIndex())
402 Возвращает FinalPartition
```

<a id="sym-570204"></a>

## PCGMetadataPartitionCommon::AttributeGenericPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 421 · function

```
TArray<TArray<int32>> PCGMetadataPartitionCommon::AttributeGenericPartition(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 421–502

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector)
426 Если (InSelectorArrayView.Num() == 1)
428   Возвращает AttributeGenericPartition<TArray<int32>>(InData, InSelectorArrayView[0], InOptionalContext, bSilenceMissingAttributeErrors)
431 Если (!InData || InSelectorArrayView.IsEmpty() || !InData->ConstMetadata())
433   Возвращает {}
437 Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InData, InSelectorArrayView[0]);
438 Если (!Keys.IsValid())
440   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidKeys", "Could not create keys for the input data with selector {0}"), InSelectorArrayView[0].GetDisplayText()), InOptionalContext)
441   Возвращает {}
444 Объявляет — const int32 NumElements = Keys->GetNum();
445 Объявляет — const int32 NumAttributes = InSelectorArrayView.Num();
447 Объявляет — TArray<IndexPartition> PerAttributePartitions;
448 Вызывает PerAttributePartitions.SetNum(NumAttributes)
451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataPartitionCommon::AttributeGenericPartition::MultiSelector::PerAttributePartition)
454 Цикл — for (int32 I = 0; I < NumAttributes; ++I)
456   Записывает в PerAttributePartitions[I] значение AttributeGenericPartition<TArray<int32>>(InData, InSelectorArrayView[I], InOptionalContext, bSilenceMissingAttributeErrors)
458   Если (PerAttributePartitions[I].IsEmpty())
460     Если (NumElements > 0 && !bSilenceMissingAttributeErrors)
462       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("AttributeResultsInZeroPartitions", "Attribute resulted in zero partitions. Check selector {0}"), InSelectorArrayView[I].GetDisplayText()), InOptionalContext)
465     Возвращает {}
470 Объявляет — bool bUseMixedRadixHash = CVarPCGMetadataPartitionMixedRadixHash.GetValueOnAnyThread();
472 Если (CVarPCGMetadataPartitionValidateOverflow.GetValueOnAnyThread())
478   Объявляет — uint64 Multiplier = 1;
479   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
481     Объявляет — const int32 NumPartitions = PerAttributePartitions[AttributeIndex].Num();
482     Если (Multiplier > (std::numeric_limits<uint64>::max() / FMath::Max(NumPartitions, 1)))
484       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("AttributePartitionOverflow", "Overflow in partitioning too many unique attribute partitions. Falling back to slower algorithm."), InOptionalContext)
485       Записывает в bUseMixedRadixHash значение false
486       Выходит из ближайшего цикла или switch — break;
489     Обновляет Multiplier операцией *= с NumPartitions
494 Если (bUseMixedRadixHash)
496   Возвращает MixedRadixCompositeKeyPartition(PerAttributePartitions, NumElements, NumAttributes)
498 Иначе
500   Возвращает BitwiseIntersectionPartition(PerAttributePartitions, NumElements)
```

<a id="sym-570205"></a>

## PCGMetadataPartitionCommon::AttributePointPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 507 · function

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributePointPartition(const UPCGBasePointData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 507–537

```
509 Объявляет — TArray<TArray<int32>> Partition = AttributeGenericPartition(InData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors);
510 Если (Partition.IsEmpty())
512   Возвращает {}
515 Объявляет — TArray<UPCGData*> PartitionedData;
516 Вызывает PartitionedData.Reserve(Partition.Num())
518 Перебор — for (TArray<int32>& Indices : Partition)
520   Если (Indices.IsEmpty())
522     Переходит к следующей итерации — continue;
525   Объявляет — UPCGBasePointData* CurrentPointData = FPCGContext::NewPointData_AnyThread(InOptionalContext);
526   Вызывает PartitionedData.Add(CurrentPointData)
528   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InData);
529   Записывает в InitializeFromDataParams.bInheritSpatialData значение false
531   Вызывает CurrentPointData->InitializeFromDataWithParams(InitializeFromDataParams)
533   Вызывает UPCGBasePointData::SetPoints(InData, CurrentPointData, Indices, /*bCopyAll=*/false)
536 Возвращает PartitionedData
```

<a id="sym-570206"></a>

## PCGMetadataPartitionCommon::RemoveDuplicatesPoint

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 539 · function

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicatesPoint(const UPCGBasePointData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 539–577

```
541 Объявляет — TArray<TArray<int32>> Partition = AttributeGenericPartition(InData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors);
542 Если (Partition.IsEmpty())
544   Возвращает nullptr
547 Объявляет — UPCGBasePointData* OutputPointData = nullptr;
548 Объявляет — TArray<int32> IndicesToCopy;
549 Вызывает IndicesToCopy.Reserve(Partition.Num())
551 Перебор — for (TArray<int32>& Indices : Partition)
553   Если (Indices.IsEmpty())
555     Переходит к следующей итерации — continue;
558   Вызывает IndicesToCopy.Add(Indices[0])
561 Если (IndicesToCopy.IsEmpty())
563   Возвращает nullptr
566 Записывает в OutputPointData значение FPCGContext::NewPointData_AnyThread(InOptionalContext)
568 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InData);
569 Записывает в InitializeFromDataParams.bInheritSpatialData значение false
571 Вызывает OutputPointData->InitializeFromDataWithParams(InitializeFromDataParams)
572 Вызывает OutputPointData->SetNumPoints(IndicesToCopy.Num())
574 Вызывает UPCGBasePointData::SetPoints(InData, OutputPointData, IndicesToCopy, /*bCopyAll=*/false)
576 Возвращает OutputPointData
```

<a id="sym-570207"></a>

## PCGMetadataPartitionCommon::AttributeParamSpatialPartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 579 · function

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributeParamSpatialPartition(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArray,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 579–654

```
581 Если (!InData)
583   Возвращает {}
586 Если (!InData->IsA<UPCGSpatialData>() && !InData->IsA<UPCGParamData>())
588   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidDataType", "Input data is not an attribute set nor a spatial data. Operation not supported."), InOptionalContext)
589   Возвращает {}
592 Объявляет — const TArray<TArray<int32>> Partition = AttributeGenericPartition(InData, InSelectorArray, InOptionalContext, bSilenceMissingAttributeErrors);
594 Если (Partition.IsEmpty())
596   Возвращает {}
599 Объявляет — const UPCGSpatialData* InSpatialData = Cast<const UPCGSpatialData>(InData);
601 Объявляет — TArray<UPCGData*> PartitionedData;
602 Вызывает PartitionedData.Reserve(Partition.Num())
604 Объявляет — TArray<FName> AttributeNames;
605 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
606 Объявляет — const UPCGMetadata* OriginalMetadata = InData->ConstMetadata();
607 Вызывает OriginalMetadata->GetAttributes(AttributeNames, AttributeTypes)
609 Перебор — for (const TArray<int32>& Indices : Partition)
611   Если (Indices.IsEmpty())
613     Переходит к следующей итерации — continue;
616   Объявляет — UPCGMetadata* NewMetadata = nullptr;
618   Если (InSpatialData)
620     Объявляет — UPCGSpatialData* NewData = FPCGContext::NewObject_AnyThread<UPCGSpatialData>(InOptionalContext, GetTransientPackage(), InSpatialData->GetClass());
621     Вызывает NewData->InitializeFromData(InSpatialData)
622     Записывает в NewMetadata значение NewData->Metadata
623     Вызывает PartitionedData.Add(NewData)
625   Иначе
627     Объявляет — UPCGParamData* NewData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InOptionalContext);
628     Вызывает PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy(InData, NewData)
629     Записывает в NewMetadata значение NewData->Metadata
630     Вызывает PartitionedData.Add(NewData)
633   Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
634   Вызывает EntryKeys.Reserve(Indices.Num())
635   Цикл — for (int32 i = 0; i < Indices.Num(); ++i)
637     Вызывает EntryKeys.Add(NewMetadata->AddEntry())
640   Перебор — for (const FName AttributeName : AttributeNames)
642     Объявляет — const FPCGMetadataAttributeBase* OriginalAttribute = OriginalMetadata->GetConstAttribute(AttributeName);
643     Объявляет — FPCGMetadataAttributeBase* NewAttribute = NewMetadata->GetMutableAttribute(AttributeName);
644     Вызывает check(OriginalAttribute && NewAttribute)
646     Цикл — for (int32 i = 0; i < Indices.Num(); ++i)
648       Вызывает NewAttribute->SetValue(EntryKeys[i], OriginalAttribute, Indices[i])
653 Возвращает PartitionedData
```

<a id="sym-570208"></a>

## PCGMetadataPartitionCommon::RemoveDuplicatesParamSpatial

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 656 · function

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicatesParamSpatial(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArray,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 656–726

```
658 Если (!InData)
660   Возвращает nullptr
663 Если (!InData->IsA<UPCGSpatialData>() && !InData->IsA<UPCGParamData>())
665   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidDataType", "Input data is not an attribute set nor a spatial data. Operation not supported."), InOptionalContext)
666   Возвращает nullptr
669 Объявляет — const TArray<TArray<int32>> Partition = AttributeGenericPartition(InData, InSelectorArray, InOptionalContext, bSilenceMissingAttributeErrors);
671 Если (Partition.IsEmpty())
673   Возвращает nullptr
676 Объявляет — const UPCGSpatialData* InSpatialData = Cast<const UPCGSpatialData>(InData);
678 Объявляет — UPCGData* OutputData = nullptr;
679 Объявляет — UPCGMetadata* OutMetadata = nullptr;
681 Объявляет — TArray<FName> AttributeNames;
682 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
683 Объявляет — const UPCGMetadata* OriginalMetadata = InData->ConstMetadata();
684 Вызывает OriginalMetadata->GetAttributes(AttributeNames, AttributeTypes)
686 Перебор — for (const TArray<int32>& Indices : Partition)
688   Если (Indices.IsEmpty())
690     Переходит к следующей итерации — continue;
693   Если (!OutputData)
695     Если (InSpatialData)
697       Объявляет — UPCGSpatialData* NewData = FPCGContext::NewObject_AnyThread<UPCGSpatialData>(InOptionalContext, GetTransientPackage(), InSpatialData->GetClass());
698       Вызывает NewData->InitializeFromData(InSpatialData)
699       Записывает в OutputData значение NewData
700       Записывает в OutMetadata значение NewData->Metadata
702     Иначе
704       Объявляет — UPCGParamData* NewData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InOptionalContext);
705       Вызывает PCGMetadataHelpers::InitializeMetadataWithDataDomainCopyAndElementsNoCopy(InData, NewData)
706       Записывает в OutputData значение NewData
707       Записывает в OutMetadata значение NewData->Metadata
711   Вызывает check(OutMetadata)
713   Объявляет — const PCGMetadataEntryKey CurrentEntryKey = OutMetadata->AddEntry();
715   Перебор — for (const FName AttributeName : AttributeNames)
717     Объявляет — const FPCGMetadataAttributeBase* OriginalAttribute = OriginalMetadata->GetConstAttribute(AttributeName);
718     Объявляет — FPCGMetadataAttributeBase* NewAttribute = OutMetadata->GetMutableAttribute(AttributeName);
719     Вызывает check(OriginalAttribute && NewAttribute)
721     Вызывает NewAttribute->SetValue(CurrentEntryKey, OriginalAttribute, Indices[0])
725 Возвращает OutputData
```

<a id="sym-570209"></a>

## PCGMetadataPartitionCommon::AttributePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 728 · function

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributePartition(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 728–731

```
730 Возвращает AttributePartition(InData, TArrayView<const FPCGAttributePropertySelector>(&InSelector, 1), InOptionalContext, bSilenceMissingAttributeErrors)
```

<a id="sym-570210"></a>

## PCGMetadataPartitionCommon::AttributePartition

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 733 · function

```
TArray<UPCGData * > PCGMetadataPartitionCommon::AttributePartition(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 733–743

```
735 Если (const UPCGBasePointData* InPointData = Cast<UPCGBasePointData>(InData))
737   Возвращает AttributePointPartition(InPointData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors)
739 Иначе
741   Возвращает AttributeParamSpatialPartition(InData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors)
```

<a id="sym-570211"></a>

## PCGMetadataPartitionCommon::RemoveDuplicates

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 745 · function

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicates(const UPCGData * InData,const FPCGAttributePropertySelector & InSelector,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 745–748

```
747 Возвращает RemoveDuplicates(InData, TArrayView<const FPCGAttributePropertySelector>(&InSelector, 1), InOptionalContext, bSilenceMissingAttributeErrors)
```

<a id="sym-570212"></a>

## PCGMetadataPartitionCommon::RemoveDuplicates

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataPartitionCommon.cpp, строка 750 · function

```
UPCGData * PCGMetadataPartitionCommon::RemoveDuplicates(const UPCGData * InData,const TArrayView<const FPCGAttributePropertySelector> & InSelectorArrayView,FPCGContext * InOptionalContext,bool bSilenceMissingAttributeErrors)
```

AST · строки 750–760

```
752 Если (const UPCGBasePointData* InPointData = Cast<UPCGBasePointData>(InData))
754   Возвращает RemoveDuplicatesPoint(InPointData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors)
756 Иначе
758   Возвращает RemoveDuplicatesParamSpatial(InData, InSelectorArrayView, InOptionalContext, bSilenceMissingAttributeErrors)
```

<a id="sym-570213"></a>

## FPCGMetadataTypesConstantStruct::ToString

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataTypesConstantStruct.cpp, строка 7 · function

```
FString FPCGMetadataTypesConstantStruct::ToString() const
```

AST · строки 7–46

```
9 Выбор ветви — switch (Type)
11   Ветка EPCGMetadataTypes::Integer32
12     Возвращает FString::Printf(TEXT("%d"), Int32Value)
13   Ветка EPCGMetadataTypes::Float
14     Возвращает FString::Printf(TEXT("%g"), FloatValue)
15   Ветка EPCGMetadataTypes::Integer64
16     Возвращает FString::Printf(TEXT("%lld"), IntValue)
17   Ветка EPCGMetadataTypes::Double
18     Возвращает FString::Printf(TEXT("%g"), DoubleValue)
19   Ветка EPCGMetadataTypes::String
20     Возвращает FString::Printf(TEXT("\"%s\""), *StringValue)
21   Ветка EPCGMetadataTypes::Name
22     Возвращает FString::Printf(TEXT("N(\"%s\")"), *NameValue.ToString())
23   Ветка EPCGMetadataTypes::Vector2
24     Возвращает FString::Printf(TEXT("V(%g, %g)"), Vector2Value.X, Vector2Value.Y)
25   Ветка EPCGMetadataTypes::Vector
26     Возвращает FString::Printf(TEXT("V(%g, %g, %g)"), VectorValue.X, VectorValue.Y, VectorValue.Z)
27   Ветка EPCGMetadataTypes::Vector4
28     Возвращает FString::Printf(TEXT("V(%g, %g, %g, %g)"), Vector4Value.X, Vector4Value.Y, Vector4Value.Z, Vector4Value.W)
29   Ветка EPCGMetadataTypes::Rotator
30     Возвращает FString::Printf(TEXT("R(%g, %g, %g)"), RotatorValue.Roll, RotatorValue.Pitch, RotatorValue.Yaw)
31   Ветка EPCGMetadataTypes::Quaternion
32     Возвращает FString::Printf(TEXT("Q(%g, %g, %g, %g)"), QuatValue.X, QuatValue.Y, QuatValue.Z, QuatValue.W)
33   Ветка EPCGMetadataTypes::Transform
34     Возвращает FString::Printf(TEXT("Transform"))
35   Ветка EPCGMetadataTypes::Boolean
36     Возвращает FString::Printf(TEXT("%s"), (BoolValue ? TEXT("True") : TEXT("False")))
37   Ветка EPCGMetadataTypes::SoftObjectPath
38     Возвращает FString::Printf(TEXT("%s"), *SoftObjectPathValue.ToString())
39   Ветка EPCGMetadataTypes::SoftClassPath
40     Возвращает FString::Printf(TEXT("%s"), *SoftClassPathValue.ToString())
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
45 Возвращает FString()
```

<a id="sym-570214"></a>

## FPCGMetadataTypesConstantStruct::TypeToString

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataTypesConstantStruct.cpp, строка 48 · function

```
FString FPCGMetadataTypesConstantStruct::TypeToString() const
```

AST · строки 48–52

```
50 Объявляет — const UEnum* EnumPtr = StaticEnum<EPCGMetadataTypes>();
51 Возвращает EnumPtr ? EnumPtr->GetNameStringByValue(static_cast<int64>(Type)) : FString{}
```

<a id="sym-570215"></a>

## FPCGMetadataTypesConstantStruct::OnPostLoad

Plugins/PCG/Source/PCG/Private/Metadata/PCGMetadataTypesConstantStruct.cpp, строка 55 · function

```
void FPCGMetadataTypesConstantStruct::OnPostLoad()
```

AST · строки 55–69

```
58 Если (Type == EPCGMetadataTypes::String)
60   Если (StringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftObjectPath)
62     Записывает в Type значение EPCGMetadataTypes::SoftObjectPath
64   Если (StringMode_DEPRECATED == EPCGMetadataTypesConstantStructStringMode::SoftClassPath)
66     Записывает в Type значение EPCGMetadataTypes::SoftClassPath
```

<a id="sym-570216"></a>

## PCGObjectPropertyOverrideHelpers::CreateObjectPropertiesOverridePin

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 20 · function

```
FPCGPinProperties PCGObjectPropertyOverrideHelpers::CreateObjectPropertiesOverridePin(FName Label,const FText & Tooltip)
```

AST · строки 20–25

```
22 Объявляет — FPCGPinProperties ObjectOverridePinProperties(Label, EPCGDataType::Param, /*bAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false, Tooltip);
23 Вызывает ObjectOverridePinProperties.SetAdvancedPin()
24 Возвращает ObjectOverridePinProperties
```

<a id="sym-570217"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverrides

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 27 · function

```
void PCGObjectPropertyOverrideHelpers::ApplyOverrides(const TArray<FPCGObjectPropertyOverrideDescription> & InObjectPropertyOverrideDescriptions,const TArray<TPair<UObject *,int32>> & TargetObjectToOverrideIndices,FName OverridesPinLabel,int32 InInputDataIndex,FPCGContext * Context,bool bPropagateEditChangeEvent)
```

AST · строки 27–58

```
29 Если (!Context || TargetObjectToOverrideIndices.IsEmpty() || OverridesPinLabel == NAME_None || InInputDataIndex == INDEX_NONE)
31   Завершает вызов без значения
34 Объявляет — const TArray<FPCGTaggedData> OverridesTaggedData = Context->InputData.GetInputsByPin(OverridesPinLabel);
35 Если (OverridesTaggedData.IsEmpty())
37   Завершает вызов без значения
40 Если (!OverridesTaggedData.IsValidIndex(InInputDataIndex))
42   Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("InconsistentDataCount", "The data provided on pin '{0}' does not have a consistent size with the input index '{1}'. Will use the first one."), FText::FromName(OverridesPinLabel), FText::AsNumber(InInputDataIndex)), Context)
43   Записывает в InInputDataIndex значение 0
46 Объявляет — const UPCGData* OverrideData = OverridesTaggedData[InInputDataIndex].Data;
48 Объявляет — FApplyOverrideParams Params = { .ObjectPropertyOverrideDescriptions = InObjectPropertyOverrideDescriptions, .TargetObjectToOverrideIndices = TargetObjectToOverrideIndices, .OverridesData = MakeConstArrayView(&OverrideData, 1), .OptionalContext = Context, .bPropagateEditChangeEvent = bPropagateEditChangeEvent };
57 Возвращает ApplyOverrides(Params)
```

<a id="sym-570218"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverrides

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 60 · function

```
void PCGObjectPropertyOverrideHelpers::ApplyOverrides(const FApplyOverrideParams & InParams)
```

AST · строки 60–114

```
62 Если (InParams.TargetObjectToOverrideIndices.IsEmpty() || InParams.OverridesData.IsEmpty())
64   Завершает вызов без значения
67 Если (InParams.OverridesData.Num() == 0)
69   Завершает вызов без значения
71 Иначе
71   Если (InParams.OverridesData.Num() > 1)
73     Если (!InParams.bOneDataSetPerElement)
75       Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("TooManyData", "When not having a Data set per element it is expected to pass just a single override data. Will use the first one"), InParams.OptionalContext)
77     Иначе
77       Если (InParams.OverridesData.Num() != InParams.TargetObjectToOverrideIndices.Num())
79         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ExpectedSameDataCount", "When having one data set per element, it is expected to have the same number of override data than elements, we expected {0} and got {1} data."), InParams.TargetObjectToOverrideIndices.Num(), InParams.OverridesData.Num()), InParams.OptionalContext)
80         Завершает вызов без значения
84 Перебор — for (const TPair<UObject*, int32>& TargetObjectAndIndex : InParams.TargetObjectToOverrideIndices)
86   Объявляет — UObject* TargetObject = TargetObjectAndIndex.Key;
87   Объявляет — int32 InputKeyIndex = TargetObjectAndIndex.Value;
89   Если (!IsValid(TargetObject))
91     Переходит к следующей итерации — continue;
94   Объявляет — const UPCGData* OverrideData = InParams.bOneDataSetPerElement ? InParams.OverridesData[InputKeyIndex % InParams.OverridesData.Num()] : InParams.OverridesData[0];
96   Объявляет — FPCGObjectOverrides<UObject> ObjectOverrides(TargetObject);
98   Объявляет — FPCGObjectOverrides<UObject>::FInitializeParams Params = { .OverrideDescriptions = InParams.ObjectPropertyOverrideDescriptions, .TemplateObject = TargetObject, .SourceData = OverrideData, .OptionalContext = InParams.OptionalContext, .bInPropagateEditChangeEvent = InParams.bPropagateEditChangeEvent, .bAllowedToUseAllSourceDataForContainers = InParams.bOneDataSetPerElement };
108   Вызывает ObjectOverrides.Initialize(Params)
109   Если (!ObjectOverrides.Apply(InputKeyIndex))
111     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ApplyOverrideFailed", "Failed to apply property overrides to object '%s'."), FText::FromName(TargetObject->GetClass()->GetFName())), InParams.OptionalContext)
```

<a id="sym-570219"></a>

## PCGObjectPropertyOverrideHelpers::ApplyOverridesFromParams

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 116 · function

```
void PCGObjectPropertyOverrideHelpers::ApplyOverridesFromParams(const TArray<FPCGObjectPropertyOverrideDescription> & InObjectPropertyOverrideDescriptions,UObject * TargetObject,FName OverridesPinLabel,FPCGContext * Context,bool bPropagateEditChangeEvent)
```

AST · строки 116–124

```
118 Вызывает ApplyOverrides(InObjectPropertyOverrideDescriptions, { TPair<UObject*, int32>(TargetObject, /*Entry index=*/0) }, OverridesPinLabel, /*InInputDataIndex=*/0, Context, bPropagateEditChangeEvent)
```

<a id="sym-570220"></a>

## FPCGObjectSingleOverride::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 127 · function

```
void FPCGObjectSingleOverride::Initialize(const FPCGAttributePropertySelector & InputSelector,const FString & OutputProperty,const UStruct * TemplateClass,const UPCGData * SourceData,FPCGContext * Context,bool bComputePropertyEditChain)
```

AST · строки 127–140

```
129 Объявляет — FInitializeParams Params = { .InputSelector = &InputSelector, .OutputProperty = MakeStringView(OutputProperty), .TemplateClass = TemplateClass, .SourceData = SourceData, .OptionalContext = Context, .bComputePropertyEditChain = bComputePropertyEditChain };
139 Вызывает Initialize(Params)
```

<a id="sym-570221"></a>

## FPCGObjectSingleOverride::Initialize

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 142 · function

```
void FPCGObjectSingleOverride::Initialize(const FInitializeParams & InParams)
```

AST · строки 142–247

```
144 Если (!InParams.InputSelector)
146   Завершает вызов без значения
149 Записывает в InputKeys значение PCGAttributeAccessorHelpers::CreateConstKeys(InParams.SourceData, *InParams.InputSelector)
150 Записывает в ObjectOverrideInputAccessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(InParams.SourceData, *InParams.InputSelector)
152 Если (!ObjectOverrideInputAccessor.IsValid())
154   Вызывает PCGLog::LogWarningOnGraph(FText::Format(NSLOCTEXT("PCGObjectPropertyOverride", "OverrideInputInvalid", "ObjectOverride for input '{0}' does not exist or is unsupported. Check the attribute or property selection."), InParams.InputSelector->GetDisplayText()), InParams.OptionalContext)
155   Завершает вызов без значения
158 Объявляет — const FPCGAttributePropertySelector OutputSelector = FPCGAttributePropertySelector::CreateSelectorFromString(InParams.OutputProperty);
160 Объявляет — const TArray<FString>& ExtraNames = OutputSelector.GetExtraNames();
162 Объявляет — TArray<FName> PropertyNames;
163 Вызывает PropertyNames.Reserve(ExtraNames.Num() + 1)
164 Вызывает PropertyNames.Add(OutputSelector.GetAttributeName())
165 Перебор — for (const FString& Name : ExtraNames)
167   Вызывает PropertyNames.Add(FName(Name))
170 Объявляет — TArray<const FProperty*> PropertyChain;
171 Вызывает PCGAttributeAccessorHelpers::GetPropertyChain(PropertyNames, InParams.TemplateClass, PropertyChain)
172 Если (!PropertyChain.IsEmpty())
174   Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
175   Записывает в bWillNeedLoading значение PropertyChain.Last()->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong)
177   Объявляет — int32 NumContainers = 0;
178   Перебор — for (const FProperty* Property : PropertyChain)
180     Если (ensure(Property) && Property->IsA<FArrayProperty>())
182       Операция — NumContainers++
185     Ветка препроцессора — #if WITH_EDITOR
186       Если (InParams.bComputePropertyEditChain)
188         Вызывает EditPropertyChain.AddTail(const_cast<FProperty*>(Property))
193   Если (NumContainers > 1)
196     Вызывает ObjectOverrideInputAccessor.Reset()
198     Вызывает PCGLog::LogErrorOnGraph(FText::Format(NSLOCTEXT("PCGObjectPropertyOverride", "OverrideOutputTooManyContainers", "ObjectOverride for output '{0}' is within multiple containers. Unsupported."), OutputSelector.GetDisplayText()), InParams.OptionalContext)
199     Завершает вызов без значения
203   Объявляет — const FPCGMetadataAttributeDesc PropertyDesc = FPCGMetadataAttributeDesc::CreateFromProperty(PropertyChain.Last());
204   Объявляет — const bool bDescriptorsMatch = PropertyDesc.IsSameType(ObjectOverrideInputAccessor->GetUnderlyingDesc());
205   Объявляет — const bool bUseGenericAccessors = PropertyDesc.IsValid() && (!ObjectOverrideInputAccessor->GetUnderlyingDesc().IsSingleValue() || bDescriptorsMatch);
207   Если (PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(PropertyChain.Last(), bUseGenericAccessors))
209     Записывает в ObjectOverrideOutputAccessor значение NumContainers == 1 ? PCGContainerAccessorHelpers::MakeContainerAccessor(PropertyChain, bUseGenericAccessors) : PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(MoveTemp(PropertyChain), bUseGenericAccessors)
210     Записывает в bIsContainer значение NumContainers == 1
214 Если (!ObjectOverrideOutputAccessor.IsValid())
216   Вызывает ObjectOverrideInputAccessor.Reset()
217   Вызывает PCGLog::LogWarningOnGraph(FText::Format(NSLOCTEXT("PCGObjectPropertyOverride", "OverrideOutputInvalid", "ObjectOverride for object property '{0}' is invalid or unsupported. Check the attribute or property selection."), FText::FromStringView(InParams.OutputProperty)), InParams.OptionalContext)
218   Завершает вызов без значения
222 Объявляет — FPCGMetadataAttributeDesc InputDesc = ObjectOverrideInputAccessor->GetUnderlyingDesc();
223 Объявляет — const FPCGMetadataAttributeDesc& OutputDesc = ObjectOverrideOutputAccessor->GetUnderlyingDesc();
224 Если (OutputDesc.IsArray() && InputDesc.IsSingleValue())
226   Записывает в InputDesc.ContainerTypes значение OutputDesc.ContainerTypes
229 Если (!PCG::Private::IsBroadcastableOrConstructible(InputDesc, OutputDesc))
231   Вызывает PCGLog::LogWarningOnGraph( FText::Format( NSLOCTEXT("PCGObjectPropertyOverride", "TypesIncompatible", "ObjectOverride cannot set input '{0}' to output '{1}'. Cannot convert type '{2}' to type '{3}'. Will be skipped."), InParams.InputSelector->GetDisplayText(), FText::FromStringView(InParams.OutputProperty), ObjectOverrideInputAccessor->GetUnderlyingDesc().GetTypeText(), ObjectOverrideOutputAccessor->GetUnderlyingDesc().GetTypeText()), InParams.OptionalContext)
240   Вызывает ObjectOverrideInputAccessor.Reset()
241   Вызывает ObjectOverrideOutputAccessor.Reset()
242   Завершает вызов без значения
245 Записывает в ObjectOverrideInputSelector значение *InParams.InputSelector
246 Записывает в bAllowedToUseAllSourceDataForContainers значение InParams.bAllowedToUseAllSourceDataForContainers
```

<a id="sym-570222"></a>

## FPCGObjectSingleOverride::IsValid

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 249 · function

```
bool FPCGObjectSingleOverride::IsValid() const
```

AST · строки 249–252

```
251 Возвращает InputKeys.IsValid() && ObjectOverrideInputAccessor.IsValid() && ObjectOverrideOutputAccessor.IsValid()
```

<a id="sym-570223"></a>

## FPCGObjectSingleOverride::PreApply

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 254 · function

```
void FPCGObjectSingleOverride::PreApply(UObject * TargetObject)
```

AST · строки 254–262

```
256 Ветка препроцессора — #if WITH_EDITOR
257   Если (TargetObject && !EditPropertyChain.IsEmpty())
259     Вызывает TargetObject->PreEditChange(EditPropertyChain)
```

<a id="sym-570224"></a>

## FPCGObjectSingleOverride::PostApply

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 264 · function

```
void FPCGObjectSingleOverride::PostApply(UObject * TargetObject)
```

AST · строки 264–273

```
266 Ветка препроцессора — #if WITH_EDITOR
267   Если (TargetObject && !EditPropertyChain.IsEmpty())
269     Объявляет — FPropertyChangedChainEvent ChangedEvent{EditPropertyChain, FPropertyChangedEvent{EditPropertyChain.GetHead()->GetValue(), EPropertyChangeType::ValueSet}};
270     Вызывает TargetObject->PostEditChangeChainProperty(ChangedEvent)
```

<a id="sym-570225"></a>

## FPCGObjectSingleOverride::Apply

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 275 · function

```
bool FPCGObjectSingleOverride::Apply(int32 InputKeyIndex,IPCGAttributeAccessorKeys & OutputKey)
```

AST · строки 275–293

```
277 Если (!IsValid())
279   Возвращает false
282 Вызывает check(ObjectOverrideInputAccessor.IsValid())
283 Вызывает check(ObjectOverrideOutputAccessor.IsValid())
285 Если (bAllowedToUseAllSourceDataForContainers && bIsContainer)
287   Возвращает ObjectOverrideInputAccessor->CopyTo(*InputKeys, *ObjectOverrideOutputAccessor, OutputKey, InputKeyIndex, /*OutputIndex=*/0, /*Count=*/InputKeys->GetNum(), EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowRangeOfValuesIntoSingleContainer)
289 Иначе
291   Возвращает ObjectOverrideInputAccessor->CopyTo(*InputKeys, *ObjectOverrideOutputAccessor, OutputKey, InputKeyIndex, /*OutputIndex=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowRangeOfValuesIntoSingleContainer)
```

<a id="sym-570226"></a>

## FPCGObjectSingleOverride::GatherAllOverridesToLoad

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 295 · function

```
void FPCGObjectSingleOverride::GatherAllOverridesToLoad(TArray<FSoftObjectPath> & OutObjectsToLoad) const
```

AST · строки 295–310

```
297 Если (!bWillNeedLoading || !IsValid())
299   Завершает вызов без значения
302 Вызывает PCGMetadataElementCommon::ApplyOnAccessor<FSoftObjectPath>(*InputKeys, *ObjectOverrideInputAccessor, [&OutObjectsToLoad](FSoftObjectPath&& Value, int32 Index) { // Only keep valid paths if (!Value.IsNull()) { OutObjectsToLoad.AddUnique(std::move(Value)); } })
```

<a id="sym-570227"></a>

## FPCGObjectSingleOverride::GatherAllOverridesToLoad::__anon9acd04290102

Plugins/PCG/Source/PCG/Private/Metadata/PCGObjectPropertyOverride.cpp, строка 303 · function

```
FPCGObjectSingleOverride::GatherAllOverridesToLoad::__anon9acd04290102(FSoftObjectPath&& Value, int32 Index)
```

Лямбда AST · строки 303–309

```
302 Захват лямбды — [&OutObjectsToLoad]
305 Если (!Value.IsNull())
307   Вызывает OutObjectsToLoad.AddUnique(std::move(Value))
```

<a id="sym-570228"></a>

## UPCGAssetExporter::BP_GetAssetType_Implementation

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 16 · function

```
TSubclassOf<UPCGDataAsset> UPCGAssetExporter::BP_GetAssetType_Implementation() const
```

Возвращает результат UPCGDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UPCGDataAsset::StaticClass()
```

<a id="sym-570229"></a>

## UPCGAssetExporter::GetAssetType

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 21 · function

```
TSubclassOf<UPCGDataAsset> UPCGAssetExporter::GetAssetType() const
```

Возвращает результат BP_GetAssetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает BP_GetAssetType()
```

<a id="sym-570230"></a>

## UPCGAssetExporter::BP_ExportToAsset_Implementation

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 26 · function

```
bool UPCGAssetExporter::BP_ExportToAsset_Implementation(UPCGDataAsset * Asset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–30

```
29 Возвращает false
```

<a id="sym-570231"></a>

## UPCGAssetExporter::Update

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 32 · function

```
UPackage * UPCGAssetExporter::Update(const FAssetData & PCGAsset)
```

AST с фрагментами · строки 32–51

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает SerializeMetadataFromAsset(PCGAsset)
36   Если (UPackage* Package = UpdateAsset(PCGAsset))
38     Вызывает SerializeMetadataToAsset(PCGAsset)
39     Вызывает Package->MarkPackageDirty()
40     Возвращает Package
42   Иначе
44     Вызывает UE_LOGF(LogPCG, Warning, "Updating the '%ls' PCG asset failed.", *PCGAsset.AssetName.ToString())
45     Возвращает nullptr
47   Ветка препроцессора — #else
48     Вызывает UE_LOGF(LogPCG, Error, "PCG Asset update is not supported in non-editor builds.")
49     Возвращает nullptr
```

<a id="sym-570232"></a>

## UPCGAssetExporter::UpdateAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 53 · function

```
UPackage * UPCGAssetExporter::UpdateAsset(const FAssetData & PCGAsset)
```

AST · строки 53–66

```
56 Объявляет — UPCGDataAsset* LoadedAsset = Cast<UPCGDataAsset>(PCGAsset.GetAsset());
58 Если (LoadedAsset && BP_ExportToAsset(LoadedAsset))
60   Возвращает LoadedAsset->GetPackage()
62 Иначе
64   Возвращает nullptr
```

<a id="sym-570233"></a>

## UPCGAssetExporter::Export

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 68 · function

```
bool UPCGAssetExporter::Export(const FString & PackageName,UPCGDataAsset * Asset)
```

AST · строки 68–94

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Если (Asset)
73     Записывает в Asset->ExporterClass значение GetClass()
74     Если (ExportAsset(PackageName, Asset))
76       Вызывает DuplicateAndReOuterData(Asset)
77       Вызывает SerializeMetadataToAsset(Asset)
78       Вызывает Asset->MarkPackageDirty()
79       Возвращает true
81     Иначе
83       Возвращает false
86   Иначе
88     Возвращает false
90   Ветка препроцессора — #else
91     Вызывает UE_LOGF(LogPCG, Error, "PCG Asset export should not be used in non-editor builds.")
92     Возвращает false
```

<a id="sym-570234"></a>

## UPCGAssetExporter::ExportAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 96 · function

```
bool UPCGAssetExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

Возвращает результат BP_ExportToAsset с аргументами Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает BP_ExportToAsset(Asset)
```

<a id="sym-570235"></a>

## UPCGAssetExporter::SerializeMetadataFromAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 101 · function

```
void UPCGAssetExporter::SerializeMetadataFromAsset(const FAssetData & PCGAsset)
```

AST · строки 101–119

```
103 Ветка препроцессора — #if WITH_EDITOR
104   Объявляет — const FString ExporterMetadata = PCGAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, ExporterMetadata));
106   Объявляет — TArray<uint8> PayloadData;
107   Если (FBase64::Decode(ExporterMetadata, PayloadData))
109     Объявляет — FMemoryReader PayloadAr(PayloadData, /*bIsPersistent=*/true);
112     Объявляет — FCustomVersionContainer CustomVersions;
113     Вызывает CustomVersions.Serialize(PayloadAr)
114     Вызывает PayloadAr.SetCustomVersions(CustomVersions)
116     Вызывает SerializeMetadata(PayloadAr)
```

<a id="sym-570236"></a>

## UPCGAssetExporter::SerializeMetadataToAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 121 · function

```
void UPCGAssetExporter::SerializeMetadataToAsset(const FAssetData & PCGAsset)
```

AST · строки 121–148

```
123 Ветка препроцессора — #if WITH_EDITOR
125   Объявляет — UPCGDataAsset* Asset = Cast<UPCGDataAsset>(PCGAsset.GetAsset());
127   Если (!Asset)
129     Завершает вызов без значения
132   Объявляет — TArray<uint8> PayloadData;
133   Объявляет — FMemoryWriter PayloadAr(PayloadData, /*bIsPersistent=*/true);
135   Вызывает SerializeMetadata(PayloadAr)
138   Объявляет — TArray<uint8> HeaderData;
139   Объявляет — FMemoryWriter HeaderAr(HeaderData);
140   Объявляет — FCustomVersionContainer CustomVersions = PayloadAr.GetCustomVersions();
141   Вызывает CustomVersions.Serialize(HeaderAr)
143   Объявляет — TArray<uint8> SerializedMetadata = MoveTemp(HeaderData);
144   Вызывает SerializedMetadata.Append(PayloadData)
146   Записывает в Asset->ExporterMetadata значение FBase64::Encode(SerializedMetadata)
```

<a id="sym-570237"></a>

## UPCGAssetExporter::DuplicateAndReOuterData

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 150 · function

```
void UPCGAssetExporter::DuplicateAndReOuterData(UPCGDataAsset * Asset)
```

AST · строки 150–177

```
152 Если (!Asset)
154   Завершает вызов без значения
159 Перебор — for (FPCGTaggedData& TaggedData : Asset->Data.TaggedData)
161   Если (TaggedData.Data && TaggedData.Data->GetOuter() == GetTransientPackage())
163     Объявляет — UPCGData* DuplicatedData = TaggedData.Data->DuplicateData(nullptr);
164     Вызывает DuplicatedData->Rename(nullptr, Asset)
166     Вызывает DuplicatedData->VisitDataNetwork([Asset](const UPCGData* InData) { if (InData && InData->GetOuter() == Asset) { const_cast<UPCGData*>(InData)->Flatten(); } })
174     Записывает в TaggedData.Data значение DuplicatedData
```

<a id="sym-570238"></a>

## UPCGAssetExporter::DuplicateAndReOuterData::__anone6db84f60102

Plugins/PCG/Source/PCG/Private/PCGAssetExporter.cpp, строка 167 · function

```
UPCGAssetExporter::DuplicateAndReOuterData::__anone6db84f60102(const UPCGData* InData)
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [Asset]
168 Если (InData && InData->GetOuter() == Asset)
170   Вызывает const_cast<UPCGData*>(InData)->Flatten()
```

<a id="sym-570239"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 25 · function

```
UPackage * UPCGAssetExporterUtils::CreateAsset(UPCGAssetExporter * Exporter,FPCGAssetExporterParameters Parameters)
```

Возвращает результат CreateAsset с аргументами Exporter, Parameters, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает CreateAsset(Exporter, Parameters, nullptr)
```

<a id="sym-570240"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 30 · function

```
UPackage * UPCGAssetExporterUtils::CreateAsset(UPCGAssetExporter * Exporter,const FPCGAssetExporterParameters & Parameters,FPCGContext * Context)
```

AST · строки 30–63

```
32 Ветка препроцессора — #if WITH_EDITOR
33   Если (!Exporter || !Exporter->GetAssetType())
35     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("MissingExporter", "Unable to create asset without an exporter, or exporter is not setup properly."), Context)
36     Возвращает nullptr
39   Объявляет — const bool bExporterNeedsRooting = !Exporter->IsRooted();
40   Если (bExporterNeedsRooting)
42     Вызывает Exporter->AddToRoot()
45   Объявляет — UPackage* ResultPackage = CreateAsset(Exporter->GetAssetType(), Parameters, [Exporter](const FString& PackagePath, UObject* Asset) -> bool { return Exporter->Export(PackagePath, CastChecked<UPCGDataAsset>(Asset)); }, Context);
53   Если (bExporterNeedsRooting)
55     Вызывает Exporter->RemoveFromRoot()
58   Возвращает ResultPackage
59   Ветка препроцессора — #else
60     Вызывает PCGLog::LogErrorOnGraph(PCGAssetExporterUtils::NonEditorError, Context)
61     Возвращает nullptr
```

<a id="sym-570241"></a>

## UPCGAssetExporterUtils::CreateAsset::__anone1e70c670102

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 48 · function

```
bool UPCGAssetExporterUtils::CreateAsset::__anone1e70c670102(const FString& PackagePath, UObject* Asset)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [Exporter]
49 Возвращает Exporter->Export(PackagePath, CastChecked<UPCGDataAsset>(Asset))
```

<a id="sym-570242"></a>

## UPCGAssetExporterUtils::CreateAsset

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 65 · function

```
UPackage * UPCGAssetExporterUtils::CreateAsset(const UClass * AssetClass,const FPCGAssetExporterParameters & Parameters,TFunctionRef<bool (const FString &,UObject *)> ExportFunc,FPCGContext * Context)
```

AST · строки 65–186

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (!AssetClass)
70     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("MissingAssetClass", "Unable to create asset without a class."), Context)
71     Возвращает nullptr
74   Объявляет — FString AssetName = Parameters.AssetName;
75   Объявляет — FString AssetPath = Parameters.AssetPath;
76   Объявляет — FString PackageName = FPaths::Combine(AssetPath, AssetName);
78   Если (Parameters.bOpenSaveDialog)
80     Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
81     Записывает в SaveAssetDialogConfig.DefaultPath значение AssetPath
82     Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
83     Вызывает SaveAssetDialogConfig.AssetClassNames.Add(AssetClass->GetClassPathName())
84     Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
85     Записывает в SaveAssetDialogConfig.DialogTitleOverride значение NSLOCTEXT("PCGAssetExporter", "SaveAssetToFileDialogTitle", "Save PCG Asset")
87     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
88     Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
89     Если (!SaveObjectPath.IsEmpty())
91       Записывает в AssetName значение FPackageName::ObjectPathToObjectName(SaveObjectPath)
92       Записывает в AssetPath значение FString()
93       Записывает в PackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
95     Иначе
97       Возвращает nullptr
100   Иначе
103     Объявляет — FText Reason;
104     Если (!FPackageName::IsValidObjectPath(PackageName, &Reason))
106       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidPackagePath", "Invalid package path '{0}': {1}."), { FText::FromString(PackageName), Reason }), Context)
107       Возвращает nullptr
111   Объявляет — UPackage* Package = FPackageName::DoesPackageExist(PackageName) ? LoadPackage(nullptr, *PackageName, LOAD_None) : FindPackage(nullptr, *PackageName);
113   Объявляет — UObject* Asset = nullptr;
114   Объявляет — bool NewAssetCreated = false;
116   Если (Package)
118     Объявляет — UObject* Object = FindObjectFast<UObject>(Package, *AssetName);
119     Если (Object && Object->GetClass() != AssetClass)
121       Вызывает Object->SetFlags(RF_Transient)
122       Вызывает Object->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
123       Записывает в NewAssetCreated значение true
125     Иначе
127       Записывает в Asset значение Object
130   Иначе
132     Записывает в Package значение CreatePackage(*PackageName)
134     Если (Package)
136       Записывает в NewAssetCreated значение true
138     Иначе
140       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("UnableToCreatePackage", "Unable to create the package with name '{0}'."), FText::FromString(PackageName)), Context)
141       Возвращает nullptr
145   Если (!Asset)
147     Объявляет — const EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
148     Записывает в Asset значение NewObject<UObject>(Package, AssetClass, FName(*AssetName), Flags)
151   Если (Asset)
153     Если (NewAssetCreated)
156       Вызывает FAssetRegistryModule::AssetCreated(Asset)
159     Если (ExportFunc(PackageName, Asset))
162       Если (!NewAssetCreated)
164         Вызывает FCoreUObjectDelegates::BroadcastOnObjectModified(Asset)
167     Иначе
169       Возвращает nullptr
174   Если (Package && Parameters.bSaveOnExportEnded)
177     Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, GIsRunningUnattendedScript || IsRunningCommandlet());
178     Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ Package }, /*bCheckDirty=*/false, /*bPromptToSave=*/false)
181   Возвращает Package
182   Ветка препроцессора — #else
183     Вызывает PCGLog::LogErrorOnGraph(PCGAssetExporterUtils::NonEditorError, Context)
184     Возвращает nullptr
```

<a id="sym-570243"></a>

## UPCGAssetExporterUtils::UpdateAssets

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 188 · function

```
void UPCGAssetExporterUtils::UpdateAssets(const TArray<FAssetData> & PCGAssets,FPCGAssetExporterParameters InParameters)
```

Передаёт управление UpdateAssets с аргументами PCGAssets, InParameters, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает UpdateAssets(PCGAssets, InParameters, nullptr)
```

<a id="sym-570244"></a>

## UPCGAssetExporterUtils::UpdateAssets

Plugins/PCG/Source/PCG/Private/PCGAssetExporterUtils.cpp, строка 193 · function

```
void UPCGAssetExporterUtils::UpdateAssets(const TArray<FAssetData> & PCGAssets,const FPCGAssetExporterParameters & InParameters,FPCGContext * Context)
```

AST · строки 193–247

```
195 Ветка препроцессора — #if WITH_EDITOR
196   Объявляет — TArray<UPackage*> PackagesToSave;
197   Объявляет — FPCGAssetExporterParameters Parameters = InParameters;
200   Записывает в Parameters.bOpenSaveDialog значение false
202   Перебор — for (const FAssetData& PCGAsset : PCGAssets)
204     Объявляет — TSubclassOf<UPCGAssetExporter> ExporterSubclass;
206     Объявляет — const FString ExporterClassString = PCGAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, ExporterClass));
207     Объявляет — TSoftClassPtr<> ExporterClass(ExporterClassString);
208     Если (ExporterClass.IsValid() && ExporterClass->IsChildOf<UPCGAssetExporter>())
210       Записывает в ExporterSubclass значение ExporterClass.Get()
212     Иначе
214       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidExporterOnAsset", "Unable to update asset '{0}' because exporter isn't valid."), FText::FromName(PCGAsset.AssetName)), Context)
215       Переходит к следующей итерации — continue;
218     Объявляет — UPCGAssetExporter* Exporter = NewObject<UPCGAssetExporter>(GetTransientPackage(), ExporterSubclass);
220     Если (!Exporter)
222       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("UnableToCreateExporter", "Unable to create exporter for asset '{0}' during update process."), FText::FromName(PCGAsset.AssetName)), Context)
223       Переходит к следующей итерации — continue;
226     Вызывает Exporter->AddToRoot()
228     Если (UPackage* Package = Exporter->Update(PCGAsset))
230       Вызывает FCoreUObjectDelegates::BroadcastOnObjectModified(PCGAsset.GetAsset())
231       Вызывает PackagesToSave.Add(Package)
234     Вызывает Exporter->RemoveFromRoot()
238   Если (!PackagesToSave.IsEmpty() && Parameters.bSaveOnExportEnded)
241     Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, GIsRunningUnattendedScript || IsRunningCommandlet());
242     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, /*bCheckDirty=*/false, /*bPromptToSave=*/false)
244   Ветка препроцессора — #else
245     Вызывает PCGLog::LogErrorOnGraph(PCGAssetExporterUtils::NonEditorError, Context)
```

<a id="sym-570245"></a>

## PCGLog::GetComponentOwnerName

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 13 · function

```
FString PCGLog::GetComponentOwnerName(const UPCGComponent * InComponent,bool bUseLabel,FString InDefaultName)
```

AST · строки 13–32

```
15 Если (InComponent && InComponent->GetOwner())
17   Если (IsRunningCommandlet())
19     Возвращает InComponent->GetOwner()->GetPathName()
21   Иначе
21     Если (bUseLabel)
23       Возвращает InComponent->GetOwner()->GetActorNameOrLabel()
25     Иначе
27       Возвращает InComponent->GetOwner()->GetName()
31 Возвращает InDefaultName
```

<a id="sym-570246"></a>

## PCGLog::GetExecutionSourceName

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 34 · function

```
FString PCGLog::GetExecutionSourceName(const IPCGGraphExecutionSource * InExecutionSource,bool bUseLabel,FString InDefaultSource)
```

AST · строки 34–49

```
36 Объявляет — const UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
37 Если (PCGComponent)
39   Возвращает GetComponentOwnerName(PCGComponent, bUseLabel, InDefaultSource)
41 Иначе
41   Если (InExecutionSource)
43     Возвращает InExecutionSource->GetExecutionState().GetDebugName()
45   Иначе
47     Возвращает InDefaultSource
```

<a id="sym-570247"></a>

## PCGFeatureSwitches::__anon1f4ee5a60102

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 65 · function

```
PCGFeatureSwitches::__anon1f4ee5a60102()
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — []
66 Если (InVariable->GetFloat() < 0.f || InVariable->GetFloat() > 1.0)
68   Вызывает InVariable->SetWithCurrentPriority(FMath::Clamp(InVariable->GetFloat(), 0.f, 1.f))
```

<a id="sym-570248"></a>

## PCGFeatureSwitches::Helpers::GetAvailableMemoryForSamplers

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 75 · function

```
uint64 PCGFeatureSwitches::Helpers::GetAvailableMemoryForSamplers()
```

AST · строки 75–81

```
77 Объявляет — const FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
80 Возвращает CVarSamplerMemoryThreshold.GetValueOnAnyThread() * FMath::Min(MemoryStats.AvailablePhysical, MemoryStats.AvailableVirtual)
```

<a id="sym-570249"></a>

## PCGHiGenGrid::IsValidGridSize

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 140 · function

```
bool PCGHiGenGrid::IsValidGridSize(uint32 InGridSize)
```

AST · строки 140–143

```
142 Возвращает InGridSize > UninitializedGridSize() && InGridSize < UnboundedGridSize()
```

<a id="sym-570250"></a>

## PCGHiGenGrid::IsValidGrid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 145 · function

```
bool PCGHiGenGrid::IsValidGrid(EPCGHiGenGrid InGrid)
```

AST · строки 145–149

```
148 Возвращает InGrid >= EPCGHiGenGrid::GridMin && static_cast<uint32>(InGrid) < 2 * static_cast<uint32>(EPCGHiGenGrid::GridMax)
```

<a id="sym-570251"></a>

## PCGHiGenGrid::IsValidGridOrUninitialized

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 151 · function

```
bool PCGHiGenGrid::IsValidGridOrUninitialized(EPCGHiGenGrid InGrid)
```

AST · строки 151–154

```
153 Возвращает IsValidGrid(InGrid) || InGrid == EPCGHiGenGrid::Uninitialized
```

<a id="sym-570252"></a>

## PCGHiGenGrid::IsValidGridOrUninitialized

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 156 · function

```
bool PCGHiGenGrid::IsValidGridOrUninitialized(uint32 InGridSize)
```

AST · строки 156–159

```
158 Возвращает IsValidGridSize(InGridSize) || InGridSize == PCGHiGenGrid::UninitializedGridSize()
```

<a id="sym-570253"></a>

## PCGHiGenGrid::GridToGridSize

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 161 · function

```
uint32 PCGHiGenGrid::GridToGridSize(EPCGHiGenGrid InGrid)
```

AST · строки 161–167

```
163 Объявляет — const uint32 GridAsUint = static_cast<uint32>(InGrid);
164 Вызывает ensure(FMath::IsPowerOfTwo(GridAsUint))
166 Возвращает IsValidGrid(InGrid) ? (GridAsUint * 100) : UninitializedGridSize()
```

<a id="sym-570254"></a>

## PCGHiGenGrid::GridSizeToGrid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 169 · function

```
EPCGHiGenGrid PCGHiGenGrid::GridSizeToGrid(uint32 InGridSize)
```

AST · строки 169–187

```
171 Если (InGridSize == UnboundedGridSize())
173   Возвращает EPCGHiGenGrid::Unbounded
175 Иначе
175   Если (InGridSize <= GridToGridSize(EPCGHiGenGrid::GridMin))
177     Возвращает EPCGHiGenGrid::GridMin
179   Иначе
179     Если (InGridSize >= GridToGridSize(EPCGHiGenGrid::GridMax))
181       Возвращает EPCGHiGenGrid::GridMax
185 Объявляет — const uint32 RoundedGridSizeMeters = FMath::RoundUpToPowerOfTwo(InGridSize / 100);
186 Возвращает static_cast<EPCGHiGenGrid>(RoundedGridSizeMeters)
```

<a id="sym-570255"></a>

## PCGHiGenGrid::ScaledGridSizeToGrid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 189 · function

```
EPCGHiGenGrid PCGHiGenGrid::ScaledGridSizeToGrid(uint32 InScaledGridSize,double InGridScale)
```

AST · строки 189–208

```
191 Если (InScaledGridSize == UnboundedGridSize())
193   Возвращает EPCGHiGenGrid::Unbounded
195 Иначе
195   Если (InScaledGridSize == UninitializedGridSize())
197     Возвращает EPCGHiGenGrid::Uninitialized
199   Иначе
199     Если (InGridScale <= UE_KINDA_SMALL_NUMBER)
201       Вызывает ensure(false)
202       Возвращает EPCGHiGenGrid::Uninitialized
205 Объявляет — const uint32 UnscaledGridSize = static_cast<uint32>(FMath::RoundToInt(static_cast<double>(InScaledGridSize) / InGridScale));
207 Возвращает GridSizeToGrid(UnscaledGridSize)
```

<a id="sym-570256"></a>

## PCGHiGenGrid::UninitializedGridSize

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 210 · function

```
uint32 PCGHiGenGrid::UninitializedGridSize()
```

AST · строки 210–213

```
212 Возвращает static_cast<uint32>(EPCGHiGenGrid::Uninitialized)
```

<a id="sym-570257"></a>

## PCGHiGenGrid::UnboundedGridSize

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 215 · function

```
uint32 PCGHiGenGrid::UnboundedGridSize()
```

AST · строки 215–218

```
217 Возвращает static_cast<uint32>(EPCGHiGenGrid::Unbounded)
```

<a id="sym-570258"></a>

## PCGHiGenGrid::SanitizeGridSizeMultiplier

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 220 · function

```
double PCGHiGenGrid::SanitizeGridSizeMultiplier(double InGridSizeMultiplier)
```

AST · строки 220–227

```
223 Объявляет — const double SmallestGridSize = static_cast<double>(GridToGridSize(EPCGHiGenGrid::GridMin));
225 Объявляет — const double SmallestScaledGridSize = 100.0;
226 Возвращает FMath::Max(SmallestScaledGridSize, FMath::RoundToDouble(InGridSizeMultiplier * SmallestGridSize)) / SmallestGridSize
```

<a id="sym-570259"></a>

## FPCGRuntimeGenerationRadii::PostSerialize

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 230 · function

```
void FPCGRuntimeGenerationRadii::PostSerialize(const FArchive & Ar)
```

Передаёт управление ComputeHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает ComputeHash()
```

<a id="sym-570260"></a>

## FPCGRuntimeGenerationRadii::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 235 · function

```
double FPCGRuntimeGenerationRadii::GetGenerationRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 235–267

```
237 Объявляет — const int32 QualityLevel = UPCGSubsystem::GetPCGQualityLevel();
239 Выбор ветви — switch (Grid)
241   Ветка EPCGHiGenGrid::Grid4
241     Возвращает Radius400.GetValue(QualityLevel)
242   Ветка EPCGHiGenGrid::Grid8
242     Возвращает Radius800.GetValue(QualityLevel)
243   Ветка EPCGHiGenGrid::Grid16
243     Возвращает Radius1600.GetValue(QualityLevel)
244   Ветка EPCGHiGenGrid::Grid32
244     Возвращает Radius3200.GetValue(QualityLevel)
245   Ветка EPCGHiGenGrid::Grid64
245     Возвращает Radius6400.GetValue(QualityLevel)
246   Ветка EPCGHiGenGrid::Grid128
246     Возвращает Radius12800.GetValue(QualityLevel)
247   Ветка EPCGHiGenGrid::Grid256
247     Возвращает Radius25600.GetValue(QualityLevel)
248   Ветка EPCGHiGenGrid::Grid512
248     Возвращает Radius51200.GetValue(QualityLevel)
249   Ветка EPCGHiGenGrid::Grid1024
249     Возвращает Radius102400.GetValue(QualityLevel)
250   Ветка EPCGHiGenGrid::Grid2048
250     Возвращает Radius204800.GetValue(QualityLevel)
251   Ветка EPCGHiGenGrid::Grid4096
251     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 1)
252   Ветка EPCGHiGenGrid::Grid8192
252     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 2)
253   Ветка EPCGHiGenGrid::Grid16384
253     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 3)
254   Ветка EPCGHiGenGrid::Grid32768
254     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 4)
255   Ветка EPCGHiGenGrid::Grid65536
255     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 5)
256   Ветка EPCGHiGenGrid::Grid131072
256     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 6)
257   Ветка EPCGHiGenGrid::Grid262144
257     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 7)
258   Ветка EPCGHiGenGrid::Grid524288
258     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 8)
259   Ветка EPCGHiGenGrid::Grid1048576
259     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 9)
260   Ветка EPCGHiGenGrid::Grid2097152
260     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 10)
261   Ветка EPCGHiGenGrid::Grid4194304
261     Возвращает Radius204800.GetValue(QualityLevel) * (1 << 11)
262   Ветка EPCGHiGenGrid::Unbounded
262     Возвращает RadiusUnbounded.GetValue(QualityLevel)
265 Вызывает ensure(false)
266 Возвращает 0
```

<a id="sym-570261"></a>

## FPCGRuntimeGenerationRadii::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 269 · function

```
double FPCGRuntimeGenerationRadii::GetCleanupRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 269–272

```
271 Возвращает GetGenerationRadiusFromGrid(Grid) * CleanupRadiusScalar.GetValue(UPCGSubsystem::GetPCGQualityLevel())
```

<a id="sym-570262"></a>

## FPCGRuntimeGenerationRadii::operator ==

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 274 · function

```
bool FPCGRuntimeGenerationRadii::operator ==(const FPCGRuntimeGenerationRadii & Other) const
```

AST · строки 274–316

```
276 Объявляет — auto ArePerQualityFloatsEqual = [](const FPerQualityLevelFloat& A, const FPerQualityLevelFloat& B) { if (A.GetDefault() != B.GetDefault()) { return false; } const TMap<int32, float>& QualityValuesA = A.PerQuality; const TMap<int32, float>& QualityValuesB = B.PerQuality; if (QualityValuesA.Num() != QualityValuesB.Num()) { return false; } for (const auto& [QualityLevel, ValueA] : QualityValuesA) { const float* ValueB = QualityValuesB.Find(QualityLevel); if (!ValueB || !FMath::IsNearlyEqual(ValueA, *ValueB)) { return false; } } return true; };
304 Возвращает ArePerQualityFloatsEqual(RadiusUnbounded, Other.RadiusUnbounded) && ArePerQualityFloatsEqual(Radius400, Other.Radius400) && ArePerQualityFloatsEqual(Radius800, Other.Radius800) && ArePerQualityFloatsEqual(Radius1600, Other.Radius1600) && ArePerQualityFloatsEqual(Radius3200, Other.Radius3200) && ArePerQualityFloatsEqual(Radius6400, Other.Radius6400) && ArePerQualityFloatsEqual(Radius12800, Other.Radius12800) && ArePerQualityFloatsEqual(Radius25600, Other.Radius25600) && ArePerQualityFloatsEqual(Radius51200, Other.Radius51200) && ArePerQualityFloatsEqual(Radius102400, Other.Radius102400) && ArePerQualityFloatsEqual(Radius204800, Other.Radius204800) && ArePerQualityFloatsEqual(CleanupRadiusScalar, Other.CleanupRadiusScalar)
```

<a id="sym-570263"></a>

## FPCGRuntimeGenerationRadii::operator ==::__anon1f4ee5a60202

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 277 · function

```
FPCGRuntimeGenerationRadii::operator ==::__anon1f4ee5a60202(const FPerQualityLevelFloat& A, const FPerQualityLevelFloat& B)
```

Лямбда AST · строки 277–302

```
276 Захват лямбды — []
278 Если (A.GetDefault() != B.GetDefault())
280   Возвращает false
283 Объявляет — const TMap<int32, float>& QualityValuesA = A.PerQuality;
284 Объявляет — const TMap<int32, float>& QualityValuesB = B.PerQuality;
286 Если (QualityValuesA.Num() != QualityValuesB.Num())
288   Возвращает false
291 Перебор — for (const auto& [QualityLevel, ValueA] : QualityValuesA)
293   Объявляет — const float* ValueB = QualityValuesB.Find(QualityLevel);
295   Если (!ValueB || !FMath::IsNearlyEqual(ValueA, *ValueB))
297     Возвращает false
301 Возвращает true
```

<a id="sym-570264"></a>

## FPCGRuntimeGenerationRadii::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 319 · function

```
void FPCGRuntimeGenerationRadii::ApplyDeprecation()
```

AST · строки 319–392

```
321 Если (GenerationRadius != 0.0)
323   Записывает в RadiusUnbounded значение GenerationRadius
324   Записывает в GenerationRadius значение 0.0
327 Если (GenerationRadius400 != 0.0)
329   Записывает в Radius400 значение GenerationRadius400
330   Записывает в GenerationRadius400 значение 0.0
333 Если (GenerationRadius800 != 0.0)
335   Записывает в Radius800 значение GenerationRadius800
336   Записывает в GenerationRadius800 значение 0.0
339 Если (GenerationRadius1600 != 0.0)
341   Записывает в Radius1600 значение GenerationRadius1600
342   Записывает в GenerationRadius1600 значение 0.0
345 Если (GenerationRadius3200 != 0.0)
347   Записывает в Radius3200 значение GenerationRadius3200
348   Записывает в GenerationRadius3200 значение 0.0
351 Если (GenerationRadius6400 != 0.0)
353   Записывает в Radius6400 значение GenerationRadius6400
354   Записывает в GenerationRadius6400 значение 0.0
357 Если (GenerationRadius12800 != 0.0)
359   Записывает в Radius12800 значение GenerationRadius12800
360   Записывает в GenerationRadius12800 значение 0.0
363 Если (GenerationRadius25600 != 0.0)
365   Записывает в Radius25600 значение GenerationRadius25600
366   Записывает в GenerationRadius25600 значение 0.0
369 Если (GenerationRadius51200 != 0.0)
371   Записывает в Radius51200 значение GenerationRadius51200
372   Записывает в GenerationRadius51200 значение 0.0
375 Если (GenerationRadius102400 != 0.0)
377   Записывает в Radius102400 значение GenerationRadius102400
378   Записывает в GenerationRadius102400 значение 0.0
381 Если (GenerationRadius204800 != 0.0)
383   Записывает в Radius204800 значение GenerationRadius204800
384   Записывает в GenerationRadius204800 значение 0.0
387 Если (CleanupRadiusMultiplier != 0.0)
389   Записывает в CleanupRadiusScalar значение CleanupRadiusMultiplier
390   Записывает в CleanupRadiusMultiplier значение 0.0
```

<a id="sym-570265"></a>

## FPCGRuntimeGenerationRadii::ComputeHash

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 395 · function

```
void FPCGRuntimeGenerationRadii::ComputeHash()
```

AST · строки 395–433

```
397 Записывает в Hash значение 0
399 Объявляет — auto HashQualityFloat = [](const FPerQualityLevelFloat& InQualityFloat) { uint32 Hash = 0; TArray<int32, TInlineAllocator<4>> QualityLevels; InQualityFloat.PerQuality.GetKeys(QualityLevels); // Sort quality levels so that the hash will be stable. QualityLevels.Sort(); for (const int32 QualityLevel : QualityLevels) { const float Value = InQualityFloat.GetValue(QualityLevel); Hash = HashCombine(Hash, HashCombine(QualityLevel, Value)); } Hash = HashCombine(Hash, InQualityFloat.GetDefault()); return Hash; };
421 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(RadiusUnbounded))
422 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius400))
423 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius800))
424 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius1600))
425 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius3200))
426 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius6400))
427 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius12800))
428 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius25600))
429 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius51200))
430 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius102400))
431 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(Radius204800))
432 Записывает в Hash значение HashCombine(Hash, HashQualityFloat(CleanupRadiusScalar))
```

<a id="sym-570266"></a>

## FPCGRuntimeGenerationRadii::ComputeHash::__anon1f4ee5a60302

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 400 · function

```
FPCGRuntimeGenerationRadii::ComputeHash::__anon1f4ee5a60302(const FPerQualityLevelFloat& InQualityFloat)
```

Лямбда AST · строки 400–419

```
399 Захват лямбды — []
401 Объявляет — uint32 Hash = 0;
403 Объявляет — TArray<int32, TInlineAllocator<4>> QualityLevels;
404 Вызывает InQualityFloat.PerQuality.GetKeys(QualityLevels)
407 Вызывает QualityLevels.Sort()
409 Перебор — for (const int32 QualityLevel : QualityLevels)
411   Объявляет — const float Value = InQualityFloat.GetValue(QualityLevel);
413   Записывает в Hash значение HashCombine(Hash, HashCombine(QualityLevel, Value))
416 Записывает в Hash значение HashCombine(Hash, InQualityFloat.GetDefault())
418 Возвращает Hash
```

<a id="sym-570267"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 435 · function

```
uint32 GetTypeHash(const FPCGRuntimeGenerationRadii & InGenerationRadii)
```

AST · строки 435–438

```
437 Возвращает InGenerationRadii.Hash
```

<a id="sym-570268"></a>

## PCGPinIdHelpers::NodeIdAndPinIndexToPinId

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 449 · function

```
FPCGPinId PCGPinIdHelpers::NodeIdAndPinIndexToPinId(FPCGTaskId NodeId,uint64 PinIndex)
```

AST · строки 449–454

```
452 Вызывает ensure(PinIndex < PCGPinIdHelpers::MaxOutputPins)
453 Возвращает (NodeId * PCGPinIdHelpers::PinActiveBitmaskSize) + (PinIndex % PCGPinIdHelpers::PinActiveBitmaskSize)
```

<a id="sym-570269"></a>

## PCGPinIdHelpers::NodeIdToPinId

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 456 · function

```
FPCGPinId PCGPinIdHelpers::NodeIdToPinId(FPCGTaskId NodeId)
```

AST · строки 456–460

```
459 Возвращает (NodeId * PCGPinIdHelpers::PinActiveBitmaskSize) + PCGPinIdHelpers::MaxOutputPins
```

<a id="sym-570270"></a>

## PCGPinIdHelpers::OffsetNodeIdInPinId

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 462 · function

```
FPCGPinId PCGPinIdHelpers::OffsetNodeIdInPinId(FPCGPinId PinId,uint64 NodeIDOffset)
```

AST · строки 462–465

```
464 Возвращает NodeIDOffset * PCGPinIdHelpers::PinActiveBitmaskSize + PinId
```

<a id="sym-570271"></a>

## PCGPinIdHelpers::GetNodeIdFromPinId

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 467 · function

```
FPCGTaskId PCGPinIdHelpers::GetNodeIdFromPinId(FPCGPinId PinId)
```

AST · строки 467–470

```
469 Возвращает PinId / PCGPinIdHelpers::PinActiveBitmaskSize
```

<a id="sym-570272"></a>

## PCGPinIdHelpers::GetPinIndexFromPinId

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 472 · function

```
uint64 PCGPinIdHelpers::GetPinIndexFromPinId(FPCGPinId PinId)
```

AST · строки 472–475

```
474 Возвращает PinId % PCGPinIdHelpers::PinActiveBitmaskSize
```

<a id="sym-570273"></a>

## PCGPointCustomPropertyNames::IsCustomPropertyName

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 480 · function

```
bool PCGPointCustomPropertyNames::IsCustomPropertyName(FName Name)
```

AST · строки 480–489

```
482 Возвращает Name == PCGPointCustomPropertyNames::ExtentsName || Name == PCGPointCustomPropertyNames::LocalCenterName || Name == PCGPointCustomPropertyNames::PositionName || Name == PCGPointCustomPropertyNames::RotationName || Name == PCGPointCustomPropertyNames::ScaleName || Name == PCGPointCustomPropertyNames::LocalSizeName || Name == PCGPointCustomPropertyNames::ScaledLocalSizeName
```

<a id="sym-570274"></a>

## PCGQualityHelpers::GetQualityPinLabel

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 575 · function

```
FName PCGQualityHelpers::GetQualityPinLabel()
```

AST · строки 575–602

```
577 Объявляет — const int32 QualityLevel = UPCGSubsystem::GetPCGQualityLevel();
578 Объявляет — FName SelectedPinLabel = NAME_None;
580 Выбор ветви — switch (QualityLevel)
582   Ветка 0
583     Записывает в SelectedPinLabel значение PinLabelLow
584     Выходит из ближайшего цикла или switch — break;
585   Ветка 1
586     Записывает в SelectedPinLabel значение PinLabelMedium
587     Выходит из ближайшего цикла или switch — break;
588   Ветка 2
589     Записывает в SelectedPinLabel значение PinLabelHigh
590     Выходит из ближайшего цикла или switch — break;
591   Ветка 3
592     Записывает в SelectedPinLabel значение PinLabelEpic
593     Выходит из ближайшего цикла или switch — break;
594   Ветка 4
595     Записывает в SelectedPinLabel значение PinLabelCinematic
596     Выходит из ближайшего цикла или switch — break;
597   Ветка default
598     Записывает в SelectedPinLabel значение PinLabelDefault
601 Возвращает SelectedPinLabel
```

<a id="sym-570275"></a>

## FPCGStackHandle::FPCGStackHandle

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 605 · function

```
FPCGStackHandle::FPCGStackHandle(TSharedPtr<const FPCGStackContext> InStackContext,int32 InStackIndex)
```

AST · строки 605–609

```
606 Инициализирует — : StackContext(InStackContext) , StackIndex(InStackIndex)
608 Пустое тело функции.
```

<a id="sym-570276"></a>

## FPCGStackHandle::IsValid

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 611 · function

```
bool FPCGStackHandle::IsValid() const
```

AST · строки 611–614

```
613 Возвращает StackContext && StackIndex >= 0 && StackIndex < StackContext->GetNumStacks()
```

<a id="sym-570277"></a>

## FPCGStackHandle::GetStack

Plugins/PCG/Source/PCG/Private/PCGCommon.cpp, строка 616 · function

```
const FPCGStack * FPCGStackHandle::GetStack() const
```

AST · строки 616–619

```
618 Возвращает IsValid() ? StackContext->GetStack(StackIndex) : nullptr
```

<a id="sym-570278"></a>

## PCGComponent::BroadcastDynamicDelegate

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 68 · function

```
void PCGComponent::BroadcastDynamicDelegate(const DelegateType & Delegate,UPCGComponent * PCGComponent,Args &&...InArgs)
```

AST · строки 68–74

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Объявляет — const TGuardValue ScriptExecutionGuard(GAllowActorScriptExecutionInEditor, true);
73 Вызывает Delegate.Broadcast(PCGComponent, std::forward<Args>(InArgs)...)
```

<a id="sym-570279"></a>

## PCGComponent::RoundTrackingPriority

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 98 · function

```
double PCGComponent::RoundTrackingPriority(double InTrackingPriority)
```

AST · строки 98–103

```
101 Объявляет — constexpr double Factor = 10000;
102 Возвращает FMath::RoundToDouble(InTrackingPriority * Factor) / Factor
```

<a id="sym-570280"></a>

## PCGComponent::GetUnscaledGenerationGrid

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 105 · function

```
EPCGHiGenGrid PCGComponent::GetUnscaledGenerationGrid(uint32 ScaledGridSize,const UPCGGraph * Graph)
```

AST · строки 105–109

```
107 Объявляет — const double GridScale = Graph ? Graph->GetGridSizeMultiplier() : 1.0;
108 Возвращает PCGHiGenGrid::ScaledGridSizeToGrid(ScaledGridSize, GridScale)
```

<a id="sym-570281"></a>

## UPCGComponent::UPCGComponent

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 112 · function

```
UPCGComponent::UPCGComponent(const FObjectInitializer & InObjectInitializer)
```

AST · строки 112–127

```
113 Инициализирует — : Super(InObjectInitializer)
115 Вызывает SetFlags(RF_Transactional)
116 Записывает в ExecutionState.Component значение this
117 Записывает в GraphInstance значение InObjectInitializer.CreateDefaultSubobject<UPCGGraphInstance>(this, TEXT("PCGGraphInstance"))
118 Записывает в SchedulingPolicyClass значение UPCGSchedulingPolicyDistanceAndDirection::StaticClass()
120 Ветка препроцессора — #if WITH_EDITOR
122   Если (!PCGHelpers::IsRuntimeOrPIE() && !GetOwner() && !HasAnyFlags(RF_ClassDefaultObject))
124     Записывает в bForceGenerateOnBPAddedToWorld значение true
```

<a id="sym-570282"></a>

## UPCGComponent::CanPartition

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 129 · function

```
bool UPCGComponent::CanPartition() const
```

AST · строки 129–132

```
131 Возвращает Cast<APCGPartitionActor>(GetOwner()) == nullptr
```

<a id="sym-570283"></a>

## UPCGComponent::IsPartitioned

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 134 · function

```
bool UPCGComponent::IsPartitioned() const
```

AST · строки 134–137

```
136 Возвращает bIsComponentPartitioned && CanPartition()
```

<a id="sym-570284"></a>

## UPCGComponent::SetIsPartitioned

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 139 · function

```
void UPCGComponent::SetIsPartitioned(bool bIsNowPartitioned)
```

AST · строки 139–170

```
141 Если (bIsNowPartitioned == bIsComponentPartitioned)
143   Завершает вызов без значения
147 Если (!GetOwner())
149   Записывает в bIsComponentPartitioned значение bIsNowPartitioned
150   Завершает вызов без значения
153 Объявляет — bool bDoActorMapping = bGenerated || PCGHelpers::IsRuntimeOrPIE();
155 Если (UPCGSubsystem* Subsystem = GetSubsystem())
157   Если (bGenerated)
159     Вызывает CleanupLocalImmediate(/*bRemoveComponents=*/true)
163   Записывает в bIsComponentPartitioned значение bIsNowPartitioned
164   Вызывает Subsystem->RegisterOrUpdateExecutionSource(this, bDoActorMapping)
166 Иначе
168   Записывает в bIsComponentPartitioned значение false
```

<a id="sym-570285"></a>

## UPCGComponent::Use2DGrid

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 172 · function

```
bool UPCGComponent::Use2DGrid() const
```

AST · строки 172–180

```
174 Если (UPCGGraph* PCGGraph = GetGraph())
176   Возвращает PCGGraph->Use2DGrid()
179 Возвращает GetDefault<UPCGGraph>()->Use2DGrid()
```

<a id="sym-570286"></a>

## UPCGComponent::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 182 · function

```
FPCGGridDescriptor UPCGComponent::GetGridDescriptor(uint32 GridSize) const
```

Возвращает результат GetGridDescriptorInternal с аргументами GridSize, /*bRuntimeHashUpdate=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает GetGridDescriptorInternal(GridSize, /*bRuntimeHashUpdate=*/false)
```

<a id="sym-570287"></a>

## UPCGComponent::GetGridDescriptorInternal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 187 · function

```
FPCGGridDescriptor UPCGComponent::GetGridDescriptorInternal(uint32 GridSize,bool bRuntimeHashUpdate) const
```

AST · строки 187–225

```
190 Если (APCGPartitionActor* PartitionActorOwner = Cast<APCGPartitionActor>(GetOwner()))
192   Объявляет — const FPCGGridDescriptor GridDescriptor = PartitionActorOwner->GetGridDescriptor();
194   Вызывает check(GridSize == GridDescriptor.GetGridSize())
196   Возвращает GridDescriptor
199 Объявляет — FPCGGridDescriptor PCGGridDescriptor = FPCGGridDescriptor() .SetGridSize(GridSize) .SetIs2DGrid(Use2DGrid()) .SetIsRuntime(IsManagedByRuntimeGenSystem());
206 Если (!IsManagedByRuntimeGenSystem())
208   Ветка препроцессора — #if WITH_EDITORONLY_DATA
210     Если (GetWorld() && GetWorld()->IsPlayInEditor() && !bRuntimeHashUpdate)
212       Вызывает PCGGridDescriptor.SetRuntimeHash(RuntimeGridDescriptorHash)
214     Иначе
216       Вызывает PCGGridDescriptor.SetDataLayerAssets(GetOwner()->GetDataLayerAssets())
217       Вызывает PCGGridDescriptor.SetHLODLayer(GetOwner()->GetHLODLayer())
219     Ветка препроцессора — #else
220       Вызывает PCGGridDescriptor.SetRuntimeHash(RuntimeGridDescriptorHash)
224 Возвращает PCGGridDescriptor
```

<a id="sym-570288"></a>

## UPCGComponent::SetGraph_Implementation

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 227 · function

```
void UPCGComponent::SetGraph_Implementation(UPCGGraphInterface * InGraph)
```

Передаёт управление SetGraphInterfaceLocal с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает SetGraphInterfaceLocal(InGraph)
```

<a id="sym-570289"></a>

## UPCGComponent::GetGraph

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 232 · function

```
UPCGGraph * UPCGComponent::GetGraph() const
```

AST · строки 232–235

```
234 Возвращает (GraphInstance ? GraphInstance->GetGraph() : nullptr)
```

<a id="sym-570290"></a>

## UPCGComponent::SetGraphLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 237 · function

```
void UPCGComponent::SetGraphLocal(UPCGGraphInterface * InGraph)
```

Передаёт управление SetGraphInterfaceLocal с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает SetGraphInterfaceLocal(InGraph)
```

<a id="sym-570291"></a>

## UPCGComponent::SetGraphInterfaceLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 242 · function

```
void UPCGComponent::SetGraphInterfaceLocal(UPCGGraphInterface * InGraphInterface)
```

AST · строки 242–249

```
244 Если (ensure(GraphInstance))
246   Вызывает GraphInstance->SetGraph(InGraphInterface)
247   Вызывает RefreshAfterGraphChanged(GraphInstance, EPCGChangeType::Structural | EPCGChangeType::GenerationGrid)
```

<a id="sym-570292"></a>

## UPCGComponent::AddToManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 251 · function

```
void UPCGComponent::AddToManagedResources(UPCGManagedResource * InResource)
```

AST · строки 251–255

```
253 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
254 Вызывает ContainerHelper.AddManagedResource(InResource)
```

<a id="sym-570293"></a>

## UPCGComponent::OnManagedResourceAdded

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 257 · function

```
void UPCGComponent::OnManagedResourceAdded(UPCGManagedResource * InResource)
```

AST · строки 257–266

```
259 Если (InResource)
261   Если (!ensure(InResource->GetOuter() == this))
263     Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(LOCTEXT("ResourceNotOutered", "Managed resources need to be outered to their PCG component."))
```

<a id="sym-570294"></a>

## UPCGComponent::AddComponentsToManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 268 · function

```
void UPCGComponent::AddComponentsToManagedResources(const TArray<UActorComponent * > & InComponents)
```

AST · строки 268–311

```
270 Если (InComponents.IsEmpty())
272   Завершает вызов без значения
275 Перебор — for (UActorComponent* Component : InComponents)
277   Если (Component && !Component->ComponentHasTag(PCGHelpers::DefaultPCGTag))
279     Вызывает Component->Modify()
280     Вызывает Component->ComponentTags.Add(PCGHelpers::DefaultPCGTag)
284 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
285 Объявляет — UE::TScopeLock ResourcesLock(GeneratedResourcesLock);
286 Вызывает ensure(ContainerHelper.AreResourcesAccessible())
288 Объявляет — UPCGManagedComponentDefaultList* DefaultList = nullptr;
289 Перебор — for (const TObjectPtr<UPCGManagedResource>& ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock())
291   Если (UPCGManagedComponentDefaultList* ExistingList = Cast<UPCGManagedComponentDefaultList>(ManagedResource))
293     Записывает в DefaultList значение ExistingList
294     Выходит из ближайшего цикла или switch — break;
298 Если (!DefaultList)
300   Записывает в DefaultList значение NewObject<UPCGManagedComponentDefaultList>(this)
301   Вызывает ContainerHelper.AddManagedResourceNoLock(DefaultList)
304 Вызывает check(DefaultList)
307 Объявляет — TArray<TSoftObjectPtr<UActorComponent>> Components;
308 Вызывает Algo::Transform(InComponents, Components, [](UActorComponent* Component) { return TSoftObjectPtr<UActorComponent>(Component); })
310 Вызывает DefaultList->AddGeneratedComponentsFromBP(Components)
```

<a id="sym-570295"></a>

## UPCGComponent::AddComponentsToManagedResources::__anonb22d30b00102

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 308 · function

```
UPCGComponent::AddComponentsToManagedResources::__anonb22d30b00102(UActorComponent* Component)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — []
308 Возвращает TSoftObjectPtr<UActorComponent>(Component)
```

<a id="sym-570296"></a>

## UPCGComponent::AddActorsToManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 313 · function

```
void UPCGComponent::AddActorsToManagedResources(const TArray<AActor * > & InActors)
```

AST · строки 313–340

```
315 Объявляет — TArray<TSoftObjectPtr<AActor>> ValidActors;
317 Перебор — for (AActor* Actor : InActors)
319   Если (Actor)
321     Если (!Actor->Tags.Contains(PCGHelpers::DefaultPCGActorTag))
323       Вызывает Actor->Modify()
324       Вызывает Actor->Tags.Add(PCGHelpers::DefaultPCGActorTag)
327     Вызывает ValidActors.AddUnique(Actor)
331 Если (ValidActors.IsEmpty())
333   Завершает вызов без значения
336 Объявляет — UPCGManagedActors* ManagedResource = NewObject<UPCGManagedActors>(this);
337 Записывает в ManagedResource->GetMutableGeneratedActors() значение std::move(ValidActors)
339 Вызывает AddToManagedResources(ManagedResource)
```

<a id="sym-570297"></a>

## UPCGComponent::AreManagedResourcesAccessible

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 342 · function

```
bool UPCGComponent::AreManagedResourcesAccessible() const
```

AST · строки 342–346

```
344 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
345 Возвращает ContainerHelper.AreResourcesAccessible()
```

<a id="sym-570298"></a>

## UPCGComponent::ForEachManagedResource

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 348 · function

```
void UPCGComponent::ForEachManagedResource(TFunctionRef<void (UPCGManagedResource *)> InFunction)
```

AST · строки 348–352

```
350 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
351 Вызывает ContainerHelper.ForEachManagedResource(InFunction)
```

<a id="sym-570299"></a>

## UPCGComponent::ForEachConstManagedResource

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 354 · function

```
void UPCGComponent::ForEachConstManagedResource(TFunctionRef<void (const UPCGManagedResource *)> InFunction) const
```

AST · строки 354–358

```
356 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
357 Вызывает ContainerHelper.ForEachConstManagedResource(InFunction)
```

<a id="sym-570300"></a>

## UPCGComponent::IsAnyObjectManagedByResource

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 360 · function

```
bool UPCGComponent::IsAnyObjectManagedByResource(const TArrayView<const UObject * > InObjects) const
```

AST · строки 360–364

```
362 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
363 Возвращает ContainerHelper.IsAnyObjectManagedByResource(InObjects)
```

<a id="sym-570301"></a>

## UPCGComponent::ShouldGenerate

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 366 · function

```
bool UPCGComponent::ShouldGenerate(bool bForce,EPCGComponentGenerationTrigger RequestedGenerationTrigger) const
```

AST с фрагментами · строки 366–411

```
368 Если (!bActivated || !GetGraph() || !GetSubsystem())
370   Возвращает false
373 Если (IsManagedByRuntimeGenSystem())
376   Объявляет — const bool bShouldGenerate = RequestedGenerationTrigger == EPCGComponentGenerationTrigger::GenerateAtRuntime;
377   Если (!bShouldGenerate)
379     Вызывает UE_LOGF(LogPCG, Warning, "Generation request with trigger %d denied as this component is managed by the runtime generation scheduler.", (int)RequestedGenerationTrigger)
382   Возвращает bShouldGenerate
385 Ветка препроцессора — #if WITH_EDITOR
387   Если (IsPartitioned() && !PCGHelpers::IsRuntimeOrPIE())
389     Возвращает true
394 Если (bProceduralInstancesInUse)
396   Возвращает true
401 Объявляет — const bool bValidRequest = !(RequestedGenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnLoad && GenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnDemand);
404 Объявляет — const bool bConsiderGenerated = bGenerated && !IsCleaningUp();
406 Фрагмент с неоднозначным синтаксисом — return ((!bConsiderGenerated && bValidRequest) ||
407 Ветка препроцессора — #if WITH_EDITOR
408   Операция — bDirtyGenerated || #endif bForce
```

<a id="sym-570302"></a>

## UPCGComponent::SetPropertiesFromOriginal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 413 · function

```
void UPCGComponent::SetPropertiesFromOriginal(const UPCGComponent * Original)
```

AST · строки 413–484

```
415 Вызывает check(Original)
417 Объявляет — EPCGComponentInput NewInputType = Original->InputType;
421 Если (NewInputType == EPCGComponentInput::Actor)
423   Если (Cast<ALandscapeProxy>(Original->GetOwner()) != nullptr && Cast<ALandscapeProxy>(GetOwner()) == nullptr)
425     Записывает в NewInputType значение EPCGComponentInput::Landscape
429 Если (!ensure(GraphInstance))
431   Завершает вызов без значения
435 Записывает в ComponentTags значение Original->ComponentTags
437 Объявляет — const bool bGraphInstanceIsDifferent = !GraphInstance->IsEquivalent(Original->GraphInstance);
439 Ветка препроцессора — #if WITH_EDITOR
440   Объявляет — const bool bHasDirtyInput = InputType != NewInputType;
441   Объявляет — bool bIsDirty = bHasDirtyInput || bGraphInstanceIsDifferent;
444 Записывает в InputType значение NewInputType
445 Записывает в Seed значение Original->Seed
446 Записывает в GenerationTrigger значение Original->GenerationTrigger
447 Записывает в bOverrideGenerationRadii значение Original->bOverrideGenerationRadii
448 Записывает в GenerationRadii значение Original->GenerationRadii
449 Записывает в bActivated значение Original->bActivated
453 Объявляет — UPCGGraphInterface* OriginalGraph = Original->GraphInstance ? Original->GraphInstance->Graph : nullptr;
454 Если (OriginalGraph != GraphInstance->Graph)
456   Вызывает GraphInstance->SetGraph(OriginalGraph)
459 Если (bGraphInstanceIsDifferent && OriginalGraph)
461   Вызывает GraphInstance->CopyParameterOverrides(Original->GraphInstance)
464 Записывает в SchedulingPolicyClass значение Original->SchedulingPolicyClass
465 Вызывает RefreshSchedulingPolicy()
467 Если (SchedulingPolicy && ensure(Original->SchedulingPolicy) && !SchedulingPolicy->IsEquivalent(Original->SchedulingPolicy))
469   Вызывает UEngine::CopyPropertiesForUnrelatedObjects(Original->SchedulingPolicy, SchedulingPolicy)
471   Ветка препроцессора — #if WITH_EDITOR
472     Записывает в bIsDirty значение true
476 Ветка препроцессора — #if WITH_EDITOR
478   Если (bIsDirty)
480     Вызывает Modify(!IsInPreviewMode())
481     Вызывает DirtyGenerated(bHasDirtyInput ? EPCGComponentDirtyFlag::Input : EPCGComponentDirtyFlag::None)
```

<a id="sym-570303"></a>

## UPCGComponent::Generate

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 486 · function

```
void UPCGComponent::Generate()
```

AST · строки 486–494

```
488 Если (IsGenerating())
490   Завершает вызов без значения
493 Вызывает GenerateLocal(/*bForce=*/false)
```

<a id="sym-570304"></a>

## UPCGComponent::Generate_Implementation

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 496 · function

```
void UPCGComponent::Generate_Implementation(bool bForce)
```

Передаёт управление GenerateLocal с аргументами bForce. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает GenerateLocal(bForce)
```

<a id="sym-570305"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 501 · function

```
void UPCGComponent::GenerateLocal(bool bForce)
```

Передаёт управление GenerateLocalGetTaskId с аргументами bForce. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает GenerateLocalGetTaskId(bForce)
```

<a id="sym-570306"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 506 · function

```
void UPCGComponent::GenerateLocal(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid,const TArray<FPCGTaskId> & Dependencies)
```

Передаёт управление GenerateInternal с аргументами bForce, Grid, RequestedGenerationTrigger, Dependencies. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает GenerateInternal(bForce, Grid, RequestedGenerationTrigger, Dependencies)
```

<a id="sym-570307"></a>

## UPCGComponent::GenerateLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 512 · function

```
void UPCGComponent::GenerateLocal(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 512–515

```
514 Вызывает GenerateInternal(bForce, PCGHiGenGrid::GridToGridSize(Grid), RequestedGenerationTrigger, Dependencies)
```

<a id="sym-570308"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 517 · function

```
FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(bool bForce)
```

AST · строки 517–520

```
519 Возвращает GenerateInternal(bForce, PCGHiGenGrid::UninitializedGridSize(), EPCGComponentGenerationTrigger::GenerateOnDemand, {})
```

<a id="sym-570309"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 522 · function

```
FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid)
```

Возвращает результат GenerateInternal с аргументами bForce, Grid, RequestedGenerationTrigger, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает GenerateInternal(bForce, Grid, RequestedGenerationTrigger, {})
```

<a id="sym-570310"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 527 · function

```
FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,uint32 Grid,const TArray<FPCGTaskId> & Dependencies)
```

Возвращает результат GenerateInternal с аргументами bForce, Grid, RequestedGenerationTrigger, Dependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает GenerateInternal(bForce, Grid, RequestedGenerationTrigger, Dependencies)
```

<a id="sym-570311"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 533 · function

```
FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid)
```

AST · строки 533–536

```
535 Возвращает GenerateInternal(bForce, PCGHiGenGrid::GridToGridSize(Grid), RequestedGenerationTrigger, {})
```

<a id="sym-570312"></a>

## UPCGComponent::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 539 · function

```
FPCGTaskId UPCGComponent::GenerateLocalGetTaskId(EPCGComponentGenerationTrigger RequestedGenerationTrigger,bool bForce,EPCGHiGenGrid Grid,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 539–542

```
541 Возвращает GenerateInternal(bForce, PCGHiGenGrid::GridToGridSize(Grid), RequestedGenerationTrigger, Dependencies)
```

<a id="sym-570313"></a>

## UPCGComponent::GenerateInternal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 544 · function

```
FPCGTaskId UPCGComponent::GenerateInternal(bool bForce,uint32 Grid,EPCGComponentGenerationTrigger RequestedGenerationTrigger,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 544–578

```
546 Если (IsGenerating() || !GetSubsystem() || !ShouldGenerate(bForce, RequestedGenerationTrigger))
548   Возвращает InvalidPCGTaskId
551 Вызывает Modify(!IsInPreviewMode())
553 Ветка препроцессора — #if WITH_EDITOR
554   Записывает в LocalChangedBounds значение FBox(EForceInit::ForceInit)
558 Записывает в bProceduralInstancesInUse значение false
560 Записывает в CurrentGenerationTask значение GetSubsystem()->ScheduleComponent(this, Grid, bForce, Dependencies)
562 Если (CurrentGenerationTask != InvalidPCGTaskId)
564   Вызывает ClearPerPinGeneratedOutput()
566   Ветка препроцессора — #if WITH_EDITOR
567     Вызывает PCG_EXECUTION_CACHE_VALIDATION_CREATE_SCOPE(this)
569     Вызывает GetSubsystem()->OnPCGGraphStartGenerating(this)
572   Вызывает OnPCGGraphStartGeneratingDelegate.Broadcast(this)
574   Вызывает PCGComponent::BroadcastDynamicDelegate(OnPCGGraphStartGeneratingExternal, this)
577 Возвращает CurrentGenerationTask
```

<a id="sym-570314"></a>

## UPCGComponent::CreateGenerateTask

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 580 · function

```
FPCGTaskId UPCGComponent::CreateGenerateTask(bool bForce,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 580–625

```
582 Если (IsGenerating())
584   Возвращает InvalidPCGTaskId
587 Ветка препроцессора — #if WITH_EDITOR
596 Объявляет — TArray<FPCGTaskId> AdditionalDependencies;
597 Объявляет — const TArray<FPCGTaskId>* AllDependencies = &Dependencies;
599 Если (bGenerated)
601   Вызывает CleanupLocal(/*bRemoveComponents=*/false, Dependencies)
604 Если (IsCleaningUp())
606   Вызывает AdditionalDependencies.Reserve(Dependencies.Num() + 1)
607   Вызывает AdditionalDependencies.Append(Dependencies)
608   Вызывает AdditionalDependencies.Add(CurrentCleanupTask)
609   Записывает в AllDependencies значение &AdditionalDependencies
612 Объявляет — const FBox NewBounds = GetGridBounds();
613 Если (!NewBounds.IsValid)
615   Вызывает OnProcessGraphAborted()
616   Возвращает InvalidPCGTaskId
619 Ветка препроцессора — #if WITH_EDITOR
621   Вызывает ChangeTracker.ResetCurrentExecution()
624 Возвращает GetSubsystem()->ScheduleGraph(this, *AllDependencies)
```

<a id="sym-570315"></a>

## UPCGComponent::PostProcessGraph

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 627 · function

```
void UPCGComponent::PostProcessGraph(const FBox & InNewBounds,bool bInGenerated,FPCGContext * Context)
```

AST · строки 627–847

```
629 Вызывает PCGGraphExecutionLogging::LogPostProcessGraph(this)
631 Записывает в LastGeneratedBounds значение InNewBounds
633 Объявляет — const bool bHadGeneratedOutputBefore = GeneratedGraphOutput.TaggedData.Num() > 0;
635 Вызывает CleanupUnusedManagedResources()
637 Вызывает ClearGraphGeneratedOutput()
639 Ветка препроцессора — #if WITH_EDITOR
640   Вызывает ResetIgnoredChangeOrigins(/*bLogIfAnyPresent=*/true)
643 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
645 Если (bInGenerated)
647   Записывает в bGenerated значение true
648   Ветка препроцессора — #if WITH_EDITOR
649     Записывает в bWasGeneratedThisSession значение true
652   Записывает в CurrentGenerationTask значение InvalidPCGTaskId
657   Если (Context)
660     Перебор — for (const FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
664       Если (ensure(TaggedData.Data && TaggedData.Data->CanBeSerialized()))
671         Объявляет — bool bDataCanBeStolen = !TaggedData.bIsUsedMultipleTimes && !PCGComponent::CVarDisableStealingForFlattenInPostProcessGraph.GetValueOnAnyThread();
672         Ветка препроцессора — #if WITH_EDITOR
673           Обновляет bDataCanBeStolen операцией &= с (GetOwner() && GetOwner()->GetWorld() && (GetOwner()->GetLevel() == GetOwner()->GetWorld()->PersistentLevel))
676         Если (bDataCanBeStolen)
678           Вызывает TaggedData.Data->VisitDataNetwork([this, &bDataCanBeStolen](const UPCGData* InData) { if (InData && InData->GetOuter() != GetTransientPackage() && InData->GetOuter() != this) { bDataCanBeStolen = false; } })
687         Объявляет — FPCGTaggedData OutputTaggedData = TaggedData;
689         Если (!bDataCanBeStolen)
691           Если (UPCGData* DuplicatedData = TaggedData.Data->DuplicateData(Context))
693             Записывает в OutputTaggedData.Data значение DuplicatedData
695           Иначе
698             Вызывает UE_LOGF(LogPCG, Warning, "Failed data duplication in the PostProcessGraph - will be missing from the generated output data.")
699             Переходит к следующей итерации — continue;
703         Иначе
703           Если (IsInPreviewMode())
707             Вызывает OutputTaggedData.Data->VisitDataNetwork([this](const UPCGData* InData) { if (InData) { const_cast<UPCGData*>(InData)->Rename(nullptr, GetTransientPackage(), IsInPreviewMode() ? REN_DoNotDirty : REN_None); } })
717         Вызывает OutputTaggedData.Data->VisitDataNetwork([](const UPCGData* InData) { if (InData) { const_cast<UPCGData*>(InData)->Flatten(); } })
726         Вызывает OutputTaggedData.Data->VisitDataNetwork([this](const UPCGData* InData) { if (InData) { InData->MarkUsage(EPCGDataUsage::ComponentOutputData); const_cast<UPCGData*>(InData)->Rename(nullptr, this, IsInPreviewMode() ? REN_DoNotDirty : REN_None); } })
736         Если (PCGComponent::CVarConvertToPointDataInPostProcessGraph.GetValueOnAnyThread())
741           Если (const UPCGPointArrayData* PointArrayData = Cast<UPCGPointArrayData>(OutputTaggedData.Data.Get()))
743             Записывает в OutputTaggedData.Data значение PointArrayData->ToPointData(Context)
745             Вызывает UE_LOGF(LogPCG, Warning, "UPCGPointArrayData was converted to UPCGPointData. Please update your code to support UPCGBasePointData if needed and set pcg.Advanced.ConvertToPointDataInPostProcessGraph to 0")
750         Вызывает GeneratedGraphOutput.TaggedData.Add(OutputTaggedData)
758     Записывает в Context->OutputData значение Context->InputData
761   Ветка препроцессора — #if WITH_EDITOR
763     Записывает в bForceGenerateOnBPAddedToWorld значение false
765     Записывает в bDirtyGenerated значение false
767     Объявляет — bool bEnableLocalRefreshForPCGComponentDependencies = PCGComponent::CVarEnableLocalRefreshForPCGComponentDependencies.GetValueOnAnyThread();
769     Если (bEnableLocalRefreshForPCGComponentDependencies)
772       Объявляет — const UPCGGraph* Graph = GraphInstance ? GraphInstance->GetGraph() : nullptr;
774       Если (!Graph)
778         Записывает в bEnableLocalRefreshForPCGComponentDependencies значение false
780       Иначе
782         Объявляет — const bool bOriginalExecuted = !IsPartitioned() || !Graph || (Graph->IsHierarchicalGenerationEnabled() && Graph->GetDefaultGridSize() == PCGHiGenGrid::UnboundedGridSize());
783         Если (IsLocalComponent() || bOriginalExecuted)
785           Записывает в LocalChangedBounds значение GetTotalBounds()
788         Если (UPCGComponent* OriginalComponent = GetOriginalComponent(); OriginalComponent != this)
790           Объявляет — PCG::TScopeLock Lock(OriginalComponent->LocalChangedBoundsLock);
791           Обновляет OriginalComponent->LocalChangedBounds операцией += с LocalChangedBounds
797     Если (Subsystem)
799       Вызывает Subsystem->OnPCGGraphGenerated(this, bEnableLocalRefreshForPCGComponentDependencies ? LocalChangedBounds : TOptional<FBox>{})
804   Вызывает OnPCGGraphGeneratedDelegate.Broadcast(this)
806   Ветка препроцессора — #if WITH_EDITOR
807     Вызывает UpdateDynamicTracking()
810   Если (IsValidChecked(this) && Context)
812     Вызывает CallPostGenerateFunctions(Context)
816   Если (IsValidChecked(this))
818     Вызывает PCGComponent::BroadcastDynamicDelegate(OnPCGGraphGeneratedExternal, this)
823 Ветка препроцессора — #if WITH_EDITOR
824   Объявляет — const bool bHasGeneratedOutputAfter = GeneratedGraphOutput.TaggedData.Num() > 0;
826   Если (IsValidChecked(this) && (bHasGeneratedOutputAfter || bHadGeneratedOutputBefore))
828     Объявляет — FProperty* GeneratedOutputProperty = FindFProperty<FProperty>(UPCGComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGComponent, GeneratedGraphOutput));
829     Вызывает check(GeneratedOutputProperty)
830     Объявляет — FPropertyChangedEvent GeneratedOutputChangedEvent(GeneratedOutputProperty, EPropertyChangeType::ValueSet);
831     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, GeneratedOutputChangedEvent)
834   Вызывает StopGenerationInProgress()
837 Ветка препроцессора — #if PCG_PROFILING_ENABLED
838   Если (Subsystem)
840     Вызывает Subsystem->OnPCGSourceGenerationDone(IsValidChecked(this) ? this : nullptr, EPCGGenerationStatus::Completed)
844 Ветка препроцессора — #if WITH_EDITOR
845   Записывает в LocalChangedBounds значение FBox(EForceInit::ForceInit)
```

<a id="sym-570316"></a>

## UPCGComponent::PostProcessGraph::__anonb22d30b00202

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 679 · function

```
UPCGComponent::PostProcessGraph::__anonb22d30b00202(const UPCGData* InData)
```

Лямбда AST · строки 679–684

```
678 Захват лямбды — [this, &bDataCanBeStolen]
680 Если (InData && InData->GetOuter() != GetTransientPackage() && InData->GetOuter() != this)
682   Записывает в bDataCanBeStolen значение false
```

<a id="sym-570317"></a>

## UPCGComponent::PostProcessGraph::__anonb22d30b00302

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 708 · function

```
UPCGComponent::PostProcessGraph::__anonb22d30b00302(const UPCGData* InData)
```

Лямбда AST · строки 708–713

```
707 Захват лямбды — [this]
709 Если (InData)
711   Вызывает const_cast<UPCGData*>(InData)->Rename(nullptr, GetTransientPackage(), IsInPreviewMode() ? REN_DoNotDirty : REN_None)
```

<a id="sym-570318"></a>

## UPCGComponent::PostProcessGraph::__anonb22d30b00402

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 718 · function

```
UPCGComponent::PostProcessGraph::__anonb22d30b00402(const UPCGData* InData)
```

Лямбда AST · строки 718–723

```
717 Захват лямбды — []
719 Если (InData)
721   Вызывает const_cast<UPCGData*>(InData)->Flatten()
```

<a id="sym-570319"></a>

## UPCGComponent::PostProcessGraph::__anonb22d30b00502

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 727 · function

```
UPCGComponent::PostProcessGraph::__anonb22d30b00502(const UPCGData* InData)
```

Лямбда AST · строки 727–734

```
726 Захват лямбды — [this]
728 Если (InData)
730   Вызывает InData->MarkUsage(EPCGDataUsage::ComponentOutputData)
732   Вызывает const_cast<UPCGData*>(InData)->Rename(nullptr, this, IsInPreviewMode() ? REN_DoNotDirty : REN_None)
```

<a id="sym-570320"></a>

## UPCGComponent::CallPostGenerateFunctions

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 849 · function

```
void UPCGComponent::CallPostGenerateFunctions(FPCGContext * Context) const
```

AST · строки 849–900

```
851 Вызывает check(Context)
853 Если (AActor* Owner = GetOwner())
855   Перебор — for (const FName& FunctionName : PostGenerateFunctionNames)
857     Если (UFunction* PostGenerateFunc = Owner->GetClass()->FindFunctionByName(FunctionName))
860       Если (PostGenerateFunc->NumParms != 1)
862         Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent] PostGenerateFunction \"%ls\" from actor \"%ls\" doesn't have exactly 1 parameter. Will skip the call.", *FunctionName.ToString(), *Owner->GetFName().ToString())
863         Переходит к следующей итерации — continue;
866       Объявляет — bool bIsValid = false;
867       Объявляет — TFieldIterator<FProperty> PropIterator(PostGenerateFunc);
868       Цикл с условием — while (PropIterator)
870         Если (!!(PropIterator->PropertyFlags & CPF_Parm))
872           Если (FStructProperty* Property = CastField<FStructProperty>(*PropIterator))
874             Если (Property->Struct == FPCGDataCollection::StaticStruct())
876               Записывает в bIsValid значение true
877               Выходит из ближайшего цикла или switch — break;
882         Операция — ++PropIterator
885       Если (bIsValid)
887         Вызывает Owner->ProcessEvent(PostGenerateFunc, &Context->InputData)
889       Иначе
891         Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent] PostGenerateFunction \"%ls\" from actor \"%ls\" parameter type is not PCGDataCollection. Will skip the call.", *FunctionName.ToString(), *Owner->GetFName().ToString())
894     Иначе
896       Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent] PostGenerateFunction \"%ls\" was not found in the component owner \"%ls\".", *FunctionName.ToString(), *Owner->GetFName().ToString())
```

<a id="sym-570321"></a>

## UPCGComponent::PostCleanupGraph

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 902 · function

```
void UPCGComponent::PostCleanupGraph(bool bRemoveComponents)
```

AST · строки 902–944

```
904 Записывает в CurrentCleanupTask значение InvalidPCGTaskId
906 Если (!bRemoveComponents)
909   Завершает вызов без значения
912 Записывает в bGenerated значение false
913 Объявляет — const bool bHadGeneratedGraphOutput = GeneratedGraphOutput.TaggedData.Num() > 0;
915 Вызывает ClearGraphGeneratedOutput()
916 Вызывает ClearPerPinGeneratedOutput()
918 Ветка препроцессора — #if WITH_EDITOR
919   Вызывает ChangeTracker.DynamicallyTrackedKeysToSettings.Reset()
922   Если (UPCGSubsystem* Subsystem = GetSubsystem())
924     Вызывает Subsystem->OnPCGGraphCleaned(this)
929 Вызывает OnPCGGraphCleanedDelegate.Broadcast(this)
931 Ветка препроцессора — #if WITH_EDITOR
932   Записывает в bDirtyGenerated значение false
934   Если (bHadGeneratedGraphOutput)
936     Объявляет — FProperty* GeneratedOutputProperty = FindFProperty<FProperty>(UPCGComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UPCGComponent, GeneratedGraphOutput));
937     Вызывает check(GeneratedOutputProperty)
938     Объявляет — FPropertyChangedEvent GeneratedOutputChangedEvent(GeneratedOutputProperty, EPropertyChangeType::ValueSet);
939     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, GeneratedOutputChangedEvent)
943 Вызывает PCGComponent::BroadcastDynamicDelegate(OnPCGGraphCleanedExternal, this)
```

<a id="sym-570322"></a>

## UPCGComponent::OnProcessGraphAborted

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 946 · function

```
void UPCGComponent::OnProcessGraphAborted(bool bQuiet,bool bCleanupUnusedResources)
```

AST · строки 946–997

```
948 Если (!bQuiet)
950   Вызывает UE_LOGF(LogPCG, Warning, "Process Graph was called but aborted, check for errors in log if you expected a result.")
953 Ветка препроцессора — #if WITH_EDITOR
955   Вызывает ResetIgnoredChangeOrigins(/*bLogIfAnyPresent=*/false)
957   Записывает в LocalChangedBounds значение FBox(EForceInit::ForceInit)
960 Если (bCleanupUnusedResources)
962   Вызывает CleanupUnusedManagedResources()
965 Записывает в CurrentGenerationTask значение InvalidPCGTaskId
966 Записывает в CurrentCleanupTask значение InvalidPCGTaskId
968 Ветка препроцессора — #if PCG_PROFILING_ENABLED
969   Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
972 Ветка препроцессора — #if WITH_EDITOR
973   Записывает в CurrentRefreshTask значение InvalidPCGTaskId
977   Вызывает StopGenerationInProgress()
980   Если (Subsystem)
982     Вызывает Subsystem->OnPCGGraphCancelled(this)
987 Вызывает OnPCGGraphCancelledDelegate.Broadcast(this)
989 Ветка препроцессора — #if PCG_PROFILING_ENABLED
990   Если (Subsystem)
992     Вызывает Subsystem->OnPCGSourceGenerationDone(this, EPCGGenerationStatus::Aborted)
996 Вызывает PCGComponent::BroadcastDynamicDelegate(OnPCGGraphCancelledExternal, this)
```

<a id="sym-570323"></a>

## UPCGComponent::Cleanup

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 999 · function

```
void UPCGComponent::Cleanup()
```

AST · строки 999–1012

```
1001 Если (IsManagedByRuntimeGenSystem())
1003   Вызывает UE_LOGF(LogPCG, Warning, "Cleanup request denied as this component is managed by the runtime generation scheduler.")
1004   Завершает вызов без значения
1007 Ветка препроцессора — #if WITH_EDITOR
1008   Объявляет — FScopedTransaction Transaction(LOCTEXT("PCGCleanup", "Clean up PCG component"));
1011 Вызывает CleanupLocal(/*bRemoveComponents=*/true)
```

<a id="sym-570324"></a>

## UPCGComponent::Cleanup_Implementation

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1014 · function

```
void UPCGComponent::Cleanup_Implementation(bool bRemoveComponents)
```

Передаёт управление CleanupLocal с аргументами bRemoveComponents. Сам вызов записан как отдельная инструкция.

AST · строки 1014–1017

```
1016 Вызывает CleanupLocal(bRemoveComponents)
```

<a id="sym-570325"></a>

## UPCGComponent::PurgeUnlinkedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1019 · function

```
void UPCGComponent::PurgeUnlinkedResources(const AActor * InActor)
```

AST · строки 1019–1100

```
1021 Объявляет — const AActor* ThisActor = InActor;
1022 Если (!ThisActor)
1024   Завершает вызов без значения
1027 Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
1029 Объявляет — TArray<AActor*>AttachedActors;
1030 Объявляет — TArray<UActorComponent*> ActorComponentList;
1032 Вызывает ThisActor->GetAttachedActors(AttachedActors)
1034 Перебор — for (AActor* Actor : AttachedActors)
1036   Если (Actor && Actor->ActorHasTag(PCGHelpers::DefaultPCGActorTag))
1038     Вызывает ActorsToDelete.Add(Actor)
1040 Операция — ;
1043 Вызывает ThisActor->ForEachComponent(/*bIncludeFromChildActors=*/true, [&ActorComponentList](UActorComponent* ActorComponent) { if (ActorComponent && ActorComponent->ComponentHasTag(PCGHelpers::DefaultPCGTag)) { ActorComponentList.Add(ActorComponent); } })
1051 Объявляет — bool bCanPurge = true;
1053 Вызывает ThisActor->ForEachComponent<UPCGComponent>(/*bIncludeFromChildActors=*/true, [&ActorComponentList, &ActorsToDelete, &bCanPurge](UPCGComponent* Component) { if(!bCanPurge) { return; } UE::TScopeLock ResourcesLock(Component->GeneratedResourcesLock); FPCGManagedResourceContainerHelper ContainerHelper(Component); if(ensure(ContainerHelper.AreResourcesAccessible())) { for (UPCGManagedResource* ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock()) { if (UPCGManagedComponent* ManagedComponent = Cast<UPCGManagedComponent>(ManagedResource)) { ActorComponentList.RemoveSwap(ManagedComponent->GeneratedComponent.Get()); } else if (UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(ManagedResource)) { for (const TSoftObjectPtr<AActor>& GeneratedActor : ManagedActors->GetConstGeneratedActors()) { ActorsToDelete.Remove(GeneratedActor); } } } } else { bCanPurge = false; } })
1085 Если (!bCanPurge)
1087   Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent::PurgeUnlinkedResources] Coouldd not purge resources because some were inacessible.")
1088   Завершает вызов без значения
1091 Перебор — for (UActorComponent* ActorComponent : ActorComponentList)
1093   Вызывает ActorComponent->DestroyComponent()
1096 Если (UWorld* World = InActor->GetWorld())
1098   Вызывает UPCGActorHelpers::DeleteActors(World, ActorsToDelete.Array())
```

<a id="sym-570326"></a>

## UPCGComponent::PurgeUnlinkedResources::__anonb22d30b00602

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1044 · function

```
UPCGComponent::PurgeUnlinkedResources::__anonb22d30b00602(UActorComponent* ActorComponent)
```

Лямбда AST · строки 1044–1049

```
1043 Захват лямбды — [&ActorComponentList]
1045 Если (ActorComponent && ActorComponent->ComponentHasTag(PCGHelpers::DefaultPCGTag))
1047   Вызывает ActorComponentList.Add(ActorComponent)
```

<a id="sym-570327"></a>

## UPCGComponent::PurgeUnlinkedResources::__anonb22d30b00702

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1054 · function

```
UPCGComponent::PurgeUnlinkedResources::__anonb22d30b00702(UPCGComponent* Component)
```

Лямбда AST · строки 1054–1083

```
1053 Захват лямбды — [&ActorComponentList, &ActorsToDelete, &bCanPurge]
1055 Если (!bCanPurge)
1057   Завершает вызов без значения
1060 Объявляет — UE::TScopeLock ResourcesLock(Component->GeneratedResourcesLock);
1061 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(Component);
1062 Если (ensure(ContainerHelper.AreResourcesAccessible()))
1064   Перебор — for (UPCGManagedResource* ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock())
1066     Если (UPCGManagedComponent* ManagedComponent = Cast<UPCGManagedComponent>(ManagedResource))
1068       Вызывает ActorComponentList.RemoveSwap(ManagedComponent->GeneratedComponent.Get())
1070     Иначе
1070       Если (UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(ManagedResource))
1072         Перебор — for (const TSoftObjectPtr<AActor>& GeneratedActor : ManagedActors->GetConstGeneratedActors())
1074           Вызывает ActorsToDelete.Remove(GeneratedActor)
1079 Иначе
1081   Записывает в bCanPurge значение false
```

<a id="sym-570328"></a>

## UPCGComponent::CleanupLocalDeleteAllGeneratedObjects

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1102 · function

```
void UPCGComponent::CleanupLocalDeleteAllGeneratedObjects(const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 1102–1145

```
1104 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
1105 Если (!Subsystem)
1107   Завершает вызов без значения
1110 Объявляет — TArray<FPCGTaskId> TaskIds;
1112 Объявляет — auto SchedulePurge = [this, Subsystem, &TaskIds, &Dependencies](UPCGComponent* Component) { FPCGTaskId TaskId; TWeakObjectPtr<UPCGComponent> ScheduledComponent(Component); TaskId = Subsystem->ScheduleGeneric([this, ScheduledComponent]() { if (UPCGComponent* Component = ScheduledComponent.Get()) { if (IsValid(Component)) { Component->PurgeUnlinkedResources(this->GetOwner()); } } return true; }, this, Dependencies); if (TaskId != InvalidPCGTaskId) { TaskIds.Add(TaskId); } };
1137 Вызывает SchedulePurge(this)
1139 Если (IsPartitioned())
1141   Вызывает Subsystem->ForAllRegisteredLocalComponents(this, SchedulePurge)
1144 Вызывает CleanupLocal(/*bRemoveComponents=*/true, TaskIds)
```

<a id="sym-570329"></a>

## UPCGComponent::CleanupLocalDeleteAllGeneratedObjects::__anonb22d30b00802

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1113 · function

```
UPCGComponent::CleanupLocalDeleteAllGeneratedObjects::__anonb22d30b00802(UPCGComponent* Component)
```

Лямбда AST · строки 1113–1135

```
1112 Захват лямбды — [this, Subsystem, &TaskIds, &Dependencies]
1114 Объявляет — FPCGTaskId TaskId;
1115 Объявляет — TWeakObjectPtr<UPCGComponent> ScheduledComponent(Component);
1117 Записывает в TaskId значение Subsystem->ScheduleGeneric([this, ScheduledComponent]() { if (UPCGComponent* Component = ScheduledComponent.Get()) { if (IsValid(Component)) { Component->PurgeUnlinkedResources(this->GetOwner()); } } return true; }, this, Dependencies)
1131 Если (TaskId != InvalidPCGTaskId)
1133   Вызывает TaskIds.Add(TaskId)
```

<a id="sym-570330"></a>

## UPCGComponent::CleanupLocalDeleteAllGeneratedObjects::__anonb22d30b00802::__anonb22d30b00902

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1118 · function

```
UPCGComponent::CleanupLocalDeleteAllGeneratedObjects::__anonb22d30b00802::__anonb22d30b00902()
```

Лямбда AST · строки 1118–1128

```
1117 Захват лямбды — [this, ScheduledComponent]
1119 Если (UPCGComponent* Component = ScheduledComponent.Get())
1121   Если (IsValid(Component))
1123     Вызывает Component->PurgeUnlinkedResources(this->GetOwner())
1127 Возвращает true
```

<a id="sym-570331"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1147 · function

```
void UPCGComponent::CleanupLocal(bool bRemoveComponents)
```

AST · строки 1147–1150

```
1149 Вызывает CleanupLocal(bRemoveComponents, TArray<FPCGTaskId>())
```

<a id="sym-570332"></a>

## UPCGComponent::CleanupLocal

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1152 · function

```
FPCGTaskId UPCGComponent::CleanupLocal(bool bRemoveComponents,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 1152–1178

```
1154 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
1156 Если (!Subsystem || IsCleaningUp())
1158   Возвращает InvalidPCGTaskId
1161 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
1162 Объявляет — const bool bNeedsLocalCleanup = bGenerated || IsGenerating() || !ContainerHelper.IsEmpty();
1163 Если (!bNeedsLocalCleanup && Subsystem->GetPCGComponentPartitionActorMappings(this).IsEmpty())
1165   Возвращает InvalidPCGTaskId
1168 Вызывает PCGGeneratedResourcesLogging::LogCleanupLocal(this, bRemoveComponents)
1170 Вызывает Modify(!IsInPreviewMode() && bNeedsLocalCleanup)
1172 Ветка препроцессора — #if WITH_EDITOR
1173   Вызывает ExtraCapture.ResetCapturedMessages()
1176 Записывает в CurrentCleanupTask значение Subsystem->ScheduleCleanup(this, bRemoveComponents, Dependencies)
1177 Возвращает CurrentCleanupTask
```

<a id="sym-570333"></a>

## UPCGComponent::CancelGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1180 · function

```
void UPCGComponent::CancelGeneration()
```

AST · строки 1180–1186

```
1182 Если (CurrentGenerationTask != InvalidPCGTaskId && GetSubsystem())
1184   Вызывает GetSubsystem()->CancelGeneration(this)
```

<a id="sym-570334"></a>

## UPCGComponent::NotifyPropertiesChangedFromBlueprint

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1188 · function

```
void UPCGComponent::NotifyPropertiesChangedFromBlueprint()
```

AST · строки 1188–1194

```
1190 Ветка препроцессора — #if WITH_EDITOR
1191   Вызывает DirtyGenerated(EPCGComponentDirtyFlag::Actor)
1192   Вызывает Refresh()
```

<a id="sym-570335"></a>

## UPCGComponent::ClearPCGLink

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1196 · function

```
AActor * UPCGComponent::ClearPCGLink(UClass * TemplateActorClass)
```

AST · строки 1196–1204

```
1198 Объявляет — FPCGMoveResourceParams Params { .TemplateTargetClass = TemplateActorClass };
1203 Возвращает ClearPCGLink(Params)
```

<a id="sym-570336"></a>

## UPCGComponent::ClearPCGLink

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1206 · function

```
AActor * UPCGComponent::ClearPCGLink(const FPCGMoveResourceParams & InParams)
```

AST · строки 1206–1320

```
1208 Если (!bGenerated || !GetOwner() || !GetWorld())
1210   Возвращает nullptr
1213 Объявляет — FPCGMoveResourceParams Params = InParams;
1216 Если (IsGenerating() || IsCleaningUp())
1218   Возвращает nullptr
1222 Объявляет — UWorld* World = GetWorld();
1223 Объявляет — AActor* NewActor = nullptr;
1225 Если (!Params.Target)
1227   Объявляет — FActorSpawnParameters ActorSpawnParams;
1228   Объявляет — UClass* SpawnClass = Params.GetTemplateClass<AActor>() ? Params.GetTemplateClass<AActor>().Get() : AActor::StaticClass();
1230   Объявляет — const FName DefaultName = Params.DefaultName == NAME_None ? TEXT("PCGStamp") : Params.DefaultName;
1232   Записывает в ActorSpawnParams.Name значение DefaultName
1233   Записывает в ActorSpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
1234   Записывает в ActorSpawnParams.OverrideLevel значение GetOwner()->GetLevel()
1236   Объявляет — UPCGActorHelpers::FSpawnDefaultActorParams SpawnDefaultActorParams(World, SpawnClass, GetOwner()->GetTransform(), ActorSpawnParams);
1238   Если (Params.bAttachToParent)
1240     Записывает в SpawnDefaultActorParams.Parent значение GetOwner()
1243   Ветка препроцессора — #if WITH_EDITOR
1244     Записывает в SpawnDefaultActorParams.DataLayerInstances значение GetOwner()->GetDataLayerInstances()
1245     Записывает в SpawnDefaultActorParams.HLODLayer значение GetOwner()->GetHLODLayer()
1249   Записывает в NewActor значение UPCGActorHelpers::SpawnDefaultActor(SpawnDefaultActorParams)
1250   Ветка препроцессора — #if WITH_EDITOR
1251     Если (NewActor)
1253       Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, GetOwner()->GetActorLabel() + TEXT("_") + DefaultName.ToString())
1254       Вызывает NewActor->SetFolderPath(GetOwner()->GetFolderPath())
1259   Записывает в Params.Target значение NewActor
1263 Объявляет — bool bHasMovedResources = MoveResourcesToNewActor(Params, /*bCreateChild=*/false);
1266 Если (IsPartitioned())
1268   Ветка препроцессора — #if WITH_EDITOR
1269     Если (UPCGSubsystem* Subsystem = GetSubsystem())
1271       Вызывает Subsystem->ClearPCGLink(this, LastGeneratedBounds, Params)
1275 Иначе
1277   Если (bHasMovedResources)
1279     Ветка препроцессора — #if WITH_EDITOR
1280       Вызывает DirtyGenerated(EPCGComponentDirtyFlag::Input, /*bDispatchToLocalComponents=*/true)
1283   Иначе
1283     Если (NewActor)
1285       Вызывает NewActor->Destroy()
1286       Записывает в NewActor значение nullptr
1290 Ветка препроцессора — #if WITH_EDITOR
1292   Если (World && NewActor)
1294     Объявляет — FString GeneratedFolderPath;
1295     Вызывает PCGHelpers::GetGeneratedActorsFolderPath(GetOwner(), GeneratedFolderPath)
1297     Объявляет — FString GeneratedStampFolder;
1298     Вызывает PCGHelpers::GetGeneratedActorsFolderPath(NewActor, GeneratedStampFolder)
1300     Если (!GeneratedFolderPath.IsEmpty() && !GeneratedStampFolder.IsEmpty())
1302       Объявляет — FFolder GeneratedFolder(FFolder::GetWorldRootFolder(World).GetRootObject(), *GeneratedFolderPath);
1303       Объявляет — FFolder StampFolder(FFolder::GetWorldRootFolder(World).GetRootObject(), *GeneratedStampFolder);
1305       Объявляет — const bool bGeneratedFolderExists = GeneratedFolder.IsValid() && FActorFolders::Get().ContainsFolder(*World, GeneratedFolder);
1306       Объявляет — const bool bStampFolderExists = FActorFolders::Get().ContainsFolder(*World, StampFolder);
1309       Если (bGeneratedFolderExists && !bStampFolderExists)
1311         Вызывает FActorFolders::Get().RenameFolderInWorld(*World, GeneratedFolder, StampFolder)
1317 Вызывает PCGComponent::BroadcastDynamicDelegate(OnPCGLinkClearedExternal, this, NewActor)
1319 Возвращает NewActor
```

<a id="sym-570337"></a>

## UPCGComponent::GetUnscaledGenerationGrid

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1322 · function

```
EPCGHiGenGrid UPCGComponent::GetUnscaledGenerationGrid() const
```

AST · строки 1322–1325

```
1324 Возвращает PCGComponent::GetUnscaledGenerationGrid(GetGenerationGridSize(), GetGraph())
```

<a id="sym-570338"></a>

## UPCGComponent::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1327 · function

```
void UPCGComponent::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData)
```

AST · строки 1327–1352

```
1329 Объявляет — UE::TWriteScopeLock ScopedWriteLock(PerPinGeneratedOutputLock);
1331 Вызывает InData.MarkUsage(EPCGDataUsage::ComponentPerPinOutputData)
1333 Объявляет — FPCGDataCollection* FoundExistingData = PerPinGeneratedOutput.Find(InResourceKey);
1336 Если (FoundExistingData)
1338   Перебор — for (const FPCGTaggedData& ExistingData : FoundExistingData->TaggedData)
1340     Если (ExistingData.Data && !InData.TaggedData.FindByPredicate([&ExistingData](const FPCGTaggedData& NewData) { return ExistingData.Data == NewData.Data; }))
1342       Вызывает ExistingData.Data->ClearUsage(EPCGDataUsage::ComponentPerPinOutputData)
1346   Записывает в *FoundExistingData значение InData
1348 Иначе
1350   Вызывает PerPinGeneratedOutput.Add(InResourceKey, InData)
```

<a id="sym-570339"></a>

## UPCGComponent::StoreOutputDataForPin::__anonb22d30b00a02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1340 · function

```
UPCGComponent::StoreOutputDataForPin::__anonb22d30b00a02(const FPCGTaggedData& NewData)
```

Лямбда AST · строки 1340–1340

```
1340 Захват лямбды — [&ExistingData]
1340 Возвращает ExistingData.Data == NewData.Data
```

<a id="sym-570340"></a>

## UPCGComponent::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1354 · function

```
const FPCGDataCollection * UPCGComponent::RetrieveOutputDataForPin(const FString & InResourceKey)
```

AST · строки 1354–1358

```
1356 Объявляет — UE::TReadScopeLock ScopedReadLock(PerPinGeneratedOutputLock);
1357 Возвращает PerPinGeneratedOutput.Find(InResourceKey)
```

<a id="sym-570341"></a>

## UPCGComponent::ClearPerPinGeneratedOutput

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1360 · function

```
void UPCGComponent::ClearPerPinGeneratedOutput()
```

AST · строки 1360–1370

```
1362 Объявляет — UE::TWriteScopeLock ScopedWriteLock(PerPinGeneratedOutputLock);
1364 Перебор — for (TPair<FString, FPCGDataCollection>& Entry : PerPinGeneratedOutput)
1366   Вызывает Entry.Value.ClearUsage(EPCGDataUsage::ComponentPerPinOutputData)
1369 Вызывает PerPinGeneratedOutput.Reset()
```

<a id="sym-570342"></a>

## UPCGComponent::SetSchedulingPolicyClass

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1372 · function

```
void UPCGComponent::SetSchedulingPolicyClass(TSubclassOf<UPCGSchedulingPolicyBase> InSchedulingPolicyClass)
```

AST · строки 1372–1376

```
1374 Записывает в SchedulingPolicyClass значение InSchedulingPolicyClass
1375 Вызывает RefreshSchedulingPolicy()
```

<a id="sym-570343"></a>

## UPCGComponent::GetGenerationRadii

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1378 · function

```
const FPCGRuntimeGenerationRadii & UPCGComponent::GetGenerationRadii() const
```

Границы Ctags · строки 1378–1381

```
1380 Возвращает (bOverrideGenerationRadii || !GetGraph()) ? GenerationRadii : GetGraph()->GenerationRadii
```

<a id="sym-570344"></a>

## UPCGComponent::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1383 · function

```
double UPCGComponent::GetGenerationRadiusFromGrid(uint32 Grid) const
```

AST · строки 1383–1401

```
1385 Объявляет — const double Multiplier = FMath::Max(PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationRadiusMultiplier.GetValueOnAnyThread(), 0.0f);
1387 Объявляет — const UPCGGraph* Graph = GetGraph();
1388 Вызывает ensure(Graph)
1390 Если (bOverrideGenerationRadii)
1392   Объявляет — const EPCGHiGenGrid UnscaledGrid = PCGComponent::GetUnscaledGenerationGrid(Grid, GetGraph());
1393   Возвращает Multiplier * GenerationRadii.GetGenerationRadiusFromGrid(UnscaledGrid)
1395 Иначе
1395   Если (Graph)
1397     Возвращает Multiplier * Graph->GetGridGenerationRadiusFromGrid(Grid)
1400 Возвращает 0
```

<a id="sym-570345"></a>

## UPCGComponent::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1403 · function

```
double UPCGComponent::GetCleanupRadiusFromGrid(uint32 Grid) const
```

AST · строки 1403–1421

```
1405 Объявляет — const double Multiplier = FMath::Max(PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationRadiusMultiplier.GetValueOnAnyThread(), 0.0f);
1407 Объявляет — const UPCGGraph* Graph = GetGraph();
1408 Вызывает ensure(Graph)
1410 Если (bOverrideGenerationRadii)
1412   Объявляет — const EPCGHiGenGrid UnscaledGrid = PCGComponent::GetUnscaledGenerationGrid(Grid, GetGraph());
1413   Возвращает Multiplier * GenerationRadii.GetCleanupRadiusFromGrid(UnscaledGrid)
1415 Иначе
1415   Если (Graph)
1417     Возвращает Multiplier * Graph->GetGridCleanupRadiusFromGrid(Grid)
1420 Возвращает 0
```

<a id="sym-570346"></a>

## UPCGComponent::UseActorComponentlessGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1423 · function

```
bool UPCGComponent::UseActorComponentlessGeneration() const
```

AST · строки 1423–1431

```
1425 Если (bOverrideUseActorComponentlessGeneration)
1427   Возвращает bUseActorComponentlessGeneration
1430 Возвращает GetGraph() && GetGraph()->UseActorComponentlessGeneration()
```

<a id="sym-570347"></a>

## UPCGComponent::MoveResourcesToNewActor

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1433 · function

```
bool UPCGComponent::MoveResourcesToNewActor(const FPCGMoveResourceParams & Params,bool bCreateChild)
```

AST · строки 1433–1624

```
1436 Если (IsGenerating() || IsCleaningUp())
1438   Возвращает false
1441 Объявляет — const AActor* Owner = GetOwner();
1442 Если (!Owner)
1444   Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent::MoveResourcesToNewActor] Owner is null, child actor not created.")
1445   Возвращает false
1448 Объявляет — AActor* TargetActor = Params.GetTarget<AActor>();
1449 Вызывает check(TargetActor)
1450 Объявляет — AActor* ParentActor = TargetActor;
1451 Объявляет — AActor* CreatedChildActor = nullptr;
1453 Объявляет — bool bHasMovedResources = false;
1455 Вызывает Modify(!IsInPreviewMode())
1457 Ветка препроцессора — #if WITH_EDITOR
1458   Объявляет — FName FolderPath;
1461 Если (bCreateChild)
1463   Объявляет — FActorSpawnParameters ActorSpawnParams;
1464   Объявляет — const FString DefaultName(TEXT("PCGStampChild"));
1465   Записывает в ActorSpawnParams.Name значение *DefaultName
1466   Записывает в ActorSpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
1467   Записывает в ActorSpawnParams.OverrideLevel значение Owner->GetLevel()
1469   Объявляет — UPCGActorHelpers::FSpawnDefaultActorParams SpawnDefaultActorParams(GetWorld(), ParentActor->GetClass(), Owner->GetTransform(), ActorSpawnParams);
1471   Ветка препроцессора — #if WITH_EDITOR
1472     Записывает в SpawnDefaultActorParams.DataLayerInstances значение Owner->GetDataLayerInstances()
1473     Записывает в SpawnDefaultActorParams.HLODLayer значение Owner->GetHLODLayer()
1476   Записывает в CreatedChildActor значение UPCGActorHelpers::SpawnDefaultActor(SpawnDefaultActorParams)
1477   Ветка препроцессора — #if WITH_EDITOR
1479     Если (CreatedChildActor)
1481       Вызывает FActorLabelUtilities::SetActorLabelUnique(CreatedChildActor, DefaultName)
1484     Если (TargetActor->GetFolderPath() != NAME_None)
1486       Записывает в FolderPath значение FName(*(ParentActor->GetFolderPath().ToString() / ParentActor->GetActorLabel()))
1488     Иначе
1490       Записывает в FolderPath значение FName(*ParentActor->GetActorLabel())
1496 Объявляет — FPCGMoveResourceParams PotentiallyRetargetedParams = Params;
1497 Записывает в PotentiallyRetargetedParams.Target значение CreatedChildActor ? CreatedChildActor : ParentActor
1498 Записывает в PotentiallyRetargetedParams.ExpectedPreviousOwner значение Owner
1500 Ветка препроцессора — #if WITH_EDITOR
1502   Объявляет — TSet<TSoftObjectPtr<AActor>> MovedActors;
1505   Объявляет — FPCGManagedActorLoadingScope Scope(/*bInShouldLoadActors=*/true);
1508 Объявляет — UE::TScopeLock ResourcesLock(GeneratedResourcesLock);
1509 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1510 Вызывает ensure(ContainerHelper.AreResourcesAccessible())
1511 Ветка препроцессора — #if WITH_EDITOR
1512   Вызывает Scope.AddResources(this, ContainerHelper.GetConstManagedResourcesNoLock())
1514 Объявляет — TArray<TSoftObjectPtr<AActor>> TentativeMovedGeneratedActors;
1515 Объявляет — const TArray<TObjectPtr<UPCGManagedResource>>& ManagedResources = ContainerHelper.GetConstManagedResourcesNoLock();
1517 Цикл — for(int ResourceIndex = ManagedResources.Num() - 1; ResourceIndex >=0; --ResourceIndex)
1519   Объявляет — TObjectPtr<UPCGManagedResource> GeneratedResource = ManagedResources[ResourceIndex];
1520   Вызывает TentativeMovedGeneratedActors.Reset()
1522   Если (GeneratedResource)
1524     Ветка препроцессора — #if WITH_EDITOR
1525       Если (UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(GeneratedResource))
1527         Записывает в TentativeMovedGeneratedActors значение ManagedActors->GetConstGeneratedActors()
1530     Если (GeneratedResource->MoveResource(PotentiallyRetargetedParams))
1532       Объявляет — TSet<TSoftObjectPtr<AActor>> Dummy;
1533       Вызывает GeneratedResource->ReleaseIfUnused(Dummy)
1534       Записывает в bHasMovedResources значение true
1536       Ветка препроцессора — #if WITH_EDITOR
1537         Если (!TentativeMovedGeneratedActors.IsEmpty())
1539           Вызывает MovedActors.Append(TentativeMovedGeneratedActors)
1543       Вызывает ContainerHelper.RemoveManagedResourceAtNoLock(ResourceIndex)
1546   Иначе
1548     Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent::MoveResourcesToNewActor] Null generated resource encountered on actor \"%ls\" and will be skipped.", *Owner->GetFName().ToString())
1554 Если (Params.TargetDataCollection)
1556   Цикл — for(int DataIndex = GeneratedGraphOutput.TaggedData.Num() - 1; DataIndex >= 0; --DataIndex)
1558     Объявляет — FPCGTaggedData OutputData = GeneratedGraphOutput.TaggedData[DataIndex];
1560     Если (Params.Accepts(OutputData))
1562       Вызывает check(OutputData.Data)
1564       Вызывает OutputData.Data->ClearUsage(EPCGDataUsage::ComponentOutputData)
1565       Вызывает GeneratedGraphOutput.TaggedData.RemoveAt(DataIndex)
1566       Вызывает Params.TargetDataCollection->TaggedData.Add(OutputData)
1568       Записывает в bHasMovedResources значение true
1573 Если (CreatedChildActor)
1576   Если (!bHasMovedResources)
1578     Вызывает GetWorld()->DestroyActor(CreatedChildActor)
1579     Возвращает false
1582   Объявляет — USceneComponent* RootComponent = CreatedChildActor->GetRootComponent();
1583   Вызывает check(RootComponent)
1585   Объявляет — TArray<AActor*> AttachedActors;
1586   Вызывает CreatedChildActor->GetAttachedActors(AttachedActors)
1589   Объявляет — const bool bDestroyActor = RootComponent->GetNumChildrenComponents() == 0 && AttachedActors.IsEmpty();
1591   Ветка препроцессора — #if WITH_EDITOR
1592     Объявляет — const bool bSetFolderPath = !MovedActors.IsEmpty() || !bDestroyActor;
1593     Если (bSetFolderPath)
1595       Вызывает CreatedChildActor->SetFolderPath(FolderPath)
1599     Если (!MovedActors.IsEmpty())
1601       Объявляет — FString OutGeneratedFolderStr;
1602       Вызывает PCGHelpers::GetGeneratedActorsFolderPath(CreatedChildActor, OutGeneratedFolderStr)
1603       Объявляет — FName GeneratedFolder(*OutGeneratedFolderStr);
1605       Перебор — for (const TSoftObjectPtr<AActor>& MovedActorPtr : MovedActors)
1607         Если (AActor* MovedActor = MovedActorPtr.Get())
1609           Вызывает MovedActor->SetFolderPath(GeneratedFolder)
1616   Если (bDestroyActor)
1618     Вызывает GetWorld()->DestroyActor(CreatedChildActor)
1619     Возвращает false
1623 Возвращает bHasMovedResources
```

<a id="sym-570348"></a>

## UPCGComponent::CleanupLocalImmediate

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1626 · function

```
void UPCGComponent::CleanupLocalImmediate(bool bRemoveComponents,bool bCleanupLocalComponents)
```

AST · строки 1626–1657

```
1628 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1629 Вызывает PCGGeneratedResourcesLogging::LogCleanupLocalImmediate(this, bRemoveComponents, ContainerHelper.GetManagedResourcesCopy())
1631 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
1635 Объявляет — bool bHasUnbounded = true;
1637 Если (Subsystem)
1639   Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
1640   Вызывает ensure(PCGHelpers::GetGenerationGridSizes(GetGraph(), Subsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded))
1644 Вызывает CancelGeneration()
1646 Вызывает ContainerHelper.Cleanup(bRemoveComponents)
1648 Вызывает PostCleanupGraph(bRemoveComponents)
1651 Если (Subsystem && bCleanupLocalComponents && IsPartitioned())
1653   Вызывает Subsystem->CleanupLocalComponentsImmediate(this, bRemoveComponents)
1656 Вызывает PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished(this, ContainerHelper.GetManagedResourcesCopy())
```

<a id="sym-570349"></a>

## UPCGComponent::CreateCleanupTask

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1659 · function

```
FPCGTaskId UPCGComponent::CreateCleanupTask(bool bRemoveComponents,const TArray<FPCGTaskId> & Dependencies)
```

AST · строки 1659–1700

```
1661 Если (GetSubsystem() && GetSubsystem()->IsGraphCacheDebuggingEnabled())
1663   Вызывает UE_LOGF(LogPCG, Log, "[%ls] --- CLEANUP COMPONENT ---", GetOwner() ? *GetOwner()->GetName() : TEXT("MissingComponent"))
1666 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1667 Если ((!bGenerated && ContainerHelper.IsEmpty() && !IsGenerating()) || IsCleaningUp())
1669   Возвращает InvalidPCGTaskId
1672 Вызывает PCGGeneratedResourcesLogging::LogCreateCleanupTask(this, bRemoveComponents)
1675 Объявляет — TArray<FPCGTaskId> AdditionalDependencies;
1676 Объявляет — const TArray<FPCGTaskId>* AllDependencies = &Dependencies;
1678 Если (IsGenerating())
1680   Вызывает AdditionalDependencies.Reserve(Dependencies.Num() + 1)
1681   Вызывает AdditionalDependencies.Append(Dependencies)
1682   Вызывает AdditionalDependencies.Add(CurrentGenerationTask)
1683   Записывает в AllDependencies значение &AdditionalDependencies
1686 Объявляет — TSharedPtr<FPCGManagedResourceContainerHelper::FCleanupTask> ContainerCleanup = ContainerHelper.CreateCleanupTask();
1688 Объявляет — auto AbortCleanup = [ContainerCleanup]() { ContainerCleanup->Abort(); return true; };
1694 Объявляет — auto CleanupTask = [ContainerCleanup, bRemoveComponents]() { return ContainerCleanup->Execute(bRemoveComponents); };
1699 Возвращает GetSubsystem()->ScheduleGeneric(CleanupTask, AbortCleanup, this, *AllDependencies)
```

<a id="sym-570350"></a>

## UPCGComponent::CreateCleanupTask::__anonb22d30b00b02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1689 · function

```
UPCGComponent::CreateCleanupTask::__anonb22d30b00b02()
```

Лямбда AST · строки 1689–1692

```
1688 Захват лямбды — [ContainerCleanup]
1690 Вызывает ContainerCleanup->Abort()
1691 Возвращает true
```

<a id="sym-570351"></a>

## UPCGComponent::CreateCleanupTask::__anonb22d30b00c02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1695 · function

```
UPCGComponent::CreateCleanupTask::__anonb22d30b00c02()
```

Лямбда AST · строки 1695–1697

```
1694 Захват лямбды — [ContainerCleanup, bRemoveComponents]
1696 Возвращает ContainerCleanup->Execute(bRemoveComponents)
```

<a id="sym-570352"></a>

## UPCGComponent::CleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1702 · function

```
void UPCGComponent::CleanupUnusedManagedResources()
```

AST · строки 1702–1706

```
1704 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1705 Вызывает ContainerHelper.CleanupUnusedManagedResources()
```

<a id="sym-570353"></a>

## UPCGComponent::ClearGraphGeneratedOutput

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1708 · function

```
void UPCGComponent::ClearGraphGeneratedOutput(bool bClearLoadedPreviewData)
```

AST с фрагментами · строки 1708–1741

```
1710 Вызывает GeneratedGraphOutput.ClearUsage(EPCGDataUsage::ComponentOutputData)
1712 Ветка препроцессора — #if WITH_EDITOR
1714   Объявляет — auto IsLoadedPreviewData = [this, bClearLoadedPreviewData](const UPCGData* InData) { return !bClearLoadedPreviewData && LoadedPreviewGeneratedGraphOutput.TaggedData.ContainsByPredicate([InData](const FPCGTaggedData & TaggedData) { return TaggedData.Data == InData; }); };
1720 Перебор — for (FPCGTaggedData& GeneratedData : GeneratedGraphOutput.TaggedData)
1722   Если ( GeneratedData.Data && GeneratedData.Data->GetOuter() == this #if WITH_EDITOR && !IsLoadedPreviewData(GeneratedData.Data.Get()) #endif )
1729     Вызывает const_cast<UPCGData*>(GeneratedData.Data.Get())->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
1733 Ветка препроцессора — #if WITH_EDITOR
1734   Если (bClearLoadedPreviewData)
1736     Вызывает LoadedPreviewGeneratedGraphOutput.Reset()
1740 Вызывает GeneratedGraphOutput.Reset()
```

<a id="sym-570354"></a>

## UPCGComponent::ClearGraphGeneratedOutput::__anonb22d30b00d02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1715 · function

```
UPCGComponent::ClearGraphGeneratedOutput::__anonb22d30b00d02(const UPCGData* InData)
```

Лямбда AST · строки 1715–1717

```
1714 Захват лямбды — [this, bClearLoadedPreviewData]
1716 Возвращает !bClearLoadedPreviewData && LoadedPreviewGeneratedGraphOutput.TaggedData.ContainsByPredicate([InData](const FPCGTaggedData & TaggedData) { return TaggedData.Data == InData; })
```

<a id="sym-570355"></a>

## UPCGComponent::ClearGraphGeneratedOutput::__anonb22d30b00d02::__anonb22d30b00e02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1716 · function

```
UPCGComponent::ClearGraphGeneratedOutput::__anonb22d30b00d02::__anonb22d30b00e02(const FPCGTaggedData & TaggedData)
```

Лямбда AST · строки 1716–1716

```
1716 Захват лямбды — [InData]
1716 Возвращает TaggedData.Data == InData
```

<a id="sym-570356"></a>

## UPCGComponent::BeginPlay

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1743 · function

```
void UPCGComponent::BeginPlay()
```

AST · строки 1743–1773

```
1745 Вызывает LLM_SCOPE_BYTAG(PCG)
1746 Вызывает Super::BeginPlay()
1748 Ветка препроцессора — #if WITH_EDITOR
1750   Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
1752     Завершает вызов без значения
1757 Если (GetSubsystem())
1759   Вызывает ensure(!bGenerated || LastGeneratedBounds.IsValid)
1760   Вызывает GetSubsystem()->RegisterOrUpdateExecutionSource(this)
1764 Объявляет — const bool bAlreadyGenerated = bGenerated && !bProceduralInstancesInUse;
1767 Объявляет — UPCGComponent* OriginalComponent = GetOriginalComponent();
1769 Если (OriginalComponent && bActivated && !bAlreadyGenerated && GenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnLoad)
1771   Вызывает GenerateInternal(/*bForce=*/false, PCGHiGenGrid::UninitializedGridSize(), EPCGComponentGenerationTrigger::GenerateOnLoad, {})
```

<a id="sym-570357"></a>

## UPCGComponent::EndPlay

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1775 · function

```
void UPCGComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 1775–1792

```
1782 Если (UPCGSubsystem* Subsystem = GetSubsystem())
1784   Вызывает Subsystem->CancelGeneration(this)
1785   Вызывает Subsystem->UnregisterExecutionSource(this)
1788 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1789 Вызывает ContainerHelper.EndPlay()
1791 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-570358"></a>

## UPCGComponent::OnUnregister

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1794 · function

```
void UPCGComponent::OnUnregister()
```

AST · строки 1794–1859

```
1796 Ветка препроцессора — #if WITH_EDITOR
1797   Если (UPCGSubsystem* Subsystem = GetSubsystem())
1800     Записывает в bUnregisteredThroughLoading значение Subsystem->IsComponentBeingUnloaded(this)
1802     Если (!PCGHelpers::IsRuntimeOrPIE())
1804       Вызывает Subsystem->CancelGeneration(this)
1808     Если (bUnregisteredThroughLoading)
1810       Вызывает Subsystem->UnregisterExecutionSource(this, /*bForce=*/true)
1817   Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
1819   Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1820   Объявляет — UE::TScopeLock ResourcesLock(GeneratedResourcesLock);
1821   Если (ensure(ContainerHelper.AreResourcesAccessible()))
1823     Объявляет — const bool bCleanupPersistentResources = bUnregisteredThroughLoading && PCGComponent::CVarDeletePreviewResourcesWhenUnloading.GetValueOnAnyThread() && CurrentEditingMode == EPCGEditorDirtyMode::Preview;
1825     Перебор — for (UPCGManagedResource* ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock())
1827       Если (ManagedResource)
1830         Объявляет — const bool bReleasePersistent = bCleanupPersistentResources && !ManagedResource->IsMarkedTransientOnLoad() && !ContainerHelper.GetConstLoadedPreviewResourcesNoLock().Contains(ManagedResource);
1834         Если (bReleasePersistent || ManagedResource->ReleaseOnTeardown())
1836           Вызывает ManagedResource->Release(/*bHardRelease=*/true, ActorsToDelete)
1843   Если (!ActorsToDelete.IsEmpty())
1846     Вызывает ::ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakWorld = TWeakObjectPtr<UWorld>(GetWorld()), InActorsToDelete = MoveTemp(ActorsToDelete)]() { LLM_SCOPE_BYTAG(PCG); if (UWorld* World = WeakWorld.Get()) { UPCGActorHelpers::DeleteActors(World, InActorsToDelete.Array()); } })
1858 Вызывает Super::OnUnregister()
```

<a id="sym-570359"></a>

## UPCGComponent::OnUnregister::__anonb22d30b00f02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1847 · function

```
UPCGComponent::OnUnregister::__anonb22d30b00f02()
```

Лямбда AST · строки 1847–1854

```
1846 Захват лямбды — [WeakWorld = TWeakObjectPtr<UWorld>(GetWorld()), InActorsToDelete = MoveTemp(ActorsToDelete)]
1848 Вызывает LLM_SCOPE_BYTAG(PCG)
1850 Если (UWorld* World = WeakWorld.Get())
1852   Вызывает UPCGActorHelpers::DeleteActors(World, InActorsToDelete.Array())
```

<a id="sym-570360"></a>

## UPCGComponent::OnComponentDestroyed

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1861 · function

```
void UPCGComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 1861–1899

```
1863 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComponent::OnComponentDestroyed)
1864 Ветка препроцессора — #if WITH_EDITOR
1868   Если (GraphInstance)
1870     Вызывает GraphInstance->OnGraphChangedDelegate.RemoveAll(this)
1871     Вызывает GraphInstance->TeardownCallbacks()
1877 Если (APCGPartitionActor* PAOwner = Cast<APCGPartitionActor>(GetOwner()))
1879   Вызывает PAOwner->RemoveLocalComponent(this)
1882 Ветка препроцессора — #if WITH_EDITOR
1884   Если (UPCGSubsystem* Subsystem = GetSubsystem())
1886     Если (!PCGHelpers::IsRuntimeOrPIE())
1888       Вызывает Subsystem->UnregisterExecutionSource(this)
1891     Если (IsCreatedByConstructionScript())
1893       Вызывает Subsystem->SetConstructionScriptSourceComponent(this)
1898 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-570361"></a>

## UPCGComponent::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1902 · function

```
void UPCGComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1902–1909

```
1904 Объявляет — UPCGComponent* This = CastChecked<UPCGComponent>(InThis);
1906 Вызывает This->ExecutionInspection.AddReferencedObjects(Collector)
1908 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-570362"></a>

## UPCGComponent::Serialize

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1912 · function

```
void UPCGComponent::Serialize(FArchive & Ar)
```

AST · строки 1912–1969

```
1914 Вызывает LLM_SCOPE_BYTAG(PCG)
1916 Ветка препроцессора — #if WITH_EDITOR
1917   Объявляет — TArray<TObjectPtr<UPCGManagedResource>> GeneratedResourcesCopy;
1918   Объявляет — FPCGDataCollection GeneratedGraphOutputCopy;
1920   Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1921   Если (!Ar.IsLoading() && CurrentEditingMode == EPCGEditorDirtyMode::Preview)
1923     Вызывает ContainerHelper.BeginPreviewSave(GeneratedResourcesCopy)
1925     Записывает в GeneratedGraphOutputCopy значение GeneratedGraphOutput
1926     Записывает в GeneratedGraphOutput значение LoadedPreviewGeneratedGraphOutput
1930   Если (Ar.IsSaving() && (Ar.GetPortFlags() & PPF_DuplicateForPIE))
1932     Вызывает UpdateRuntimeGridDescriptorHash()
1936 Вызывает Ar.UsingCustomVersion(FPCGCustomVersion::GUID)
1938 Вызывает Super::Serialize(Ar)
1940 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1941   Если (!Ar.IsCooking() && !Ar.IsLoadingFromCookedPackage())
1943     Объявляет — int32 DataVersion = FPCGCustomVersion::LatestVersion;
1944     Если (Ar.IsLoading())
1946       Записывает в DataVersion значение Ar.CustomVer(FPCGCustomVersion::GUID)
1948       Если (DataVersion < FPCGCustomVersion::SupportPartitionedComponentsInNonPartitionedLevels)
1950         Записывает в bDisableIsComponentPartitionedOnLoad значение true
1954     Если (DataVersion >= FPCGCustomVersion::DynamicTrackingKeysSerializedInComponent)
1956       Вызывает ChangeTracker.Serialize(Ar)
1962 Ветка препроцессора — #if WITH_EDITOR
1963   Если (!Ar.IsLoading() && CurrentEditingMode == EPCGEditorDirtyMode::Preview)
1965     Вызывает ContainerHelper.EndPreviewSave(GeneratedResourcesCopy)
1966     Записывает в GeneratedGraphOutput значение GeneratedGraphOutputCopy
```

<a id="sym-570363"></a>

## UPCGComponent::PostLoad

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 1971 · function

```
void UPCGComponent::PostLoad()
```

AST с фрагментами · строки 1971–2096

```
1973 Вызывает LLM_SCOPE_BYTAG(PCG)
1974 Вызывает Super::PostLoad()
1976 Ветка препроцессора — #if WITH_EDITOR
1978   Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
1979   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!GeneratedResources_DEPRECATED.IsEmpty())
1982   Вызывает ContainerHelper.SetManagedResources(MoveTemp(GeneratedResources_DEPRECATED))
1984   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Debug resources are transient and will generate null entries on save, clean them up here ContainerHelper.RemoveManagedResourceNoLock(nullptr);
1990   Записывает в bDirtyGenerated значение false
1993   Если (!GetGraph())
1995     Записывает в bGenerated значение false
1997   Иначе
1997     Если (IsTemplate())
2001       Записывает в bGenerated значение false
2002       Вызывает GeneratedGraphOutput.Reset()
2006   Если (bDisableIsComponentPartitionedOnLoad)
2008     Объявляет — const UWorld* World = GetOwner() ? GetOwner()->GetWorld() : nullptr;
2010     Если (IsPartitioned() && !IsManagedByRuntimeGenSystem() && World && World->GetWorldPartition() == nullptr)
2012       Записывает в bIsComponentPartitioned значение false
2015     Записывает в bDisableIsComponentPartitionedOnLoad значение false
2019   Если (GetOwner() && bGenerated && ContainerHelper.IsEmpty())
2021     Объявляет — TArray<UInstancedStaticMeshComponent*> ISMCs;
2022     Вызывает GetOwner()->GetComponents(ISMCs)
2024     Перебор — for (UInstancedStaticMeshComponent* ISMC : ISMCs)
2026       Если (ISMC->ComponentTags.Contains(GetFName()))
2028         Объявляет — UPCGManagedISMComponent* ManagedComponent = NewObject<UPCGManagedISMComponent>(this);
2029         Записывает в ManagedComponent->GeneratedComponent значение ISMC
2030         Вызывает ContainerHelper.AddManagedResourceNoLock(ManagedComponent)
2034     Если (GeneratedActors_DEPRECATED.Num() > 0)
2036       Объявляет — UPCGManagedActors* ManagedActors = NewObject<UPCGManagedActors>(this);
2037       Записывает в ManagedActors->GetMutableGeneratedActors() значение GeneratedActors_DEPRECATED.Array()
2038       Вызывает ContainerHelper.AddManagedResourceNoLock(ManagedActors)
2039       Вызывает GeneratedActors_DEPRECATED.Reset()
2043   Если (Graph_DEPRECATED)
2045     Вызывает GraphInstance->SetGraph(Graph_DEPRECATED)
2046     Записывает в Graph_DEPRECATED значение nullptr
2049   Вызывает GenerationRadii.ApplyDeprecation()
2051   Вызывает SetupCallbacksOnCreation()
2054   Записывает в CurrentEditingMode значение IsManagedByRuntimeGenSystem() ? EPCGEditorDirtyMode::Preview : SerializedEditingMode
2056   Если (CurrentEditingMode == EPCGEditorDirtyMode::Preview)
2059     Если (CurrentEditingMode != SerializedEditingMode)
2061       Записывает в PreviousEditingMode значение SerializedEditingMode
2062       Вызывает ChangeTransientState(CurrentEditingMode)
2065     Записывает в bGenerated значение false
2067   Иначе
2067     Если (CurrentEditingMode == EPCGEditorDirtyMode::LoadAsPreview && !PCGHelpers::IsRuntimeOrPIE() && bGenerated)
2069       Записывает в CurrentEditingMode значение EPCGEditorDirtyMode::Preview
2070       Вызывает MarkResourcesAsTransientOnLoad()
2071       Записывает в LoadedPreviewGeneratedGraphOutput значение GeneratedGraphOutput
2072       Записывает в bDirtyGenerated значение PCGSystemSwitches::CVarDirtyLoadAsPreviewOnLoad.GetValueOnAnyThread()
2078 Если (!IsValid(SchedulingPolicy))
2080   Вызывает RefreshSchedulingPolicy()
2082 Иначе
2086   Вызывает SchedulingPolicy->ClearFlags(RF_Transactional)
2087   Объявляет — const EObjectFlags Flags = GetMaskedFlags(RF_PropagateToSubObjects);
2088   Вызывает SchedulingPolicy->SetFlags(Flags)
2089   Ветка препроцессора — #if WITH_EDITOR
2090     Вызывает SchedulingPolicy->SetShouldDisplayProperties(IsManagedByRuntimeGenSystem())
2095 Записывает в bGeneratedOffline значение bGenerated
```

<a id="sym-570364"></a>

## UPCGComponent::SetupCallbacksOnCreation

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2099 · function

```
void UPCGComponent::SetupCallbacksOnCreation()
```

AST · строки 2099–2110

```
2101 Вызывает UpdateTrackingCache()
2103 Если (GraphInstance)
2107   Вызывает GraphInstance->OnGraphChangedDelegate.RemoveAll(this)
2108   Вызывает GraphInstance->OnGraphChangedDelegate.AddUObject(this, &UPCGComponent::OnGraphChanged)
```

<a id="sym-570365"></a>

## UPCGComponent::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2112 · function

```
bool UPCGComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 2112–2116

```
2115 Возвращает !bIsComponentLocal && Super::CanEditChange(InProperty)
```

<a id="sym-570366"></a>

## UPCGComponent::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2119 · function

```
void UPCGComponent::BeginDestroy()
```

AST · строки 2119–2141

```
2121 Вызывает GeneratedGraphOutput.Reset()
2122 Вызывает PerPinGeneratedOutput.Reset()
2124 Ветка препроцессора — #if WITH_EDITOR
2127   Если (GraphInstance)
2129     Вызывает GraphInstance->OnGraphChangedDelegate.RemoveAll(this)
2134   Если (UPCGSubsystem* PCGSubsystem = GetSubsystem())
2136     Вызывает PCGSubsystem->UnregisterExecutionSource(this, /*bForce=*/true)
2140 Вызывает Super::BeginDestroy()
```

<a id="sym-570367"></a>

## UPCGComponent::IsEditorOnly

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2143 · function

```
bool UPCGComponent::IsEditorOnly() const
```

AST · строки 2143–2153

```
2145 Ветка препроцессора — #if WITH_EDITOR
2146   Если (FPCGModule::IsEditorOnlyGeneration())
2148     Возвращает true
2152 Возвращает Super::IsEditorOnly() || (GraphInstance && GraphInstance->IsEditorOnly())
```

<a id="sym-570368"></a>

## UPCGComponent::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2155 · function

```
bool UPCGComponent::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 2155–2164

```
2157 Если (!Super::NeedsLoadForTargetPlatform(TargetPlatform))
2159   Возвращает false
2162 Объявляет — const UPCGGraph* PCGGraph = GetGraph();
2163 Возвращает !PCGGraph || PCGGraph->NeedsLoadForTargetPlatform(TargetPlatform)
```

<a id="sym-570369"></a>

## UPCGComponent::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2166 · function

```
void UPCGComponent::PostInitProperties()
```

AST · строки 2166–2175

```
2168 Вызывает LLM_SCOPE_BYTAG(PCG)
2170 Ветка препроцессора — #if WITH_EDITOR
2171   Вызывает GraphInstance->OnGraphChangedDelegate.AddUObject(this, &UPCGComponent::OnGraphChanged)
2174 Вызывает Super::PostInitProperties()
```

<a id="sym-570370"></a>

## UPCGComponent::OnRegister

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2177 · function

```
void UPCGComponent::OnRegister()
```

AST · строки 2177–2203

```
2179 Вызывает LLM_SCOPE_BYTAG(PCG)
2180 Вызывает Super::OnRegister()
2182 Ветка препроцессора — #if WITH_EDITOR
2183   Записывает в bUnregisteredThroughLoading значение false
2186   Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
2188     Завершает вызов без значения
2194   Если (!PCGHelpers::IsRuntimeOrPIE() && GetSubsystem())
2196     Если (UWorld* World = GetWorld())
2198       Вызывает ensure(!bGenerated || LastGeneratedBounds.IsValid)
2199       Вызывает GetSubsystem()->RegisterOrUpdateExecutionSource(this, bGenerated)
```

<a id="sym-570371"></a>

## UPCGComponent::GetComponentInstanceData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2205 · function

```
TStructOnScope<FActorComponentInstanceData> UPCGComponent::GetComponentInstanceData() const
```

AST · строки 2205–2209

```
2207 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData = MakeStructOnScope<FActorComponentInstanceData, FPCGComponentInstanceData>(this);
2208 Возвращает InstanceData
```

<a id="sym-570372"></a>

## UPCGComponent::OnGraphChanged

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2211 · function

```
void UPCGComponent::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

Передаёт управление RefreshAfterGraphChanged с аргументами InGraph, ChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 2211–2214

```
2213 Вызывает RefreshAfterGraphChanged(InGraph, ChangeType)
```

<a id="sym-570373"></a>

## UPCGComponent::RefreshAfterGraphChanged

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2216 · function

```
void UPCGComponent::RefreshAfterGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 2216–2287

```
2218 Если (InGraph != GraphInstance)
2220   Завершает вызов без значения
2223 Объявляет — const bool bIsTrivial = (ChangeType & ~(EPCGChangeType::Cosmetic | EPCGChangeType::GraphCustomization)) == EPCGChangeType::None;
2224 Если (bIsTrivial)
2227   Завершает вызов без значения
2230 Объявляет — const bool bHasGraph = (InGraph && InGraph->GetGraph());
2232 Объявляет — const bool bIsStructural = ((ChangeType & (EPCGChangeType::Edge | EPCGChangeType::Structural)) != EPCGChangeType::None);
2233 Объявляет — const bool bDirtyInputs = bIsStructural || ((ChangeType & EPCGChangeType::Input) != EPCGChangeType::None);
2235 Ветка препроцессора — #if WITH_EDITOR
2237   Если (!PCGHelpers::IsRuntimeOrPIE())
2239     Если (UPCGSubsystem* Subsystem = GetSubsystem())
2242       Объявляет — TArray<FPCGSelectionKey> ChangedKeys;
2243       Если (UpdateTrackingCache(&ChangedKeys))
2245         Вызывает Subsystem->UpdateTracking(this, &ChangedKeys)
2249     Вызывает DirtyGenerated(bDirtyInputs ? (EPCGComponentDirtyFlag::Actor | EPCGComponentDirtyFlag::Landscape) : EPCGComponentDirtyFlag::None)
2252     Если (bHasGraph || IsManagedByRuntimeGenSystem())
2254       Вызывает Refresh(ChangeType)
2256     Иначе
2259       Вызывает CleanupLocal(/*bRemoveComponents=*/true)
2262     Вызывает ExecutionState.GetInspection().ClearInspectionData()
2264     Завершает вызов без значения
2268 Если (IsManagedByRuntimeGenSystem())
2270   Если (UPCGSubsystem* Subsystem = GetSubsystem())
2272     Вызывает Subsystem->RefreshRuntimeGenExecutionSource(this, ChangeType)
2275 Иначе
2278   Если (bHasGraph && bGenerated)
2280     Вызывает GenerateLocal(/*bForce=*/true)
2282   Иначе
2282     Если (!bHasGraph)
2284       Вызывает CleanupLocal(/*bRemoveComponents=*/true)
```

<a id="sym-570374"></a>

## UPCGComponent::PreEditChange

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2290 · function

```
void UPCGComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 2290–2326

```
2292 Вызывает Super::PreEditChange(PropertyAboutToChange)
2294 Если (!PropertyAboutToChange)
2296   Завершает вызов без значения
2299 Объявляет — const FName PropName = PropertyAboutToChange->GetFName();
2301 Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, GenerationTrigger))
2303   Если (IsManagedByRuntimeGenSystem())
2305     Если (UPCGSubsystem* Subsystem = GetSubsystem())
2308       Вызывает Subsystem->RefreshRuntimeGenExecutionSource(this, EPCGChangeType::GenerationGrid)
2312     Вызывает SetEditingMode(PreviousEditingMode, SerializedEditingMode)
2315 Иначе
2315   Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, bIsComponentPartitioned))
2317     Если (IsManagedByRuntimeGenSystem())
2319       Если (UPCGSubsystem* Subsystem = GetSubsystem())
2322         Вызывает Subsystem->RefreshRuntimeGenExecutionSource(this, EPCGChangeType::GenerationGrid)
```

<a id="sym-570375"></a>

## UPCGComponent::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2328 · function

```
void UPCGComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2328–2486

```
2330 Вызывает LLM_SCOPE_BYTAG(PCG)
2332 Если (!PropertyChangedEvent.Property || !IsValidChecked(this))
2334   Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2335   Завершает вызов без значения
2338 Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
2340 Объявляет — bool bTransientPropertyChangedThatDoesNotRequireARefresh = false;
2345 Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, CurrentEditingMode))
2348   Вызывает SetEditingMode(CurrentEditingMode, CurrentEditingMode)
2349   Вызывает ChangeTransientState(CurrentEditingMode)
2350   Записывает в bTransientPropertyChangedThatDoesNotRequireARefresh значение true
2353 Объявляет — bool bWasDirtyGenerated = bDirtyGenerated;
2354 Записывает в bDirtyGenerated значение true
2356 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2359 Если (!IsValidChecked(this))
2361   Завершает вызов без значения
2365 Записывает в bDirtyGenerated значение bWasDirtyGenerated
2367 Объявляет — const FName MemberName = PropertyChangedEvent.MemberProperty->GetFName();
2369 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPCGComponent, bOverrideGenerationRadii))
2372   Завершает вызов без значения
2374 Иначе
2374   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPCGComponent, GenerationRadii))
2377     Вызывает GenerationRadii.ComputeHash()
2378     Завершает вызов без значения
2383 Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, bIsComponentPartitioned))
2385   Если (CanPartition())
2390     Объявляет — bool bIsNowPartitioned = bIsComponentPartitioned;
2391     Записывает в bIsComponentPartitioned значение !bIsComponentPartitioned
2394     Объявляет — bool bWasGenerated = bGenerated;
2395     Вызывает SetIsPartitioned(bIsNowPartitioned)
2400     Если (bWasGenerated && bActivated)
2402       Если (UPCGSubsystem* Subsystem = GetSubsystem())
2404         Вызывает Subsystem->ScheduleGeneric([this]() { GenerateLocal(/*bForce=*/false); return true; }, this, {})
2413 Иначе
2413   Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, GraphInstance))
2417   Иначе
2417     Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, InputType))
2419       Если (UPCGSubsystem* Subsystem = GetSubsystem())
2421         Объявляет — TArray<FPCGSelectionKey> ChangedKeys;
2422         Если (UpdateTrackingCache(&ChangedKeys))
2424           Вызывает Subsystem->UpdateTracking(this, &ChangedKeys)
2428       Вызывает DirtyGenerated(EPCGComponentDirtyFlag::Input)
2429       Вызывает Refresh()
2431     Иначе
2431       Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, bParseActorComponents))
2433         Вызывает DirtyGenerated(EPCGComponentDirtyFlag::Input)
2434         Вызывает Refresh()
2436       Иначе
2436         Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, Seed))
2438           Вызывает DirtyGenerated()
2439           Вызывает Refresh()
2441         Иначе
2441           Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, TrackingPriority))
2443             Записывает в TrackingPriority значение PCGComponent::RoundTrackingPriority(TrackingPriority)
2445             Вызывает DirtyGenerated()
2446             Вызывает Refresh()
2448           Иначе
2448             Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, SchedulingPolicyClass))
2451               Вызывает RefreshSchedulingPolicy()
2453             Иначе
2453               Если (PropName == GET_MEMBER_NAME_CHECKED(UPCGComponent, GenerationTrigger))
2456                 Если (!SchedulingPolicy)
2458                   Вызывает RefreshSchedulingPolicy()
2460                 Иначе
2463                   Вызывает SchedulingPolicy->SetShouldDisplayProperties(IsManagedByRuntimeGenSystem())
2466                 Если (IsManagedByRuntimeGenSystem())
2469                   Вызывает CleanupLocalImmediate(/*bRemoveComponents=*/true, /*bCleanupLocalComponents=*/true)
2471                   Записывает в PreviousEditingMode значение CurrentEditingMode
2473                   Вызывает SetEditingMode(/*InEditingMode=*/EPCGEditorDirtyMode::Preview, SerializedEditingMode)
2474                   Вызывает ChangeTransientState(CurrentEditingMode)
2476                 Иначе
2478                   Вызывает Refresh()
2482               Иначе
2482                 Если (!bTransientPropertyChangedThatDoesNotRequireARefresh)
2484                   Вызывает Refresh()
```

<a id="sym-570376"></a>

## UPCGComponent::PostEditChangeProperty::__anonb22d30b01002

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2405 · function

```
UPCGComponent::PostEditChangeProperty::__anonb22d30b01002()
```

Лямбда AST · строки 2405–2408

```
2404 Захват лямбды — [this]
2406 Вызывает GenerateLocal(/*bForce=*/false)
2407 Возвращает true
```

<a id="sym-570377"></a>

## UPCGComponent::PostEditChangeProperty::__anonb22d30b01102

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2408 · function

```
UPCGComponent::PostEditChangeProperty::__anonb22d30b01102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-570377)

<a id="sym-570378"></a>

## UPCGComponent::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2488 · function

```
void UPCGComponent::PostEditImport()
```

AST · строки 2488–2494

```
2490 Вызывает LLM_SCOPE_BYTAG(PCG)
2491 Вызывает Super::PostEditImport()
2493 Вызывает SetupCallbacksOnCreation()
```

<a id="sym-570379"></a>

## UPCGComponent::PreSave

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2496 · function

```
void UPCGComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 2496–2505

```
2498 Вызывает Super::PreSave(ObjectSaveContext)
2501 Если (!ObjectSaveContext.IsCooking())
2503   Вызывает UpdateRuntimeGridDescriptorHash()
```

<a id="sym-570380"></a>

## UPCGComponent::UpdateRuntimeGridDescriptorHash

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2507 · function

```
void UPCGComponent::UpdateRuntimeGridDescriptorHash()
```

AST · строки 2507–2515

```
2510 Если (!IsTemplate() && GetOwner() && !GetOwner()->IsA<APCGPartitionActor>())
2512   Объявляет — FPCGGridDescriptor GridDescriptor = GetGridDescriptorInternal(0, /*bRuntimeHashUpdate=*/true);
2513   Записывает в RuntimeGridDescriptorHash значение GridDescriptor.GetRuntimeHash()
```

<a id="sym-570381"></a>

## UPCGComponent::Modify

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2517 · function

```
bool UPCGComponent::Modify(const bool bAlwaysMarkDirty)
```

AST · строки 2517–2526

```
2519 Объявляет — const bool bResult = Super::Modify(bAlwaysMarkDirty);
2523 Вызывает SaveToTransactionBuffer(this, /*bMarkDirty=*/false)
2525 Возвращает bResult
```

<a id="sym-570382"></a>

## UPCGComponent::FactoryTransactionAnnotation

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2528 · function

```
TSharedPtr<ITransactionObjectAnnotation> UPCGComponent::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

AST · строки 2528–2531

```
2530 Возвращает InCreationMode == ETransactionAnnotationCreationMode::DefaultInstance ? PCG::Transaction::CreateAnnotation() : PCG::Transaction::CreateAnnotation(*this)
```

<a id="sym-570383"></a>

## UPCGComponent::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2533 · function

```
void UPCGComponent::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 2533–2539

```
2535 Вызывает PCG::Transaction::RestoreFromAnnotation(*this, TransactionAnnotation)
2538 Вызывает UPCGComponent::PostEditUndo()
```

<a id="sym-570384"></a>

## UPCGComponent::PreEditUndo

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2541 · function

```
void UPCGComponent::PreEditUndo()
```

AST · строки 2541–2569

```
2543 Вызывает Super::PreEditUndo()
2547 Записывает в LastGeneratedBoundsPriorToUndo значение LastGeneratedBounds
2551 Записывает в LastEditingModePriorToUndo значение CurrentEditingMode
2553 Если (IsManagedByRuntimeGenSystem())
2556   Если (UPCGSubsystem* Subsystem = GetSubsystem())
2558     Вызывает Subsystem->RefreshRuntimeGenExecutionSource(this, EPCGChangeType::GenerationGrid)
2562 Если (bGenerated)
2565   Вызывает CleanupLocalImmediate(/*bRemoveComponents=*/true)
2567   Записывает в bGenerated значение true
```

<a id="sym-570385"></a>

## UPCGComponent::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2571 · function

```
void UPCGComponent::PostEditUndo()
```

AST · строки 2571–2600

```
2573 Записывает в LastGeneratedBounds значение LastGeneratedBoundsPriorToUndo
2576 Если (LastEditingModePriorToUndo != CurrentEditingMode)
2578   Вызывает ChangeTransientState(CurrentEditingMode)
2579   Записывает в LastEditingModePriorToUndo значение CurrentEditingMode
2582 Вызывает UpdateTrackingCache()
2583 Вызывает DirtyGenerated(EPCGComponentDirtyFlag::All)
2585 Если (UPCGSubsystem* Subsystem = GetSubsystem())
2587   Вызывает Subsystem->UpdateTracking(this)
2590 Если (bGenerated)
2596   Вызывает Refresh(EPCGChangeType::Structural | EPCGChangeType::GenerationGrid, /*bCancelExistingRefresh=*/true)
2599 Вызывает Super::PostEditUndo()
```

<a id="sym-570386"></a>

## UPCGComponent::UpdateTrackingCache

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2602 · function

```
bool UPCGComponent::UpdateTrackingCache(TArray<FPCGSelectionKey> * OptionalChangedKeys)
```

AST с фрагментами · строки 2602–2649

```
2606 Если (!GetOwner() || IsLocalComponent())
2608   Возвращает false
2612 Объявляет — FPCGSelectionKeyToSettingsMap NewTrackedKeysToSettings;
2614 Объявляет — const int32 PreviousKeyCount = ChangeTracker.StaticallyTrackedKeysToSettings.Num();
2616 Объявляет — bool bHasChanged = false;
2618 Если (UPCGGraph* PCGGraph = GetGraph())
2621   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2630   Записывает в bHasChanged значение PCGGraph->UpdateTrackedSelectionKeys(ChangeTracker.StaticallyTrackedKeysToSettings, NewTrackedKeysToSettings, OptionalChangedKeys)
2632 Иначе
2635   Записывает в bHasChanged значение ChangeTracker.StaticallyTrackedKeysToSettings.Num() > 0
2636   Если (OptionalChangedKeys)
2638     Вызывает OptionalChangedKeys->Reserve(ChangeTracker.StaticallyTrackedKeysToSettings.Num())
2639     Перебор — for (const TPair<FPCGSelectionKey, TArray<FPCGSettingsAndCulling>>& It : ChangeTracker.StaticallyTrackedKeysToSettings)
2641       Вызывает OptionalChangedKeys->Add(It.Key)
2646 Записывает в ChangeTracker.StaticallyTrackedKeysToSettings значение MoveTemp(NewTrackedKeysToSettings)
2648 Возвращает bHasChanged
```

<a id="sym-570387"></a>

## UPCGComponent::DirtyGenerated

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2651 · function

```
void UPCGComponent::DirtyGenerated(EPCGComponentDirtyFlag DirtyFlag,const bool bDispatchToLocalComponents)
```

AST · строки 2651–2702

```
2653 Если (GetSubsystem() && GetSubsystem()->IsGraphCacheDebuggingEnabled())
2655   Вызывает UE_LOGF(LogPCG, Log, "[%ls] --- DIRTY GENERATED ---", *GetOwner()->GetName())
2658 Записывает в bDirtyGenerated значение true
2661 Если (!!(DirtyFlag & EPCGComponentDirtyFlag::Actor))
2663   Записывает в CachedActorData значение nullptr
2665   Записывает в CachedLandscapeData значение nullptr
2666   Записывает в CachedLandscapeHeightData значение nullptr
2667   Записывает в CachedInputData значение nullptr
2668   Записывает в CachedPCGData значение nullptr
2671 Если (!!(DirtyFlag & EPCGComponentDirtyFlag::Landscape))
2673   Записывает в CachedLandscapeData значение nullptr
2674   Записывает в CachedLandscapeHeightData значение nullptr
2675   Если (InputType == EPCGComponentInput::Landscape)
2677     Записывает в CachedInputData значение nullptr
2678     Записывает в CachedPCGData значение nullptr
2682 Если (!!(DirtyFlag & EPCGComponentDirtyFlag::Input))
2684   Записывает в CachedInputData значение nullptr
2685   Записывает в CachedPCGData значение nullptr
2688 Если (!!(DirtyFlag & EPCGComponentDirtyFlag::Data))
2690   Записывает в CachedPCGData значение nullptr
2695 Если (bActivated && IsPartitioned() && bDispatchToLocalComponents)
2697   Если (GetSubsystem())
2699     Вызывает GetSubsystem()->DirtyGraph(this, LastGeneratedBounds, DirtyFlag)
```

<a id="sym-570388"></a>

## UPCGComponent::ResetLastGeneratedBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2704 · function

```
void UPCGComponent::ResetLastGeneratedBounds()
```

AST · строки 2704–2707

```
2706 Записывает в LastGeneratedBounds значение FBox(EForceInit::ForceInit)
```

<a id="sym-570389"></a>

## UPCGComponent::IsInspecting

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2710 · function

```
bool UPCGComponent::IsInspecting() const
```

Возвращает результат ExecutionInspection.IsInspecting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2710–2713

```
2712 Возвращает ExecutionInspection.IsInspecting()
```

<a id="sym-570390"></a>

## UPCGComponent::EnableInspection

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2716 · function

```
void UPCGComponent::EnableInspection()
```

Передаёт управление ExecutionInspection.EnableInspection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2716–2719

```
2718 Вызывает ExecutionInspection.EnableInspection()
```

<a id="sym-570391"></a>

## UPCGComponent::DisableInspection

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2722 · function

```
void UPCGComponent::DisableInspection()
```

Передаёт управление ExecutionInspection.DisableInspection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2722–2725

```
2724 Вызывает ExecutionInspection.DisableInspection()
```

<a id="sym-570392"></a>

## UPCGComponent::NotifyNodeExecuted

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2728 · function

```
void UPCGComponent::NotifyNodeExecuted(const UPCGNode * InNode,const FPCGStack * InStack,const PCGUtils::FCallTime * InTimer,bool bNodeUsedCache)
```

Передаёт управление ExecutionInspection.NotifyNodeExecuted с аргументами InNode, InStack, InTimer, bNodeUsedCache. Сам вызов записан как отдельная инструкция.

AST · строки 2728–2731

```
2730 Вызывает ExecutionInspection.NotifyNodeExecuted(InNode, InStack, InTimer, bNodeUsedCache)
```

<a id="sym-570393"></a>

## UPCGComponent::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2735 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TMap<TObjectKey<const UPCGNode>,TSet<UPCGComponent::NodeExecutedNotificationData>> UPCGComponent::GetExecutedNodeStacks() const
```

AST · строки 2735–2749

```
2737 Объявляет — TMap<TObjectKey<const UPCGNode>, TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>> ExecutedNodeStacks = ExecutionInspection.GetExecutedNodeStacks();
2738 Объявляет — TMap<TObjectKey<const UPCGNode>, TSet<UPCGComponent::NodeExecutedNotificationData>> DeprecatedExecutedNodeStacks;
2739 Перебор — for(auto& Pair : ExecutedNodeStacks)
2741   Объявляет — TSet<UPCGComponent::NodeExecutedNotificationData>& DeprecatedNotifications = DeprecatedExecutedNodeStacks.Add(Pair.Key);
2742   Вызывает Algo::Transform(Pair.Value, DeprecatedNotifications, [](const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& Notification) { return UPCGComponent::NodeExecutedNotificationData(Notification.Stack, Notification.Timer); })
2748 Возвращает DeprecatedExecutedNodeStacks
```

<a id="sym-570394"></a>

## UPCGComponent::GetExecutedNodeStacks::__anonb22d30b01202

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2743 · function

```
UPCGComponent::GetExecutedNodeStacks::__anonb22d30b01202(const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& Notification)
```

Лямбда AST · строки 2743–2745

```
2742 Захват лямбды — []
2744 Возвращает UPCGComponent::NodeExecutedNotificationData(Notification.Stack, Notification.Timer)
```

<a id="sym-570395"></a>

## UPCGComponent::GetNodeInactivePinMask

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2753 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint64 UPCGComponent::GetNodeInactivePinMask(const UPCGNode * InNode,const FPCGStack & Stack) const
```

Возвращает результат ExecutionInspection.GetNodeInactivePinMask с аргументами InNode, Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2753–2756

```
2755 Возвращает ExecutionInspection.GetNodeInactivePinMask(InNode, Stack)
```

<a id="sym-570396"></a>

## UPCGComponent::NotifyNodeDynamicInactivePins

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2759 · function

```
void UPCGComponent::NotifyNodeDynamicInactivePins(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactivePinBitmask) const
```

Передаёт управление ExecutionInspection.NotifyNodeDynamicInactivePins с аргументами InNode, InStack, InactivePinBitmask. Сам вызов записан как отдельная инструкция.

AST · строки 2759–2762

```
2761 Вызывает ExecutionInspection.NotifyNodeDynamicInactivePins(InNode, InStack, InactivePinBitmask)
```

<a id="sym-570397"></a>

## UPCGComponent::WasNodeExecuted

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2765 · function

```
bool UPCGComponent::WasNodeExecuted(const UPCGNode * InNode,const FPCGStack & Stack) const
```

Возвращает результат ExecutionInspection.WasNodeExecuted с аргументами InNode, Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2765–2768

```
2767 Возвращает ExecutionInspection.WasNodeExecuted(InNode, Stack)
```

<a id="sym-570398"></a>

## UPCGComponent::StoreInspectionData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2771 · function

```
void UPCGComponent::StoreInspectionData(const FPCGStack * InStack,const UPCGNode * InNode,const PCGUtils::FCallTime * InTimer,const FPCGDataCollection & InInputData,const FPCGDataCollection & InOutputData,bool bUsedCache)
```

Передаёт управление ExecutionInspection.StoreInspectionData с аргументами InStack, InNode, InTimer, InInputData, InOutputData, bUsedCache. Сам вызов записан как отдельная инструкция.

AST · строки 2771–2774

```
2773 Вызывает ExecutionInspection.StoreInspectionData(InStack, InNode, InTimer, InInputData, InOutputData, bUsedCache)
```

<a id="sym-570399"></a>

## UPCGComponent::GetInspectionData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2777 · function

```
const FPCGDataCollection * UPCGComponent::GetInspectionData(const FPCGStack & InStack) const
```

AST с фрагментами · строки 2777–2782

```
2779 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ExecutionInspection.GetInspectionData(InStack);
2781 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-570400"></a>

## UPCGComponent::ClearInspectionData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2785 · function

```
void UPCGComponent::ClearInspectionData(bool bClearPerNodeExecutionData)
```

Передаёт управление ExecutionInspection.ClearInspectionData с аргументами bClearPerNodeExecutionData. Сам вызов записан как отдельная инструкция.

AST · строки 2785–2788

```
2787 Вызывает ExecutionInspection.ClearInspectionData(bClearPerNodeExecutionData)
```

<a id="sym-570401"></a>

## UPCGComponent::HasNodeProducedData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2791 · function

```
bool UPCGComponent::HasNodeProducedData(const UPCGNode * InNode,const FPCGStack & Stack) const
```

Возвращает результат ExecutionInspection.HasNodeProducedData с аргументами InNode, Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2791–2794

```
2793 Возвращает ExecutionInspection.HasNodeProducedData(InNode, Stack)
```

<a id="sym-570402"></a>

## UPCGComponent::Refresh

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2796 · function

```
void UPCGComponent::Refresh(EPCGChangeType ChangeType,bool bCancelExistingRefresh)
```

AST · строки 2796–2868

```
2799 Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
2801   Завершает вызов без значения
2805 Если (IsManagedByRuntimeGenSystem())
2807   Если (UPCGSubsystem* Subsystem = GetSubsystem())
2809     Вызывает Subsystem->RefreshRuntimeGenExecutionSource(this, ChangeType)
2812   Завершает вызов без значения
2819 Если (!bRegenerateInEditor && bActivated)
2823   Если (UPCGSubsystem* Subsystem = GetSubsystem())
2825     Вызывает Subsystem->RegisterOrUpdateExecutionSource(this, bGenerated)
2828   Завершает вызов без значения
2832 Если (PCGSystemSwitches::CVarGlobalDisableRefresh.GetValueOnAnyThread() || IsRunningCommandlet())
2834   Завершает вызов без значения
2838 Если (UPCGSubsystem* Subsystem = GetSubsystem())
2842   Объявляет — const bool bGenerationWasInProgress = IsGenerationInProgress();
2843   Объявляет — const bool bStructural = !!(ChangeType & EPCGChangeType::Structural);
2844   Объявляет — bool bNeedToCancelCurrentTasks = (CurrentGenerationTask != InvalidPCGTaskId && (bStructural || bGenerationWasInProgress));
2847   Если (bCancelExistingRefresh && CurrentRefreshTask != InvalidPCGTaskId)
2849     Записывает в bNeedToCancelCurrentTasks значение true
2851     Записывает в CurrentRefreshTask значение InvalidPCGTaskId
2854   Объявляет — const bool bScheduleRefresh = CurrentRefreshTask == InvalidPCGTaskId && CurrentCleanupTask == InvalidPCGTaskId;
2856   Если (bNeedToCancelCurrentTasks)
2858     Вызывает Subsystem->CancelGeneration(this, /*bCleanupManagedResources=*/!bScheduleRefresh)
2863   Если (bScheduleRefresh)
2865     Записывает в CurrentRefreshTask значение Subsystem->ScheduleRefresh(this, bGenerationWasInProgress)
```

<a id="sym-570403"></a>

## UPCGComponent::StartGenerationInProgress

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2870 · function

```
void UPCGComponent::StartGenerationInProgress()
```

AST · строки 2870–2884

```
2875 Записывает в bGenerationInProgress значение true
2877 Если (IsLocalComponent())
2879   Если (UPCGComponent* OriginalComponent = CastChecked<APCGPartitionActor>(GetOwner())->GetOriginalComponent(this))
2881     Записывает в OriginalComponent->bGenerationInProgress значение true
```

<a id="sym-570404"></a>

## UPCGComponent::StopGenerationInProgress

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2886 · function

```
void UPCGComponent::StopGenerationInProgress()
```

Выполняет присваивание bGenerationInProgress из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2886–2889

```
2888 Записывает в bGenerationInProgress значение false
```

<a id="sym-570405"></a>

## UPCGComponent::IsGenerationInProgress

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2891 · function

```
bool UPCGComponent::IsGenerationInProgress()
```

AST · строки 2891–2894

```
2893 Возвращает bGenerationInProgress
```

<a id="sym-570406"></a>

## UPCGComponent::ShouldGenerateBPPCGAddedToWorld

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2896 · function

```
bool UPCGComponent::ShouldGenerateBPPCGAddedToWorld() const
```

AST · строки 2896–2915

```
2898 Если (PCGHelpers::IsRuntimeOrPIE())
2900   Возвращает false
2902 Иначе
2905   Если (const UPCGEngineSettings* Settings = GetDefault<UPCGEngineSettings>())
2907     Возвращает Settings->bGenerateOnDrop && bForceGenerateOnBPAddedToWorld && (GenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnLoad || (GenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnDemand && bGenerateOnDropWhenTriggerOnDemand))
2910   Иначе
2912     Возвращает false
```

<a id="sym-570407"></a>

## UPCGComponent::IsObjectTracked

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2918 · function

```
bool UPCGComponent::IsObjectTracked(const UObject * InObject,bool & bOutIsCulled) const
```

AST с фрагментами · строки 2918–2964

```
2920 Вызывает check(InObject)
2922 Если (!GetOwner())
2924   Возвращает false
2929 Если (GetOwner() == InObject)
2931   Записывает в bOutIsCulled значение false
2932   Возвращает true
2936 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If we track the landscape using legacy methods and it is a landscape, it should be tracked as culled if (InObject && InObject->IsA<ALandscapeProxy>() && ShouldTrackLandscape())
2940 Записывает в bOutIsCulled значение true
2941 Возвращает true
2943 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FPCGSelectionKey ObjectKey = FPCGSelectionKey::CreateFromObjectPtr(InObject);
2947 Объявляет — auto CheckMap = [this, &ObjectKey, &bOutIsCulled](const FPCGSelectionKeyToSettingsMap& InMap) -> bool { for (const auto& It : InMap) { bool bFound = It.Key.IsMatching(ObjectKey, this); if (bFound) { bOutIsCulled = PCGSettings::IsKeyCulled(It.Value); return true; } } return false; };
2963 Возвращает CheckMap(ChangeTracker.StaticallyTrackedKeysToSettings) || CheckMap(ChangeTracker.DynamicallyTrackedKeysToSettings)
```

<a id="sym-570408"></a>

## UPCGComponent::IsObjectTracked::__anonb22d30b01302

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2948 · function

```
bool UPCGComponent::IsObjectTracked::__anonb22d30b01302(const FPCGSelectionKeyToSettingsMap& InMap)
```

Лямбда AST · строки 2948–2961

```
2947 Захват лямбды — [this, &ObjectKey, &bOutIsCulled]
2949 Перебор — for (const auto& It : InMap)
2951   Объявляет — bool bFound = It.Key.IsMatching(ObjectKey, this);
2953   Если (bFound)
2955     Записывает в bOutIsCulled значение PCGSettings::IsKeyCulled(It.Value)
2956     Возвращает true
2960 Возвращает false
```

<a id="sym-570409"></a>

## UPCGComponent::OnRefresh

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 2966 · function

```
void UPCGComponent::OnRefresh(bool bForceRefresh)
```

AST · строки 2966–3011

```
2968 Вызывает check(!IsManagedByRuntimeGenSystem())
2971 Записывает в CurrentRefreshTask значение InvalidPCGTaskId
2975 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
2976 Объявляет — const bool bWasGenerated = bGenerated;
2977 Объявляет — const bool bWasGeneratedOrGenerating = bWasGenerated || bForceRefresh || IsGenerating();
2979 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
2982 Если (IsPartitioned() && !ContainerHelper.IsEmpty())
2984   Вызывает CleanupLocalImmediate(/*bRemoveComponents=*/true)
2987 Если (Subsystem)
2989   Вызывает Subsystem->RegisterOrUpdateExecutionSource(this, /*bDoActorMapping=*/ bWasGeneratedOrGenerating)
2994 Если (!bActivated)
2996   Вызывает CleanupLocalImmediate(/*bRemoveComponents=*/true, /*bCleanupLocalComponents=*/true)
2998   Записывает в bGenerated значение bWasGenerated
3000   Записывает в bDirtyGenerated значение bWasGenerated
3002 Иначе
3006   Если ((bWasGeneratedOrGenerating || ShouldGenerateBPPCGAddedToWorld()) && !IsLocalComponent() && (!bGenerated || bRegenerateInEditor))
3008     Вызывает GenerateLocal(/*bForce=*/false)
```

<a id="sym-570410"></a>

## UPCGComponent::GetPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3024 · function

```
UPCGData * UPCGComponent::GetPCGData() const
```

AST · строки 3024–3036

```
3027 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::PCGData, [this]() { if (!CachedPCGData) { CachedPCGData = CreatePCGData(); } return CachedPCGData; }, /*bValidateWritable=*/false)
```

<a id="sym-570411"></a>

## UPCGComponent::GetPCGData::__anonb22d30b01402

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3029 · function

```
UPCGComponent::GetPCGData::__anonb22d30b01402()
```

Лямбда AST · строки 3029–3035

```
3028 Захват лямбды — [this]
3030 Если (!CachedPCGData)
3032   Записывает в CachedPCGData значение CreatePCGData()
3034 Возвращает CachedPCGData
```

<a id="sym-570412"></a>

## UPCGComponent::GetInputPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3038 · function

```
UPCGData * UPCGComponent::GetInputPCGData() const
```

AST · строки 3038–3050

```
3041 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::InputData, [this]() { if (!CachedInputData) { CachedInputData = CreateInputPCGData(); } return CachedInputData; }, /*bValidateWritable=*/false)
```

<a id="sym-570413"></a>

## UPCGComponent::GetInputPCGData::__anonb22d30b01502

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3043 · function

```
UPCGComponent::GetInputPCGData::__anonb22d30b01502()
```

Лямбда AST · строки 3043–3049

```
3042 Захват лямбды — [this]
3044 Если (!CachedInputData)
3046   Записывает в CachedInputData значение CreateInputPCGData()
3048 Возвращает CachedInputData
```

<a id="sym-570414"></a>

## UPCGComponent::GetActorPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3052 · function

```
UPCGData * UPCGComponent::GetActorPCGData() const
```

AST · строки 3052–3063

```
3054 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::SelfData, [this]() { if (!CachedActorData || IsLandscapeCachedDataDirty(CachedActorData)) { CachedActorData = CreateActorPCGData(); } return CachedActorData; })
```

<a id="sym-570415"></a>

## UPCGComponent::GetActorPCGData::__anonb22d30b01602

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3056 · function

```
UPCGComponent::GetActorPCGData::__anonb22d30b01602()
```

Лямбда AST · строки 3056–3062

```
3055 Захват лямбды — [this]
3057 Если (!CachedActorData || IsLandscapeCachedDataDirty(CachedActorData))
3059   Записывает в CachedActorData значение CreateActorPCGData()
3061 Возвращает CachedActorData
```

<a id="sym-570416"></a>

## UPCGComponent::GetLandscapePCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3065 · function

```
UPCGData * UPCGComponent::GetLandscapePCGData() const
```

AST · строки 3065–3077

```
3068 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::LandscapeData, [this]() { if (!CachedLandscapeData || IsLandscapeCachedDataDirty(CachedLandscapeData)) { CachedLandscapeData = CreateLandscapePCGData(/*bHeightOnly=*/false); } return CachedLandscapeData; }, /*bValidateWritable=*/false)
```

<a id="sym-570417"></a>

## UPCGComponent::GetLandscapePCGData::__anonb22d30b01702

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3070 · function

```
UPCGComponent::GetLandscapePCGData::__anonb22d30b01702()
```

Лямбда AST · строки 3070–3076

```
3069 Захват лямбды — [this]
3071 Если (!CachedLandscapeData || IsLandscapeCachedDataDirty(CachedLandscapeData))
3073   Записывает в CachedLandscapeData значение CreateLandscapePCGData(/*bHeightOnly=*/false)
3075 Возвращает CachedLandscapeData
```

<a id="sym-570418"></a>

## UPCGComponent::GetLandscapeHeightPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3079 · function

```
UPCGData * UPCGComponent::GetLandscapeHeightPCGData() const
```

AST · строки 3079–3091

```
3082 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::LandscapeHeightData, [this]() { if (!CachedLandscapeHeightData || IsLandscapeCachedDataDirty(CachedLandscapeHeightData)) { CachedLandscapeHeightData = CreateLandscapePCGData(/*bHeightOnly=*/true); } return CachedLandscapeHeightData; }, /*bValidateWritable=*/false)
```

<a id="sym-570419"></a>

## UPCGComponent::GetLandscapeHeightPCGData::__anonb22d30b01802

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3084 · function

```
UPCGComponent::GetLandscapeHeightPCGData::__anonb22d30b01802()
```

Лямбда AST · строки 3084–3090

```
3083 Захват лямбды — [this]
3085 Если (!CachedLandscapeHeightData || IsLandscapeCachedDataDirty(CachedLandscapeHeightData))
3087   Записывает в CachedLandscapeHeightData значение CreateLandscapePCGData(/*bHeightOnly=*/true)
3089 Возвращает CachedLandscapeHeightData
```

<a id="sym-570420"></a>

## UPCGComponent::GetOriginalActorPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3093 · function

```
UPCGData * UPCGComponent::GetOriginalActorPCGData() const
```

AST · строки 3093–3117

```
3095 Объявляет — APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(GetOwner());
3096 Если (!PartitionActor)
3098   Возвращает GetActorPCGData()
3102 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::OriginalSelfData, [this, PartitionActor]() { UPCGData* Data = nullptr; if (UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this)) { Data = OriginalComponent->GetActorPCGData(); if (!Data) { PCG_EXECUTION_CACHE_VALIDATION_CHECK(this); Data = OriginalComponent->CreateActorPCGData(); } } return Data; }, /*bValidateWritable=*/false)
```

<a id="sym-570421"></a>

## UPCGComponent::GetOriginalActorPCGData::__anonb22d30b01902

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3104 · function

```
UPCGComponent::GetOriginalActorPCGData::__anonb22d30b01902()
```

Лямбда AST · строки 3104–3116

```
3103 Захват лямбды — [this, PartitionActor]
3105 Объявляет — UPCGData* Data = nullptr;
3106 Если (UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this))
3108   Записывает в Data значение OriginalComponent->GetActorPCGData()
3109   Если (!Data)
3111     Вызывает PCG_EXECUTION_CACHE_VALIDATION_CHECK(this)
3112     Записывает в Data значение OriginalComponent->CreateActorPCGData()
3115 Возвращает Data
```

<a id="sym-570422"></a>

## UPCGComponent::GetOriginalComponent

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3119 · function

```
UPCGComponent * UPCGComponent::GetOriginalComponent() const
```

AST · строки 3119–3128

```
3121 Если (!IsLocalComponent())
3123   Возвращает const_cast<UPCGComponent*>(this)
3126 Объявляет — const APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(GetOwner());
3127 Возвращает ensure(PartitionActor) ? PartitionActor->GetOriginalComponent(this) : const_cast<UPCGComponent*>(this)
```

<a id="sym-570423"></a>

## UPCGComponent::GetConstOriginalComponent

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3130 · function

```
const UPCGComponent * UPCGComponent::GetConstOriginalComponent() const
```

AST · строки 3130–3139

```
3132 Если (!IsLocalComponent())
3134   Возвращает this
3137 Объявляет — const APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(GetOwner());
3138 Возвращает ensure(PartitionActor) ? PartitionActor->GetOriginalComponent(this) : this
```

<a id="sym-570424"></a>

## UPCGComponent::DoesGridDependOnWorldStreaming

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3141 · function

```
bool UPCGComponent::DoesGridDependOnWorldStreaming(uint32 InGridSize) const
```

AST · строки 3141–3144

```
3143 Возвращает SchedulingPolicy && SchedulingPolicy->DoesGridDependOnWorldStreaming(InGridSize)
```

<a id="sym-570425"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3146 · function

```
UPCGData * UPCGComponent::CreateActorPCGData() const
```

AST · строки 3146–3149

```
3148 Возвращает CreateActorPCGData(GetOwner(), bParseActorComponents)
```

<a id="sym-570426"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3151 · function

```
UPCGData * UPCGComponent::CreateActorPCGData(AActor * Actor,bool bParseActor) const
```

Возвращает результат CreateActorPCGData с аргументами Actor, this, bParseActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3151–3154

```
3153 Возвращает CreateActorPCGData(Actor, this, bParseActor)
```

<a id="sym-570427"></a>

## UPCGComponent::CreateActorPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3156 · function

```
UPCGData * UPCGComponent::CreateActorPCGData(AActor * Actor,const UPCGComponent * Component,bool bParseActor)
```

AST · строки 3156–3177

```
3158 Объявляет — FPCGDataCollection Collection = CreateActorPCGDataCollection(Actor, Component, EPCGDataType::Any, bParseActor);
3159 Если (Collection.TaggedData.Num() > 1)
3161   Объявляет — UPCGUnionData* Union = NewObject<UPCGUnionData>();
3162   Перебор — for (const FPCGTaggedData& TaggedData : Collection.TaggedData)
3164     Вызывает Union->AddData(CastChecked<const UPCGSpatialData>(TaggedData.Data))
3167   Возвращает Union
3169 Иначе
3169   Если (Collection.TaggedData.Num() == 1)
3171     Возвращает const_cast<UPCGData*>(Collection.TaggedData[0].Data.Get())
3173   Иначе
3175     Возвращает nullptr
```

<a id="sym-570428"></a>

## UPCGComponent::CreateActorPCGDataCollection

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3179 · function

```
FPCGDataCollection UPCGComponent::CreateActorPCGDataCollection(AActor * Actor,const UPCGComponent * Component,EPCGDataType InDataFilter,bool bParseActor,bool * bOutOptionalSanitizedTagAttributeName)
```

AST · строки 3179–3192

```
3181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComponent::CreateActorPCGData)
3183 Объявляет — FPCGGetDataFunctionRegistryParams Params;
3184 Записывает в Params.Source значение Component
3185 Записывает в Params.bParseActor значение bParseActor
3186 Записывает в Params.DataTypeFilter значение InDataFilter
3188 Объявляет — FPCGGetDataFunctionRegistryOutput Output;
3189 Вызывает FPCGModule::ConstGetDataFunctionRegistry().GetDataFromActor(/*Context=*/nullptr, Params, Actor, Output)
3191 Возвращает Output.Collection
```

<a id="sym-570429"></a>

## UPCGComponent::RefreshSchedulingPolicy

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3194 · function

```
void UPCGComponent::RefreshSchedulingPolicy()
```

AST · строки 3194–3227

```
3196 Если (SchedulingPolicy && (!SchedulingPolicyClass || SchedulingPolicy->GetClass() != SchedulingPolicyClass || !IsManagedByRuntimeGenSystem()))
3199   Если (IsValid(SchedulingPolicy) && SchedulingPolicy->GetOuter() == this)
3201     Ветка препроцессора — #if WITH_EDITOR
3205       Вызывает SchedulingPolicy->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
3208     Вызывает SchedulingPolicy->MarkAsGarbage()
3211   Записывает в SchedulingPolicy значение nullptr
3215 Если (SchedulingPolicyClass && !SchedulingPolicy && IsManagedByRuntimeGenSystem() && !IsLocalComponent())
3217   Объявляет — const EObjectFlags Flags = GetMaskedFlags(RF_PropagateToSubObjects);
3218   Записывает в SchedulingPolicy значение NewObject<UPCGSchedulingPolicyBase>(this, SchedulingPolicyClass, NAME_None, Flags)
3221 Ветка препроцессора — #if WITH_EDITOR
3222   Если (SchedulingPolicy)
3224     Вызывает SchedulingPolicy->SetShouldDisplayProperties(IsManagedByRuntimeGenSystem())
```

<a id="sym-570430"></a>

## UPCGComponent::ExecutePreGraph

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3229 · function

```
void UPCGComponent::ExecutePreGraph(FPCGContext * InContext)
```

AST · строки 3229–3245

```
3231 Ветка препроцессора — #if WITH_EDITOR
3232   Вызывает StartGenerationInProgress()
3235 Вызывает ensureMsgf(GetGenerationTaskId() != InvalidPCGTaskId, TEXT("Component was Scheduled for generation without having its CurrentGenerationTask assigned"))
3238 Вызывает GetActorPCGData()
3239 Вызывает GetOriginalActorPCGData()
3240 Вызывает GetGridBounds()
3241 Вызывает GetOriginalGridBounds()
3242 Вызывает GetLocalSpaceBounds()
3243 Вызывает GetOriginalLocalSpaceBounds()
3244 Вызывает GetTotalBounds()
```

<a id="sym-570431"></a>

## UPCGComponent::CreatePCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3247 · function

```
UPCGData * UPCGComponent::CreatePCGData() const
```

AST · строки 3247–3251

```
3249 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComponent::CreatePCGData)
3250 Возвращает GetInputPCGData()
```

<a id="sym-570432"></a>

## UPCGComponent::CreateLandscapePCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3253 · function

```
UPCGData * UPCGComponent::CreateLandscapePCGData(bool bHeightOnly) const
```

AST · строки 3253–3316

```
3255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComponent::CreateLandscapePCGData)
3256 Объявляет — AActor* Actor = GetOwner();
3258 Если (!Actor)
3260   Возвращает nullptr
3263 Объявляет — UPCGData* ActorData = GetActorPCGData();
3265 Если (ALandscapeProxy* Landscape = Cast<ALandscapeProxy>(Actor))
3267   Возвращает ActorData
3270 Объявляет — const UPCGSpatialData* ActorSpatialData = Cast<const UPCGSpatialData>(ActorData);
3272 Объявляет — FBox ActorBounds;
3274 Если (ActorSpatialData)
3276   Записывает в ActorBounds значение ActorSpatialData->GetBounds()
3278 Иначе
3280   Объявляет — FVector Origin;
3281   Объявляет — FVector Extent;
3282   Вызывает Actor->GetActorBounds(/*bOnlyCollidingComponents=*/false, Origin, Extent)
3283   Записывает в ActorBounds значение FBox::BuildAABB(Origin, Extent)
3286 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> Landscapes = PCGHelpers::GetLandscapeProxies(Actor->GetWorld(), ActorBounds);
3288 Если (Landscapes.IsEmpty())
3291   Возвращает nullptr
3294 Объявляет — FBox LandscapeBounds(EForceInit::ForceInit);
3296 Перебор — for (TWeakObjectPtr<ALandscapeProxy> Landscape : Landscapes)
3298   Если (Landscape.IsValid())
3300     Обновляет LandscapeBounds операцией += с GetGridBounds(Landscape.Get())
3305 Объявляет — UPCGLandscapeData* LandscapeData = NewObject<UPCGLandscapeData>();
3306 Объявляет — const UPCGGraph* PCGGraph = GetGraph();
3308 Объявляет — FPCGLandscapeDataProps LandscapeDataProps;
3309 Записывает в LandscapeDataProps.bGetHeightOnly значение bHeightOnly
3310 Записывает в LandscapeDataProps.bGetLayerWeights значение (PCGGraph && PCGGraph->bLandscapeUsesMetadata)
3311 Записывает в LandscapeDataProps.bSampleVirtualTextures значение false
3313 Вызывает LandscapeData->Initialize(Landscapes, LandscapeBounds, LandscapeDataProps)
3315 Возвращает LandscapeData
```

<a id="sym-570433"></a>

## UPCGComponent::CreateInputPCGData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3318 · function

```
UPCGData * UPCGComponent::CreateInputPCGData() const
```

AST · строки 3318–3372

```
3320 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGComponent::CreateInputPCGData)
3321 Объявляет — AActor* Actor = GetOwner();
3322 Вызывает check(Actor)
3325 Если (InputType == EPCGComponentInput::Actor)
3327   Возвращает GetActorPCGData()
3329 Иначе
3329   Если (InputType == EPCGComponentInput::Landscape)
3331     Объявляет — UPCGData* ActorData = GetActorPCGData();
3333     Объявляет — const UPCGSpatialData* ActorSpatialData = Cast<const UPCGSpatialData>(ActorData);
3335     Если (!ActorSpatialData)
3338       Возвращает nullptr
3341     Объявляет — const UPCGSpatialData* LandscapeData = Cast<const UPCGSpatialData>(GetLandscapePCGData());
3343     Если (!LandscapeData)
3345       Возвращает nullptr
3348     Если (LandscapeData == ActorSpatialData)
3350       Возвращает ActorData
3357     Если (ActorSpatialData->GetDimension() >= 3)
3359       Возвращает LandscapeData->IntersectWith(nullptr, ActorSpatialData)
3361     Иначе
3363       Возвращает ActorSpatialData->ProjectOn(nullptr, LandscapeData)
3366   Иначе
3370     Возвращает nullptr
```

<a id="sym-570434"></a>

## UPCGComponent::IsLandscapeCachedDataDirty

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3374 · function

```
bool UPCGComponent::IsLandscapeCachedDataDirty(const UPCGData * Data) const
```

AST · строки 3374–3385

```
3376 Объявляет — bool IsCacheDirty = false;
3378 Если (const UPCGLandscapeData* CachedData = Cast<UPCGLandscapeData>(Data))
3380   Объявляет — const UPCGGraph* PCGGraph = GetGraph();
3381   Записывает в IsCacheDirty значение PCGGraph && (CachedData->IsUsingMetadata() != PCGGraph->bLandscapeUsesMetadata)
3384 Возвращает IsCacheDirty
```

<a id="sym-570435"></a>

## UPCGComponent::GetGridBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3387 · function

```
FBox UPCGComponent::GetGridBounds() const
```

AST · строки 3387–3394

```
3389 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::Bounds, [this]() { return PCGHelpers::GetGridBounds(GetOwner(), this); })
```

<a id="sym-570436"></a>

## UPCGComponent::GetGridBounds::__anonb22d30b01a02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3391 · function

```
UPCGComponent::GetGridBounds::__anonb22d30b01a02()
```

Лямбда AST · строки 3391–3393

```
3390 Захват лямбды — [this]
3392 Возвращает PCGHelpers::GetGridBounds(GetOwner(), this)
```

<a id="sym-570437"></a>

## UPCGComponent::GetOriginalGridBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3396 · function

```
FBox UPCGComponent::GetOriginalGridBounds() const
```

AST · строки 3396–3411

```
3398 Объявляет — const APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(GetOwner());
3399 Если (!PartitionActor)
3401   Возвращает GetGridBounds()
3404 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::OriginalBounds, [this, PartitionActor]() { const UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this); const UPCGComponent* ValidComponent = OriginalComponent ? OriginalComponent : this; return PCGHelpers::GetGridBounds(ValidComponent->GetOwner(), ValidComponent); })
```

<a id="sym-570438"></a>

## UPCGComponent::GetOriginalGridBounds::__anonb22d30b01b02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3406 · function

```
UPCGComponent::GetOriginalGridBounds::__anonb22d30b01b02()
```

Лямбда AST · строки 3406–3410

```
3405 Захват лямбды — [this, PartitionActor]
3407 Объявляет — const UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this);
3408 Объявляет — const UPCGComponent* ValidComponent = OriginalComponent ? OriginalComponent : this;
3409 Возвращает PCGHelpers::GetGridBounds(ValidComponent->GetOwner(), ValidComponent)
```

<a id="sym-570439"></a>

## UPCGComponent::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3413 · function

```
FBox UPCGComponent::GetLocalSpaceBounds() const
```

AST · строки 3413–3420

```
3415 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::LocalSpaceBounds, [this]() { return PCGHelpers::GetActorLocalBounds(GetOwner()); })
```

<a id="sym-570440"></a>

## UPCGComponent::GetLocalSpaceBounds::__anonb22d30b01c02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3417 · function

```
UPCGComponent::GetLocalSpaceBounds::__anonb22d30b01c02()
```

Лямбда AST · строки 3417–3419

```
3416 Захват лямбды — [this]
3418 Возвращает PCGHelpers::GetActorLocalBounds(GetOwner())
```

<a id="sym-570441"></a>

## UPCGComponent::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3422 · function

```
FBox UPCGComponent::GetOriginalLocalSpaceBounds() const
```

AST · строки 3422–3437

```
3424 Объявляет — const APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(GetOwner());
3425 Если (!PartitionActor)
3427   Возвращает GetLocalSpaceBounds()
3430 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::OriginalLocalSpaceBounds, [this, PartitionActor]() { const UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this); const UPCGComponent* ValidComponent = OriginalComponent ? OriginalComponent : this; return PCGHelpers::GetActorLocalBounds(ValidComponent->GetOwner()); })
```

<a id="sym-570442"></a>

## UPCGComponent::GetOriginalLocalSpaceBounds::__anonb22d30b01d02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3432 · function

```
UPCGComponent::GetOriginalLocalSpaceBounds::__anonb22d30b01d02()
```

Лямбда AST · строки 3432–3436

```
3431 Захват лямбды — [this, PartitionActor]
3433 Объявляет — const UPCGComponent* OriginalComponent = PartitionActor->GetOriginalComponent(this);
3434 Объявляет — const UPCGComponent* ValidComponent = OriginalComponent ? OriginalComponent : this;
3435 Возвращает PCGHelpers::GetActorLocalBounds(ValidComponent->GetOwner())
```

<a id="sym-570443"></a>

## UPCGComponent::GetTotalBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3439 · function

```
FBox UPCGComponent::GetTotalBounds() const
```

AST · строки 3439–3447

```
3442 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::TotalBounds, [this]() { return PCGHelpers::GetActorBounds(GetOwner(), /*bIgnorePCGCreatedComponents=*/false); })
```

<a id="sym-570444"></a>

## UPCGComponent::GetTotalBounds::__anonb22d30b01e02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3444 · function

```
UPCGComponent::GetTotalBounds::__anonb22d30b01e02()
```

Лямбда AST · строки 3444–3446

```
3443 Захват лямбды — [this]
3445 Возвращает PCGHelpers::GetActorBounds(GetOwner(), /*bIgnorePCGCreatedComponents=*/false)
```

<a id="sym-570445"></a>

## UPCGComponent::GetGridBounds

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3449 · function

```
FBox UPCGComponent::GetGridBounds(const AActor * Actor) const
```

Возвращает результат PCGHelpers::GetGridBounds с аргументами Actor, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3449–3452

```
3451 Возвращает PCGHelpers::GetGridBounds(Actor, this)
```

<a id="sym-570446"></a>

## UPCGComponent::GetSubsystem

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3454 · function

```
UPCGSubsystem * UPCGComponent::GetSubsystem() const
```

AST · строки 3454–3457

```
3456 Возвращает GetOwner() ? UPCGSubsystem::GetInstance(GetOwner()->GetWorld()) : nullptr
```

<a id="sym-570447"></a>

## UPCGComponent::ApplyToEachSettings

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3460 · function

```
void UPCGComponent::ApplyToEachSettings(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

Передаёт управление ChangeTracker.ForEachSettingTrackingKey с аргументами InKey, InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 3460–3463

```
3462 Вызывает ChangeTracker.ForEachSettingTrackingKey(InKey, InCallback)
```

<a id="sym-570448"></a>

## UPCGComponent::GatherTrackingKeys

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3465 · function

```
TArray<FPCGSelectionKey> UPCGComponent::GatherTrackingKeys() const
```

Возвращает результат ChangeTracker.GatherTrackingKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3465–3468

```
3467 Возвращает ChangeTracker.GatherTrackingKeys()
```

<a id="sym-570449"></a>

## UPCGComponent::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3470 · function

```
bool UPCGComponent::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

Возвращает результат ChangeTracker.IsKeyTrackedAndCulled с аргументами Key, bOutIsCulled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3470–3473

```
3472 Возвращает ChangeTracker.IsKeyTrackedAndCulled(Key, bOutIsCulled)
```

<a id="sym-570450"></a>

## UPCGComponent::ShouldTrackLandscape

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3476 · function

```
bool UPCGComponent::ShouldTrackLandscape() const
```

AST · строки 3476–3490

```
3478 Объявляет — const UPCGGraph* PCGGraph = GetGraph();
3481 Объявляет — const bool bUseLandscapePin = PCGGraph && (PCGGraph->GetInputNode()->IsOutputPinConnected(PCGInputOutputConstants::DefaultLandscapeLabel) || PCGGraph->GetInputNode()->IsOutputPinConnected(PCGInputOutputConstants::DefaultLandscapeHeightLabel));
3486 Объявляет — const bool bHasLandscapeHasInput = PCGGraph && InputType == EPCGComponentInput::Landscape && Algo::AnyOf(PCGGraph->GetInputNode()->GetOutputPins(), [](const UPCGPin* InPin) { return InPin && InPin->IsConnected(); });
3489 Возвращает bUseLandscapePin || bHasLandscapeHasInput
```

<a id="sym-570451"></a>

## UPCGComponent::ShouldTrackLandscape::__anonb22d30b01f02

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3487 · function

```
UPCGComponent::ShouldTrackLandscape::__anonb22d30b01f02(const UPCGPin* InPin)
```

Лямбда AST · строки 3487–3487

```
3487 Захват лямбды — []
3487 Возвращает InPin && InPin->IsConnected()
```

<a id="sym-570452"></a>

## UPCGComponent::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3492 · function

```
void UPCGComponent::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

Передаёт управление ChangeTracker.RegisterDynamicTracking с аргументами InSettings, InDynamicKeysAndCulling. Сам вызов записан как отдельная инструкция.

AST · строки 3492–3495

```
3494 Вызывает ChangeTracker.RegisterDynamicTracking(InSettings, InDynamicKeysAndCulling)
```

<a id="sym-570453"></a>

## UPCGComponent::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3497 · function

```
void UPCGComponent::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

Передаёт управление ChangeTracker.RegisterDynamicTracking с аргументами InKeysToSettings. Сам вызов записан как отдельная инструкция.

AST · строки 3497–3500

```
3499 Вызывает ChangeTracker.RegisterDynamicTracking(InKeysToSettings)
```

<a id="sym-570454"></a>

## UPCGComponent::UpdateDynamicTracking

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3502 · function

```
void UPCGComponent::UpdateDynamicTracking()
```

Передаёт управление ChangeTracker.UpdateDynamicTracking с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 3502–3505

```
3504 Вызывает ChangeTracker.UpdateDynamicTracking(this)
```

<a id="sym-570455"></a>

## UPCGComponent::StartIgnoringChangeOriginDuringGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3507 · function

```
void UPCGComponent::StartIgnoringChangeOriginDuringGeneration(const UObject * InChangeOriginToIgnore)
```

AST · строки 3507–3510

```
3509 Вызывает StartIgnoringChangeOriginsDuringGeneration(TArrayView<const UObject*>(&InChangeOriginToIgnore, 1))
```

<a id="sym-570456"></a>

## UPCGComponent::StartIgnoringChangeOriginsDuringGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3512 · function

```
void UPCGComponent::StartIgnoringChangeOriginsDuringGeneration(const TArrayView<const UObject * > InChangeOriginsToIgnore)
```

AST · строки 3512–3529

```
3514 Объявляет — UE::TWriteScopeLock Lock(IgnoredChangeOriginsLock);
3515 Перебор — for (const UObject* InChangeOriginToIgnore : InChangeOriginsToIgnore)
3517   Если (int32* FoundCounter = IgnoredChangeOriginsToCounters.Find(InChangeOriginToIgnore))
3519     Объявляет — int32& Counter = *FoundCounter;
3520     Вызывает ensure(Counter >= 0)
3522     Записывает в Counter значение FMath::Max(0, Counter) + 1
3524   Иначе
3526     Вызывает IgnoredChangeOriginsToCounters.Add(InChangeOriginToIgnore, 1)
```

<a id="sym-570457"></a>

## UPCGComponent::StopIgnoringChangeOriginDuringGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3531 · function

```
void UPCGComponent::StopIgnoringChangeOriginDuringGeneration(const UObject * InChangeOriginToIgnore)
```

AST · строки 3531–3534

```
3533 Вызывает StopIgnoringChangeOriginsDuringGeneration(TArrayView<const UObject*>(&InChangeOriginToIgnore, 1))
```

<a id="sym-570458"></a>

## UPCGComponent::StopIgnoringChangeOriginsDuringGeneration

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3536 · function

```
void UPCGComponent::StopIgnoringChangeOriginsDuringGeneration(const TArrayView<const UObject * > InChangeOriginsToIgnore)
```

AST · строки 3536–3554

```
3538 Объявляет — UE::TWriteScopeLock Lock(IgnoredChangeOriginsLock);
3540 Перебор — for (const UObject* InChangeOriginToIgnore : InChangeOriginsToIgnore)
3542   Объявляет — int32* FoundCounter = IgnoredChangeOriginsToCounters.Find(InChangeOriginToIgnore);
3543   Если (ensure(FoundCounter))
3545     Объявляет — int32& Counter = *FoundCounter;
3546     Вызывает ensure(Counter > 0)
3548     Если (--Counter <= 0)
3550       Вызывает IgnoredChangeOriginsToCounters.Remove(InChangeOriginToIgnore)
```

<a id="sym-570459"></a>

## UPCGComponent::IsIgnoringChangeOrigin

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3556 · function

```
bool UPCGComponent::IsIgnoringChangeOrigin(const UObject * InChangeOrigin) const
```

AST · строки 3556–3560

```
3558 Объявляет — const UObject* Dummy = nullptr;
3559 Возвращает IsIgnoringAnyChangeOrigins(TArrayView<const UObject*>(&InChangeOrigin, 1), Dummy)
```

<a id="sym-570460"></a>

## UPCGComponent::IsIgnoringAnyChangeOrigins

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3562 · function

```
bool UPCGComponent::IsIgnoringAnyChangeOrigins(const TArrayView<const UObject * > InChangeOrigins,const UObject * & OutFirstObjectFound) const
```

AST · строки 3562–3566

```
3564 Объявляет — EPCGIgnoreChangeOriginReason Reason;
3565 Возвращает IsIgnoringAnyChangeOrigins(InChangeOrigins, OutFirstObjectFound, Reason)
```

<a id="sym-570461"></a>

## UPCGComponent::IsIgnoringAnyChangeOrigins

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3568 · function

```
bool UPCGComponent::IsIgnoringAnyChangeOrigins(const TArrayView<const UObject * > InChangeOrigins,const UObject * & OutFirstObjectFound,EPCGIgnoreChangeOriginReason & OutReason) const
```

AST · строки 3568–3614

```
3570 Записывает в OutReason значение EPCGIgnoreChangeOriginReason::None
3572 Если ((bIgnoreLandscapeTracking || (GetGraph() && GetGraph()->bIgnoreLandscapeTracking)))
3574   Объявляет — const int32 Index = Algo::IndexOfByPredicate(InChangeOrigins, [](const UObject* ChangeOrigin) { return Cast<ALandscapeProxy>(ChangeOrigin); });
3575   Если (Index != INDEX_NONE)
3577     Записывает в OutFirstObjectFound значение InChangeOrigins[Index]
3578     Записывает в OutReason значение bIgnoreLandscapeTracking ? EPCGIgnoreChangeOriginReason::ComponentDisabledLandscapeTracking : EPCGIgnoreChangeOriginReason::GraphDisabledLandscapeTracking
3579     Возвращает true
3584 Объявляет — UE::TReadScopeLock Lock(IgnoredChangeOriginsLock);
3585 Перебор — for (const UObject* ChangeOrigin : InChangeOrigins)
3587   Объявляет — const int32* Counter = IgnoredChangeOriginsToCounters.Find(ChangeOrigin);
3588   Если (Counter && ensure(*Counter > 0))
3590     Записывает в OutFirstObjectFound значение ChangeOrigin
3591     Записывает в OutReason значение EPCGIgnoreChangeOriginReason::GenerationIgnoredObject
3592     Возвращает true
3597 Если (UPCGGraph* Graph = GetGraph())
3599   Перебор — for (UClass* ChangeTrackingIgnoredClass : Graph->GetChangeTrackingIgnoredClasses())
3601     Перебор — for (const UObject* ChangeOrigin : InChangeOrigins)
3603       Если (ChangeOrigin && ChangeOrigin->IsA(ChangeTrackingIgnoredClass))
3605         Записывает в OutFirstObjectFound значение ChangeOrigin
3606         Записывает в OutReason значение EPCGIgnoreChangeOriginReason::GraphIgnoredClass
3607         Возвращает true
3613 Возвращает false
```

<a id="sym-570462"></a>

## UPCGComponent::IsIgnoringAnyChangeOrigins::__anonb22d30b02002

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3574 · function

```
UPCGComponent::IsIgnoringAnyChangeOrigins::__anonb22d30b02002(const UObject* ChangeOrigin)
```

Лямбда AST · строки 3574–3574

```
3574 Захват лямбды — []
3574 Возвращает Cast<ALandscapeProxy>(ChangeOrigin)
```

<a id="sym-570463"></a>

## UPCGComponent::ResetIgnoredChangeOrigins

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3616 · function

```
void UPCGComponent::ResetIgnoredChangeOrigins(bool bLogIfAnyPresent)
```

AST · строки 3616–3629

```
3618 Объявляет — UE::TWriteScopeLock Lock(IgnoredChangeOriginsLock);
3620 Если (bLogIfAnyPresent && !IgnoredChangeOriginsToCounters.IsEmpty())
3622   Вызывает UE_LOG(LogPCG, Warning, TEXT("[%s/%s] ResetIgnoredChangeOrigins: IgnoredChangeOrigins should be empty but %d found, purged."), GetOwner() ? *GetOwner()->GetName() : TEXT("MISSINGACTOR"), *GetName(), IgnoredChangeOriginsToCounters.Num())
3628 Вызывает IgnoredChangeOriginsToCounters.Reset()
```

<a id="sym-570464"></a>

## UPCGComponent::SetManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3632 · function

```
void UPCGComponent::SetManagedResources(const TArray<TObjectPtr<UPCGManagedResource>> & Resources)
```

AST · строки 3632–3636

```
3634 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
3635 Вызывает ContainerHelper.SetManagedResources(Resources)
```

<a id="sym-570465"></a>

## UPCGComponent::GetManagedResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3638 · function

```
void UPCGComponent::GetManagedResources(TArray<TObjectPtr<UPCGManagedResource>> & Resources) const
```

AST · строки 3638–3642

```
3640 Объявляет — const FPCGManagedResourceConstContainerHelper ContainerHelper(this);
3641 Записывает в Resources значение ContainerHelper.GetManagedResourcesCopy()
```

<a id="sym-570466"></a>

## UPCGComponent::SetEditingMode

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3644 · function

```
void UPCGComponent::SetEditingMode(EPCGEditorDirtyMode InEditingMode,EPCGEditorDirtyMode InSerializedEditingMode)
```

AST · строки 3644–3648

```
3646 Записывает в CurrentEditingMode значение InEditingMode
3647 Записывает в SerializedEditingMode значение InSerializedEditingMode
```

<a id="sym-570467"></a>

## UPCGComponent::DeletePreviewResources

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3651 · function

```
bool UPCGComponent::DeletePreviewResources()
```

AST · строки 3651–3655

```
3653 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
3654 Возвращает ContainerHelper.DeletePreviewResources()
```

<a id="sym-570468"></a>

## UPCGComponent::MarkResourcesAsTransientOnLoad

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3657 · function

```
void UPCGComponent::MarkResourcesAsTransientOnLoad()
```

AST · строки 3657–3667

```
3659 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
3660 Вызывает ContainerHelper.MarkResourcesAsTransientOnLoad()
3663 Если (AActor* Owner = GetOwner())
3665   Записывает в Owner->bForceDuplicateInPIE значение true
```

<a id="sym-570469"></a>

## UPCGComponent::ChangeTransientState

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3669 · function

```
void UPCGComponent::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 3669–3732

```
3673 Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
3675 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
3676 Объявляет — bool bShouldMarkDirty = ContainerHelper.ChangeTransientState(NewEditingMode);
3678 Если (NewEditingMode != EPCGEditorDirtyMode::Preview)
3680   Обновляет bShouldMarkDirty операцией |= с (LoadedPreviewGeneratedGraphOutput != GeneratedGraphOutput)
3681   Вызывает LoadedPreviewGeneratedGraphOutput.Reset()
3684 Если (IsLocalComponent())
3686   Если (NewEditingMode == EPCGEditorDirtyMode::Preview)
3688     Записывает в bShouldMarkDirty значение true
3689     Вызывает MarkPackageDirty()
3692   Если (NewEditingMode == EPCGEditorDirtyMode::Preview)
3694     Вызывает SetFlags(RF_Transient)
3696   Иначе
3698     Вызывает ClearFlags(RF_Transient)
3701   Вызывает ForEachObjectWithOuter(this, [NewEditingMode](UObject* Object) { if (NewEditingMode == EPCGEditorDirtyMode::Preview) { Object->SetFlags(RF_Transient); } else { Object->ClearFlags(RF_Transient); } })
3713   Если (NewEditingMode != EPCGEditorDirtyMode::Preview)
3715     Записывает в bShouldMarkDirty значение true
3716     Вызывает MarkPackageDirty()
3719 Иначе
3719   Если (bShouldMarkDirty)
3721     Вызывает MarkPackageDirty()
3725 Если (IsPartitioned())
3727   Если (UPCGSubsystem* Subsystem = GetSubsystem())
3729     Вызывает Subsystem->PropagateEditingModeToLocalComponents(this, NewEditingMode)
```

<a id="sym-570470"></a>

## UPCGComponent::ChangeTransientState::__anonb22d30b02102

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3702 · function

```
UPCGComponent::ChangeTransientState::__anonb22d30b02102(UObject* Object)
```

Лямбда AST · строки 3702–3711

```
3701 Захват лямбды — [NewEditingMode]
3703 Если (NewEditingMode == EPCGEditorDirtyMode::Preview)
3705   Вызывает Object->SetFlags(RF_Transient)
3707 Иначе
3709   Вызывает Object->ClearFlags(RF_Transient)
```

<a id="sym-570471"></a>

## UPCGComponent::GetStackContext

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3734 · function

```
bool UPCGComponent::GetStackContext(FPCGStackContext & OutStackContext) const
```

AST · строки 3734–3746

```
3736 Объявляет — UPCGSubsystem* Subsystem = GetSubsystem();
3737 Если (Subsystem && Subsystem->GetStackContext(this, OutStackContext))
3739   Объявляет — FPCGStack ComponentStack;
3740   Вызывает ComponentStack.PushFrame(this)
3741   Вызывает OutStackContext.PrependParentStack(&ComponentStack)
3742   Возвращает true
3745 Возвращает false
```

<a id="sym-570472"></a>

## UPCGComponent::GetManagedActorPaths

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3748 · function

```
TArray<TSoftObjectPtr<AActor>> UPCGComponent::GetManagedActorPaths(AActor * InActor)
```

AST · строки 3748–3768

```
3750 Объявляет — TSet<TSoftObjectPtr<AActor>> ManagedActorPaths;
3751 Вызывает InActor->ForEachComponent<UPCGComponent>(/*bIncludeFromChildActors=*/true, [&ManagedActorPaths](UPCGComponent* Component) { FPCGManagedResourceContainerHelper ContainerHelper(Component); PCG::TScopeLock ResourceLock(Component->GeneratedResourcesLock); if (ensure(ContainerHelper.AreResourcesAccessible())) { for (const UPCGManagedResource* ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock()) { if (const UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(ManagedResource)) { ManagedActorPaths.Append(ManagedActors->GetConstGeneratedActors()); } } } })
3767 Возвращает ManagedActorPaths.Array()
```

<a id="sym-570473"></a>

## UPCGComponent::GetManagedActorPaths::__anonb22d30b02202

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3752 · function

```
UPCGComponent::GetManagedActorPaths::__anonb22d30b02202(UPCGComponent* Component)
```

Лямбда AST · строки 3752–3765

```
3751 Захват лямбды — [&ManagedActorPaths]
3753 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(Component);
3754 Объявляет — PCG::TScopeLock ResourceLock(Component->GeneratedResourcesLock);
3755 Если (ensure(ContainerHelper.AreResourcesAccessible()))
3757   Перебор — for (const UPCGManagedResource* ManagedResource : ContainerHelper.GetConstManagedResourcesNoLock())
3759     Если (const UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(ManagedResource))
3761       Вызывает ManagedActorPaths.Append(ManagedActors->GetConstGeneratedActors())
```

<a id="sym-570474"></a>

## FPCGComponentInstanceData::FPCGComponentInstanceData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3772 · function

```
FPCGComponentInstanceData::FPCGComponentInstanceData(const UPCGComponent * InSourceComponent)
```

AST · строки 3772–3797

```
3773 Инициализирует — : FActorComponentInstanceData(InSourceComponent) , SourceComponent(InSourceComponent) #if WITH_EDITOR , CurrentEditingMode(InSourceComponent->CurrentEditingMode) , PreviousEditingMode(InSourceComponent->PreviousEditingMode) , bForceGenerateOnBPAddedToWorld(InSourceComponent->bForceGenerateOnBPAddedToWorld) , bGeneratedOffline(InSourceComponent->bGeneratedOffline)
3782 Ветка препроцессора — #if WITH_EDITOR
3783   Объявляет — auto CopyFromTrackingKeys = [](const FPCGSelectionKeyToSettingsMap& InKeysToSettingsMap, TArray<FPCGTrackedKeyInstanceData>& OutTrackingKeys) { for (const auto& KeyValuePair : InKeysToSettingsMap) { for (const auto& SettingsAndCullingPair : KeyValuePair.Value) { OutTrackingKeys.Add(FPCGTrackedKeyInstanceData { KeyValuePair.Key, SettingsAndCullingPair.Key, SettingsAndCullingPair.Value }); } } };
3794   Вызывает CopyFromTrackingKeys(InSourceComponent->ChangeTracker.DynamicallyTrackedKeysToSettings, DynamicallyTrackedKeysToSettings)
3795   Вызывает CopyFromTrackingKeys(InSourceComponent->ChangeTracker.StaticallyTrackedKeysToSettings, StaticallyTrackedKeysToSettings)
```

<a id="sym-570475"></a>

## FPCGComponentInstanceData::FPCGComponentInstanceData::__anonb22d30b02302

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3784 · function

```
FPCGComponentInstanceData::FPCGComponentInstanceData::__anonb22d30b02302(const FPCGSelectionKeyToSettingsMap& InKeysToSettingsMap, TArray<FPCGTrackedKeyInstanceData>& OutTrackingKeys)
```

Лямбда AST · строки 3784–3792

```
3783 Захват лямбды — []
3785 Перебор — for (const auto& KeyValuePair : InKeysToSettingsMap)
3787   Перебор — for (const auto& SettingsAndCullingPair : KeyValuePair.Value)
3789     Вызывает OutTrackingKeys.Add(FPCGTrackedKeyInstanceData { KeyValuePair.Key, SettingsAndCullingPair.Key, SettingsAndCullingPair.Value })
```

<a id="sym-570476"></a>

## FPCGComponentInstanceData::ContainsData

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3799 · function

```
bool FPCGComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3799–3802

```
3801 Возвращает true
```

<a id="sym-570477"></a>

## FPCGComponentInstanceData::ApplyToComponent

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3804 · function

```
void FPCGComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 3804–3983

```
3806 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
3808 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
3810   Объявляет — UPCGComponent* PCGComponent = CastChecked<UPCGComponent>(Component);
3818   Объявляет — const UPCGComponent* ConstructionSourceComponent = SourceComponent;
3819   Ветка препроцессора — #if WITH_EDITOR
3820     Если (UPCGSubsystem* Subsystem = PCGComponent->GetSubsystem())
3822       Объявляет — UPCGComponent* FoundConstructionSourceComponent = nullptr;
3823       Если (Subsystem->RemoveAndCopyConstructionScriptSourceComponent(Component->GetOwner(), Component->GetFName(), FoundConstructionSourceComponent))
3825         Записывает в ConstructionSourceComponent значение FoundConstructionSourceComponent
3836     Записывает в PCGComponent->bForceGenerateOnBPAddedToWorld значение bForceGenerateOnBPAddedToWorld
3837     Записывает в PCGComponent->PreviousEditingMode значение PreviousEditingMode
3838     Записывает в PCGComponent->CurrentEditingMode значение CurrentEditingMode
3839     Записывает в PCGComponent->bGeneratedOffline значение bGeneratedOffline
3841     Объявляет — auto CopyToTrackingKeys = [](const TArray<FPCGTrackedKeyInstanceData>& InTrackingKeys, FPCGSelectionKeyToSettingsMap& OutKeysToSettingsMap) { OutKeysToSettingsMap.Empty(); for(const FPCGTrackedKeyInstanceData& InstanceData : InTrackingKeys) { OutKeysToSettingsMap.FindOrAdd(InstanceData.SelectionKey).Add({ InstanceData.Settings , InstanceData.bValue }); } };
3850     Вызывает CopyToTrackingKeys(StaticallyTrackedKeysToSettings, PCGComponent->ChangeTracker.StaticallyTrackedKeysToSettings)
3851     Вызывает CopyToTrackingKeys(DynamicallyTrackedKeysToSettings, PCGComponent->ChangeTracker.DynamicallyTrackedKeysToSettings)
3855   Если (ConstructionSourceComponent)
3857     Объявляет — const FPCGManagedResourceConstContainerHelper ConstructionContainerHelper(ConstructionSourceComponent);
3860     Записывает в PCGComponent->LastGeneratedBounds значение ConstructionSourceComponent->LastGeneratedBounds
3863     Ветка препроцессора — #if WITH_EDITOR
3864       Объявляет — TMap<TObjectPtr<UPCGManagedResource>, TObjectPtr<UPCGManagedResource>> GeneratedResourceMapping;
3866     Объявляет — TArray<TObjectPtr<UPCGManagedResource>> DuplicatedResources;
3867     Перебор — for (const TObjectPtr<UPCGManagedResource>& Resource : ConstructionContainerHelper.GetConstManagedResourcesNoLock())
3869       Если (Resource)
3871         Объявляет — UPCGManagedResource* DuplicatedResource = CastChecked<UPCGManagedResource>(StaticDuplicateObject(Resource, PCGComponent, FName()));
3872         Вызывает DuplicatedResource->PostApplyToComponent()
3873         Вызывает DuplicatedResources.Add(DuplicatedResource)
3875         Ветка препроцессора — #if WITH_EDITOR
3876           Вызывает GeneratedResourceMapping.Add(Resource, DuplicatedResource)
3881     Если (DuplicatedResources.Num() > 0)
3883       Вызывает PCGComponent->SetManagedResources(MoveTemp(DuplicatedResources))
3886     Ветка препроцессора — #if WITH_EDITOR
3888       Записывает в PCGComponent->bDirtyGenerated значение ConstructionSourceComponent->bDirtyGenerated
3890       Объявляет — TArray<TObjectPtr<UPCGManagedResource>> DuplicateLoadedPreviewResources;
3891       Перебор — for (const TObjectPtr<UPCGManagedResource>& Resource : ConstructionContainerHelper.GetConstLoadedPreviewResourcesNoLock())
3893         Если (Resource)
3895           Объявляет — UPCGManagedResource* DuplicatedResource = nullptr;
3896           Если (TObjectPtr<UPCGManagedResource>* FoundDuplicate = GeneratedResourceMapping.Find(Resource))
3898             Записывает в DuplicatedResource значение *FoundDuplicate
3900           Иначе
3902             Записывает в DuplicatedResource значение CastChecked<UPCGManagedResource>(StaticDuplicateObject(Resource, PCGComponent, FName()))
3903             Вызывает DuplicatedResource->PostApplyToComponent()
3905           Вызывает DuplicateLoadedPreviewResources.Add(DuplicatedResource)
3909       Если (DuplicateLoadedPreviewResources.Num() > 0)
3911         Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(PCGComponent);
3912         Вызывает ContainerHelper.SetLoadedPreviewResourcesNoLock(MoveTemp(DuplicateLoadedPreviewResources))
3915       Записывает в PCGComponent->LoadedPreviewGeneratedGraphOutput значение ConstructionSourceComponent->LoadedPreviewGeneratedGraphOutput
3917       Перебор — for (FPCGTaggedData& LoadedPreviewTaggedData : PCGComponent->LoadedPreviewGeneratedGraphOutput.TaggedData)
3919         Если (LoadedPreviewTaggedData.Data)
3921           Записывает в LoadedPreviewTaggedData.Data значение CastChecked<UPCGData>(StaticDuplicateObject(LoadedPreviewTaggedData.Data.Get(), PCGComponent))
3925       Записывает в PCGComponent->bWasGeneratedThisSession значение ConstructionSourceComponent->bWasGeneratedThisSession
3927       Записывает в PCGComponent->ExecutionInspection.InspectionCounter значение ConstructionSourceComponent->ExecutionInspection.InspectionCounter
3928       Записывает в PCGComponent->TrackingPriority значение PCGComponent::RoundTrackingPriority(PCGComponent->TrackingPriority)
3932   Ветка препроцессора — #if WITH_EDITOR
3934     Если (PCGComponent->GraphInstance)
3936       Вызывает PCGComponent->GraphInstance->SetupCallbacks()
3937       Вызывает PCGComponent->GraphInstance->OnGraphChangedDelegate.RemoveAll(PCGComponent)
3938       Вызывает PCGComponent->GraphInstance->OnGraphChangedDelegate.AddUObject(PCGComponent, &UPCGComponent::OnGraphChanged)
3942   Объявляет — bool bDoActorMapping = PCGComponent->bGenerated || PCGHelpers::IsRuntimeOrPIE();
3945   Вызывает PCGComponent->RefreshSchedulingPolicy()
3948   Объявляет — UPCGSubsystem* Subsystem = PCGComponent->GetSubsystem();
3949   Если (Subsystem && ConstructionSourceComponent)
3951     Вызывает Subsystem->RemapExecutionSource(ConstructionSourceComponent, PCGComponent, bDoActorMapping)
3954   Ветка препроцессора — #if WITH_EDITOR
3956     Если (ConstructionSourceComponent)
3958       Если (ConstructionSourceComponent->GraphInstance)
3960         Вызывает ConstructionSourceComponent->GraphInstance->TeardownCallbacks()
3965     Вызывает PCGComponent->ChangeTransientState(PCGComponent->CurrentEditingMode)
3971     Если (!ConstructionSourceComponent || !ConstructionSourceComponent->HasAllFlags(RF_WasLoaded))
3973       Вызывает PCGComponent->Refresh()
3978   Если (ConstructionSourceComponent)
3980     Записывает в PCGComponent->SourceDataContainer значение ConstructionSourceComponent->SourceDataContainer
```

<a id="sym-570478"></a>

## FPCGComponentInstanceData::ApplyToComponent::__anonb22d30b02402

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3842 · function

```
FPCGComponentInstanceData::ApplyToComponent::__anonb22d30b02402(const TArray<FPCGTrackedKeyInstanceData>& InTrackingKeys, FPCGSelectionKeyToSettingsMap& OutKeysToSettingsMap)
```

Лямбда AST · строки 3842–3848

```
3841 Захват лямбды — []
3843 Вызывает OutKeysToSettingsMap.Empty()
3844 Перебор — for(const FPCGTrackedKeyInstanceData& InstanceData : InTrackingKeys)
3846   Вызывает OutKeysToSettingsMap.FindOrAdd(InstanceData.SelectionKey).Add({ InstanceData.Settings , InstanceData.bValue })
```

<a id="sym-570479"></a>

## FPCGComponentInstanceData::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGComponent.cpp, строка 3985 · function

```
void FPCGComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3985–3990

```
3987 Вызывает Super::AddReferencedObjects(Collector)
3989 Вызывает Collector.AddReferencedObject(SourceComponent)
```

<a id="sym-570480"></a>

## FPCGComponentExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 12 · function

```
UPCGData * FPCGComponentExecutionState::GetSelfData() const
```

AST · строки 12–16

```
14 Вызывает check(Component)
15 Возвращает Component->GetActorPCGData()
```

<a id="sym-570481"></a>

## FPCGComponentExecutionState::GetSeed

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 18 · function

```
int32 FPCGComponentExecutionState::GetSeed() const
```

AST · строки 18–22

```
20 Вызывает check(Component)
21 Возвращает Component->Seed
```

<a id="sym-570482"></a>

## FPCGComponentExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 24 · function

```
FString FPCGComponentExecutionState::GetDebugName() const
```

AST · строки 24–28

```
26 Вызывает check(Component && Component->GetOwner())
27 Возвращает Component->GetOwner()->GetName()
```

<a id="sym-570483"></a>

## FPCGComponentExecutionState::GetTransform

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 30 · function

```
FTransform FPCGComponentExecutionState::GetTransform() const
```

AST · строки 30–34

```
32 Вызывает check(Component && Component->GetOwner())
33 Возвращает Component->GetOwner()->GetTransform()
```

<a id="sym-570484"></a>

## FPCGComponentExecutionState::GetOriginalTransform

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 36 · function

```
FTransform FPCGComponentExecutionState::GetOriginalTransform() const
```

AST · строки 36–46

```
38 Если (IPCGGraphExecutionSource* OriginalSource = GetOriginalSource())
40   Возвращает OriginalSource->GetExecutionState().GetTransform()
42 Иначе
44   Возвращает GetTransform()
```

<a id="sym-570485"></a>

## FPCGComponentExecutionState::GetWorld

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 48 · function

```
UWorld * FPCGComponentExecutionState::GetWorld() const
```

AST · строки 48–52

```
50 Вызывает check(Component)
51 Возвращает Component->GetWorld()
```

<a id="sym-570486"></a>

## FPCGComponentExecutionState::GetTarget

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 54 · function

```
UObject * FPCGComponentExecutionState::GetTarget() const
```

AST · строки 54–58

```
56 Вызывает check(Component)
57 Возвращает Component->GetOwner()
```

<a id="sym-570487"></a>

## FPCGComponentExecutionState::IsActive

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 60 · function

```
bool FPCGComponentExecutionState::IsActive() const
```

AST · строки 60–64

```
62 Вызывает check(Component)
63 Возвращает Component->bActivated
```

<a id="sym-570488"></a>

## FPCGComponentExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 66 · function

```
bool FPCGComponentExecutionState::HasAuthority() const
```

AST · строки 66–70

```
68 Вызывает check(Component && Component->GetOwner())
69 Возвращает Component->GetOwner()->HasAuthority()
```

<a id="sym-570489"></a>

## FPCGComponentExecutionState::GetBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 72 · function

```
FBox FPCGComponentExecutionState::GetBounds() const
```

AST · строки 72–76

```
74 Вызывает check(Component)
75 Возвращает Component->GetGridBounds()
```

<a id="sym-570490"></a>

## FPCGComponentExecutionState::GetOriginalBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 78 · function

```
FBox FPCGComponentExecutionState::GetOriginalBounds() const
```

AST · строки 78–82

```
80 Вызывает check(Component)
81 Возвращает Component->GetOriginalGridBounds()
```

<a id="sym-570491"></a>

## FPCGComponentExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 84 · function

```
FBox FPCGComponentExecutionState::GetLocalSpaceBounds() const
```

AST · строки 84–88

```
86 Вызывает check(Component)
87 Возвращает Component->GetLocalSpaceBounds()
```

<a id="sym-570492"></a>

## FPCGComponentExecutionState::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 90 · function

```
FBox FPCGComponentExecutionState::GetOriginalLocalSpaceBounds() const
```

AST · строки 90–94

```
92 Вызывает check(Component)
93 Возвращает Component->GetOriginalLocalSpaceBounds()
```

<a id="sym-570493"></a>

## FPCGComponentExecutionState::GetTotalBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 96 · function

```
FBox FPCGComponentExecutionState::GetTotalBounds() const
```

AST · строки 96–100

```
98 Вызывает check(Component)
99 Возвращает Component->GetTotalBounds()
```

<a id="sym-570494"></a>

## FPCGComponentExecutionState::Use2DGrid

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 102 · function

```
bool FPCGComponentExecutionState::Use2DGrid() const
```

AST · строки 102–106

```
104 Вызывает check(Component)
105 Возвращает Component->Use2DGrid()
```

<a id="sym-570495"></a>

## FPCGComponentExecutionState::GetGraph

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 108 · function

```
UPCGGraph * FPCGComponentExecutionState::GetGraph() const
```

AST · строки 108–112

```
110 Вызывает check(Component)
111 Возвращает Component->GetGraph()
```

<a id="sym-570496"></a>

## FPCGComponentExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 114 · function

```
UPCGGraphInstance * FPCGComponentExecutionState::GetGraphInstance() const
```

AST · строки 114–118

```
116 Вызывает check(Component)
117 Возвращает Component->GetGraphInstance()
```

<a id="sym-570497"></a>

## FPCGComponentExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 120 · function

```
void FPCGComponentExecutionState::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

AST · строки 120–124

```
122 Вызывает check(Component)
123 Вызывает Component->OnProcessGraphAborted(bQuiet, bCleanupUnusedResources)
```

<a id="sym-570498"></a>

## FPCGComponentExecutionState::Cancel

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 126 · function

```
void FPCGComponentExecutionState::Cancel()
```

AST · строки 126–130

```
128 Вызывает check(Component)
129 Вызывает Component->CancelGeneration()
```

<a id="sym-570499"></a>

## FPCGComponentExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 132 · function

```
bool FPCGComponentExecutionState::IsGenerating() const
```

AST · строки 132–136

```
134 Вызывает check(Component)
135 Возвращает Component->IsGenerating()
```

<a id="sym-570500"></a>

## FPCGComponentExecutionState::IsGenerated

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 138 · function

```
bool FPCGComponentExecutionState::IsGenerated() const
```

AST · строки 138–142

```
140 Вызывает check(Component)
141 Возвращает Component->bGenerated
```

<a id="sym-570501"></a>

## FPCGComponentExecutionState::GetGeneratedBounds

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 144 · function

```
FBox FPCGComponentExecutionState::GetGeneratedBounds() const
```

AST · строки 144–148

```
146 Вызывает check(Component)
147 Возвращает Component->GetLastGeneratedBounds()
```

<a id="sym-570502"></a>

## FPCGComponentExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 150 · function

```
void FPCGComponentExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

AST · строки 150–154

```
152 Вызывает check(Component)
153 Вызывает Component->ExecutePreGraph(InContext)
```

<a id="sym-570503"></a>

## FPCGComponentExecutionState::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 156 · function

```
bool FPCGComponentExecutionState::IsManagedByRuntimeGenSystem() const
```

AST · строки 156–160

```
158 Вызывает check(Component)
159 Возвращает Component->IsManagedByRuntimeGenSystem()
```

<a id="sym-570504"></a>

## FPCGComponentExecutionState::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 162 · function

```
const UPCGSchedulingPolicyBase * FPCGComponentExecutionState::GetRuntimeGenSchedulingPolicy() const
```

AST · строки 162–166

```
164 Вызывает check(Component)
165 Возвращает Component->GetRuntimeGenSchedulingPolicy()
```

<a id="sym-570505"></a>

## FPCGComponentExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 168 · function

```
const FPCGRuntimeGenerationRadii & FPCGComponentExecutionState::GetGenerationRadii() const
```

Границы Ctags · строки 168–172

```
170 Вызывает check(Component)
171 Возвращает Component->GetGenerationRadii()
```

<a id="sym-570506"></a>

## FPCGComponentExecutionState::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 174 · function

```
double FPCGComponentExecutionState::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

AST · строки 174–178

```
176 Вызывает check(Component)
177 Возвращает Component->GetGenerationRadiusFromGrid(InGrid)
```

<a id="sym-570507"></a>

## FPCGComponentExecutionState::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 180 · function

```
double FPCGComponentExecutionState::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

AST · строки 180–184

```
182 Вызывает check(Component)
183 Возвращает Component->GetCleanupRadiusFromGrid(InGrid)
```

<a id="sym-570508"></a>

## FPCGComponentExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 186 · function

```
IPCGGraphExecutionSource * FPCGComponentExecutionState::GetOriginalSource() const
```

AST · строки 186–190

```
188 Вызывает check(Component)
189 Возвращает Component->GetOriginalComponent()
```

<a id="sym-570509"></a>

## FPCGComponentExecutionState::GetLocalSource

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 192 · function

```
IPCGGraphExecutionSource * FPCGComponentExecutionState::GetLocalSource(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

AST · строки 192–205

```
194 Вызывает check(Component)
196 Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(GetSubsystem()))
198   Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(GetOriginalSource()))
200     Возвращает Subsystem->GetLocalComponent(GridDescriptor, CellCoords, OriginalComponent)
204 Возвращает nullptr
```

<a id="sym-570510"></a>

## FPCGComponentExecutionState::IsPartitioned

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 207 · function

```
bool FPCGComponentExecutionState::IsPartitioned() const
```

AST · строки 207–211

```
209 Вызывает check(Component)
210 Возвращает Component->IsPartitioned()
```

<a id="sym-570511"></a>

## FPCGComponentExecutionState::IsLocalSource

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 213 · function

```
bool FPCGComponentExecutionState::IsLocalSource() const
```

AST · строки 213–217

```
215 Вызывает check(Component)
216 Возвращает Component->IsLocalComponent()
```

<a id="sym-570512"></a>

## FPCGComponentExecutionState::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 219 · function

```
FPCGGridDescriptor FPCGComponentExecutionState::GetGridDescriptor(uint32 InGridSize) const
```

AST · строки 219–223

```
221 Вызывает check(Component)
222 Возвращает Component->GetGridDescriptor(InGridSize)
```

<a id="sym-570513"></a>

## FPCGComponentExecutionState::GetGenerationGridSize

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 225 · function

```
uint32 FPCGComponentExecutionState::GetGenerationGridSize() const
```

AST · строки 225–229

```
227 Вызывает check(Component)
228 Возвращает (IsPartitioned() || IsLocalSource()) ? Component->GetGenerationGridSize() : PCGHiGenGrid::UninitializedGridSize()
```

<a id="sym-570514"></a>

## FPCGComponentExecutionState::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 231 · function

```
FIntVector FPCGComponentExecutionState::GetGenerationGridCoords() const
```

AST · строки 231–241

```
233 Вызывает check(Component)
235 Если (APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(Component->GetOwner()))
237   Возвращает PartitionActor->GetGridCoord()
240 Возвращает FIntVector::ZeroValue
```

<a id="sym-570515"></a>

## FPCGComponentExecutionState::IsInPreviewMode

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 243 · function

```
bool FPCGComponentExecutionState::IsInPreviewMode() const
```

AST · строки 243–247

```
245 Вызывает check(Component)
246 Возвращает Component->IsInPreviewMode()
```

<a id="sym-570516"></a>

## FPCGComponentExecutionState::GetGenerationTaskId

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 249 · function

```
FPCGTaskId FPCGComponentExecutionState::GetGenerationTaskId() const
```

AST · строки 249–253

```
251 Вызывает check(Component)
252 Возвращает Component->GetGenerationTaskId()
```

<a id="sym-570517"></a>

## FPCGComponentExecutionState::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 255 · function

```
void FPCGComponentExecutionState::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData) const
```

AST · строки 255–259

```
257 Вызывает check(Component)
258 Вызывает Component->StoreOutputDataForPin(InResourceKey, InData)
```

<a id="sym-570518"></a>

## FPCGComponentExecutionState::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 261 · function

```
const FPCGDataCollection * FPCGComponentExecutionState::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

AST · строки 261–265

```
263 Вызывает check(Component)
264 Возвращает Component->RetrieveOutputDataForPin(InResourceKey)
```

<a id="sym-570519"></a>

## FPCGComponentExecutionState::OnManagedResourceAdded

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 267 · function

```
void FPCGComponentExecutionState::OnManagedResourceAdded(UPCGManagedResource * InResource)
```

AST · строки 267–271

```
269 Вызывает check(Component)
270 Вызывает Component->OnManagedResourceAdded(InResource)
```

<a id="sym-570520"></a>

## FPCGComponentExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 273 · function

```
FPCGManagedResourceContainer * FPCGComponentExecutionState::GetManagedResourceContainer()
```

AST · строки 273–277

```
275 Вызывает check(Component)
276 Возвращает &Component->ManagedResourceContainer
```

<a id="sym-570521"></a>

## FPCGComponentExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 279 · function

```
FTransactionallySafeCriticalSection * FPCGComponentExecutionState::GetManagedResourceContainerLock()
```

AST · строки 279–283

```
281 Вызывает check(Component)
282 Возвращает &Component->GeneratedResourcesLock
```

<a id="sym-570522"></a>

## FPCGComponentExecutionState::Generate

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 285 · function

```
FPCGTaskId FPCGComponentExecutionState::Generate(const FGenerateParams & InGenerateParams)
```

AST · строки 285–292

```
287 Вызывает check(Component)
289 Объявляет — const uint32 Grid = InGenerateParams.bGenerateLocalSources ? PCGHiGenGrid::UninitializedGridSize() : GetGenerationGridSize();
290 Объявляет — const EPCGComponentGenerationTrigger GenTrigger = IsManagedByRuntimeGenSystem() ? EPCGComponentGenerationTrigger::GenerateAtRuntime : EPCGComponentGenerationTrigger::GenerateOnDemand;
291 Возвращает Component->GenerateLocalGetTaskId(GenTrigger, InGenerateParams.bEvenIfAlreadyGenerated, Grid, InGenerateParams.Dependencies)
```

<a id="sym-570523"></a>

## FPCGComponentExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 294 · function

```
FPCGSourceDataContainer * FPCGComponentExecutionState::GetSourceDataContainer()
```

AST · строки 294–298

```
296 Вызывает check(Component)
297 Возвращает &Component->SourceDataContainer
```

<a id="sym-570524"></a>

## FPCGComponentExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 300 · function

```
const FPCGSourceDataContainer * FPCGComponentExecutionState::GetSourceDataContainer() const
```

AST · строки 300–304

```
302 Вызывает check(Component)
303 Возвращает &Component->SourceDataContainer
```

<a id="sym-570525"></a>

## FPCGComponentExecutionState::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 307 · function

```
FPCGTaskId FPCGComponentExecutionState::GenerateLocalGetTaskId(EPCGHiGenGrid Grid)
```

AST · строки 307–314

```
309 Объявляет — FGenerateParams GenerateParams;
310 Записывает в GenerateParams.bEvenIfAlreadyGenerated значение true
311 Записывает в GenerateParams.bGenerateLocalSources значение Grid == EPCGHiGenGrid::Uninitialized
313 Возвращает Generate(GenerateParams)
```

<a id="sym-570526"></a>

## FPCGComponentExecutionState::Cleanup

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 316 · function

```
FPCGTaskId FPCGComponentExecutionState::Cleanup(const FCleanupParams & InCleanupParams)
```

AST · строки 316–334

```
318 Вызывает check(Component)
320 Если (InCleanupParams.bImmediate)
322   Вызывает Component->CleanupLocalImmediate(InCleanupParams.bReleaseManagedResources, InCleanupParams.bCleanupLocalSources)
323   Возвращает InvalidPCGTaskId
327 Если (!InCleanupParams.bCleanupLocalSources && IsPartitioned())
329   Вызывает UE_LOGF(LogPCG, Warning, "Tried to schedule cleanup on a partitioned original execution source with bCleanupLocalSources=false, but that is not supported. Local components will be cleaned up.")
333 Возвращает Component->CleanupLocal(InCleanupParams.bReleaseManagedResources, InCleanupParams.Dependencies)
```

<a id="sym-570527"></a>

## FPCGComponentExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 337 · function

```
const PCGUtils::FExtraCapture & FPCGComponentExecutionState::GetExtraCapture() const
```

Границы Ctags · строки 337–341

```
339 Вызывает check(Component)
340 Возвращает Component->ExtraCapture
```

<a id="sym-570528"></a>

## FPCGComponentExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 343 · function

```
PCGUtils::FExtraCapture & FPCGComponentExecutionState::GetExtraCapture()
```

Границы Ctags · строки 343–347

```
345 Вызывает check(Component)
346 Возвращает Component->ExtraCapture
```

<a id="sym-570529"></a>

## FPCGComponentExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 349 · function

```
const FPCGGraphExecutionInspection & FPCGComponentExecutionState::GetInspection() const
```

Границы Ctags · строки 349–353

```
351 Вызывает check(Component)
352 Возвращает Component->ExecutionInspection
```

<a id="sym-570530"></a>

## FPCGComponentExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 355 · function

```
FPCGGraphExecutionInspection & FPCGComponentExecutionState::GetInspection()
```

Границы Ctags · строки 355–359

```
357 Вызывает check(Component)
358 Возвращает Component->ExecutionInspection
```

<a id="sym-570531"></a>

## FPCGComponentExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 363 · function

```
void FPCGComponentExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

AST · строки 363–367

```
365 Вызывает check(Component)
366 Вызывает Component->RegisterDynamicTracking(InSettings, InDynamicKeysAndCulling)
```

<a id="sym-570532"></a>

## FPCGComponentExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 369 · function

```
void FPCGComponentExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

AST · строки 369–373

```
371 Вызывает check(Component)
372 Вызывает Component->RegisterDynamicTracking(InKeysToSettings)
```

<a id="sym-570533"></a>

## FPCGComponentExecutionState::GatherTrackingKeys

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 375 · function

```
TArray<FPCGSelectionKey> FPCGComponentExecutionState::GatherTrackingKeys() const
```

AST · строки 375–379

```
377 Вызывает check(Component)
378 Возвращает Component->GatherTrackingKeys()
```

<a id="sym-570534"></a>

## FPCGComponentExecutionState::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 381 · function

```
bool FPCGComponentExecutionState::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

AST · строки 381–385

```
383 Вызывает check(Component)
384 Возвращает Component->IsKeyTrackedAndCulled(Key, bOutIsCulled)
```

<a id="sym-570535"></a>

## FPCGComponentExecutionState::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 387 · function

```
void FPCGComponentExecutionState::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

AST · строки 387–391

```
389 Вызывает check(Component)
390 Вызывает Component->ApplyToEachSettings(InKey, InCallback)
```

<a id="sym-570536"></a>

## FPCGComponentExecutionState::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 393 · function

```
void FPCGComponentExecutionState::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

AST · строки 393–397

```
395 Вызывает check(Component)
396 Вызывает Component->ChangeTracker.AddLocalSourceDynamicTrackingKeys(LocalSourceDynamicTrackingKeys)
```

<a id="sym-570537"></a>

## FPCGComponentExecutionState::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 399 · function

```
void FPCGComponentExecutionState::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

AST · строки 399–403

```
401 Вызывает check(Component)
402 Вызывает Component->ChangeTracker.AddLocalSourceCurrentTrackingKeys(LocalSourceCurrentExecutionTrackingKeys, LocalSourceCurrentExecutionTrackingSettings)
```

<a id="sym-570538"></a>

## FPCGComponentExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 405 · function

```
bool FPCGComponentExecutionState::IsRefreshInProgress() const
```

AST · строки 405–409

```
407 Вызывает check(Component)
408 Возвращает Component->IsRefreshInProgress()
```

<a id="sym-570539"></a>

## FPCGComponentExecutionState::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 411 · function

```
bool FPCGComponentExecutionState::WasGeneratedThisSession() const
```

AST · строки 411–415

```
413 Вызывает check(Component)
414 Возвращает Component->WasGeneratedThisSession()
```

<a id="sym-570540"></a>

## FPCGComponentExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Private/PCGComponentExecutionState.cpp, строка 417 · function

```
FPCGDynamicTrackingPriority FPCGComponentExecutionState::GetDynamicTrackingPriority() const
```

AST · строки 417–429

```
419 Вызывает check(Component)
422 Объявляет — double Fraction = static_cast<double>(GetTypeHash(Component->GetPathName())) / std::numeric_limits<uint32>::max();
425 Обновляет Fraction операцией /= с 16384
428 Возвращает Component->TrackingPriority >= 0 ? (double)Component->TrackingPriority + Fraction : (double)Component->TrackingPriority - Fraction
```

<a id="sym-570541"></a>

## FPCGContext::~FPCGContext

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 42 · function

```
FPCGContext::~FPCGContext()
```

AST · строки 42–60

```
45 Вызывает InputData.Reset()
46 Вызывает OutputData.Reset()
48 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
50   Вызывает Executor->RemoveReleasedContextForGC(this)
55 Вызывает ensureMsgf(!Handle, TEXT("FPCGContext deleted without first setting the Handle to nullptr, probably a delete that should be replaced by a FPCGContext::Release call"))
56 Если (Handle)
58   Записывает в Handle->Context значение nullptr
```

<a id="sym-570542"></a>

## FPCGContextHandle::~FPCGContextHandle

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 62 · function

```
FPCGContextHandle::~FPCGContextHandle()
```

AST · строки 62–68

```
64 Если (Context)
66   Операция — delete Context
```

<a id="sym-570543"></a>

## FPCGContext::InitFromParams

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 70 · function

```
void FPCGContext::InitFromParams(const FPCGInitializeElementParams & InParams)
```

AST с фрагментами · строки 70–79

```
72 Записывает в ExecutionSource значение InParams.ExecutionSource
73 Записывает в InputData значение *InParams.InputData
74 Записывает в Node значение InParams.Node
76 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SourceComponent = Cast<UPCGComponent>(ExecutionSource.Get());
78 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-570544"></a>

## FPCGContext::NewPointData_AnyThread

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 81 · function

```
UPCGBasePointData * FPCGContext::NewPointData_AnyThread(FPCGContext * Context)
```

AST · строки 81–91

```
83 Если (CVarPCGEnablePointArrayData.GetValueOnAnyThread())
85   Возвращает NewObject_AnyThread<UPCGPointArrayData>(Context)
87 Иначе
89   Возвращает NewObject_AnyThread<UPCGPointData>(Context)
```

<a id="sym-570545"></a>

## FPCGContext::GetDefaultPointDataClass

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 93 · function

```
TSubclassOf<UPCGBasePointData> FPCGContext::GetDefaultPointDataClass()
```

AST · строки 93–97

```
95 Возвращает CVarPCGEnablePointArrayData.GetValueOnAnyThread() ? UPCGPointArrayData::StaticClass() : UPCGPointData::StaticClass()
```

<a id="sym-570546"></a>

## FPCGContext::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 99 · function

```
FPCGTaskId FPCGContext::GetGraphExecutionTaskId() const
```

AST · строки 99–103

```
101 Объявляет — const FPCGStack* StackPtr = GetStack();
102 Возвращает ensure(StackPtr) ? StackPtr->GetGraphExecutionTaskId() : InvalidPCGTaskId
```

<a id="sym-570547"></a>

## FPCGContext::GetTaskName

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 105 · function

```
FString FPCGContext::GetTaskName() const
```

AST · строки 105–136

```
107 Если (Node)
109   Объявляет — const FName NodeName = ((Node->NodeTitle != NAME_None) ? Node->NodeTitle : Node->GetFName());
112   Объявляет — thread_local bool bIsResolvingTaskName = false;
113   Если (bIsResolvingTaskName)
115     Возвращает NodeName.ToString()
118   Объявляет — TGuardValue<bool> RecursionGuard(/*ReferenceValue=*/bIsResolvingTaskName, /*NewValue=*/true);
120   Объявляет — const UPCGSettings* Settings = GetInputSettings<UPCGSettings>();
121   Объявляет — const FString NodeAdditionalInformation = Settings ? Settings->GetAdditionalTitleInformation() : FString();
123   Если (NodeAdditionalInformation.IsEmpty() || NodeAdditionalInformation == NodeName)
125     Возвращает NodeName.ToString()
127   Иначе
129     Возвращает FString::Printf(TEXT("%s (%s)"), *NodeName.ToString(), *NodeAdditionalInformation)
132 Иначе
134   Возвращает TEXT("Anonymous task")
```

<a id="sym-570548"></a>

## FPCGContext::GetSeed

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 138 · function

```
int FPCGContext::GetSeed() const
```

AST · строки 138–152

```
140 Если (const UPCGSettings* Settings = GetInputSettings<UPCGSettings>())
142   Возвращает Settings->GetSeed(ExecutionSource.Get())
144 Иначе
144   Если (ExecutionSource.IsValid())
146     Возвращает ExecutionSource->GetExecutionState().GetSeed()
148   Иначе
150     Возвращает PCGValueConstants::DefaultSeed
```

<a id="sym-570549"></a>

## FPCGContext::GetComponentName

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 154 · function

```
FString FPCGContext::GetComponentName() const
```

Возвращает результат GetExecutionSourceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает GetExecutionSourceName()
```

<a id="sym-570550"></a>

## FPCGContext::GetExecutionSourceName

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 159 · function

```
FString FPCGContext::GetExecutionSourceName() const
```

AST · строки 159–162

```
161 Возвращает PCGLog::GetExecutionSourceName(ExecutionSource.Get(), /*bUseLabel=*/false, /*InDefaultName=*/TEXT("Non-PCG Component"))
```

<a id="sym-570551"></a>

## FPCGContext::GetTargetActor

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 164 · function

```
AActor * FPCGContext::GetTargetActor(const UPCGSpatialData * InSpatialData) const
```

AST · строки 164–174

```
166 Если (InSpatialData && InSpatialData->TargetActor.Get())
168   Возвращает InSpatialData->TargetActor.Get()
170 Иначе
172   Возвращает GetTypedExecutionTarget<AActor>()
```

<a id="sym-570552"></a>

## FPCGContext::GetExecutionTarget

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 176 · function

```
UObject * FPCGContext::GetExecutionTarget() const
```

AST · строки 176–186

```
178 Если (IPCGGraphExecutionSource* ExecutionSourcePtr = ExecutionSource.Get())
180   Возвращает ExecutionSourcePtr->GetExecutionState().GetTarget()
182 Иначе
184   Возвращает nullptr
```

<a id="sym-570553"></a>

## FPCGContext::GetInputSettingsInterface

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 188 · function

```
const UPCGSettingsInterface * FPCGContext::GetInputSettingsInterface() const
```

AST · строки 188–198

```
190 Если (Node)
192   Возвращает InputData.GetSettingsInterface(Node->GetSettingsInterface())
194 Иначе
196   Возвращает InputData.GetSettingsInterface()
```

<a id="sym-570554"></a>

## FPCGContext::IsInitializingSettings

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 200 · function

```
bool FPCGContext::IsInitializingSettings()
```

AST · строки 200–203

```
202 Возвращает PCGContextHelpers::bIsInitializingSettings
```

<a id="sym-570555"></a>

## FPCGContext::InitializeSettings

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 205 · function

```
void FPCGContext::InitializeSettings(bool bSkipPostLoad)
```

AST с фрагментами · строки 205–348

```
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGContext::InitializeSettings)
209 Если (SettingsWithOverride)
211   Завершает вызов без значения
215 Записывает в PCGContextHelpers::bIsInitializingSettings значение true
216 Операция — ON_SCOPE_EXIT { PCGContextHelpers::bIsInitializingSettings = false; }
221 Если (const UPCGSettings* NodeSettings = GetOriginalSettings<UPCGSettings>())
224   Если (!NodeSettings->bEnabled)
226     Завершает вызов без значения
230   Объявляет — const TArray<FPCGSettingsOverridableParam>& OverridableParams = NodeSettings->OverridableParams();
231   Если (!OverridableParams.IsEmpty())
233     Объявляет — bool bHasParamConnected = !InputData.GetParamsByPin(PCGPinConstants::DefaultParamsLabel).IsEmpty();
235     Объявляет — int32 Index = 0;
236     Цикл с условием — while (!bHasParamConnected && Index < OverridableParams.Num())
238       Обновляет bHasParamConnected операцией |= с !InputData.GetParamsByPin(OverridableParams[Index++].Label).IsEmpty()
241     Если (bHasParamConnected)
245       Если (NodeSettings->HasAnyOverridableHardReferences())
247         Перебор — for (const FPCGSettingsOverridableParam& Param : OverridableParams)
250           Если (!Param.IsHardReferenceOverride())
252             Переходит к следующей итерации — continue;
255           Объявляет — PCGAttributeAccessorHelpers::AccessorParamResult AccessorResult{};
256           Объявляет — TUniquePtr<const IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult(InputData, Param, &AccessorResult);
259           Если (!AttributeAccessor.IsValid())
261             Переходит к следующей итерации — continue;
265           Объявляет — TArray<FSoftObjectPath> ObjectPaths;
266           Если (ensure(Param.NumContainers <= 1))
268             Если (Param.NumContainers == 1 && ensure(AccessorResult.Keys.IsValid()))
270               Вызывает ObjectPaths.SetNum(AccessorResult.Keys->GetNum())
271               Если (!AttributeAccessor->GetRange<FSoftObjectPath>(ObjectPaths, 0, *AccessorResult.Keys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
273                 Переходит к следующей итерации — continue;
276             Иначе
278               Если (!PCGAttributeAccessorHelpers::GetOverrideParamValue(*AttributeAccessor, ObjectPaths.Emplace_GetRef()))
280                 Переходит к следующей итерации — continue;
284             Объявляет — FGCScopeGuard GCScope;
285             Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
287               Если (!ObjectPath.ResolveObject())
290                 Вызывает RequestToRunOnMainThread()
291                 Выходит из ближайшего цикла или switch — break;
296           Если (CanExecuteOnlyOnMainThread())
298             Выходит из ближайшего цикла или switch — break;
303       Объявляет — FObjectDuplicationParameters DuplicateParams(const_cast<UPCGSettings*>(NodeSettings), GetTransientPackage());
304       Записывает в DuplicateParams.bSkipPostLoad значение bSkipPostLoad
305       Записывает в DuplicateParams.ApplyFlags значение RF_Transient
310       Обновляет DuplicateParams.FlagMask операцией &= с ~(RF_WasLoaded | RF_LoadCompleted | RF_Transactional)
312       Объявляет — TMap<UObject*, UObject*> CreatedObjects;
313       Записывает в DuplicateParams.CreatedObjects значение &CreatedObjects
316       Объявляет — FGCScopeGuard Scope;
317       Записывает в SettingsWithOverride значение Cast<UPCGSettings>(StaticDuplicateObjectEx(DuplicateParams))
320       Объявляет — const bool bIsInGameThread = IsInGameThread();
321       Перебор — for (auto& KeyValuePair : CreatedObjects)
323         Если (KeyValuePair.Value)
325           Если (!bIsInGameThread)
328             Вызывает AsyncObjects.Add(KeyValuePair.Value)
331           Если (bSkipPostLoad)
334             Вызывает KeyValuePair.Value->ClearFlags(EObjectFlags::RF_NeedPostLoad | EObjectFlags::RF_NeedPostLoadSubobjects)
340       Записывает в SettingsWithOverride->Seed значение NodeSettings->Seed
341       Записывает в SettingsWithOverride->OriginalSettings значение NodeSettings
344       Вызывает SettingsWithOverride->OnOverrideSettingsDuplicated(bSkipPostLoad)
```

<a id="sym-570556"></a>

## FPCGContext::OverrideSettings

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 350 · function

```
void FPCGContext::OverrideSettings()
```

AST с фрагментами · строки 350–517

```
352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGContext::OverrideSettings)
355 Вызывает check(!bMustRunOnMainThread || IsInGameThread())
356 Записывает в bMustRunOnMainThread значение false
359 Объявляет — const UPCGSettings* OriginalSettings = GetOriginalSettings<UPCGSettings>();
361 Если (!SettingsWithOverride || !OriginalSettings)
363   Завершает вызов без значения
366 Перебор — for (const FPCGSettingsOverridableParam& Param : OriginalSettings->OverridableParams())
368   Если (!ensure(!Param.Properties.IsEmpty()))
370     Вызывает PCGE_LOG_C(Error, GraphAndLog, this, FText::Format(LOCTEXT("ParamPropertyIsEmpty", "Override pin '{0}' has no property set, we can't override it."), FText::FromName(Param.Label)))
371     Переходит к следующей итерации — continue;
375   Объявляет — void* Container = nullptr;
377   Если (!Param.PropertyClass)
379     Переходит к следующей итерации — continue;
382   Если (!SettingsWithOverride->GetClass()->IsChildOf(Param.PropertyClass))
384     Объявляет — UObject* ObjectPtr = GetExternalContainerForOverridableParam(Param);
386     Если (ObjectPtr && ObjectPtr->IsA(Param.Properties[0]->GetOwnerClass()))
388       Записывает в Container значение ObjectPtr
390     Иначе
390       Если (!ObjectPtr)
392         Объявляет — FStructView StructView = GetExternalStructContainerForOverridableParam(Param);
393         Если (StructView.IsValid() && StructView.GetScriptStruct() == Param.Properties[0]->GetOwnerStruct())
395           Записывает в Container значение StructView.GetMemory()
397         Иначе
397           Если (!StructView.IsValid())
399             Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // It's the responsability of the callee to make sure we have a valid memory space to read from. Container = GetUnsafeExternalContainerForOverridableParam(Param);
402             Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
406   Иначе
408     Если (!SettingsWithOverride->IsA(Param.Properties[0]->GetOwnerClass()))
410       Переходит к следующей итерации — continue;
413     Записывает в Container значение SettingsWithOverride.Get()
416   Если (!Container)
418     Переходит к следующей итерации — continue;
421   Объявляет — PCGAttributeAccessorHelpers::AccessorParamResult AccessorResult{};
422   Объявляет — TUniquePtr<const IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateConstAccessorForOverrideParamWithResult(InputData, Param, &AccessorResult);
424   Объявляет — const FName AttributeName = AccessorResult.AttributeName;
427   Если (!AttributeAccessor)
430     Если (AccessorResult.bPinConnected)
432       Вызывает PCGE_LOG_C(Warning, GraphAndLog, this, FText::Format(LOCTEXT("AttributeNotFoundOnConnectedPin", "Override pin '{0}' is connected, but attribute '{1}' was not found."), FText::FromName(Param.Label), FText::FromName(AttributeName)))
435     Переходит к следующей итерации — continue;
439   Если (AccessorResult.bUsedAliases)
441     Вызывает PCGE_LOG_C(Warning, GraphAndLog, this, FText::Format(LOCTEXT("OverrideWithAlias", "Attribute '{0}' was not found, but one of its deprecated aliases ('{1}') was. Please update the name to the new value."), FText::FromName(AttributeName), FText::FromName(AccessorResult.AliasUsed)))
445   Если (AccessorResult.bHasMultipleAttributeSetsOnOverridePin || AccessorResult.bHasMultipleDataInAttributeSet)
447     Объявляет — const FText OverridePinText = AccessorResult.bPinConnected ? FText::Format(LOCTEXT("OverridePinText", "override pin '{0}'"), FText::FromName(Param.Label)) : LOCTEXT("GlobalOverridePinText", "global override pin");
449     Если (AccessorResult.bHasMultipleAttributeSetsOnOverridePin)
451       Вызывает PCGE_LOG_C(Warning, GraphAndLog, this, FText::Format(LOCTEXT("HasMultipleAttributeSetsOnOverridePin", "Multiple attribute sets were found on the {0}. We will use the first one."), OverridePinText))
454     Если (AccessorResult.bHasMultipleDataInAttributeSet && Param.NumContainers == 0)
456       Вызывает PCGE_LOG_C(Warning, GraphAndLog, this, FText::Format(LOCTEXT("HasMultipleDataInAttributeSet", "Multi entry attribute set was found on the {0}. We will only use the first entry to override."), OverridePinText))
460   Если (Param.NumContainers > 1)
462     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("TooManyContainers", "Property {0} is within multiple containers (i.e. array of array) which is not supported."), FText::FromName(Param.Label)), this)
463     Переходит к следующей итерации — continue;
466   Объявляет — FPCGAttributeAccessorKeysSingleObjectPtr PropertyObjectKey(Container);
469   Объявляет — const FPCGMetadataAttributeDesc PropertyDesc = FPCGMetadataAttributeDesc::CreateFromProperty(Param.Properties.Last());
470   Объявляет — const bool bDescriptorsMatch = PropertyDesc.IsSameType(AttributeAccessor->GetUnderlyingDesc());
471   Объявляет — const bool bUseGenericAccessors = PropertyDesc.IsValid() && (!AttributeAccessor->GetUnderlyingDesc().IsSingleValue() || bDescriptorsMatch);
473   Объявляет — TUniquePtr<IPCGAttributeAccessor> PropertyAccessor;
475   Если (PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(Param.Properties.Last(), bUseGenericAccessors))
477     Записывает в PropertyAccessor значение Param.NumContainers == 1 ? PCGContainerAccessorHelpers::MakeContainerAccessor(Param.Properties, bUseGenericAccessors) : PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(TArray<const FProperty*>(Param.Properties), bUseGenericAccessors)
482   Если (!PropertyAccessor.IsValid() || (Param.NumContainers == 1 && !AccessorResult.Keys))
484     Переходит к следующей итерации — continue;
487   Объявляет — FPCGAttributeAccessorKeysEntries FirstEntry(PCGFirstEntryKey);
489   Объявляет — const bool bSingleValueToArrayConversion = AttributeAccessor->GetUnderlyingDesc().IsSingleValue() && Param.NumContainers == 1 && AccessorResult.Keys;
490   Объявляет — const int32 Count = bSingleValueToArrayConversion ? AccessorResult.Keys->GetNum() : 1;
491   Объявляет — const IPCGAttributeAccessorKeys& AttributeKeys = bSingleValueToArrayConversion ? *AccessorResult.Keys : FirstEntry;
493   Объявляет — bool bParamOverridden = false;
497   Объявляет — FGCScopeGuard Scope;
498   Записывает в bParamOverridden значение AttributeAccessor->CopyTo(AttributeKeys, *PropertyAccessor, PropertyObjectKey, /*Index=*/ 0, /*Count=*/ Count, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowRangeOfValuesIntoSingleContainer)
501   Если (!bParamOverridden)
503     Вызывает PCGE_LOG_C(Warning, GraphAndLog, this, FText::Format(LOCTEXT("ConversionFailed", "Parameter '{0}' ({1}) cannot be converted from attribute '{2}' ({3})"), FText::FromName(Param.Label), PropertyAccessor->GetUnderlyingDesc().GetTypeText(), FText::FromName(AttributeName), AttributeAccessor->GetUnderlyingDesc().GetTypeText()))
509   Иначе
511     Вызывает OverriddenParams.Add(&Param)
516 Вызывает SettingsWithOverride->CacheCrc()
```

<a id="sym-570557"></a>

## FPCGContext::IsValueOverriden

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 519 · function

```
bool FPCGContext::IsValueOverriden(const TArrayView<const FName> & PropertyNameChain) const
```

AST · строки 519–532

```
521 Если (PropertyNameChain.IsEmpty())
523   Возвращает false
526 Объявляет — const FPCGSettingsOverridableParam* const* OverrideParam = OverriddenParams.FindByPredicate([&PropertyNameChain](const FPCGSettingsOverridableParam* ParamToCheck) { return ParamToCheck && ParamToCheck->PropertiesNames == PropertyNameChain; });
531 Возвращает OverrideParam != nullptr
```

<a id="sym-570558"></a>

## FPCGContext::IsValueOverriden::__anon0dd780a20102

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 527 · function

```
FPCGContext::IsValueOverriden::__anon0dd780a20102(const FPCGSettingsOverridableParam* ParamToCheck)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [&PropertyNameChain]
528 Возвращает ParamToCheck && ParamToCheck->PropertiesNames == PropertyNameChain
```

<a id="sym-570559"></a>

## FPCGContext::IsValueOverriden

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 534 · function

```
bool FPCGContext::IsValueOverriden(const FName PropertyName) const
```

AST · строки 534–542

```
536 Объявляет — const FPCGSettingsOverridableParam* const* OverriddenParam = OverriddenParams.FindByPredicate([PropertyName](const FPCGSettingsOverridableParam* ParamToCheck) { return ParamToCheck && !ParamToCheck->PropertiesNames.IsEmpty() && ParamToCheck->PropertiesNames[0] == PropertyName; });
541 Возвращает OverriddenParam != nullptr
```

<a id="sym-570560"></a>

## FPCGContext::IsValueOverriden::__anon0dd780a20202

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 537 · function

```
FPCGContext::IsValueOverriden::__anon0dd780a20202(const FPCGSettingsOverridableParam* ParamToCheck)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [PropertyName]
538 Возвращает ParamToCheck && !ParamToCheck->PropertiesNames.IsEmpty() && ParamToCheck->PropertiesNames[0] == PropertyName
```

<a id="sym-570561"></a>

## FPCGContext::LogVisual

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 545 · function

```
void FPCGContext::LogVisual(ELogVerbosity::Type InVerbosity,const FText & InMessage) const
```

AST · строки 545–554

```
547 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
549   Объявляет — const FPCGStack* StackPtr = GetStack();
550   Объявляет — FPCGStack StackWithNode = StackPtr ? FPCGStack(*StackPtr) : FPCGStack();
551   Вызывает StackWithNode.PushFrame(Node)
552   Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log(StackWithNode, InVerbosity, InMessage)
```

<a id="sym-570562"></a>

## FPCGContext::HasVisualLogs

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 556 · function

```
bool FPCGContext::HasVisualLogs() const
```

AST · строки 556–567

```
558 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
560   Объявляет — const FPCGStack* StackPtr = GetStack();
561   Объявляет — FPCGStack StackWithNode = StackPtr ? FPCGStack(*StackPtr) : FPCGStack();
562   Вызывает StackWithNode.PushFrame(Node)
563   Возвращает PCGEditorModule->GetNodeVisualLogs().HasLogs(StackWithNode)
566 Возвращает false
```

<a id="sym-570563"></a>

## FPCGContext::IsExecutingGraphInspected

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 569 · function

```
bool FPCGContext::IsExecutingGraphInspected() const
```

AST · строки 569–575

```
571 Объявляет — const FPCGStack* StackPtr = GetStack();
572 Объявляет — const UPCGGraph* Graph = StackPtr ? StackPtr->GetGraphForCurrentFrame() : nullptr;
574 Возвращает Graph && Graph->IsSameInspectedStack(*StackPtr)
```

<a id="sym-570564"></a>

## FPCGContext::GetDebugDisplayActor

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 577 · function

```
AActor * FPCGContext::GetDebugDisplayActor() const
```

AST · строки 577–592

```
579 Если (AActor* Actor = GetTypedExecutionTarget<AActor>())
581   Возвращает Actor
583 Иначе
583   Если (IPCGGraphExecutionSource* ExecutionSourcePtr = ExecutionSource.Get())
585     Если (UPCGSubsystem* PCGSubsystem = Cast<UPCGSubsystem>(ExecutionSource->GetExecutionState().GetSubsystem()))
587       Возвращает PCGSubsystem->GetOrCreateDebugActor()
591 Возвращает nullptr
```

<a id="sym-570565"></a>

## FPCGContext::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 595 · function

```
void FPCGContext::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 595–612

```
597 Вызывает InputData.AddReferences(Collector)
598 Вызывает OutputData.AddReferences(Collector)
600 Перебор — for (TPair<FPCGDataCollection, FPCGDataCollection>& CachedIOResult : CachedInputToOutputInternalResults)
602   Вызывает CachedIOResult.Key.AddReferences(Collector)
603   Вызывает CachedIOResult.Value.AddReferences(Collector)
606 Если (SettingsWithOverride)
608   Вызывает Collector.AddReferencedObject(SettingsWithOverride)
611 Вызывает AddExtraStructReferencedObjects(Collector)
```

<a id="sym-570566"></a>

## FPCGContext::Release

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 614 · function

```
void FPCGContext::Release(FPCGContext * InContext)
```

AST · строки 614–637

```
616 Если (!InContext)
618   Завершает вызов без значения
622 Если (TSharedPtr<FPCGGraphExecutor> Executor = InContext->GraphExecutor.Pin())
624   Вызывает Executor->AddReleasedContextForGC(InContext)
627 Если (!InContext->Handle)
629   Операция — delete InContext
631 Иначе
635   Записывает в InContext->Handle значение nullptr
```

<a id="sym-570567"></a>

## FPCGContext::ScheduleGraph

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 639 · function

```
FPCGTaskId FPCGContext::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

AST · строки 639–649

```
641 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin(); Executor && InParams.ExecutionSource)
643   Возвращает Executor->ScheduleGraph(InParams)
645 Иначе
647   Возвращает InvalidPCGTaskId
```

<a id="sym-570568"></a>

## FPCGContext::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 651 · function

```
FPCGTaskId FPCGContext::ScheduleGeneric(const FPCGScheduleGenericParams & InParams)
```

AST · строки 651–661

```
653 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
655   Возвращает Executor->ScheduleGeneric(InParams)
657 Иначе
659   Возвращает InvalidPCGTaskId
```

<a id="sym-570569"></a>

## FPCGContext::GetOutputData

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 663 · function

```
bool FPCGContext::GetOutputData(FPCGTaskId InTaskId,FPCGDataCollection & OutData)
```

AST · строки 663–673

```
665 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
667   Возвращает Executor->GetOutputData(InTaskId, OutData)
669 Иначе
671   Возвращает false
```

<a id="sym-570570"></a>

## FPCGContext::ClearOutputData

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 675 · function

```
void FPCGContext::ClearOutputData(FPCGTaskId InTaskId)
```

AST · строки 675–681

```
677 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
679   Вызывает Executor->ClearOutputData(InTaskId)
```

<a id="sym-570571"></a>

## FPCGContext::InitializeGraphExecutor

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 683 · function

```
void FPCGContext::InitializeGraphExecutor(FPCGContext * InContext)
```

AST · строки 683–687

```
685 Вызывает check(InContext)
686 Записывает в InContext->GraphExecutor значение GraphExecutor
```

<a id="sym-570572"></a>

## FPCGContext::IsCacheEnabled

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 689 · function

```
bool FPCGContext::IsCacheEnabled()
```

AST · строки 689–699

```
691 Объявляет — IPCGGraphExecutionSource* Source = ExecutionSource.IsValid() ? ExecutionSource.Get() : nullptr;
692 Если (Source && !Source->GetExecutionState().IsCacheEnabled())
694   Возвращает false
697 Объявляет — TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin();
698 Возвращает Executor && Executor->GetCache().IsEnabled()
```

<a id="sym-570573"></a>

## FPCGContext::StoreInCache

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 701 · function

```
void FPCGContext::StoreInCache(const FPCGStoreInCacheParams & Params,const FPCGDataCollection & InOutput)
```

AST · строки 701–707

```
703 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
705   Вызывает Executor->GetCache().StoreInCache(Params, InOutput)
```

<a id="sym-570574"></a>

## FPCGContext::GetFromCache

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 709 · function

```
bool FPCGContext::GetFromCache(const FPCGGetFromCacheParams & Params,FPCGDataCollection & OutOutput) const
```

AST · строки 709–719

```
711 Если (TSharedPtr<FPCGGraphExecutor> Executor = GraphExecutor.Pin())
713   Возвращает Executor->GetCache().GetFromCache(Params, OutOutput)
715 Иначе
717   Возвращает false
```

<a id="sym-570575"></a>

## FPCGContext::GetContextForThread

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 727 · function

```
FPCGContext * FPCGContext::GetContextForThread()
```

AST · строки 727–730

```
729 Возвращает PCGContext::ThisThreadContext
```

<a id="sym-570576"></a>

## FPCGContext::GetSourceDataContainer

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 732 · function

```
FPCGSourceDataContainer * FPCGContext::GetSourceDataContainer()
```

AST · строки 732–736

```
734 Объявляет — IPCGGraphExecutionSource* Source = ExecutionSource.IsValid() ? ExecutionSource.Get() : nullptr;
735 Возвращает Source ? Source->GetExecutionState().GetSourceDataContainer() : nullptr
```

<a id="sym-570577"></a>

## FPCGContext::GetSourceDataContainer

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 738 · function

```
const FPCGSourceDataContainer * FPCGContext::GetSourceDataContainer() const
```

AST · строки 738–742

```
740 Объявляет — const IPCGGraphExecutionSource* Source = ExecutionSource.IsValid() ? ExecutionSource.Get() : nullptr;
741 Возвращает Source ? Source->GetExecutionState().GetSourceDataContainer() : nullptr
```

<a id="sym-570578"></a>

## FPCGContextScope::FPCGContextScope

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 744 · function

```
FPCGContextScope::FPCGContextScope(FPCGContext * InContext)
```

AST · строки 744–749

```
746 Записывает в PreviousContext значение PCGContext::ThisThreadContext
747 Записывает в ThisContext значение InContext
748 Записывает в PCGContext::ThisThreadContext значение InContext
```

<a id="sym-570579"></a>

## FPCGContextScope::~FPCGContextScope

Plugins/PCG/Source/PCG/Private/PCGContext.cpp, строка 751 · function

```
FPCGContextScope::~FPCGContextScope()
```

AST · строки 751–755

```
753 Вызывает checkf(PCGContext::ThisThreadContext == ThisContext, TEXT("Multiple scope are destroyed in the wrong order"))
754 Записывает в PCGContext::ThisThreadContext значение PreviousContext
```

<a id="sym-570580"></a>

## UPCGData::UPCGData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 35 · function

```
UPCGData::UPCGData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–42

```
36 Инициализирует — : Super(ObjectInitializer)
38 Если (!HasAnyFlags(RF_ClassDefaultObject))
40   Вызывает InitUID()
```

<a id="sym-570581"></a>

## UPCGData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 44 · function

```
void UPCGData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 44–52

```
46 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
48 Если (Metadata)
50   Вызывает Metadata->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-570582"></a>

## UPCGData::GetOrComputeCrc

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 54 · function

```
FPCGCrc UPCGData::GetOrComputeCrc(bool bFullDataCrc) const
```

AST · строки 54–72

```
56 Ветка препроцессора — #if WITH_EDITOR
57   Объявляет — const bool bComputeFullDataCrc = (bFullDataCrc || (CVarPCGFullDataCrcInCommandlets.GetValueOnAnyThread() && IsRunningCommandlet())) && SupportsFullDataCrc();
58   Ветка препроцессора — #else
59     Объявляет — const bool bComputeFullDataCrc = bFullDataCrc && SupportsFullDataCrc();
63 Если (Crc.IsValid() && (bIsFullDataCrc || !bComputeFullDataCrc))
65   Возвращает Crc
68 Записывает в Crc значение ComputeCrc(bComputeFullDataCrc)
69 Записывает в bIsFullDataCrc значение bComputeFullDataCrc
71 Возвращает Crc
```

<a id="sym-570583"></a>

## UPCGData::MarkUsage

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 74 · function

```
void UPCGData::MarkUsage(EPCGDataUsage InUsage) const
```

AST · строки 74–86

```
76 Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
77   Объявляет — const UEnum* PCGDataUsageEnum = StaticEnum<EPCGDataUsage>();
78   Вызывает UE_LOGF(LogPCG, Warning, "%ls: Marked usage flag %ls, flags %d -> %d", *GetName(), *PCGDataUsageEnum->GetNameStringByValue(static_cast<__underlying_type(EPCGDataUsage)>(InUsage)), Usage.load(), Usage.load() | static_cast<__underlying_type(EPCGDataUsage)>(InUsage))
85 Обновляет Usage операцией |= с static_cast<__underlying_type(EPCGDataUsage)>(InUsage)
```

<a id="sym-570584"></a>

## UPCGData::ClearUsage

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 88 · function

```
void UPCGData::ClearUsage(EPCGDataUsage InUsage) const
```

AST · строки 88–115

```
90 Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
91   Объявляет — const UEnum* PCGDataUsageEnum = StaticEnum<EPCGDataUsage>();
92   Вызывает UE_LOGF(LogPCG, Warning, "%ls: Unmarked usage flag %ls, flags %d -> %d", *GetName(), *PCGDataUsageEnum->GetNameStringByValue(static_cast<__underlying_type(EPCGDataUsage)>(InUsage)), Usage.load(), Usage.load() & ~static_cast<__underlying_type(EPCGDataUsage)>(InUsage))
99 Обновляет Usage операцией &= с ~static_cast<__underlying_type(EPCGDataUsage)>(InUsage)
101 Если (Usage == static_cast<__underlying_type(EPCGDataUsage)>(EPCGDataUsage::None) && CollectionRefCount == 0)
103   Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
104     Вызывает UE_LOGF(LogPCG, Warning, "%ls: !! ReleaseTransientResources after usage unmarked !!", *GetName())
107   Вызывает VisitDataNetwork([](const UPCGData* InData) { if (InData) { const_cast<UPCGData*>(InData)->ReleaseTransientResources(TEXT("Data unused")); } })
```

<a id="sym-570585"></a>

## UPCGData::ClearUsage::__anon6be81b170102

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 108 · function

```
UPCGData::ClearUsage::__anon6be81b170102(const UPCGData* InData)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — []
109 Если (InData)
111   Вызывает const_cast<UPCGData*>(InData)->ReleaseTransientResources(TEXT("Data unused"))
```

<a id="sym-570586"></a>

## UPCGData::HasUsage

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 117 · function

```
bool UPCGData::HasUsage(EPCGDataUsage InUsage) const
```

AST · строки 117–120

```
119 Возвращает !!(Usage & static_cast<__underlying_type(EPCGDataUsage)>(InUsage))
```

<a id="sym-570587"></a>

## UPCGData::IncCollectionRefCount

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 122 · function

```
void UPCGData::IncCollectionRefCount() const
```

AST · строки 122–125

```
124 Операция — ++CollectionRefCount
```

<a id="sym-570588"></a>

## UPCGData::DecCollectionRefCount

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 127 · function

```
void UPCGData::DecCollectionRefCount() const
```

AST · строки 127–147

```
129 Операция — --CollectionRefCount
131 Вызывает ensure(CollectionRefCount >= 0)
133 Если (Usage == static_cast<__underlying_type(EPCGDataUsage)>(EPCGDataUsage::None) && CollectionRefCount == 0)
135   Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
136     Вызывает UE_LOGF(LogPCG, Warning, "%ls: !! ReleaseTransientResources after usage unmarked !!", *GetName())
139   Вызывает VisitDataNetwork([](const UPCGData* InData) { if (InData) { const_cast<UPCGData*>(InData)->ReleaseTransientResources(TEXT("Data unused")); } })
```

<a id="sym-570589"></a>

## UPCGData::DecCollectionRefCount::__anon6be81b170202

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 140 · function

```
UPCGData::DecCollectionRefCount::__anon6be81b170202(const UPCGData* InData)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — []
141 Если (InData)
143   Вызывает const_cast<UPCGData*>(InData)->ReleaseTransientResources(TEXT("Data unused"))
```

<a id="sym-570590"></a>

## UPCGData::IsSupportedMetadataDomainID

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 149 · function

```
bool UPCGData::IsSupportedMetadataDomainID(const FPCGMetadataDomainID & InDomainID) const
```

AST · строки 149–152

```
151 Возвращает InDomainID == PCGMetadataDomainID::Default || GetAllSupportedMetadataDomainIDs().Contains(InDomainID)
```

<a id="sym-570591"></a>

## UPCGData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 154 · function

```
FPCGMetadataDomainID UPCGData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 154–169

```
156 Объявляет — const FName DomainName = InSelector.GetDomainName();
157 Если (DomainName == NAME_None || DomainName == PCGDataConstants::DefaultDomainName)
159   Возвращает PCGMetadataDomainID::Default
161 Иначе
161   Если (DomainName == PCGDataConstants::DataDomainName)
163     Возвращает PCGMetadataDomainID::Data
165   Иначе
167     Возвращает FPCGMetadataDomainID(EPCGMetadataDomainFlag::Invalid)
```

<a id="sym-570592"></a>

## UPCGData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 171 · function

```
bool UPCGData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

AST · строки 171–187

```
173 Если (InDomainID == PCGMetadataDomainID::Data)
175   Вызывает InOutSelector.SetDomainName(PCGDataConstants::DataDomainName, /*bResetExtraNames=*/false)
176   Возвращает true
178 Иначе
178   Если (InDomainID == PCGMetadataDomainID::Default)
180     Вызывает InOutSelector.SetDomainName(NAME_None, /*bResetExtraNames=*/false)
181     Возвращает true
183   Иначе
185     Возвращает false
```

<a id="sym-570593"></a>

## UPCGData::MetadataDomainSupportsMultiEntries

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 189 · function

```
bool UPCGData::MetadataDomainSupportsMultiEntries(const FPCGMetadataDomainID & InDomainID) const
```

AST · строки 189–193

```
192 Возвращает InDomainID.IsValid() && InDomainID != PCGMetadataDomainID::Data
```

<a id="sym-570594"></a>

## UPCGData::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 195 · function

```
bool UPCGData::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 195–199

```
198 Возвращает true
```

<a id="sym-570595"></a>

## UPCGData::ComputeCrc

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 201 · function

```
FPCGCrc UPCGData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 201–207

```
203 Объявляет — FArchiveCrc32 Ar;
204 Вызывает AddToCrc(Ar, bFullDataCrc)
206 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-570596"></a>

## UPCGData::AddToCrc

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 209 · function

```
void UPCGData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 209–214

```
212 Объявляет — FPCGAttributePropertyInputSelector LastSelector = GetCachedLastSelector();
213 Вызывает LastSelector.AddToCrc(Ar)
```

<a id="sym-570597"></a>

## UPCGData::VisitDataNetwork

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 216 · function

```
void UPCGData::VisitDataNetwork(TFunctionRef<void (const UPCGData *)> Action) const
```

Передаёт управление Action с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Action(this)
```

<a id="sym-570598"></a>

## UPCGData::AddUIDToCrc

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 221 · function

```
void UPCGData::AddUIDToCrc(FArchiveCrc32 & Ar) const
```

AST · строки 221–226

```
224 Объявляет — uint64 UIDValue = UID;
225 Операция — Ar << UIDValue
```

<a id="sym-570599"></a>

## UPCGData::InitUID

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 228 · function

```
void UPCGData::InitUID()
```

AST · строки 228–231

```
230 Записывает в UID значение ++UIDCounter
```

<a id="sym-570600"></a>

## UPCGData::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 233 · function

```
void UPCGData::PostEditImport()
```

AST · строки 233–237

```
235 Вызывает Super::PostEditImport()
236 Вызывает InitUID()
```

<a id="sym-570601"></a>

## UPCGData::Flatten

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 239 · function

```
void UPCGData::Flatten()
```

AST · строки 239–245

```
241 Если (UPCGMetadata* ThisMetadata = MutableMetadata())
243   Вызывает ThisMetadata->FlattenImpl()
```

<a id="sym-570602"></a>

## UPCGData::DuplicateData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 247 · function

```
UPCGData * UPCGData::DuplicateData(bool bInitializeMetadata) const
```

AST · строки 247–252

```
250 Вызывает ensure(IsInGameThread())
251 Возвращает Cast<UPCGData>(StaticDuplicateObject(this, GetTransientPackage()))
```

<a id="sym-570603"></a>

## UPCGData::DuplicateData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 254 · function

```
UPCGData * UPCGData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata) const
```

AST с фрагментами · строки 254–259

```
256 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DuplicateData(bInitializeMetadata);
258 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-570604"></a>

## FPCGTaggedData::operator ==

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 261 · function

```
bool FPCGTaggedData::operator ==(const FPCGTaggedData & Other) const
```

AST · строки 261–267

```
263 Возвращает Data == Other.Data && Tags.Num() == Other.Tags.Num() && Tags.Includes(Other.Tags) && Pin == Other.Pin
```

<a id="sym-570605"></a>

## FPCGTaggedData::operator !=

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 269 · function

```
bool FPCGTaggedData::operator !=(const FPCGTaggedData & Other) const
```

AST · строки 269–272

```
271 Возвращает !operator==(Other)
```

<a id="sym-570606"></a>

## FPCGTaggedData::ComputeCrc

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 274 · function

```
FPCGCrc FPCGTaggedData::ComputeCrc(bool bFullDataCrc) const
```

AST · строки 274–291

```
276 Объявляет — FArchiveCrc32 Ar;
278 Операция — Ar << const_cast<FName&>(Pin)
280 Если (Data)
282   Объявляет — const FPCGCrc DataCrc = Data->GetOrComputeCrc(bFullDataCrc);
283   Объявляет — uint32 CrcValue = DataCrc.GetValue();
284   Операция — Ar << CrcValue
288 Операция — Ar << const_cast<TSet<FString>&>(Tags)
290 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-570607"></a>

## FPCGDataCollection::GetInputs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 293 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetInputs() const
```

Возвращает результат GetAllSpatialInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает GetAllSpatialInputs()
```

<a id="sym-570608"></a>

## FPCGDataCollection::GetAllSpatialInputs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 298 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetAllSpatialInputs() const
```

AST · строки 298–303

```
300 Возвращает TaggedData.FilterByPredicate([](const FPCGTaggedData& Data) { return Cast<UPCGSpatialData>(Data.Data) != nullptr; })
```

<a id="sym-570609"></a>

## FPCGDataCollection::GetAllSpatialInputs::__anon6be81b170302

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 300 · function

```
FPCGDataCollection::GetAllSpatialInputs::__anon6be81b170302(const FPCGTaggedData& Data)
```

Лямбда AST · строки 300–302

```
300 Захват лямбды — []
301 Возвращает Cast<UPCGSpatialData>(Data.Data) != nullptr
```

<a id="sym-570610"></a>

## FPCGDataCollection::GetInputsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 305 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetInputsByPin(const FName & InPinLabel) const
```

AST · строки 305–315

```
307 Возвращает TaggedData.FilterByPredicate([&InPinLabel](const FPCGTaggedData& Data) { if (!ensure(Data.Data)) { return false; } return Data.Pin == InPinLabel; })
```

<a id="sym-570611"></a>

## FPCGDataCollection::GetInputsByPin::__anon6be81b170402

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 307 · function

```
FPCGDataCollection::GetInputsByPin::__anon6be81b170402(const FPCGTaggedData& Data)
```

Лямбда AST · строки 307–314

```
307 Захват лямбды — [&InPinLabel]
308 Если (!ensure(Data.Data))
310   Возвращает false
313 Возвращает Data.Pin == InPinLabel
```

<a id="sym-570612"></a>

## FPCGDataCollection::GetSpatialInputsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 317 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetSpatialInputsByPin(const FName & InPinLabel) const
```

AST · строки 317–327

```
319 Возвращает TaggedData.FilterByPredicate([&InPinLabel](const FPCGTaggedData& Data) { if (!ensure(Data.Data)) { return false; } return Data.Pin == InPinLabel && Data.Data.IsA<UPCGSpatialData>(); })
```

<a id="sym-570613"></a>

## FPCGDataCollection::GetSpatialInputsByPin::__anon6be81b170502

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 319 · function

```
FPCGDataCollection::GetSpatialInputsByPin::__anon6be81b170502(const FPCGTaggedData& Data)
```

Лямбда AST · строки 319–326

```
319 Захват лямбды — [&InPinLabel]
320 Если (!ensure(Data.Data))
322   Возвращает false
325 Возвращает Data.Pin == InPinLabel && Data.Data.IsA<UPCGSpatialData>()
```

<a id="sym-570614"></a>

## FPCGDataCollection::GetInputCountByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 329 · function

```
int32 FPCGDataCollection::GetInputCountByPin(const FName & InPinLabel) const
```

AST · строки 329–340

```
331 Объявляет — int32 Count = 0;
332 Перебор — for (const FPCGTaggedData& Data : TaggedData)
334   Если (Data.Pin == InPinLabel)
336     Операция — ++Count
339 Возвращает Count
```

<a id="sym-570615"></a>

## FPCGDataCollection::GetSpatialInputCountByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 342 · function

```
int32 FPCGDataCollection::GetSpatialInputCountByPin(const FName & InPinLabel) const
```

AST · строки 342–353

```
344 Объявляет — int32 Count = 0;
345 Перебор — for (const FPCGTaggedData& Data : TaggedData)
347   Если (Data.Pin == InPinLabel && Data.Data && Data.Data.IsA<UPCGSpatialData>())
349     Операция — ++Count
352 Возвращает Count
```

<a id="sym-570616"></a>

## FPCGDataCollection::GetSpatialUnionOfInputsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 355 · function

```
const UPCGSpatialData * FPCGDataCollection::GetSpatialUnionOfInputsByPin(const FName & InPinLabel,bool & bOutUnionDataCreated) const
```

AST · строки 355–359

```
357 Вызывает check(IsInGameThread())
358 Возвращает GetSpatialUnionOfInputsByPin(nullptr, InPinLabel, bOutUnionDataCreated)
```

<a id="sym-570617"></a>

## FPCGDataCollection::GetSpatialUnionOfInputsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 361 · function

```
const UPCGSpatialData * FPCGDataCollection::GetSpatialUnionOfInputsByPin(FPCGContext * InContext,const FName & InPinLabel,bool & bOutUnionDataCreated) const
```

AST · строки 361–405

```
363 Объявляет — TArray<FPCGTaggedData> SpatialDataOnPin = TaggedData.FilterByPredicate([&InPinLabel](const FPCGTaggedData& Data) { return Data.Pin == InPinLabel && Data.Data && Data.Data->IsA<UPCGSpatialData>(); });
367 Объявляет — const UPCGSpatialData* Result = nullptr;
368 Объявляет — UPCGUnionData* Union = nullptr;
369 Перебор — for (const FPCGTaggedData& Data : SpatialDataOnPin)
371   Объявляет — const UPCGSpatialData* SpatialInput = Data.Data ? Cast<const UPCGSpatialData>(Data.Data) : nullptr;
372   Если (!ensure(SpatialInput))
374     Переходит к следующей итерации — continue;
377   Если (!Result)
380     Записывает в Result значение SpatialInput
382   Иначе
384     Если (!Union)
387       Записывает в Union значение FPCGContext::NewObject_AnyThread<UPCGUnionData>(InContext)
388       Вызывает Union->Initialize(Result, SpatialInput)
391       Записывает в Result значение Union
393     Иначе
396       Вызывает Union->AddData(SpatialInput)
402 Записывает в bOutUnionDataCreated значение !!Union
404 Возвращает Result
```

<a id="sym-570618"></a>

## FPCGDataCollection::GetSpatialUnionOfInputsByPin::__anon6be81b170602

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 363 · function

```
FPCGDataCollection::GetSpatialUnionOfInputsByPin::__anon6be81b170602(const FPCGTaggedData& Data)
```

Лямбда AST · строки 363–365

```
363 Захват лямбды — [&InPinLabel]
364 Возвращает Data.Pin == InPinLabel && Data.Data && Data.Data->IsA<UPCGSpatialData>()
```

<a id="sym-570619"></a>

## FPCGDataCollection::GetTaggedInputs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 407 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedInputs(const FString & InTag) const
```

AST · строки 407–410

```
409 Возвращает GetTaggedTypedInputs<UPCGSpatialData>(InTag)
```

<a id="sym-570620"></a>

## FPCGDataCollection::GetAllSettings

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 412 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetAllSettings() const
```

AST · строки 412–417

```
414 Возвращает TaggedData.FilterByPredicate([](const FPCGTaggedData& Data) { return Cast<UPCGSettings>(Data.Data) != nullptr; })
```

<a id="sym-570621"></a>

## FPCGDataCollection::GetAllSettings::__anon6be81b170702

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 414 · function

```
FPCGDataCollection::GetAllSettings::__anon6be81b170702(const FPCGTaggedData& Data)
```

Лямбда AST · строки 414–416

```
414 Захват лямбды — []
415 Возвращает Cast<UPCGSettings>(Data.Data) != nullptr
```

<a id="sym-570622"></a>

## FPCGDataCollection::GetAllParams

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 419 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetAllParams() const
```

AST · строки 419–425

```
421 Возвращает TaggedData.FilterByPredicate([](const FPCGTaggedData& Data) { return Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param); })
```

<a id="sym-570623"></a>

## FPCGDataCollection::GetAllParams::__anon6be81b170802

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 422 · function

```
FPCGDataCollection::GetAllParams::__anon6be81b170802(const FPCGTaggedData& Data)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — []
423 Возвращает Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param)
```

<a id="sym-570624"></a>

## FPCGDataCollection::GetParamsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 427 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetParamsByPin(const FName & InPinLabel) const
```

AST · строки 427–433

```
429 Возвращает TaggedData.FilterByPredicate([&InPinLabel](const FPCGTaggedData& Data) { return Data.Pin == InPinLabel && (Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param)); })
```

<a id="sym-570625"></a>

## FPCGDataCollection::GetParamsByPin::__anon6be81b170902

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 430 · function

```
FPCGDataCollection::GetParamsByPin::__anon6be81b170902(const FPCGTaggedData& Data)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — [&InPinLabel]
431 Возвращает Data.Pin == InPinLabel && (Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param))
```

<a id="sym-570626"></a>

## FPCGDataCollection::GetTaggedParams

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 435 · function

```
TArray<FPCGTaggedData> FPCGDataCollection::GetTaggedParams(const FString & InTag) const
```

AST · строки 435–441

```
437 Возвращает TaggedData.FilterByPredicate([&InTag](const FPCGTaggedData& Data) { return Data.Tags.Contains(InTag) && (Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param)); })
```

<a id="sym-570627"></a>

## FPCGDataCollection::GetTaggedParams::__anon6be81b170a02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 438 · function

```
FPCGDataCollection::GetTaggedParams::__anon6be81b170a02(const FPCGTaggedData& Data)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [&InTag]
439 Возвращает Data.Tags.Contains(InTag) && (Cast<UPCGParamData>(Data.Data) || (Data.Data && Data.Data->GetUnderlyingDataType() == EPCGDataType::Param))
```

<a id="sym-570628"></a>

## FPCGDataCollection::GetParamsWithDeprecation

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 443 · function

```
UPCGParamData * FPCGDataCollection::GetParamsWithDeprecation(const UPCGNode * Node) const
```

AST · строки 443–476

```
446 Если (UPCGParamData* ParamData = GetFirstParamsOnParamsPin())
448   Возвращает ParamData
453 Если (Node)
455   Перебор — for (const UPCGPin* InputPin : Node->GetInputPins())
459     Если (InputPin->Properties.AllowedTypes == EPCGDataType::Param)
461       Переходит к следующей итерации — continue;
464     Перебор — for (const FPCGTaggedData& TaggedDatum : GetParamsByPin(InputPin->Properties.Label))
466       Если (const UPCGParamData* Params = Cast<UPCGParamData>(TaggedDatum.Data))
468         Вызывает UE_LOGF(LogPCG, Warning, "[%ls] Found an Attribute Set data on an input pin that should not accept attributes. Make sure to re-wire it to the Overrides pin if it is used for overrides.", *Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString())
469         Возвращает const_cast<UPCGParamData*>(Params)
475 Возвращает nullptr
```

<a id="sym-570629"></a>

## FPCGDataCollection::GetFirstParamsOnParamsPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 478 · function

```
UPCGParamData * FPCGDataCollection::GetFirstParamsOnParamsPin() const
```

AST · строки 478–482

```
480 Объявляет — TArray<FPCGTaggedData> ParamsOnDefaultPin = GetParamsByPin(PCGPinConstants::DefaultParamsLabel);
481 Возвращает (ParamsOnDefaultPin.IsEmpty() ? nullptr : const_cast<UPCGParamData*>(Cast<UPCGParamData>(ParamsOnDefaultPin[0].Data)))
```

<a id="sym-570630"></a>

## FPCGDataCollection::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 484 · function

```
void FPCGDataCollection::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 484–498

```
486 Перебор — for (const FPCGTaggedData& Data : TaggedData)
488   Если (Data.Data)
490     Вызывает Data.Data->VisitDataNetwork([&CumulativeResourceSize](const UPCGData* Data) { // Cast away const-ness. The extended mode of GetResourceSizeEx accounts memory for all objects outer'd
				// to this object, and that calls GetObjectsWithOuter which is non-const. We don't use this extended mode // and we need to be able to operate on const objects. const_cast<UPCGData*>(Data)->GetResourceSizeEx(CumulativeResourceSize); })
```

<a id="sym-570631"></a>

## FPCGDataCollection::GetResourceSizeEx::__anon6be81b170b02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 490 · function

```
FPCGDataCollection::GetResourceSizeEx::__anon6be81b170b02(const UPCGData* Data)
```

Лямбда AST · строки 490–495

```
490 Захват лямбды — [&CumulativeResourceSize]
494 Вызывает const_cast<UPCGData*>(Data)->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-570632"></a>

## FPCGDataCollection::GetSettings

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 500 · function

```
const UPCGSettings * FPCGDataCollection::GetSettings(const UPCGSettings * InDefaultSettings) const
```

AST · строки 500–516

```
502 Если (!InDefaultSettings)
504   Возвращает GetSettings<UPCGSettings>()
506 Иначе
508   Объявляет — const FPCGTaggedData* MatchingData = TaggedData.FindByPredicate([InDefaultSettings](const FPCGTaggedData& Data) { return Data.Data && (Data.Data->GetClass() == InDefaultSettings->GetClass() || Data.Data->GetClass()->IsChildOf(InDefaultSettings->GetClass())); });
514   Возвращает MatchingData ? Cast<const UPCGSettings>(MatchingData->Data) : InDefaultSettings
```

<a id="sym-570633"></a>

## FPCGDataCollection::GetSettings::__anon6be81b170c02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 508 · function

```
FPCGDataCollection::GetSettings::__anon6be81b170c02(const FPCGTaggedData& Data)
```

Лямбда AST · строки 508–512

```
508 Захват лямбды — [InDefaultSettings]
509 Возвращает Data.Data && (Data.Data->GetClass() == InDefaultSettings->GetClass() || Data.Data->GetClass()->IsChildOf(InDefaultSettings->GetClass()))
```

<a id="sym-570634"></a>

## FPCGDataCollection::GetSettingsInterface

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 518 · function

```
const UPCGSettingsInterface * FPCGDataCollection::GetSettingsInterface() const
```

AST · строки 518–521

```
520 Возвращает GetSettings<UPCGSettingsInterface>()
```

<a id="sym-570635"></a>

## FPCGDataCollection::GetSettingsInterface

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 523 · function

```
const UPCGSettingsInterface * FPCGDataCollection::GetSettingsInterface(const UPCGSettingsInterface * InDefaultSettingsInterface) const
```

AST · строки 523–544

```
525 Если (!InDefaultSettingsInterface || InDefaultSettingsInterface->GetSettings() == nullptr)
527   Возвращает GetSettingsInterface()
529 Иначе
531   Объявляет — const FPCGTaggedData* MatchingData = TaggedData.FindByPredicate([InDefaultSettingsInterface](const FPCGTaggedData& Data) { if (const UPCGSettingsInterface* DataSettingsInterface = Cast<UPCGSettingsInterface>(Data.Data)) { // Compare settings classes return DataSettingsInterface->GetSettings()->GetClass() == InDefaultSettingsInterface->GetSettings()->GetClass() || DataSettingsInterface->GetSettings()->GetClass()->IsChildOf(InDefaultSettingsInterface->GetSettings()->GetClass()); } return false; });
542   Возвращает MatchingData ? Cast<const UPCGSettingsInterface>(MatchingData->Data) : InDefaultSettingsInterface
```

<a id="sym-570636"></a>

## FPCGDataCollection::GetSettingsInterface::__anon6be81b170d02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 531 · function

```
FPCGDataCollection::GetSettingsInterface::__anon6be81b170d02(const FPCGTaggedData& Data)
```

Лямбда AST · строки 531–540

```
531 Захват лямбды — [InDefaultSettingsInterface]
532 Если (const UPCGSettingsInterface* DataSettingsInterface = Cast<UPCGSettingsInterface>(Data.Data))
535   Возвращает DataSettingsInterface->GetSettings()->GetClass() == InDefaultSettingsInterface->GetSettings()->GetClass() || DataSettingsInterface->GetSettings()->GetClass()->IsChildOf(InDefaultSettingsInterface->GetSettings()->GetClass())
539 Возвращает false
```

<a id="sym-570637"></a>

## FPCGDataCollection::operator ==

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 546 · function

```
bool FPCGDataCollection::operator ==(const FPCGDataCollection & Other) const
```

AST · строки 546–563

```
548 Если (bCancelExecution != Other.bCancelExecution || TaggedData.Num() != Other.TaggedData.Num())
550   Возвращает false
554 Цикл — for (int32 DataIndex = 0; DataIndex < TaggedData.Num(); ++DataIndex)
556   Если (TaggedData[DataIndex] != Other.TaggedData[DataIndex])
558     Возвращает false
562 Возвращает true
```

<a id="sym-570638"></a>

## FPCGDataCollection::operator !=

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 565 · function

```
bool FPCGDataCollection::operator !=(const FPCGDataCollection & Other) const
```

AST · строки 565–568

```
567 Возвращает !operator==(Other)
```

<a id="sym-570639"></a>

## FPCGDataCollection::operator +=

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 570 · function

```
FPCGDataCollection & FPCGDataCollection::operator +=(const FPCGDataCollection & Other)
```

Границы Ctags · строки 570–574

```
572 Вызывает AddData(Other.TaggedData, Other.DataCrcs)
573 Возвращает *this
```

<a id="sym-570640"></a>

## FPCGDataCollection::AddReferences

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 576 · function

```
void FPCGDataCollection::AddReferences(FReferenceCollector & Collector)
```

AST · строки 576–585

```
578 Перебор — for (FPCGTaggedData& Data : TaggedData)
580   Если (Data.Data)
582     Вызывает Collector.AddReferencedObject(Data.Data.Data)
```

<a id="sym-570641"></a>

## FPCGDataCollection::ComputeCrcs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 587 · function

```
void FPCGDataCollection::ComputeCrcs(bool bFullDataCrc)
```

AST · строки 587–595

```
589 Вызывает DataCrcs.SetNumUninitialized(TaggedData.Num(), EAllowShrinking::No)
591 Цикл — for (int I = 0; I < TaggedData.Num(); ++I)
593   Записывает в DataCrcs[I] значение TaggedData[I].ComputeCrc(bFullDataCrc)
```

<a id="sym-570642"></a>

## FPCGDataCollection::AddData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 597 · function

```
void FPCGDataCollection::AddData(const FPCGTaggedData & InData,const FPCGCrc & InDataCrc)
```

AST · строки 597–601

```
599 Вызывает TaggedData.Add(InData)
600 Вызывает DataCrcs.Add(InDataCrc)
```

<a id="sym-570643"></a>

## FPCGDataCollection::AddData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 603 · function

```
void FPCGDataCollection::AddData(const TConstArrayView<FPCGTaggedData> & InData,const TConstArrayView<FPCGCrc> & InDataCrcs)
```

AST · строки 603–607

```
605 Вызывает TaggedData.Append(InData)
606 Вызывает DataCrcs.Append(InDataCrcs)
```

<a id="sym-570644"></a>

## FPCGDataCollection::AddDataForPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 609 · function

```
void FPCGDataCollection::AddDataForPin(const TConstArrayView<FPCGTaggedData> & InData,const TConstArrayView<FPCGCrc> & InDataCrcs,uint32 InputPinLabelCrc)
```

AST · строки 609–620

```
611 Вызывает TaggedData.Append(InData)
612 Вызывает DataCrcs.Append(InDataCrcs)
616 Цикл — for (int I = (DataCrcs.Num() - InDataCrcs.Num()); I < DataCrcs.Num(); ++I)
618   Вызывает DataCrcs[I].Combine(InputPinLabelCrc)
```

<a id="sym-570645"></a>

## FPCGDataCollection::Reset

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 622 · function

```
void FPCGDataCollection::Reset()
```

AST · строки 622–628

```
625 Вызывает TaggedData.Reset()
626 Вызывает DataCrcs.Reset()
627 Записывает в bCancelExecution значение false
```

<a id="sym-570646"></a>

## FPCGDataCollection::StripEmptyPointData

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 630 · function

```
int32 FPCGDataCollection::StripEmptyPointData()
```

AST · строки 630–637

```
632 Возвращает TaggedData.RemoveAll([](const FPCGTaggedData& Data) { const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(Data.Data); return PointData && PointData->GetNumPoints() == 0; })
```

<a id="sym-570647"></a>

## FPCGDataCollection::StripEmptyPointData::__anon6be81b170e02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 633 · function

```
FPCGDataCollection::StripEmptyPointData::__anon6be81b170e02(const FPCGTaggedData& Data)
```

Лямбда AST · строки 633–636

```
632 Захват лямбды — []
634 Объявляет — const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(Data.Data);
635 Возвращает PointData && PointData->GetNumPoints() == 0
```

<a id="sym-570648"></a>

## UPCGDataFunctionLibrary::GetInputsByPredicate

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 639 · function

```
TArray<UPCGData * > UPCGDataFunctionLibrary::GetInputsByPredicate(const FPCGDataCollection & InCollection,TArray<FPCGTaggedData> & OutTaggedData,TFunctionRef<bool (const FPCGTaggedData &)> InPredicate)
```

AST · строки 639–654

```
641 Объявляет — TArray<UPCGData*> Inputs;
642 Вызывает OutTaggedData.Reset()
644 Перебор — for (const FPCGTaggedData& TaggedData : InCollection.TaggedData)
646   Если (InPredicate(TaggedData))
648     Вызывает Inputs.Add(const_cast<UPCGData*>(TaggedData.Data.Get()))
649     Вызывает OutTaggedData.Add(TaggedData)
653 Возвращает Inputs
```

<a id="sym-570649"></a>

## UPCGDataFunctionLibrary::GetTypedInputs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 656 · function

```
TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputs(const FPCGDataCollection & InCollection,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass)
```

AST · строки 656–662

```
658 Возвращает GetInputsByPredicate(InCollection, OutTaggedData, [InDataTypeClass](const FPCGTaggedData& TaggedData) { return TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass)); })
```

<a id="sym-570650"></a>

## UPCGDataFunctionLibrary::GetTypedInputs::__anon6be81b170f02

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 659 · function

```
UPCGDataFunctionLibrary::GetTypedInputs::__anon6be81b170f02(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 659–661

```
658 Захват лямбды — [InDataTypeClass]
660 Возвращает TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass))
```

<a id="sym-570651"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByPin

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 664 · function

```
TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByPin(const FPCGDataCollection & InCollection,const FPCGPinProperties & InPin,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass)
```

Возвращает результат GetTypedInputsByPinLabel с аргументами InCollection, InPin.Label, OutTaggedData, InDataTypeClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает GetTypedInputsByPinLabel(InCollection, InPin.Label, OutTaggedData, InDataTypeClass)
```

<a id="sym-570652"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByPinLabel

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 669 · function

```
TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByPinLabel(const FPCGDataCollection & InCollection,FName InPinLabel,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass)
```

AST · строки 669–675

```
671 Возвращает GetInputsByPredicate(InCollection, OutTaggedData, [&InPinLabel, InDataTypeClass](const FPCGTaggedData& TaggedData) { return TaggedData.Pin == InPinLabel && TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass)); })
```

<a id="sym-570653"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByPinLabel::__anon6be81b171002

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 672 · function

```
UPCGDataFunctionLibrary::GetTypedInputsByPinLabel::__anon6be81b171002(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [&InPinLabel, InDataTypeClass]
673 Возвращает TaggedData.Pin == InPinLabel && TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass))
```

<a id="sym-570654"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByTag

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 677 · function

```
TArray<UPCGData * > UPCGDataFunctionLibrary::GetTypedInputsByTag(const FPCGDataCollection & InCollection,const FString & InTag,TArray<FPCGTaggedData> & OutTaggedData,TSubclassOf<UPCGData> InDataTypeClass)
```

AST · строки 677–683

```
679 Возвращает GetInputsByPredicate(InCollection, OutTaggedData, [&InTag, InDataTypeClass](const FPCGTaggedData& TaggedData) { return TaggedData.Tags.Contains(InTag) && TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass)); })
```

<a id="sym-570655"></a>

## UPCGDataFunctionLibrary::GetTypedInputsByTag::__anon6be81b171102

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 680 · function

```
UPCGDataFunctionLibrary::GetTypedInputsByTag::__anon6be81b171102(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — [&InTag, InDataTypeClass]
681 Возвращает TaggedData.Tags.Contains(InTag) && TaggedData.Data && (!InDataTypeClass || TaggedData.Data->IsA(InDataTypeClass))
```

<a id="sym-570656"></a>

## UPCGDataFunctionLibrary::AddToCollection

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 685 · function

```
void UPCGDataFunctionLibrary::AddToCollection(FPCGDataCollection & InCollection,const UPCGData * InData,FName InPinLabel,TArray<FString> InTags)
```

AST · строки 685–694

```
687 Если (InData)
689   Объявляет — FPCGTaggedData& TaggedData = InCollection.TaggedData.Emplace_GetRef();
690   Записывает в TaggedData.Data значение InData
691   Записывает в TaggedData.Pin значение InPinLabel
692   Вызывает TaggedData.Tags.Append(InTags)
```

<a id="sym-570657"></a>

## UPCGDataFunctionLibrary::GetInputs

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 697 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputs(const FPCGDataCollection & InCollection)
```

Возвращает результат InCollection.GetAllSpatialInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает InCollection.GetAllSpatialInputs()
```

<a id="sym-570658"></a>

## UPCGDataFunctionLibrary::GetInputsByPinLabel

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 702 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputsByPinLabel(const FPCGDataCollection & InCollection,const FName InPinLabel)
```

Возвращает результат InCollection.GetInputsByPin с аргументами InPinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает InCollection.GetInputsByPin(InPinLabel)
```

<a id="sym-570659"></a>

## UPCGDataFunctionLibrary::GetInputsByTag

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 707 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetInputsByTag(const FPCGDataCollection & InCollection,const FString & InTag)
```

Возвращает результат InCollection.GetTaggedInputs с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает InCollection.GetTaggedInputs(InTag)
```

<a id="sym-570660"></a>

## UPCGDataFunctionLibrary::GetParams

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 712 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParams(const FPCGDataCollection & InCollection)
```

Возвращает результат InCollection.GetAllParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает InCollection.GetAllParams()
```

<a id="sym-570661"></a>

## UPCGDataFunctionLibrary::GetParamsByPinLabel

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 717 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParamsByPinLabel(const FPCGDataCollection & InCollection,const FName InPinLabel)
```

Возвращает результат InCollection.GetParamsByPin с аргументами InPinLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает InCollection.GetParamsByPin(InPinLabel)
```

<a id="sym-570662"></a>

## UPCGDataFunctionLibrary::GetParamsByTag

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 722 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetParamsByTag(const FPCGDataCollection & InCollection,const FString & InTag)
```

Возвращает результат InCollection.GetTaggedParams с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает InCollection.GetTaggedParams(InTag)
```

<a id="sym-570663"></a>

## UPCGDataFunctionLibrary::GetAllSettings

Plugins/PCG/Source/PCG/Private/PCGData.cpp, строка 727 · function

```
TArray<FPCGTaggedData> UPCGDataFunctionLibrary::GetAllSettings(const FPCGDataCollection & InCollection)
```

Возвращает результат InCollection.GetAllSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает InCollection.GetAllSettings()
```

<a id="sym-570664"></a>

## UPCGDataAsset::PreSave

Plugins/PCG/Source/PCG/Private/PCGDataAsset.cpp, строка 12 · function

```
void UPCGDataAsset::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 12–20

```
14 Вызывает Super::PreSave(SaveContext)
16 Ветка препроцессора — #if WITH_EDITOR
17   Записывает в CachedPins.CachedPins значение GetPins()
18   Записывает в CachedPins.bHasCachedPins значение true
```

<a id="sym-570665"></a>

## UPCGDataAsset::GetPins

Plugins/PCG/Source/PCG/Private/PCGDataAsset.cpp, строка 22 · function

```
TArray<FPCGPinProperties> UPCGDataAsset::GetPins() const
```

AST · строки 22–46

```
24 Объявляет — TArray<FPCGPinProperties> Pins;
26 Перебор — for (const FPCGTaggedData& TaggedData : Data.TaggedData)
28   Если (!TaggedData.Data)
30     Переходит к следующей итерации — continue;
33   Объявляет — FPCGPinProperties* MatchingPin = Pins.FindByPredicate([&TaggedData](const FPCGPinProperties& PinProperty) { return PinProperty.Label == TaggedData.Pin; });
35   Если (!MatchingPin)
37     Вызывает Pins.Emplace(TaggedData.Pin, TaggedData.Data->GetDataTypeId())
39   Иначе
41     Обновляет MatchingPin->AllowedTypes операцией |= с TaggedData.Data->GetDataTypeId()
45 Возвращает Pins
```

<a id="sym-570666"></a>

## UPCGDataAsset::GetPins::__anon8cc551d70102

Plugins/PCG/Source/PCG/Private/PCGDataAsset.cpp, строка 33 · function

```
UPCGDataAsset::GetPins::__anon8cc551d70102(const FPCGPinProperties& PinProperty)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&TaggedData]
33 Возвращает PinProperty.Label == TaggedData.Pin
```

<a id="sym-570667"></a>

## UPCGDataAsset::GetAssetRegistryData

Plugins/PCG/Source/PCG/Private/PCGDataAsset.cpp, строка 48 · function

```
PCGDataAsset::FGetAssetDataOutput UPCGDataAsset::GetAssetRegistryData(const TSoftObjectPtr<UPCGDataAsset> & InSoftAsset,const bool bShouldLoadAsset)
```

AST с фрагментами · строки 48–76

```
50 Если (InSoftAsset.IsNull())
52   Возвращает {}
55 Если (UPCGDataAsset* Asset = bShouldLoadAsset ? InSoftAsset.LoadSynchronous() : InSoftAsset.Get())
57   Возвращает PCGDataAsset::FGetAssetDataOutput { .Asset = Asset, .Name = Asset->Name, .CachedPins = {.CachedPins=Asset->GetPins(), .bHasCachedPins=true}, #if WITH_EDITOR .Description = Asset->Description, .Color = Asset->Color #endif // WITH_EDITOR }
69 Ветка препроцессора — #if WITH_EDITOR
70   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
71   Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(InSoftAsset.ToSoftObjectPath());
72   Возвращает GetAssetRegistryData(AssetData)
73   Ветка препроцессора — #else // !WITH_EDITOR
74     Возвращает {}
```

<a id="sym-570668"></a>

## UPCGDataAsset::GetAssetRegistryData

Plugins/PCG/Source/PCG/Private/PCGDataAsset.cpp, строка 79 · function

```
PCGDataAsset::FGetAssetDataOutput UPCGDataAsset::GetAssetRegistryData(const FAssetData & AssetData)
```

AST · строки 79–117

```
81 Если (const UClass* AssetClass = AssetData.GetClass(); AssetClass && AssetClass->IsChildOf(UPCGDataAsset::StaticClass()))
83   Объявляет — PCGDataAsset::FGetAssetDataOutput Result = { .Asset = nullptr, .Name = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Name)), .CachedPins = {}, .Description = AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Description)), .Color = {}, };
92   Объявляет — FString TempString;
93   Вызывает AssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, CachedPins), TempString)
94   Если (!TempString.IsEmpty())
96     Вызывает FPCGDataAssetCachedPins::StaticStruct()->ImportText(*TempString, &Result.CachedPins, nullptr, 0, nullptr, FString{})
100   Если (Result.CachedPins.bHasCachedPins)
103     Вызывает Result.Color.Emplace(FLinearColor::White)
105     Вызывает TempString.Reset()
106     Вызывает AssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Color), TempString)
107     Если (!TempString.IsEmpty())
109       Вызывает TBaseStructure<FLinearColor>::Get()->ImportText(*TempString, Result.Color.GetPtrOrNull(), nullptr, 0, nullptr, FString{})
113   Возвращает Result
116 Возвращает {}
```

<a id="sym-570669"></a>

## FPCGDataVisualizationRegistry::RegisterPCGDataVisualization

Plugins/PCG/Source/PCG/Private/PCGDataVisualizationRegistry.cpp, строка 8 · function

```
void FPCGDataVisualizationRegistry::RegisterPCGDataVisualization(const TSubclassOf<UPCGData> DataClass,TUniquePtr<const IPCGDataVisualization> Visualization)
```

AST · строки 8–15

```
11 Если (ensureMsgf(!ExternalRegistry.Find(DataClass), TEXT("Cannot register multiple data visualizations of the same type.")))
13   Вызывает ExternalRegistry.Add(DataClass, std::move(Visualization))
```

<a id="sym-570670"></a>

## FPCGDataVisualizationRegistry::UnregisterPCGDataVisualization

Plugins/PCG/Source/PCG/Private/PCGDataVisualizationRegistry.cpp, строка 17 · function

```
void FPCGDataVisualizationRegistry::UnregisterPCGDataVisualization(const TSubclassOf<UPCGData> DataClass)
```

Передаёт управление ExternalRegistry.Remove с аргументами DataClass. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ExternalRegistry.Remove(DataClass)
```

<a id="sym-570671"></a>

## FPCGDataVisualizationRegistry::GetDataVisualization

Plugins/PCG/Source/PCG/Private/PCGDataVisualizationRegistry.cpp, строка 22 · function

```
const IPCGDataVisualization * FPCGDataVisualizationRegistry::GetDataVisualization(const TSubclassOf<UPCGData> PCGDataTypeClass) const
```

AST · строки 22–51

```
24 Объявляет — TSubclassOf<UPCGData> CurrentClass = PCGDataTypeClass;
25 Объявляет — const TSubclassOf<UPCGData> UPCGDataSuperClass = UPCGData::StaticClass()->GetSuperClass();
28 Цикл с условием — while (CurrentClass && CurrentClass != UPCGDataSuperClass)
31   Если (const TUniquePtr<const IPCGDataVisualization>* VisualizationPtr = ExternalRegistry.Find(CurrentClass))
33     Возвращает VisualizationPtr->Get()
36   Если (const TUniquePtr<const IPCGDataVisualization>* VisualizationPtr = InternalRegistry.Find(CurrentClass))
38     Возвращает VisualizationPtr->Get()
41   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
44   Если (CurrentClass == UPCGSpatialDataWithPointCache::StaticClass())
46     Записывает в CurrentClass значение CurrentClass->GetSuperClass()
50 Возвращает nullptr
```

<a id="sym-570672"></a>

## FPCGDebugVisualizationSettings::FPCGDebugVisualizationSettings

Plugins/PCG/Source/PCG/Private/PCGDebug.cpp, строка 13 · function

```
FPCGDebugVisualizationSettings::FPCGDebugVisualizationSettings()
```

Выполняет присваивание PointMesh из PCGDebugVisConstants::DefaultPointMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в PointMesh значение PCGDebugVisConstants::DefaultPointMesh
```

<a id="sym-570673"></a>

## FPCGDebugVisualizationSettings::GetMaterial

Plugins/PCG/Source/PCG/Private/PCGDebug.cpp, строка 18 · function

```
TSoftObjectPtr<UMaterialInterface> FPCGDebugVisualizationSettings::GetMaterial() const
```

AST · строки 18–28

```
20 Если (MaterialOverride.IsNull() && PointMesh.ToSoftObjectPath() == PCGDebugVisConstants::DefaultPointMesh)
22   Возвращает TSoftObjectPtr<UMaterialInterface>(PCGDebugVisConstants::MaterialForDefaultPointMesh)
24 Иначе
26   Возвращает MaterialOverride
```

<a id="sym-570674"></a>

## UPCGDebugDrawComponent::AddDebugString

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 18 · function

```
void UPCGDebugDrawComponent::AddDebugString(const FDebugRenderSceneProxy::FText3d & TextIn3D)
```

Передаёт управление SceneProxy->Texts.Add с аргументами TextIn3D. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает SceneProxy->Texts.Add(TextIn3D)
```

<a id="sym-570675"></a>

## UPCGDebugDrawComponent::AddDebugString

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 23 · function

```
void UPCGDebugDrawComponent::AddDebugString(const FString & InString,const FVector & InLocation,const FLinearColor & InColor)
```

Передаёт управление SceneProxy->Texts.Emplace с аргументами InString, InLocation, InColor. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает SceneProxy->Texts.Emplace(InString, InLocation, InColor)
```

<a id="sym-570676"></a>

## UPCGDebugDrawComponent::AddDebugStrings

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 28 · function

```
void UPCGDebugDrawComponent::AddDebugStrings(const TArrayView<FDebugRenderSceneProxy::FText3d> TextIn3DArray)
```

Передаёт управление SceneProxy->Texts.Append с аргументами TextIn3DArray. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SceneProxy->Texts.Append(TextIn3DArray)
```

<a id="sym-570677"></a>

## UPCGDebugDrawComponent::StartTimer

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 33 · function

```
void UPCGDebugDrawComponent::StartTimer(const float DurationInMilliseconds)
```

AST с фрагментами · строки 33–54

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Если (GEditor)
38     Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, FTimerDelegate::CreateUObject(this, &UPCGDebugDrawComponent::OnTimerElapsed), DurationInMilliseconds, /*InbLoop=*/true)
40   Фрагмент с неоднозначным синтаксисом — else
43 Объявляет — UWorld* World = GetWorld();
44 Если (ensure(World))
46   Вызывает World->GetTimerManager().SetTimer(TimerHandle, FTimerDelegate::CreateUObject(this, &UPCGDebugDrawComponent::OnTimerElapsed), DurationInMilliseconds, /*InbLoop=*/true)
50 Если (TimerHandle.IsValid())
52   Вызывает DebugDrawDelegateHelper.InitDelegateHelper(SceneProxy)
```

<a id="sym-570678"></a>

## UPCGDebugDrawComponent::ClearTimer

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 56 · function

```
void UPCGDebugDrawComponent::ClearTimer()
```

AST с фрагментами · строки 56–72

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Если (GEditor)
61     Вызывает GEditor->GetTimerManager()->ClearTimer(TimerHandle)
63   Фрагмент с неоднозначным синтаксисом — else
66 Объявляет — UWorld* World = GetWorld();
67 Если (ensure(World))
69   Вызывает World->GetTimerManager().ClearTimer(TimerHandle)
```

<a id="sym-570679"></a>

## UPCGDebugDrawComponent::CreateDebugSceneProxy

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 74 · function

```
FDebugRenderSceneProxy * UPCGDebugDrawComponent::CreateDebugSceneProxy()
```

AST · строки 74–79

```
76 Записывает в SceneProxy значение new FDebugRenderSceneProxy(this)
77 Записывает в SceneProxy->ViewFlagName значение PCGEngineShowFlags::Debug
78 Возвращает SceneProxy
```

<a id="sym-570680"></a>

## UPCGDebugDrawComponent::OnUnregister

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 81 · function

```
void UPCGDebugDrawComponent::OnUnregister()
```

AST · строки 81–85

```
83 Вызывает ClearTimer()
84 Вызывает Super::OnUnregister()
```

<a id="sym-570681"></a>

## UPCGDebugDrawComponent::OnTimerElapsed

Plugins/PCG/Source/PCG/Private/PCGDebugDrawComponent.cpp, строка 87 · function

```
void UPCGDebugDrawComponent::OnTimerElapsed()
```

AST · строки 87–91

```
89 Вызывает ClearTimer()
90 Вызывает DestroyComponent()
```

<a id="sym-570682"></a>

## FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 14 · function

```
FPCGDefaultActorExecutionState::FPCGDefaultActorExecutionState(UPCGDefaultActorExecutionSource * InSource)
```

AST · строки 14–17

```
15 Инициализирует — : FPCGDefaultWorldObjectExecutionState(InSource)
16 Пустое тело функции.
```

<a id="sym-570683"></a>

## FPCGDefaultActorExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 19 · function

```
FString FPCGDefaultActorExecutionState::GetDebugName() const
```

AST с фрагментами · строки 19–34

```
21 Если (AActor* Actor = GetActor())
23   Возвращает FString(TEXT("PCGDefaultActorExecutionSource - "))
24   Ветка препроцессора — #if WITH_EDITOR
25     Операция — + Actor->GetActorLabel()
26     Ветка препроцессора — #else
27       Операция — + Actor->GetName()
30 Иначе
32   Возвращает FPCGDefaultWorldObjectExecutionState::GetDebugName()
```

<a id="sym-570684"></a>

## FPCGDefaultActorExecutionState::GetSelfDataInternal

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 37 · function

```
UPCGData * FPCGDefaultActorExecutionState::GetSelfDataInternal() const
```

AST · строки 37–69

```
39 Объявляет — AActor* Actor = GetActor();
40 Если (!Actor)
42   Возвращает FPCGDefaultWorldObjectExecutionState::GetSelfData()
45 Объявляет — FPCGGetDataFunctionRegistryParams Params;
46 Записывает в Params.Source значение GetSource()
47 Записывает в Params.bParseActor значение true
48 Записывает в Params.DataTypeFilter значение EPCGDataType::Spatial
50 Объявляет — FPCGGetDataFunctionRegistryOutput Output;
51 Вызывает FPCGModule::ConstGetDataFunctionRegistry().GetDataFromActor(/*Context=*/nullptr, Params, Actor, Output)
53 Если (Output.Collection.TaggedData.Num() > 1)
55   Объявляет — UPCGUnionData* Union = NewObject<UPCGUnionData>();
56   Перебор — for (const FPCGTaggedData& TaggedData : Output.Collection.TaggedData)
58     Вызывает Union->AddData(CastChecked<const UPCGSpatialData>(TaggedData.Data))
61   Возвращает Union
63 Иначе
63   Если (Output.Collection.TaggedData.Num() == 1)
65     Возвращает const_cast<UPCGData*>(Output.Collection.TaggedData[0].Data.Get())
68 Возвращает nullptr
```

<a id="sym-570685"></a>

## FPCGDefaultActorExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 71 · function

```
UPCGData * FPCGDefaultActorExecutionState::GetSelfData() const
```

AST · строки 71–74

```
73 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(GetTypedSource(), PCGPerExecutionCacheGuids::SelfData, [this]() { return GetSelfDataInternal(); })
```

<a id="sym-570686"></a>

## FPCGDefaultActorExecutionState::GetSelfData::__anon5e6948400102

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 73 · function

```
FPCGDefaultActorExecutionState::GetSelfData::__anon5e6948400102()
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Возвращает GetSelfDataInternal()
```

<a id="sym-570687"></a>

## FPCGDefaultActorExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 76 · function

```
void FPCGDefaultActorExecutionState::ExecutePreGraph(FPCGContext * Context)
```

AST · строки 76–81

```
78 Вызывает GetSelfData()
79 Вызывает GetBounds()
80 Вызывает GetLocalSpaceBounds()
```

<a id="sym-570688"></a>

## FPCGDefaultActorExecutionState::GetTransform

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 83 · function

```
FTransform FPCGDefaultActorExecutionState::GetTransform() const
```

AST · строки 83–93

```
85 Если (AActor* Actor = GetActor())
87   Возвращает Actor->GetTransform()
89 Иначе
91   Возвращает FPCGDefaultWorldObjectExecutionState::GetTransform()
```

<a id="sym-570689"></a>

## FPCGDefaultActorExecutionState::GetTarget

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 95 · function

```
UObject * FPCGDefaultActorExecutionState::GetTarget() const
```

Возвращает результат GetActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetActor()
```

<a id="sym-570690"></a>

## FPCGDefaultActorExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 100 · function

```
bool FPCGDefaultActorExecutionState::HasAuthority() const
```

AST · строки 100–110

```
102 Если (AActor* Actor = GetActor())
104   Возвращает Actor->HasAuthority()
106 Иначе
108   Возвращает FPCGDefaultWorldObjectExecutionState::HasAuthority()
```

<a id="sym-570691"></a>

## FPCGDefaultActorExecutionState::GetBoundsInternal

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 112 · function

```
FBox FPCGDefaultActorExecutionState::GetBoundsInternal() const
```

AST · строки 112–122

```
114 Если (AActor* Actor = GetActor())
116   Возвращает PCGHelpers::GetActorBounds(Actor)
118 Иначе
120   Возвращает FPCGDefaultWorldObjectExecutionState::GetBounds()
```

<a id="sym-570692"></a>

## FPCGDefaultActorExecutionState::GetBounds

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 124 · function

```
FBox FPCGDefaultActorExecutionState::GetBounds() const
```

AST · строки 124–127

```
126 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(GetTypedSource(), PCGPerExecutionCacheGuids::Bounds, [this]() { return GetBoundsInternal(); })
```

<a id="sym-570693"></a>

## FPCGDefaultActorExecutionState::GetBounds::__anon5e6948400202

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 126 · function

```
FPCGDefaultActorExecutionState::GetBounds::__anon5e6948400202()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Возвращает GetBoundsInternal()
```

<a id="sym-570694"></a>

## FPCGDefaultActorExecutionState::GetLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 129 · function

```
FBox FPCGDefaultActorExecutionState::GetLocalSpaceBoundsInternal() const
```

AST · строки 129–139

```
131 Если (AActor* Actor = GetActor())
133   Возвращает PCGHelpers::GetActorLocalBounds(Actor)
135 Иначе
137   Возвращает FPCGDefaultWorldObjectExecutionState::GetLocalSpaceBounds()
```

<a id="sym-570695"></a>

## FPCGDefaultActorExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 141 · function

```
FBox FPCGDefaultActorExecutionState::GetLocalSpaceBounds() const
```

AST · строки 141–144

```
143 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(GetTypedSource(), PCGPerExecutionCacheGuids::LocalSpaceBounds, [this]() { return GetLocalSpaceBoundsInternal(); })
```

<a id="sym-570696"></a>

## FPCGDefaultActorExecutionState::GetLocalSpaceBounds::__anon5e6948400302

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 143 · function

```
FPCGDefaultActorExecutionState::GetLocalSpaceBounds::__anon5e6948400302()
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Возвращает GetLocalSpaceBoundsInternal()
```

<a id="sym-570697"></a>

## UPCGDefaultActorExecutionSource::UPCGDefaultActorExecutionSource

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 146 · function

```
UPCGDefaultActorExecutionSource::UPCGDefaultActorExecutionSource()
```

AST · строки 146–150

```
149 Записывает в State значение MakeUnique<FPCGDefaultActorExecutionState>(this)
```

<a id="sym-570698"></a>

## UPCGDefaultActorExecutionSource::Initialize

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 152 · function

```
void UPCGDefaultActorExecutionSource::Initialize(const ParamsType & InParams)
```

AST · строки 152–156

```
154 Вызывает UPCGDefaultExecutionSource::Initialize(InParams)
155 Вызывает SetActor(InParams.Actor)
```

<a id="sym-570699"></a>

## UPCGDefaultActorExecutionSource::SetActor

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 158 · function

```
void UPCGDefaultActorExecutionSource::SetActor(AActor * InActor)
```

Передаёт управление SetWorldObject с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает SetWorldObject(InActor)
```

<a id="sym-570700"></a>

## UPCGDefaultActorExecutionSource::GetActor

Plugins/PCG/Source/PCG/Private/PCGDefaultActorExecutionSource.cpp, строка 163 · function

```
AActor * UPCGDefaultActorExecutionSource::GetActor()
```

AST · строки 163–166

```
165 Возвращает Cast<AActor>(GetWorldObject())
```

<a id="sym-570701"></a>

## FPCGDefaultExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 10 · function

```
UPCGData * FPCGDefaultExecutionState::GetSelfData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 10–13

```
12 Возвращает nullptr
```

<a id="sym-570702"></a>

## FPCGDefaultExecutionState::GetSeed

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 15 · function

```
int32 FPCGDefaultExecutionState::GetSeed() const
```

AST · строки 15–19

```
17 Вызывает check(Source)
18 Возвращает Source->Seed
```

<a id="sym-570703"></a>

## FPCGDefaultExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 21 · function

```
FString FPCGDefaultExecutionState::GetDebugName() const
```

Возвращает результат TEXT с аргументами "PCGDefaultExecutionSource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("PCGDefaultExecutionSource")
```

<a id="sym-570704"></a>

## FPCGDefaultExecutionState::GetTransform

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 26 · function

```
FTransform FPCGDefaultExecutionState::GetTransform() const
```

AST · строки 26–29

```
28 Возвращает FTransform::Identity
```

<a id="sym-570705"></a>

## FPCGDefaultExecutionState::GetWorld

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 31 · function

```
UWorld * FPCGDefaultExecutionState::GetWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–34

```
33 Возвращает nullptr
```

<a id="sym-570706"></a>

## FPCGDefaultExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 36 · function

```
bool FPCGDefaultExecutionState::HasAuthority() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-570707"></a>

## FPCGDefaultExecutionState::GetBounds

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 41 · function

```
FBox FPCGDefaultExecutionState::GetBounds() const
```

AST · строки 41–44

```
43 Возвращает FBox(-FVector::One(), FVector::One())
```

<a id="sym-570708"></a>

## FPCGDefaultExecutionState::GetGraph

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 46 · function

```
UPCGGraph * FPCGDefaultExecutionState::GetGraph() const
```

AST · строки 46–50

```
48 Вызывает check(Source)
49 Возвращает Source->GetGraph()
```

<a id="sym-570709"></a>

## FPCGDefaultExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 52 · function

```
UPCGGraphInstance * FPCGDefaultExecutionState::GetGraphInstance() const
```

AST · строки 52–56

```
54 Вызывает check(Source)
55 Возвращает Source->GetGraphInstance()
```

<a id="sym-570710"></a>

## FPCGDefaultExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 58 · function

```
void FPCGDefaultExecutionState::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

AST · строки 58–67

```
60 Записывает в Source->CurrentGenerationTask значение InvalidPCGTaskId
61 Ветка препроцессора — #if PCG_PROFILING_ENABLED
62   Если (IPCGBaseSubsystem* Subsystem = GetSubsystem())
64     Вызывает Subsystem->OnPCGSourceGenerationDone(Source, EPCGGenerationStatus::Aborted)
```

<a id="sym-570711"></a>

## FPCGDefaultExecutionState::Cancel

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 69 · function

```
void FPCGDefaultExecutionState::Cancel()
```

AST · строки 69–80

```
71 Если (Source->CurrentGenerationTask == InvalidPCGTaskId)
73   Завершает вызов без значения
76 Если (IPCGBaseSubsystem* Subsystem = GetSubsystem())
78   Вызывает Subsystem->CancelGeneration(Source)
```

<a id="sym-570712"></a>

## FPCGDefaultExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 82 · function

```
bool FPCGDefaultExecutionState::IsGenerating() const
```

AST · строки 82–86

```
84 Вызывает check(Source)
85 Возвращает Source->CurrentGenerationTask != InvalidPCGTaskId
```

<a id="sym-570713"></a>

## FPCGDefaultExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 88 · function

```
IPCGGraphExecutionSource * FPCGDefaultExecutionState::GetOriginalSource() const
```

AST · строки 88–92

```
91 Возвращает Source
```

<a id="sym-570714"></a>

## FPCGDefaultExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 95 · function

```
const PCGUtils::FExtraCapture & FPCGDefaultExecutionState::GetExtraCapture() const
```

Границы Ctags · строки 95–99

```
97 Вызывает check(Source)
98 Возвращает Source->ExtraCapture
```

<a id="sym-570715"></a>

## FPCGDefaultExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 101 · function

```
PCGUtils::FExtraCapture & FPCGDefaultExecutionState::GetExtraCapture()
```

Границы Ctags · строки 101–105

```
103 Вызывает check(Source)
104 Возвращает Source->ExtraCapture
```

<a id="sym-570716"></a>

## FPCGDefaultExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 107 · function

```
const FPCGGraphExecutionInspection & FPCGDefaultExecutionState::GetInspection() const
```

Границы Ctags · строки 107–111

```
109 Вызывает check(Source)
110 Возвращает Source->Inspection
```

<a id="sym-570717"></a>

## FPCGDefaultExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 113 · function

```
FPCGGraphExecutionInspection & FPCGDefaultExecutionState::GetInspection()
```

Границы Ctags · строки 113–117

```
115 Вызывает check(Source)
116 Возвращает Source->Inspection
```

<a id="sym-570718"></a>

## FPCGDefaultExecutionState::OnPostProcess

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 120 · function

```
void FPCGDefaultExecutionState::OnPostProcess(const FPCGDataCollection & InDataCollection)
```

Передаёт управление PostProcessCallback.ExecuteIfBound с аргументами InDataCollection. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает PostProcessCallback.ExecuteIfBound(InDataCollection)
```

<a id="sym-570719"></a>

## UPCGDefaultExecutionSource::SetGraphInterface

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 125 · function

```
void UPCGDefaultExecutionSource::SetGraphInterface(UPCGGraphInterface * InGraphInterface)
```

AST · строки 125–147

```
127 Если (InGraphInterface == GraphInterface)
129   Завершает вызов без значения
132 Ветка препроцессора — #if WITH_EDITOR
133   Если (GraphInterface)
135     Вызывает GraphInterface->OnGraphChangedDelegate.RemoveAll(this)
139 Записывает в GraphInterface значение InGraphInterface
141 Ветка препроцессора — #if WITH_EDITOR
142   Если (GraphInterface)
144     Вызывает GraphInterface->OnGraphChangedDelegate.AddUObject(this, &UPCGDefaultExecutionSource::OnGraphChanged)
```

<a id="sym-570720"></a>

## UPCGDefaultExecutionSource::GetGraphInstance

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 149 · function

```
UPCGGraphInstance * UPCGDefaultExecutionSource::GetGraphInstance()
```

AST · строки 149–152

```
151 Возвращает Cast<UPCGGraphInstance>(GraphInterface)
```

<a id="sym-570721"></a>

## UPCGDefaultExecutionSource::GetGraph

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 154 · function

```
UPCGGraph * UPCGDefaultExecutionSource::GetGraph()
```

AST · строки 154–157

```
156 Возвращает GraphInterface ? GraphInterface->GetMutablePCGGraph() : nullptr
```

<a id="sym-570722"></a>

## UPCGDefaultExecutionSource::OnGraphChanged

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 160 · function

```
void UPCGDefaultExecutionSource::OnGraphChanged(UPCGGraphInterface * InGraphInterface,EPCGChangeType ChangeType)
```

AST · строки 160–181

```
162 Если (InGraphInterface != GraphInterface)
164   Завершает вызов без значения
167 Если (ChangeType == EPCGChangeType::Cosmetic || ChangeType == EPCGChangeType::GraphCustomization || ChangeType == EPCGChangeType::None)
172   Завершает вызов без значения
175 Если (!InGraphInterface || !InGraphInterface->GetGraph())
177   Завершает вызов без значения
180 Вызывает Generate()
```

<a id="sym-570723"></a>

## UPCGDefaultExecutionSource::Generate

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 184 · function

```
void UPCGDefaultExecutionSource::Generate()
```

AST с фрагментами · строки 184–243

```
186 Если (CurrentGenerationTask != InvalidPCGTaskId)
188   Завершает вызов без значения
191 Если (IPCGBaseSubsystem* Subsystem = State->GetSubsystem())
193   Объявляет — FPCGScheduleGraphParams GraphParams{ /*InGraph=*/ GetGraph(), /*InExecutionSource=*/ this, /*InPreGraphElement=*/ nullptr, /*InInputElement=*/ MakeShared<FPCGInputForwardingElement>(FPCGDataCollection{}), /*InExternalDependencies*/ {}, /*InFromStack*/ nullptr, /*bInAllowHierarchicalGeneration*/ false};
202   Объявляет — const FPCGTaskId GenerationTaskId = Subsystem->ScheduleGraph(GraphParams);
203   Если (GenerationTaskId != InvalidPCGTaskId)
205     Объявляет — FPCGScheduleGenericParams Params{ /*InOperation=*/ [WeakSubsystem = TWeakInterfacePtr(Subsystem)](FPCGContext* InContext) -> bool { // Source was deleted UPCGDefaultExecutionSource* This = Cast<UPCGDefaultExecutionSource>(InContext->ExecutionSource.Get()); if (!This) { return true; } This->State->OnPostProcess(InContext->InputData); This->CurrentGenerationTask = InvalidPCGTaskId; #if PCG_PROFILING_ENABLED if (WeakSubsystem.IsValid()) { WeakSubsystem->OnPCGSourceGenerationDone(This, EPCGGenerationStatus::Completed); } #endif // PCG_PROFILING_ENABLED return true; }, /*InExecutionSource=*/this, /*InExecutionDependencies=*/{}, // Implementation note: here we're taking the generation task as a data dependency to have data passed in the callback, because we'll need it for the post process. /*InDataDependencies=*/{GenerationTaskId}, /*bSupportBasePointDataInput=*/true };
234     Записывает в CurrentGenerationTask значение Subsystem->ScheduleGeneric(Params)
236   Ветка препроцессора — #if PCG_PROFILING_ENABLED
237     Операция — else { Subsystem->OnPCGSourceGenerationDone(this, EPCGGenerationStatus::Aborted); }
```

<a id="sym-570724"></a>

## UPCGDefaultExecutionSource::Generate::__anon1725f3c70102

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 207 · function

```
bool UPCGDefaultExecutionSource::Generate::__anon1725f3c70102()
```

Лямбда AST · строки 207–226

```
206 Захват лямбды — [WeakSubsystem = TWeakInterfacePtr(Subsystem)]
209 Объявляет — UPCGDefaultExecutionSource* This = Cast<UPCGDefaultExecutionSource>(InContext->ExecutionSource.Get());
210 Если (!This)
212   Возвращает true
215 Вызывает This->State->OnPostProcess(InContext->InputData)
217 Записывает в This->CurrentGenerationTask значение InvalidPCGTaskId
218 Ветка препроцессора — #if PCG_PROFILING_ENABLED
219   Если (WeakSubsystem.IsValid())
221     Вызывает WeakSubsystem->OnPCGSourceGenerationDone(This, EPCGGenerationStatus::Completed)
225 Возвращает true
```

<a id="sym-570725"></a>

## UPCGDefaultExecutionSource::Generate::__anon1725f3c70202

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 228 · function

```
bool{},this, UPCGDefaultExecutionSource::Generate::__anon1725f3c70202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-570725)

<a id="sym-570726"></a>

## UPCGDefaultExecutionSource::Generate::__anon1725f3c70302

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 230 · function

```
bool{},this,{}, UPCGDefaultExecutionSource::Generate::__anon1725f3c70302()
```

Комментарий исходника

```
Implementation note: here we're taking the generation task as a data dependency to have data passed in the callback, because we'll need it for the post process.
```

<a id="sym-570727"></a>

## UPCGDefaultExecutionSource::Sunset

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 245 · function

```
void UPCGDefaultExecutionSource::Sunset()
```

AST · строки 245–254

```
247 Ветка препроцессора — #if WITH_EDITOR
248   Если (IsValid(GraphInterface))
250     Вызывает check(GraphInterface)
251     Вызывает GraphInterface->OnGraphChangedDelegate.RemoveAll(this)
```

<a id="sym-570728"></a>

## UPCGDefaultExecutionSource::UPCGDefaultExecutionSource

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 256 · function

```
UPCGDefaultExecutionSource::UPCGDefaultExecutionSource()
```

AST · строки 256–259

```
258 Записывает в State значение MakeUnique<FPCGDefaultExecutionState>(this)
```

<a id="sym-570729"></a>

## UPCGDefaultExecutionSource::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 261 · function

```
void UPCGDefaultExecutionSource::BeginDestroy()
```

AST · строки 261–266

```
263 Вызывает Sunset()
265 Вызывает Super::BeginDestroy()
```

<a id="sym-570730"></a>

## UPCGDefaultExecutionSource::Initialize

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 268 · function

```
void UPCGDefaultExecutionSource::Initialize(const ParamsType & InParams)
```

AST · строки 268–273

```
270 Вызывает SetGraphInterface(InParams.GraphInterface)
271 Вызывает SetSeed(InParams.Seed)
272 Вызывает State->SetPostProcessCallback(InParams.PostProcessCallback)
```

<a id="sym-570731"></a>

## UPCGDefaultExecutionSource::SetSeed

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 275 · function

```
void UPCGDefaultExecutionSource::SetSeed(int32 InSeed)
```

Выполняет присваивание Seed из InSeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–278

```
277 Записывает в Seed значение InSeed
```

<a id="sym-570732"></a>

## UPCGDefaultExecutionSource::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGDefaultExecutionSource.cpp, строка 280 · function

```
void UPCGDefaultExecutionSource::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 280–289

```
282 Объявляет — UPCGDefaultExecutionSource* This = CastChecked<UPCGDefaultExecutionSource>(InThis);
284 Ветка препроцессора — #if WITH_EDITOR
285   Вызывает This->Inspection.AddReferencedObjects(Collector)
288 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-570733"></a>

## FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 16 · function

```
FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState()
```

AST · строки 16–21

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в bUseTransactions значение CVarLevelAssetGraphsUseTransactions.GetValueOnAnyThread()
```

<a id="sym-570734"></a>

## FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 23 · function

```
FPCGDefaultWorldObjectExecutionState::FPCGDefaultWorldObjectExecutionState(UPCGDefaultWorldObjectExecutionSource * InSource)
```

AST · строки 23–29

```
24 Инициализирует — : FPCGDefaultExecutionState(InSource)
26 Ветка препроцессора — #if WITH_EDITOR
27   Записывает в bUseTransactions значение CVarLevelAssetGraphsUseTransactions.GetValueOnAnyThread()
```

<a id="sym-570735"></a>

## FPCGDefaultWorldObjectExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 31 · function

```
FString FPCGDefaultWorldObjectExecutionState::GetDebugName() const
```

AST · строки 31–34

```
33 Возвращает FString(TEXT("PCGDefaultWorldObjectExecutionSource - ")) + (GetWorldObject() ? GetWorldObject()->GetName() : TEXT("Unknown object"))
```

<a id="sym-570736"></a>

## FPCGDefaultWorldObjectExecutionState::GetTarget

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 36 · function

```
UObject * FPCGDefaultWorldObjectExecutionState::GetTarget() const
```

Возвращает результат GetWorldObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetWorldObject()
```

<a id="sym-570737"></a>

## FPCGDefaultWorldObjectExecutionState::GetWorld

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 41 · function

```
UWorld * FPCGDefaultWorldObjectExecutionState::GetWorld() const
```

AST · строки 41–51

```
43 Если (UObject* Object = GetWorldObject())
45   Возвращает Object->GetWorld()
47 Иначе
49   Возвращает FPCGDefaultExecutionState::GetWorld()
```

<a id="sym-570738"></a>

## UPCGDefaultWorldObjectExecutionSource::UPCGDefaultWorldObjectExecutionSource

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 53 · function

```
UPCGDefaultWorldObjectExecutionSource::UPCGDefaultWorldObjectExecutionSource()
```

AST · строки 53–57

```
56 Записывает в State значение MakeUnique<FPCGDefaultWorldObjectExecutionState>(this)
```

<a id="sym-570739"></a>

## UPCGDefaultWorldObjectExecutionSource::Initialize

Plugins/PCG/Source/PCG/Private/PCGDefaultWorldObjectExecutionSource.cpp, строка 59 · function

```
void UPCGDefaultWorldObjectExecutionSource::Initialize(const FPCGDefaultWorldObjectExecutionSourceParams & InParams)
```

AST · строки 59–63

```
61 Вызывает UPCGDefaultExecutionSource::Initialize(InParams)
62 Вызывает SetWorldObject(InParams.WorldObject)
```

<a id="sym-570740"></a>

## FPCGDynamicPinContainer::GetPinLabels

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 9 · function

```
TArray<FName> FPCGDynamicPinContainer::GetPinLabels() const
```

AST · строки 9–20

```
11 Объявляет — TArray<FName> Labels;
12 Вызывает Labels.Reserve(PinProperties.Num())
14 Перебор — for (const FPCGPinProperties& Props : PinProperties)
16   Вызывает Labels.Add(Props.Label)
19 Возвращает Labels
```

<a id="sym-570741"></a>

## FPCGDynamicPinContainer::AddPin

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 23 · function

```
void FPCGDynamicPinContainer::AddPin(FPCGPinProperties && Properties)
```

AST · строки 23–33

```
25 Если (Properties.Label == NAME_None)
27   Записывает в Properties.Label значение FName(TEXT("NewPin"))
30 Записывает в Properties.Label значение MakeUniqueLabel(Properties.Label)
32 Вызывает PinProperties.Emplace(MoveTemp(Properties))
```

<a id="sym-570742"></a>

## FPCGDynamicPinContainer::RemovePin

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 35 · function

```
EPCGChangeType FPCGDynamicPinContainer::RemovePin(const int32 Index,UPCGNode * Node,const EPCGPinDirection Direction)
```

AST · строки 35–59

```
37 Вызывает check(Node && Index >= 0 && Index < PinProperties.Num())
40 Объявляет — UPCGPin* Pin = (Direction == EPCGPinDirection::Input) ? Node->GetInputPin(PinProperties[Index].Label) : Node->GetOutputPin(PinProperties[Index].Label);
41 Вызывает check(Pin)
43 Объявляет — const bool bEdgeRemoved = Pin->BreakAllEdges();
46 Объявляет — const FName PlaceholderLabel = MakeUniqueLabel(NAME_Error, /*ExcludeIndex=*/Index);
47 Если (Direction == EPCGPinDirection::Input)
49   Вызывает Node->RenameInputPin(Pin->Properties.Label, PlaceholderLabel, /*bBroadcastUpdate=*/false)
51 Иначе
53   Вызывает Node->RenameOutputPin(Pin->Properties.Label, PlaceholderLabel, /*bBroadcastUpdate=*/false)
56 Вызывает PinProperties.RemoveAt(Index)
58 Возвращает EPCGChangeType::Node | EPCGChangeType::Settings | (bEdgeRemoved ? EPCGChangeType::Edge : EPCGChangeType::None)
```

<a id="sym-570743"></a>

## FPCGDynamicPinContainer::RenamePin

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 61 · function

```
EPCGChangeType FPCGDynamicPinContainer::RenamePin(const int32 Index,FName NewLabel,UPCGNode * Node,const EPCGPinDirection Direction)
```

AST · строки 61–85

```
63 Вызывает check(Node && Index >= 0 && Index < PinProperties.Num())
65 Объявляет — const FName OldLabel = PinProperties[Index].Label;
66 Если (OldLabel == NewLabel)
68   Возвращает EPCGChangeType::None
71 Записывает в NewLabel значение MakeUniqueLabel(NewLabel, Index)
73 Записывает в PinProperties[Index].Label значение NewLabel
75 Если (Direction == EPCGPinDirection::Input)
77   Вызывает Node->RenameInputPin(OldLabel, NewLabel, /*bBroadcastUpdate=*/false)
79 Иначе
81   Вызывает Node->RenameOutputPin(OldLabel, NewLabel, /*bBroadcastUpdate=*/false)
84 Возвращает EPCGChangeType::Node | EPCGChangeType::Settings
```

<a id="sym-570744"></a>

## FPCGDynamicPinContainer::MakeUniqueLabel

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 87 · function

```
FName FPCGDynamicPinContainer::MakeUniqueLabel(FName BaseName,int32 ExcludeIndex) const
```

AST · строки 87–109

```
89 Объявляет — auto LabelExists = [this, ExcludeIndex](const FName Label) { const int32 Index = FindPinIndex(Label); return Index != INDEX_NONE && Index != ExcludeIndex; };
95 Если (!LabelExists(BaseName))
97   Возвращает BaseName
100 Объявляет — const FString BaseLabel = BaseName.ToString();
101 Объявляет — uint32 Count = 1;
102 Объявляет — FName Candidate = BaseName;
103 Цикл с условием — while (LabelExists(Candidate))
105   Записывает в Candidate значение FName(FString::Printf(TEXT("%s%d"), *BaseLabel, Count++))
108 Возвращает Candidate
```

<a id="sym-570745"></a>

## FPCGDynamicPinContainer::MakeUniqueLabel::__anone70b019c0102

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 90 · function

```
FPCGDynamicPinContainer::MakeUniqueLabel::__anone70b019c0102(const FName Label)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [this, ExcludeIndex]
91 Объявляет — const int32 Index = FindPinIndex(Label);
92 Возвращает Index != INDEX_NONE && Index != ExcludeIndex
```

<a id="sym-570746"></a>

## IPCGDynamicPinsProvider::GetCombinedPinProperties

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 112 · function

```
TArray<FPCGPinProperties> IPCGDynamicPinsProvider::GetCombinedPinProperties(const EPCGPinDirection Direction) const
```

AST · строки 112–122

```
114 Объявляет — TArray<FPCGPinProperties> Combined = GetStaticPinProperties(Direction);
116 Если (const FPCGDynamicPinContainer* Container = GetDynamicPinContainer(Direction))
118   Вызывает Combined.Append(Container->PinProperties)
121 Возвращает Combined
```

<a id="sym-570747"></a>

## IPCGDynamicPinsProvider::GetAllDynamicPinLabels

Plugins/PCG/Source/PCG/Private/PCGDynamicPins.cpp, строка 124 · function

```
TArray<FName> IPCGDynamicPinsProvider::GetAllDynamicPinLabels(const EPCGPinDirection Direction) const
```

AST · строки 124–132

```
126 Если (const FPCGDynamicPinContainer* Container = GetDynamicPinContainer(Direction))
128   Возвращает Container->GetPinLabels()
131 Возвращает {}
```

<a id="sym-570748"></a>

## UPCGEdge::UPCGEdge

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 8 · function

```
UPCGEdge::UPCGEdge(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-570749"></a>

## UPCGEdge::PostLoad

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 14 · function

```
void UPCGEdge::PostLoad()
```

AST · строки 14–18

```
16 Вызывает Super::PostLoad()
17 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-570750"></a>

## UPCGEdge::IsValid

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 20 · function

```
bool UPCGEdge::IsValid() const
```

AST · строки 20–23

```
22 Возвращает InputPin.Get() && OutputPin.Get()
```

<a id="sym-570751"></a>

## UPCGEdge::GetOtherPin

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 25 · function

```
UPCGPin * UPCGEdge::GetOtherPin(const UPCGPin * Pin)
```

AST · строки 25–29

```
27 Вызывает check(Pin == InputPin || Pin == OutputPin)
28 Возвращает Pin == InputPin ? OutputPin : InputPin
```

<a id="sym-570752"></a>

## UPCGEdge::GetOtherPin

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 31 · function

```
const UPCGPin * UPCGEdge::GetOtherPin(const UPCGPin * Pin) const
```

AST · строки 31–35

```
33 Вызывает check(Pin == InputPin || Pin == OutputPin)
34 Возвращает Pin == InputPin ? OutputPin : InputPin
```

<a id="sym-570753"></a>

## UPCGEdge::GetInputNode

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 37 · function

```
const UPCGNode * UPCGEdge::GetInputNode() const
```

Выбирает возвращаемое выражение по условию InputPin. При истинном условии вычисляется InputPin->Node, при ложном — nullptr.

AST · строки 37–40

```
39 Возвращает InputPin ? InputPin->Node : nullptr
```

<a id="sym-570754"></a>

## UPCGEdge::GetOutputNode

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 42 · function

```
const UPCGNode * UPCGEdge::GetOutputNode() const
```

Выбирает возвращаемое выражение по условию OutputPin. При истинном условии вычисляется OutputPin->Node, при ложном — nullptr.

AST · строки 42–45

```
44 Возвращает OutputPin ? OutputPin->Node : nullptr
```

<a id="sym-570755"></a>

## UPCGEdge::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 47 · function

```
FName UPCGEdge::GetInputPinLabel() const
```

Выбирает возвращаемое выражение по условию InputPin. При истинном условии вычисляется InputPin->Properties.Label, при ложном — NAME_None.

AST · строки 47–50

```
49 Возвращает InputPin ? InputPin->Properties.Label : NAME_None
```

<a id="sym-570756"></a>

## UPCGEdge::GetOutputPinLabel

Plugins/PCG/Source/PCG/Private/PCGEdge.cpp, строка 52 · function

```
FName UPCGEdge::GetOutputPinLabel() const
```

Выбирает возвращаемое выражение по условию OutputPin. При истинном условии вычисляется OutputPin->Properties.Label, при ложном — NAME_None.

AST · строки 52–55

```
54 Возвращает OutputPin ? OutputPin->Properties.Label : NAME_None
```

<a id="sym-570757"></a>

## PCGElementHelpers::SplitDataPerPrimaryPin

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 68 · function

```
bool PCGElementHelpers::SplitDataPerPrimaryPin(const UPCGSettings * Settings,const FPCGDataCollection & Collection,EPCGElementExecutionLoopMode Mode,TArray<FPCGDataCollection> & OutPrimaryCollections,FPCGDataCollection & OutCommonCollection)
```

AST · строки 68–210

```
70 Вызывает check(Settings)
71 Вызывает OutPrimaryCollections.Reset()
72 Вызывает OutCommonCollection.TaggedData.Reset()
75 Если (Mode == EPCGElementExecutionLoopMode::NotALoop)
77   Возвращает false
80 Объявляет — TArray<FPCGPinProperties> RequiredPins = Settings->InputPinProperties();
81 Вызывает RequiredPins.RemoveAll([](const FPCGPinProperties& Props) { return !Props.IsRequiredPin(); })
84 Если (Mode == EPCGElementExecutionLoopMode::SinglePrimaryPin && RequiredPins.Num() != 1)
86   Возвращает false
89 Объявляет — TArray<FName, TInlineAllocator<4>> RequiredPinLabels;
90 Вызывает Algo::Transform(RequiredPins, RequiredPinLabels, [](const FPCGPinProperties& Props) { return Props.Label; })
92 Объявляет — TArray<FPCGDataCollection, TInlineAllocator<4>> DataPerRequiredPin;
93 Вызывает DataPerRequiredPin.SetNum(RequiredPinLabels.Num())
95 Цикл — for (int32 DataIndex = 0; DataIndex < Collection.TaggedData.Num(); ++DataIndex)
97   Объявляет — const FPCGTaggedData& TaggedData = Collection.TaggedData[DataIndex];
98   Объявляет — int32 RequiredPinIndex = RequiredPinLabels.IndexOfByKey(TaggedData.Pin);
100   Если (RequiredPinIndex == INDEX_NONE)
102     Вызывает OutCommonCollection.TaggedData.Add(TaggedData)
104   Иначе
106     Вызывает DataPerRequiredPin[RequiredPinIndex].TaggedData.Add(TaggedData)
110 Если (DataPerRequiredPin.IsEmpty())
112   Возвращает true
116 Если (Mode == EPCGElementExecutionLoopMode::SinglePrimaryPin)
118   Вызывает check(DataPerRequiredPin.Num() == 1)
119   Вызывает OutPrimaryCollections.Reserve(DataPerRequiredPin[0].TaggedData.Num())
121   Цикл — for(int32 DataIndex = 0; DataIndex < DataPerRequiredPin[0].TaggedData.Num(); ++DataIndex)
123     Объявляет — FPCGDataCollection& OutPrimaryCollection = OutPrimaryCollections.Emplace_GetRef();
124     Вызывает OutPrimaryCollection.TaggedData.Add(DataPerRequiredPin[0].TaggedData[DataIndex])
127 Иначе
127   Если (Mode == EPCGElementExecutionLoopMode::MatchingPrimaryPins)
129     Объявляет — const int32 NumberOfData = DataPerRequiredPin[0].TaggedData.Num();
132     Цикл — for (int32 RequiredPinIndex = 1; RequiredPinIndex < DataPerRequiredPin.Num(); ++RequiredPinIndex)
134       Если (DataPerRequiredPin[RequiredPinIndex].TaggedData.Num() != NumberOfData)
136         Возвращает false
140     Вызывает OutPrimaryCollections.SetNum(NumberOfData)
142     Цикл — for (int32 DataIndex = 0; DataIndex < NumberOfData; ++DataIndex)
144       Цикл — for (int32 RequiredPinIndex = 0; RequiredPinIndex < DataPerRequiredPin.Num(); ++RequiredPinIndex)
146         Вызывает OutPrimaryCollections[DataIndex].TaggedData.Add(DataPerRequiredPin[RequiredPinIndex].TaggedData[DataIndex])
150   Иначе
150     Если (Mode == EPCGElementExecutionLoopMode::PrimaryPinAndBroadcastablePins)
153       Объявляет — int32 NumberOfData = DataPerRequiredPin[0].TaggedData.Num();
156       Цикл — for (int32 RequiredPinIndex = 1; RequiredPinIndex < DataPerRequiredPin.Num(); ++RequiredPinIndex)
158         Объявляет — const int32 DataCountOnPin = DataPerRequiredPin[RequiredPinIndex].TaggedData.Num();
159         Если (DataCountOnPin != 1 && DataCountOnPin != NumberOfData)
161           Возвращает false
165       Вызывает OutPrimaryCollections.SetNum(NumberOfData)
167       Цикл — for (int32 RequiredPinIndex = 0; RequiredPinIndex < DataPerRequiredPin.Num(); ++RequiredPinIndex)
169         Если (DataPerRequiredPin[RequiredPinIndex].TaggedData.Num() == NumberOfData)
171           Цикл — for (int32 DataIndex = 0; DataIndex < NumberOfData; ++DataIndex)
173             Вызывает OutPrimaryCollections[DataIndex].TaggedData.Add(DataPerRequiredPin[RequiredPinIndex].TaggedData[DataIndex])
176         Иначе
178           Вызывает ensure(DataPerRequiredPin[RequiredPinIndex].TaggedData.Num() == 1)
179           Вызывает OutCommonCollection.TaggedData.Append(DataPerRequiredPin[RequiredPinIndex].TaggedData)
203     Иначе
206       Возвращает false
209 Возвращает true
```

<a id="sym-570758"></a>

## PCGElementHelpers::SplitDataPerPrimaryPin::__anon66f0d6470102

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 81 · function

```
PCGElementHelpers::SplitDataPerPrimaryPin::__anon66f0d6470102(const FPCGPinProperties& Props)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает !Props.IsRequiredPin()
```

<a id="sym-570759"></a>

## PCGElementHelpers::SplitDataPerPrimaryPin::__anon66f0d6470202

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 90 · function

```
PCGElementHelpers::SplitDataPerPrimaryPin::__anon66f0d6470202(const FPCGPinProperties& Props)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает Props.Label
```

<a id="sym-570760"></a>

## IPCGElement::Execute

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 213 · function

```
bool IPCGElement::Execute(FPCGContext * Context) const
```

AST · строки 213–307

```
216 Вызывает check(Context && Context->AsyncState.NumAvailableTasks != 0 && Context->CurrentPhase <= EPCGExecutionPhase::Done)
217 Вызывает check(Context->AsyncState.bIsRunningOnMainThread || !CanExecuteOnlyOnMainThread(Context))
219 Объявляет — FPCGContextScope ContextScope(Context);
221 Объявляет — PCGUtils::FScopedCallOutputDevice OutputDevice;
223 Цикл с условием — while (Context->CurrentPhase != EPCGExecutionPhase::Done)
225   Объявляет — PCGUtils::FScopedCall ScopedCall(this, Context, OutputDevice);
226   Объявляет — bool bExecutionPostponed = false;
228   Выбор ветви — switch (Context->CurrentPhase)
230     Ветка EPCGExecutionPhase::NotExecuted
232       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EPCGExecutionPhase::NotExecuted)
233       Вызывает PCG_ELEMENT_EXECUTION_BREAKPOINT()
235       Если (!PreExecute(Context))
237         Записывает в bExecutionPostponed значение true
240       Выходит из ближайшего цикла или switch — break;
243     Ветка EPCGExecutionPhase::PrepareData
245       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EPCGExecutionPhase::PrepareData)
246       Вызывает PCG_ELEMENT_EXECUTION_BREAKPOINT()
248       Если (PrepareData(Context))
250         Записывает в Context->CurrentPhase значение EPCGExecutionPhase::Execute
252       Иначе
254         Записывает в bExecutionPostponed значение true
256       Выходит из ближайшего цикла или switch — break;
259     Ветка EPCGExecutionPhase::Execute
261       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EPCGExecutionPhase::Execute)
262       Вызывает PCG_ELEMENT_EXECUTION_BREAKPOINT()
264       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
265         Если (PCGSystemSwitches::CVarPCGDebugDrawGeneratedCells.GetValueOnAnyThread())
267           Вызывает PCGHelpers::DebugDrawGenerationVolume(Context)
271       Если (ExecuteInternal(Context))
273         Записывает в Context->CurrentPhase значение EPCGExecutionPhase::PostExecute
275       Иначе
277         Записывает в bExecutionPostponed значение true
279       Выходит из ближайшего цикла или switch — break;
282     Ветка EPCGExecutionPhase::PostExecute
284       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EPCGExecutionPhase::PostExecute)
285       Вызывает PCG_ELEMENT_EXECUTION_BREAKPOINT()
287       Вызывает PostExecute(Context)
288       Выходит из ближайшего цикла или switch — break;
291     Ветка default
293       Вызывает check(0)
294       Выходит из ближайшего цикла или switch — break;
298   Если (bExecutionPostponed || Context->AsyncState.ShouldStop() || (!Context->AsyncState.bIsRunningOnMainThread && CanExecuteOnlyOnMainThread(Context)))
302     Выходит из ближайшего цикла или switch — break;
306 Возвращает Context->CurrentPhase == EPCGExecutionPhase::Done
```

<a id="sym-570761"></a>

## IPCGElement::PreExecute

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 309 · function

```
bool IPCGElement::PreExecute(FPCGContext * Context) const
```

AST · строки 309–378

```
311 Вызывает check(Context)
314 Если (Context->InputData.bCancelExecution || (!Context->ExecutionSource.GetWeakObjectPtr().IsExplicitlyNull() && !Context->ExecutionSource.IsValid()))
316   Записывает в Context->OutputData.bCancelExecution значение true
318   Если (IsCancellable())
321     Записывает в Context->CurrentPhase значение EPCGExecutionPhase::Done
322     Возвращает true
327 Записывает в Context->CurrentPhase значение EPCGExecutionPhase::PrepareData
329 Объявляет — const UPCGSettingsInterface* SettingsInterface = Context->GetInputSettingsInterface();
331 Если (!SettingsInterface)
333   Возвращает true
336 Если (!SettingsInterface->bEnabled)
339   Вызывает DisabledPassThroughData(Context)
340   Записывает в Context->CurrentPhase значение EPCGExecutionPhase::PostExecute
341   Возвращает true
344 Объявляет — const UPCGSettings* OriginalSettings = Context->GetOriginalSettings<UPCGSettings>();
347 Если (OriginalSettings && OriginalSettings->ShouldExecuteOnGPU())
349   Вызывает DisabledPassThroughData(Context)
350   Записывает в Context->CurrentPhase значение EPCGExecutionPhase::PostExecute
351   Возвращает true
354 Если (!ReadbackGPUDataForOverrides(Context))
356   Записывает в Context->CurrentPhase значение EPCGExecutionPhase::NotExecuted
357   Возвращает false
361 Вызывает Context->OverrideSettings()
363 Объявляет — const UPCGSettings* Settings = Context->GetInputSettings<UPCGSettings>();
365 Если (CVarPCGAllowPerDataCaching.GetValueOnAnyThread())
371   Если (ExecutionLoopMode(Settings) != EPCGElementExecutionLoopMode::NotALoop && IsCacheableInstance(Settings))
373     Вызывает PreExecutePrimaryLoopElement(Context, Settings)
377 Возвращает true
```

<a id="sym-570762"></a>

## IPCGElement::PreExecutePrimaryLoopElement

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 380 · function

```
void IPCGElement::PreExecutePrimaryLoopElement(FPCGContext * Context,const UPCGSettings * Settings) const
```

AST · строки 380–448

```
382 Вызывает check(Context)
384 Если (!Settings)
386   Завершает вызов без значения
390 Если (!Context->IsCacheEnabled())
392   Завершает вызов без значения
397 Цикл — for (int32 DataIndex = 0; DataIndex < Context->InputData.TaggedData.Num(); ++DataIndex)
399   Записывает в Context->InputData.TaggedData[DataIndex].OriginalIndex значение DataIndex
402 Объявляет — TArray<FPCGDataCollection> PrimaryDataCollections;
403 Объявляет — FPCGDataCollection OtherData;
404 Если (!PCGElementHelpers::SplitDataPerPrimaryPin(Settings, Context->InputData, ExecutionLoopMode(Settings), PrimaryDataCollections, OtherData))
406   Завершает вызов без значения
410 Если (PrimaryDataCollections.Num() <= 1)
412   Завершает вызов без значения
415 Объявляет — const bool bShouldComputeFullOutputDataCrc = ShouldComputeFullOutputDataCrc(Context);
419 Цикл — for (int32 PrimaryDataIndex = PrimaryDataCollections.Num() - 1; PrimaryDataIndex >= 0; --PrimaryDataIndex)
421   Объявляет — const FPCGDataCollection& PrimaryDataCollection = PrimaryDataCollections[PrimaryDataIndex];
422   Объявляет — FPCGDataCollection SubCollection = PrimaryDataCollection;
423   Вызывает SubCollection.TaggedData.Append(OtherData.TaggedData)
425   Вызывает SubCollection.TaggedData.Sort([](const FPCGTaggedData& A, const FPCGTaggedData& B) { return A.OriginalIndex < B.OriginalIndex; })
426   Вызывает SubCollection.ComputeCrcs(bShouldComputeFullOutputDataCrc)
428   Объявляет — FPCGGetFromCacheParams CacheParams = { .Node = Context->Node, .Element = this, .ExecutionSource = Context->ExecutionSource.Get() };
429   Вызывает GetDependenciesCrc(FPCGGetDependenciesCrcParams(&SubCollection, Settings, Context->ExecutionSource.Get()), CacheParams.Crc)
431   Объявляет — FPCGDataCollection SubCollectionOutput;
432   Если (Context->GetFromCache(CacheParams, SubCollectionOutput))
437     Объявляет — TPair<FPCGDataCollection, FPCGDataCollection>& InputToOutputResults = Context->CachedInputToOutputInternalResults.Emplace_GetRef();
438     Записывает в InputToOutputResults.Key значение PrimaryDataCollection
439     Записывает в InputToOutputResults.Value значение SubCollectionOutput
441     Вызывает Context->InputData.TaggedData.RemoveAll([&PrimaryDataCollection](const FPCGTaggedData& Data) { return PrimaryDataCollection.TaggedData.Contains(Data); })
```

<a id="sym-570763"></a>

## IPCGElement::PreExecutePrimaryLoopElement::__anon66f0d6470302

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 425 · function

```
IPCGElement::PreExecutePrimaryLoopElement::__anon66f0d6470302(const FPCGTaggedData& A, const FPCGTaggedData& B)
```

Лямбда AST · строки 425–425

```
425 Захват лямбды — []
425 Возвращает A.OriginalIndex < B.OriginalIndex
```

<a id="sym-570764"></a>

## IPCGElement::PreExecutePrimaryLoopElement::__anon66f0d6470402

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 441 · function

```
IPCGElement::PreExecutePrimaryLoopElement::__anon66f0d6470402(const FPCGTaggedData& Data)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [&PrimaryDataCollection]
441 Возвращает PrimaryDataCollection.TaggedData.Contains(Data)
```

<a id="sym-570765"></a>

## IPCGElement::PrepareData

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 450 · function

```
bool IPCGElement::PrepareData(FPCGContext * Context) const
```

AST · строки 450–458

```
452 Если (!ConvertInputsIfNeeded(Context))
454   Возвращает false
457 Возвращает PrepareDataInternal(Context)
```

<a id="sym-570766"></a>

## IPCGElement::ConvertInputsIfNeeded

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 460 · function

```
bool IPCGElement::ConvertInputsIfNeeded(FPCGContext * Context) const
```

AST · строки 460–652

```
462 Если (Context->bConvertInputsIfNeededDone)
464   Возвращает true
467 Если (Context->InputData.TaggedData.IsEmpty())
469   Записывает в Context->bConvertInputsIfNeededDone значение true
470   Возвращает true
473 Если (!SupportsGPUResidentData(Context))
480   Объявляет — bool bHasPendingProxyReadbacks = false;
482   Перебор — for (FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
484     Если (const UPCGProxyForGPUData* DataWithGPUSupport = Cast<UPCGProxyForGPUData>(TaggedData.Data))
486       Ветка препроцессора — #if WITH_EDITOR
487         Если (Context->Node && Context->GetStack() && Context->ExecutionSource.IsValid())
489           Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(Context->Node, Context->GetStack())
493       Объявляет — UPCGProxyForGPUData::FReadbackResult Result = DataWithGPUSupport->GetCPUData(Context);
494       Если (Result.bComplete)
496         Вызывает ensure(Result.TaggedData.Data)
497         Записывает в TaggedData.Data значение Result.TaggedData.Data
498         Записывает в Context->bInputDataModified значение true
500       Иначе
502         Записывает в bHasPendingProxyReadbacks значение true
507   Если (bHasPendingProxyReadbacks)
509     Записывает в Context->bIsPaused значение true
512     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ContextHandle = Context->GetOrCreateHandle()]() { if (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin()) { if (FPCGContext* ContextPtr = SharedHandle->GetContext()) { ContextPtr->bIsPaused = false; } } })
523     Возвращает false
529   Объявляет — bool bHasPendingTextureReadbacks = false;
530   Перебор — for (const FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
532     Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(TaggedData.Data))
534       Если (!TextureData->IsReadbackComplete())
536         Записывает в bHasPendingTextureReadbacks значение true
537         Выходит из ближайшего цикла или switch — break;
542   Если (bHasPendingTextureReadbacks)
544     Объявляет — auto DoTextureReadbacks = [ContextHandle = Context->GetOrCreateHandle()](FPCGContext*) { TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin(); FPCGContext* ContextPtr = SharedHandle ? SharedHandle->GetContext() : nullptr; if (!ContextPtr) { return true; } bool bAllComplete = true; for (const FPCGTaggedData& TaggedData : ContextPtr->InputData.TaggedData) { if (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(TaggedData.Data)) { if (!TextureData->IsReadbackComplete()) { #if WITH_EDITOR if (ContextPtr->Node && ContextPtr->GetStack() && ContextPtr->ExecutionSource.IsValid()) { ContextPtr->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(ContextPtr->Node, ContextPtr->GetStack()); } #endif if (!TextureData->RequestCPUReadback()) { bAllComplete = false; } } } } return bAllComplete; };
578     Объявляет — FPCGScheduleGenericParams Params(DoTextureReadbacks, Context->ExecutionSource.Get());
579     Записывает в Params.bCanExecuteOnlyOnMainThread значение true
581     Объявляет — const FPCGTaskId TextureReadbackTaskId = Context->ScheduleGeneric(Params);
582     Если (ensure(TextureReadbackTaskId != InvalidPCGTaskId))
584       Вызывает Context->DynamicDependencies.Add(TextureReadbackTaskId)
585       Возвращает false
591 Если (!SupportsBasePointDataInputs(Context))
593   Объявляет — bool bDataWasConverted = false;
595   Перебор — for (FPCGTaggedData& Data : Context->InputData.TaggedData)
597     Если (const UPCGBasePointData* BasePointData = Cast<UPCGBasePointData>(Data.Data))
600       Если (!BasePointData->IsA<UPCGPointData>())
602         Записывает в Data.Data значение BasePointData->ToPointData(Context)
603         Записывает в bDataWasConverted значение true
608   Если (bDataWasConverted && CVarPCGEnablePointArrayDataToPointDataConversionWarnings.GetValueOnAnyThread())
610     Объявляет — const UPCGSettings* Settings = Context->GetOriginalSettings<UPCGSettings>();
611     Объявляет — const FText SettingsName = Settings ? FText::FromString(Settings->GetName()) : LOCTEXT("UnknownSettings", "Unknown");
612     Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("UnsupportedPointArrayData", "ToPointData was called on inputs of node '{0}'. Consider implementing support for UPCGBasePointData (IPCGElement::SupportsBasePointDataInputs)."), SettingsName))
616 Если (EnumHasAnyFlags(GetDataOverridePhase(), EPCGDataOverridePhase::PrepareData))
618   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::ConvertInputsIfNeeded::ApplyDataOverrides)
620   Объявляет — const bool bHasNodeLevelOverrides = PCG::DataOverride::HasNodeLevelDataOverrides(Context);
621   Объявляет — bool bHasAnyOverrides = bHasNodeLevelOverrides;
625   Перебор — for (FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
628     Если (TaggedData.Data && (bHasNodeLevelOverrides || PCG::DataOverride::HasPinLevelDataOverrides(Context, TaggedData)))
630       Записывает в TaggedData.Data значение TaggedData.Data->DuplicateData(Context)
631       Записывает в bHasAnyOverrides значение true
635   Если (bHasAnyOverrides)
637     Вызывает PCG::DataOverride::ApplyDataOverrides(Context, Context->InputData.TaggedData)
639     Ветка препроцессора — #if WITH_EDITOR
642       Если (Context->Node && Context->GetStack() && Context->ExecutionSource.IsValid())
644         Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyDataOverridesApplied(Context->Node, Context->GetStack())
650 Записывает в Context->bConvertInputsIfNeededDone значение true
651 Возвращает true
```

<a id="sym-570767"></a>

## IPCGElement::ConvertInputsIfNeeded::__anon66f0d6470502

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 513 · function

```
IPCGElement::ConvertInputsIfNeeded::__anon66f0d6470502()
```

Лямбда AST · строки 513–521

```
512 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
514 Если (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin())
516   Если (FPCGContext* ContextPtr = SharedHandle->GetContext())
518     Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-570768"></a>

## IPCGElement::ConvertInputsIfNeeded::__anon66f0d6470602

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 545 · function

```
IPCGElement::ConvertInputsIfNeeded::__anon66f0d6470602(FPCGContext*)
```

Лямбда AST · строки 545–576

```
544 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
546 Объявляет — TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin();
547 Объявляет — FPCGContext* ContextPtr = SharedHandle ? SharedHandle->GetContext() : nullptr;
548 Если (!ContextPtr)
550   Возвращает true
553 Объявляет — bool bAllComplete = true;
554 Перебор — for (const FPCGTaggedData& TaggedData : ContextPtr->InputData.TaggedData)
556   Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(TaggedData.Data))
558     Если (!TextureData->IsReadbackComplete())
560       Ветка препроцессора — #if WITH_EDITOR
561         Если (ContextPtr->Node && ContextPtr->GetStack() && ContextPtr->ExecutionSource.IsValid())
563           Вызывает ContextPtr->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(ContextPtr->Node, ContextPtr->GetStack())
567       Если (!TextureData->RequestCPUReadback())
569         Записывает в bAllComplete значение false
575 Возвращает bAllComplete
```

<a id="sym-570769"></a>

## IPCGElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 654 · function

```
bool IPCGElement::PrepareDataInternal(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 654–657

```
656 Возвращает true
```

<a id="sym-570770"></a>

## IPCGElement::PostExecute

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 659 · function

```
void IPCGElement::PostExecute(FPCGContext * Context) const
```

AST · строки 659–804

```
661 Объявляет — const UPCGSettings* Settings = Context->GetInputSettings<UPCGSettings>();
665 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("IPCGElement::PostExecute::PostExecuteInternal (%s)"), Settings ? *Settings->GetName() : TEXT("")))
666 Вызывает PostExecuteInternal(Context)
670 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::CleanupAndValidateOutput)
672 Вызывает CleanupAndValidateOutput(Context)
675 Если (CVarPCGAllowPerDataCaching.GetValueOnAnyThread())
677   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::PostExecutePrimaryLoopElement)
678   Если (!Context->OutputData.bCancelExecution && ExecutionLoopMode(Settings) != EPCGElementExecutionLoopMode::NotALoop && IsCacheableInstance(Settings))
680     Вызывает PostExecutePrimaryLoopElement(Context, Settings)
684 Объявляет — const UPCGSettingsInterface* SettingsInterface = Context->GetInputSettingsInterface();
687 Если (SettingsInterface && SettingsInterface->bEnabled // Ignore overrides if node is disabled. && !Context->OutputData.TaggedData.IsEmpty() && EnumHasAnyFlags(GetDataOverridePhase(), EPCGDataOverridePhase::PostExecute) && PCG::DataOverride::HasAnyDataOverrides(Context, Context->OutputData.TaggedData))
693   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::ApplyDataOverrides)
694   Вызывает PCG::DataOverride::ApplyDataOverrides(Context, Context->OutputData.TaggedData)
696   Ветка препроцессора — #if WITH_EDITOR
699     Если (Context->Node && Context->GetStack() && Context->ExecutionSource.IsValid())
701       Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyDataOverridesApplied(Context->Node, Context->GetStack())
706 Если (Context->IsCacheEnabled())
709   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::CRC)
714   Объявляет — const bool bShouldComputeFullOutputDataCrc = ShouldComputeFullOutputDataCrc(Context);
717   Вызывает Context->OutputData.ComputeCrcs(bShouldComputeFullOutputDataCrc)
720   Ветка препроцессора — #if WITH_EDITOR
721     Объявляет — const bool bHasErrorsOrWarnings = Context->Node && Context->HasVisualLogs();
722     Ветка препроцессора — #else
723       Объявляет — const bool bHasErrorsOrWarnings = false;
727   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::StoreInCache)
731   Если (!Context->OutputData.bCancelExecution && !bHasErrorsOrWarnings && Context->DependenciesCrc.IsValid() && IsCacheableInstance(Settings))
733     Объявляет — bool bCacheable = true;
736     Перебор — for (const FPCGTaggedData& TaggedData : Context->OutputData.TaggedData)
738       Если (TaggedData.Data && !TaggedData.Data->IsCacheable())
740         Записывает в bCacheable значение false
741         Выходит из ближайшего цикла или switch — break;
745     Если (bCacheable)
747       Объявляет — FPCGStoreInCacheParams Params = { .Element = this, .Crc = Context->DependenciesCrc };
748       Вызывает Context->StoreInCache(Params, Context->OutputData)
755 Если (ShouldVerifyIfOutputsAreUsedMultipleTimes(Settings))
757   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::ShouldVerifyIfOutputsAreUsedMultipleTimes)
759   Объявляет — TSet<const UPCGData*> InputData;
760   Объявляет — TMap<const UPCGData*, int> OutputTaggedDataMap;
761   Вызывает OutputTaggedDataMap.Reserve(Context->OutputData.TaggedData.Num())
762   Перебор — for (FPCGTaggedData& OutputData : Context->OutputData.TaggedData)
764     Обновляет OutputTaggedDataMap.FindOrAdd(OutputData.Data, 0) операцией += с 1
767   Перебор — for (const FPCGTaggedData& InputTaggedData: Context->InputData.TaggedData)
769     Вызывает InputData.Add(InputTaggedData.Data)
772   Перебор — for (FPCGTaggedData& OutputData : Context->OutputData.TaggedData)
775     Если (OutputTaggedDataMap[OutputData.Data] > 1 || OutputData.bPinlessData || (Settings && Settings->CanBeDebugged() && Settings->bDebug))
777       Записывает в OutputData.bIsUsedMultipleTimes значение true
778       Переходит к следующей итерации — continue;
784     Если (OutputData.bIsUsedMultipleTimes && !InputData.Contains(OutputData.Data))
786       Ветка препроцессора — #if !UE_BUILD_SHIPPING
787         Записывает в OutputData.OriginatingNode значение Context->Node
789       Записывает в OutputData.bIsUsedMultipleTimes значение false
794 Ветка препроцессора — #if WITH_EDITOR
796   Если (Settings && Settings->CanDynamicallyTrackKeys() && Context->ExecutionSource.IsValid())
798     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::PostExecute::RegisterDynamicTracking)
799     Вызывает Context->ExecutionSource->GetExecutionState().RegisterDynamicTracking(Settings, {})
803 Записывает в Context->CurrentPhase значение EPCGExecutionPhase::Done
```

<a id="sym-570771"></a>

## IPCGElement::PostExecutePrimaryLoopElement

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 806 · function

```
void IPCGElement::PostExecutePrimaryLoopElement(FPCGContext * Context,const UPCGSettings * Settings) const
```

AST · строки 806–923

```
808 Вызывает check(Context)
810 Если (!Settings || !Context->IsCacheEnabled())
812   Завершает вызов без значения
815 Ветка препроцессора — #if WITH_EDITOR
816   Объявляет — const bool bHasErrorsOrWarnings = Context->Node && Context->HasVisualLogs();
817   Ветка препроцессора — #else
818     Объявляет — const bool bHasErrorsOrWarnings = false;
822 Объявляет — TArray<FPCGDataCollection> PrimaryDataCollections;
823 Объявляет — FPCGDataCollection OtherData;
824 Если (!Context->OutputData.bCancelExecution && !bHasErrorsOrWarnings && PCGElementHelpers::SplitDataPerPrimaryPin(Settings, Context->InputData, ExecutionLoopMode(Settings), PrimaryDataCollections, OtherData))
826   Объявляет — const bool bShouldComputeFullOutputDataCrc = ShouldComputeFullOutputDataCrc(Context);
828   Перебор — for (const FPCGDataCollection& PrimaryDataCollection : PrimaryDataCollections)
830     Если (PrimaryDataCollection.TaggedData.IsEmpty())
832       Переходит к следующей итерации — continue;
835     Объявляет — const int32 OriginalIndex = PrimaryDataCollection.TaggedData[0].OriginalIndex;
837     Если (OriginalIndex == INDEX_NONE)
839       Переходит к следующей итерации — continue;
842     Объявляет — FPCGDataCollection SubCollectionOutput;
843     Записывает в SubCollectionOutput.TaggedData значение Context->OutputData.TaggedData.FilterByPredicate([OriginalIndex](const FPCGTaggedData& TaggedData) { return TaggedData.OriginalIndex == OriginalIndex; })
845     Объявляет — bool bCacheable = true;
847     Перебор — for (const FPCGTaggedData& TaggedData : SubCollectionOutput.TaggedData)
849       Если (TaggedData.Data && !TaggedData.Data->IsCacheable())
851         Записывает в bCacheable значение false
852         Выходит из ближайшего цикла или switch — break;
856     Если (bCacheable)
858       Объявляет — FPCGDataCollection SubCollection = PrimaryDataCollection;
859       Вызывает SubCollection.TaggedData.Append(OtherData.TaggedData)
861       Вызывает SubCollection.TaggedData.Sort([](const FPCGTaggedData& A, const FPCGTaggedData& B) { return A.OriginalIndex < B.OriginalIndex; })
862       Вызывает SubCollection.ComputeCrcs(bShouldComputeFullOutputDataCrc)
864       Объявляет — FPCGCrc DependenciesCrc;
865       Вызывает GetDependenciesCrc(FPCGGetDependenciesCrcParams(&SubCollection, Settings, Context->ExecutionSource.Get()), DependenciesCrc)
867       Вызывает SubCollectionOutput.ComputeCrcs(bShouldComputeFullOutputDataCrc)
869       Объявляет — FPCGStoreInCacheParams Params = { .Element = this, .Crc = DependenciesCrc };
870       Вызывает Context->StoreInCache(Params, SubCollectionOutput)
876 Если (!Context->CachedInputToOutputInternalResults.IsEmpty())
879   Цикл — for (int CachedCollectionIndex = Context->CachedInputToOutputInternalResults.Num() - 1; CachedCollectionIndex >= 0; --CachedCollectionIndex)
882     Объявляет — const FPCGDataCollection& CachedInputData = Context->CachedInputToOutputInternalResults[CachedCollectionIndex].Key;
883     Объявляет — const int32 CacheInputOriginalIndex = (CachedInputData.TaggedData.IsEmpty() ? INDEX_NONE : CachedInputData.TaggedData[0].OriginalIndex);
885     Перебор — for (const FPCGTaggedData& CachedInput : CachedInputData.TaggedData)
887       Объявляет — const int32 InsertInputIndex = CacheInputOriginalIndex != INDEX_NONE ? Context->InputData.TaggedData.IndexOfByPredicate([InputIndex = CachedInput.OriginalIndex](const FPCGTaggedData& TaggedData) { return TaggedData.OriginalIndex > InputIndex; }) : INDEX_NONE;
889       Если (InsertInputIndex != INDEX_NONE)
891         Вызывает Context->InputData.TaggedData.Insert(CachedInput, InsertInputIndex)
893       Иначе
895         Вызывает Context->InputData.TaggedData.Add(CachedInput)
900     Объявляет — FPCGDataCollection& CachedOutputData = Context->CachedInputToOutputInternalResults[CachedCollectionIndex].Value;
903     Объявляет — const int32 CacheOutputOriginalIndex = CacheInputOriginalIndex;
906     Перебор — for (FPCGTaggedData& TaggedData : CachedOutputData.TaggedData)
908       Записывает в TaggedData.OriginalIndex значение CacheOutputOriginalIndex
911     Объявляет — const int32 InsertOutputIndex = CacheOutputOriginalIndex != INDEX_NONE ? Context->OutputData.TaggedData.IndexOfByPredicate([CacheOutputOriginalIndex](const FPCGTaggedData& TaggedData) { return TaggedData.OriginalIndex > CacheOutputOriginalIndex; }) : INDEX_NONE;
913     Если (InsertOutputIndex != INDEX_NONE)
915       Вызывает Context->OutputData.TaggedData.Insert(CachedOutputData.TaggedData, InsertOutputIndex)
917     Иначе
919       Вызывает Context->OutputData.TaggedData.Append(CachedOutputData.TaggedData)
```

<a id="sym-570772"></a>

## IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470702

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 843 · function

```
IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470702(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 843–843

```
843 Захват лямбды — [OriginalIndex]
843 Возвращает TaggedData.OriginalIndex == OriginalIndex
```

<a id="sym-570773"></a>

## IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470802

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 861 · function

```
IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470802(const FPCGTaggedData& A, const FPCGTaggedData& B)
```

Лямбда AST · строки 861–861

```
861 Захват лямбды — []
861 Возвращает A.OriginalIndex < B.OriginalIndex
```

<a id="sym-570774"></a>

## IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470902

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 887 · function

```
IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470902(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 887–887

```
887 Захват лямбды — [InputIndex = CachedInput.OriginalIndex]
887 Возвращает TaggedData.OriginalIndex > InputIndex
```

<a id="sym-570775"></a>

## IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470a02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 911 · function

```
IPCGElement::PostExecutePrimaryLoopElement::__anon66f0d6470a02(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 911–911

```
911 Захват лямбды — [CacheOutputOriginalIndex]
911 Возвращает TaggedData.OriginalIndex > CacheOutputOriginalIndex
```

<a id="sym-570776"></a>

## IPCGElement::Abort

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 925 · function

```
void IPCGElement::Abort(FPCGContext * Context) const
```

Передаёт управление AbortInternal с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 925–928

```
927 Вызывает AbortInternal(Context)
```

<a id="sym-570777"></a>

## IPCGElement::DisabledPassThroughData

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 930 · function

```
void IPCGElement::DisabledPassThroughData(FPCGContext * Context) const
```

AST · строки 930–1015

```
932 Вызывает check(Context)
934 Объявляет — const UPCGSettings* Settings = Context->GetInputSettings<UPCGSettings>();
935 Вызывает check(Settings)
937 Если (!Context->Node)
940   Записывает в Context->OutputData значение Context->InputData
941   Завершает вызов без значения
944 Если (Context->Node->GetInputPins().Num() == 0 || Context->Node->GetOutputPins().Num() == 0)
947   Завершает вызов без значения
950 Объявляет — const UPCGPin* PassThroughInputPin = Context->Node->GetPassThroughInputPin();
951 Объявляет — const UPCGPin* PassThroughOutputPin = Context->Node->GetPassThroughOutputPin();
952 Если (!PassThroughInputPin || !PassThroughOutputPin)
955   Завершает вызов без значения
958 Объявляет — const FPCGDataTypeIdentifier OutputType = PassThroughOutputPin->GetCurrentTypesID();
961 Записывает в Context->OutputData.TaggedData значение Context->InputData.GetInputsByPin(PassThroughInputPin->Properties.Label)
962 Перебор — for (FPCGTaggedData& Data : Context->OutputData.TaggedData)
964   Записывает в Data.Pin значение PassThroughOutputPin->Properties.Label
969 Объявляет — auto InputDataShouldPassThrough = [OutputType](const FPCGTaggedData& InData) { const FPCGDataTypeIdentifier InputType = InData.Data ? FPCGDataTypeIdentifier{InData.Data->GetDataTypeId()} : FPCGDataTypeIdentifier{}; const bool bInputTypeNotWiderThanOutputType = !InputType.IsWider(OutputType); return bInputTypeNotWiderThanOutputType && (InputType != EPCGDataType::Param || OutputType == EPCGDataType::Param); };
978 Если (Settings->OnlyPassThroughOneEdgeWhenDisabled())
981   Объявляет — TArray<FPCGTaggedData> InputsOnFirstPin = Context->InputData.GetInputsByPin(PassThroughInputPin->Properties.Label);
982   Объявляет — const int FirstNonParamsDataIndex = InputsOnFirstPin.IndexOfByPredicate(InputDataShouldPassThrough);
984   Если (FirstNonParamsDataIndex != INDEX_NONE)
987     Цикл — for (int Index = Context->OutputData.TaggedData.Num() - 1; Index >= 0; --Index)
989       Если (Index != FirstNonParamsDataIndex)
991         Вызывает Context->OutputData.TaggedData.RemoveAt(Index)
995   Иначе
998     Вызывает Context->OutputData.TaggedData.Empty()
1001 Иначе
1004   Объявляет — TArray<FPCGTaggedData> InputsOnFirstPin = Context->InputData.GetInputsByPin(PassThroughInputPin->Properties.Label);
1005   Цикл — for (int Index = InputsOnFirstPin.Num() - 1; Index >= 0; --Index)
1007     Объявляет — const FPCGTaggedData& Data = InputsOnFirstPin[Index];
1009     Если (!InputDataShouldPassThrough(Data))
1011       Вызывает Context->OutputData.TaggedData.RemoveAt(Index)
```

<a id="sym-570778"></a>

## IPCGElement::DisabledPassThroughData::__anon66f0d6470b02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 970 · function

```
IPCGElement::DisabledPassThroughData::__anon66f0d6470b02(const FPCGTaggedData& InData)
```

Лямбда AST · строки 970–975

```
969 Захват лямбды — [OutputType]
971 Объявляет — const FPCGDataTypeIdentifier InputType = InData.Data ? FPCGDataTypeIdentifier{InData.Data->GetDataTypeId()} : FPCGDataTypeIdentifier{};
972 Объявляет — const bool bInputTypeNotWiderThanOutputType = !InputType.IsWider(OutputType);
974 Возвращает bInputTypeNotWiderThanOutputType && (InputType != EPCGDataType::Param || OutputType == EPCGDataType::Param)
```

<a id="sym-570779"></a>

## IPCGElement::CreateContext

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1017 · function

```
FPCGContext * IPCGElement::CreateContext()
```

AST · строки 1017–1020

```
1019 Возвращает new FPCGContext()
```

<a id="sym-570780"></a>

## IPCGElement::DebugDisplay

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1023 · function

```
bool IPCGElement::DebugDisplay(FPCGContext * Context) const
```

AST · строки 1023–1170

```
1026 Объявляет — const UPCGSettingsInterface* SettingsInterface = Context->GetInputSettingsInterface();
1027 Если (!SettingsInterface || !SettingsInterface->bDebug)
1029   Возвращает true
1037 Объявляет — IPCGGraphExecutionSource* ExecutionSource = Context->ExecutionSource.Get();
1038 Объявляет — UPCGGraph* Graph = ExecutionSource ? ExecutionSource->GetExecutionState().GetGraph() : nullptr;
1039 Если (Graph && Graph->IsInspecting() && !ExecutionSource->GetExecutionState().GetInspection().IsInspecting() && Graph->DebugFlagAppliesToIndividualComponents())
1043   Если (!Graph->IsHierarchicalGenerationEnabled())
1045     Возвращает true
1050   Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(ExecutionSource->GetExecutionState().GetSubsystem()))
1052     Объявляет — const uint32 ThisGenerationGridSize = ExecutionSource->GetExecutionState().GetGenerationGridSize();
1054     Объявляет — bool bFoundInspectedChild = false;
1057     Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(ExecutionSource))
1059       Вызывает Subsystem->ForAllOverlappingComponentsInHierarchy(OriginalComponent, [ThisGenerationGridSize, &bFoundInspectedChild](UPCGComponent* InLocalComponent) { if (InLocalComponent->GetExecutionState().GetGenerationGridSize() < ThisGenerationGridSize && InLocalComponent->GetExecutionState().GetInspection().IsInspecting()) { bFoundInspectedChild = true; } })
1069     Если (!bFoundInspectedChild)
1071       Возвращает true
1077 Объявляет — const UPCGPin* FirstOutPin = Context->Node ? Context->Node->GetFirstConnectedOutputPin() : nullptr;
1079 Объявляет — bool bHasPendingReadbacks = false;
1081 Объявляет — TArray<FPCGTaggedData> DataToDebug;
1082 Вызывает DataToDebug.Reserve(Context->OutputData.TaggedData.Num())
1085 Перебор — for (const FPCGTaggedData& Output : Context->OutputData.TaggedData)
1088   Если (!Output.Data || (FirstOutPin && FirstOutPin->Properties.Label != Output.Pin))
1090     Переходит к следующей итерации — continue;
1093   Если (const UPCGProxyForGPUData* DataWithGPUSupport = Cast<UPCGProxyForGPUData>(Output.Data))
1096     Объявляет — UPCGProxyForGPUData::FReadbackResult Result = DataWithGPUSupport->GetCPUData(Context);
1098     Если (Result.bComplete)
1101       Если (ensure(Result.TaggedData.Data) && !bHasPendingReadbacks)
1103         Объявляет — FPCGTaggedData TaggedData = Output;
1104         Записывает в TaggedData.Data значение Result.TaggedData.Data
1105         Вызывает TaggedData.Tags.Append(Result.TaggedData.Tags)
1107         Вызывает DataToDebug.Add(TaggedData)
1110     Иначе
1112       Записывает в bHasPendingReadbacks значение true
1115   Иначе
1115     Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(Output.Data))
1117       Если (!TextureData->IsReadbackComplete())
1119         Если (Context->Node && Context->GetStack() && Context->ExecutionSource.IsValid())
1121           Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(Context->Node, Context->GetStack())
1125         Объявляет — auto DoReadback = [WeakTextureData = MakeWeakObjectPtr(TextureData)](FPCGContext*) { const UPCGTexture2DSingleBaseData* TexData = WeakTextureData.Get(); return !TexData || TexData->RequestCPUReadback(); };
1131         Объявляет — FPCGScheduleGenericParams Params(DoReadback, Context->ExecutionSource.Get());
1132         Записывает в Params.bCanExecuteOnlyOnMainThread значение true
1134         Объявляет — FPCGTaskId ReadbackTaskId = Context->ScheduleGeneric(Params);
1135         Если (ReadbackTaskId != InvalidPCGTaskId)
1137           Вызывает Context->DynamicDependencies.Add(ReadbackTaskId)
1140         Записывает в bHasPendingReadbacks значение true
1142       Иначе
1144         Вызывает DataToDebug.Add(Output)
1147     Иначе
1149       Вызывает DataToDebug.Add(Output)
1153 Если (bHasPendingReadbacks)
1156   Возвращает false
1159 Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
1161 Перебор — for (const FPCGTaggedData& Data : DataToDebug)
1163   Если (const IPCGDataVisualization* DataVis = DataVisRegistry.GetDataVisualization(Data.Data->GetClass()))
1165     Вызывает DataVis->ExecuteDebugDisplay(Context, SettingsInterface, Data.Data, Context->GetDebugDisplayActor())
1169 Возвращает true
```

<a id="sym-570781"></a>

## IPCGElement::DebugDisplay::__anon66f0d6470c02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1060 · function

```
IPCGElement::DebugDisplay::__anon66f0d6470c02(UPCGComponent* InLocalComponent)
```

Лямбда AST · строки 1060–1065

```
1059 Захват лямбды — [ThisGenerationGridSize, &bFoundInspectedChild]
1061 Если (InLocalComponent->GetExecutionState().GetGenerationGridSize() < ThisGenerationGridSize && InLocalComponent->GetExecutionState().GetInspection().IsInspecting())
1063   Записывает в bFoundInspectedChild значение true
```

<a id="sym-570782"></a>

## IPCGElement::DebugDisplay::__anon66f0d6470d02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1126 · function

```
IPCGElement::DebugDisplay::__anon66f0d6470d02(FPCGContext*)
```

Лямбда AST · строки 1126–1129

```
1125 Захват лямбды — [WeakTextureData = MakeWeakObjectPtr(TextureData)]
1127 Объявляет — const UPCGTexture2DSingleBaseData* TexData = WeakTextureData.Get();
1128 Возвращает !TexData || TexData->RequestCPUReadback()
```

<a id="sym-570783"></a>

## IPCGElement::CleanupAndValidateOutput

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1173 · function

```
void IPCGElement::CleanupAndValidateOutput(FPCGContext * Context) const
```

AST · строки 1173–1293

```
1175 Вызывает check(Context)
1176 Объявляет — const UPCGSettingsInterface* SettingsInterface = Context->GetInputSettingsInterface();
1177 Объявляет — const UPCGSettings* Settings = SettingsInterface ? SettingsInterface->GetSettings() : nullptr;
1181 Если (Settings && !IsPassthrough(Settings))
1185   Объявляет — TArray<FPCGPinProperties> OutputPinProperties = Settings->AllOutputPinProperties();
1186   Если (OutputPinProperties.Num() == 1)
1188     Перебор — for (FPCGTaggedData& TaggedData : Context->OutputData.TaggedData)
1190       Если (!TaggedData.bPinlessData)
1192         Записывает в TaggedData.Pin значение OutputPinProperties[0].Label
1198   Ветка препроцессора — #if WITH_EDITOR
1199     Объявляет — const bool bNeedsPinsAndTypesValidation = CVarPCGValidatePinAndTypes.GetValueOnAnyThread();
1200     Объявляет — const bool bNeedsMetadataValidation = CVarPCGValidatePointMetadata.GetValueOnAnyThread();
1202     Если (SettingsInterface->bEnabled && (bNeedsPinsAndTypesValidation || bNeedsMetadataValidation))
1204       Если (bNeedsPinsAndTypesValidation)
1207         Вызывает Context->OutputData.TaggedData.RemoveAll([this, Context](const FPCGTaggedData& TaggedData) { if (TaggedData.Data == nullptr) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("NullPinOutputData", "Invalid output(s) generated for pin '{0}'"), FText::FromName(TaggedData.Pin))); return true; } return false; })
1219       Перебор — for (FPCGTaggedData& TaggedData : Context->OutputData.TaggedData)
1221         Если (bNeedsPinsAndTypesValidation)
1223           Объявляет — const int32 MatchIndex = OutputPinProperties.IndexOfByPredicate([&TaggedData](const FPCGPinProperties& InProp) { return TaggedData.Pin == InProp.Label; });
1224           Если (MatchIndex == INDEX_NONE)
1227             Если (!TaggedData.bPinlessData)
1229               Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputCannotBeRouted", "Output data generated for non-existent output pin '{0}'"), FText::FromName(TaggedData.Pin)))
1232           Иначе
1232             Если (ensure(TaggedData.Data))
1235               Объявляет — const UPCGPin* OutputPin = Context->Node ? Context->Node->GetOutputPin(OutputPinProperties[MatchIndex].Label) : nullptr;
1236               Объявляет — const FPCGDataTypeIdentifier PinTypes = OutputPin ? OutputPin->GetCurrentTypesID() : OutputPinProperties[MatchIndex].AllowedTypes;
1238               Объявляет — FPCGDataTypeIdentifier DataType = TaggedData.Data->GetUnderlyingDataTypeId();
1239               Объявляет — const bool bTypesOverlap = !!(PinTypes & DataType);
1240               Объявляет — const bool bTypeIsSubset = !DataType.IsWider(PinTypes);
1242               Если ((!bTypesOverlap || !bTypeIsSubset) && DataType != EPCGDataType::Settings)
1244                 Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("OutputIncompatibleType", "Output data generated for pin '{0}' does not have a compatible type: '{1}'. Consider using more specific/narrower input pin types, or more general/wider output pin types."), FText::FromName(TaggedData.Pin), DataType.ToDisplayText()))
1249         Если (bNeedsMetadataValidation)
1251           Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(TaggedData.Data))
1253             Объявляет — const int32 MaxMetadataEntry = PointData->Metadata ? PointData->Metadata->GetItemCountForChild() : 0;
1255             Объявляет — bool bHasError = false;
1257             Объявляет — const TConstPCGValueRange<int64> MetadataEntryRange = PointData->GetConstMetadataEntryValueRange();
1259             Цикл — for(int32 PointIndex = 0; PointIndex < MetadataEntryRange.Num() && !bHasError; ++PointIndex)
1261               Обновляет bHasError операцией |= с (MetadataEntryRange[PointIndex] >= MaxMetadataEntry)
1264             Если (bHasError)
1266               Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("OutputMissingPointMetadata", "Output generated for pin '{0}' does not have valid point metadata"), FText::FromName(TaggedData.Pin)))
1270           Если (const UPCGMetadata* Metadata = TaggedData.Data.Get() ? TaggedData.Data->ConstMetadata() : nullptr)
1272             Объявляет — const bool bMetadataHasParent = (Metadata->GetParent() != nullptr);
1274             Объявляет — TArray<FPCGMetadataDomainID> DomainIDs = TaggedData.Data->GetAllSupportedMetadataDomainIDs();
1275             Перебор — for (FPCGMetadataDomainID DomainID : DomainIDs)
1277               Если (const FPCGMetadataDomain* Domain = Metadata->GetConstMetadataDomain(DomainID))
1279                 Объявляет — const bool bDomainHasParent = (Domain->GetParent() != nullptr);
1281                 Если (bDomainHasParent && !bMetadataHasParent)
1283                   Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InvalidDomainParenting", "Invalid parenting on the domain '{0}'."), FText::FromName(DomainID.DebugName)))
```

<a id="sym-570784"></a>

## IPCGElement::CleanupAndValidateOutput::__anon66f0d6470e02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1207 · function

```
IPCGElement::CleanupAndValidateOutput::__anon66f0d6470e02(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 1207–1216

```
1207 Захват лямбды — [this, Context]
1209 Если (TaggedData.Data == nullptr)
1211   Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("NullPinOutputData", "Invalid output(s) generated for pin '{0}'"), FText::FromName(TaggedData.Pin)))
1212   Возвращает true
1215 Возвращает false
```

<a id="sym-570785"></a>

## IPCGElement::CleanupAndValidateOutput::__anon66f0d6470f02

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1223 · function

```
IPCGElement::CleanupAndValidateOutput::__anon66f0d6470f02(const FPCGPinProperties& InProp)
```

Лямбда AST · строки 1223–1223

```
1223 Захват лямбды — [&TaggedData]
1223 Возвращает TaggedData.Pin == InProp.Label
```

<a id="sym-570786"></a>

## IPCGElement::Initialize

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1295 · function

```
FPCGContext * IPCGElement::Initialize(const FPCGDataCollection & InputData,TWeakObjectPtr<UPCGComponent> SourceComponent,const UPCGNode * Node)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1295–1298

```
1297 Возвращает nullptr
```

<a id="sym-570787"></a>

## IPCGElement::Initialize

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1300 · function

```
FPCGContext * IPCGElement::Initialize(const FPCGInitializeElementParams & InParams)
```

AST с фрагментами · строки 1300–1323

```
1302 Вызывает check(InParams.InputData)
1304 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FPCGContext* Context = Initialize(*InParams.InputData, Cast<UPCGComponent>(InParams.ExecutionSource.GetObject()), InParams.Node);
1306 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!Context)
1310 Записывает в Context значение CreateContext()
1311 Вызывает Context->InitFromParams(InParams)
1313 Операция — else { Context->ExecutionSource = InParams.ExecutionSource
1317 Объявляет — const UPCGSettings* Settings = InParams.Node ? InParams.Node->GetSettings() : nullptr;
1318 Объявляет — const FString SettingsName = Settings ? Settings->GetName() : TEXT("Unknown");
1319 Вызывает UE_LOGF(LogPCG, Warning, "This node '%ls' implements a deprecated version of Initialize. Please implement version with FPCGInitializeElementParams parameter.", *SettingsName)
```

<a id="sym-570788"></a>

## IPCGElement::IsCacheable

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1325 · function

```
bool IPCGElement::IsCacheable(const UPCGSettings * Settings) const
```

AST · строки 1325–1328

```
1327 Возвращает !Settings || !Settings->ShouldExecuteOnGPU()
```

<a id="sym-570789"></a>

## IPCGElement::IsCacheableInstance

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1330 · function

```
bool IPCGElement::IsCacheableInstance(const UPCGSettingsInterface * InSettingsInterface) const
```

AST · строки 1330–1347

```
1332 Если (InSettingsInterface)
1334   Если (!InSettingsInterface->bEnabled)
1336     Возвращает false
1338   Иначе
1340     Возвращает IsCacheable(InSettingsInterface->GetSettings())
1343 Иначе
1345   Возвращает false
```

<a id="sym-570790"></a>

## IPCGElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1349 · function

```
bool IPCGElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings * InSettings) const
```

Возвращает результат CVarPCGShouldVerifyIfOutputsAreUsedMultipleTimes.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1349–1352

```
1351 Возвращает CVarPCGShouldVerifyIfOutputsAreUsedMultipleTimes.GetValueOnAnyThread()
```

<a id="sym-570791"></a>

## IPCGElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1354 · function

```
void IPCGElement::GetDependenciesCrc(const FPCGDataCollection & InInput,const UPCGSettings * InSettings,UPCGComponent * InComponent,FPCGCrc & OutCrc) const
```

AST · строки 1354–1357

```
1355 Пустое тело функции.
```

<a id="sym-570792"></a>

## IPCGElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1359 · function

```
void IPCGElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

AST с фрагментами · строки 1359–1410

```
1361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("IPCGElement::GetDependenciesCrc (%s)"), InParams.Settings ? *InParams.Settings->GetName() : TEXT("")))
1363 Вызывает check(InParams.InputData)
1364 Объявляет — FPCGCrc CopyCrc(OutCrc);
1365 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetDependenciesCrc(*InParams.InputData, InParams.Settings, Cast<UPCGComponent>(InParams.ExecutionSource), OutCrc);
1367 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Call to deprecated method didn't yield a different Crc so we calculate it here if (!OutCrc.IsValid() || CopyCrc == OutCrc)
1373 Объявляет — FPCGCrc Crc(1000003);
1376 Перебор — for (const FPCGCrc& DataCrc : InParams.InputData->DataCrcs)
1378   Вызывает Crc.Combine(DataCrc)
1381 Если (InParams.Settings)
1383   Объявляет — FPCGCrc SettingsCrc = InParams.Settings->GetSettingsCrc();
1384   Если (ensure(SettingsCrc.IsValid()))
1386     Вызывает Crc.Combine(SettingsCrc)
1390 Если (InParams.ExecutionSource && (!InParams.Settings || InParams.Settings->UseSeed()))
1392   Вызывает Crc.Combine(InParams.ExecutionSource->GetExecutionState().GetSeed())
1395 Объявляет — const FPCGSourceDataContainer* DataContainer = InParams.ExecutionSource ? InParams.ExecutionSource->GetExecutionState().GetSourceDataContainer() : nullptr;
1396 Если (DataContainer && !DataContainer->IsEmpty())
1400   Вызывает Crc.Combine(DataContainer->GetDirtyGeneration())
1403 Записывает в OutCrc значение Crc
1405 Операция — else { const FString SettingsName = InParams.Settings ? InParams.Settings->GetName() : TEXT("Unknown"); UE_LOGF(LogPCG, Warning, "This node '%ls' implements a deprecated version of GetDependenciesCrc. Please implement version with FPCGGetDependenciesCrcParams parameter.", *SettingsName); }
```

<a id="sym-570793"></a>

## IPCGElement::BuildCacheParams

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1412 · function

```
bool IPCGElement::BuildCacheParams(IPCGGraphCache * Cache,const UPCGNode * Node,const FPCGDataCollection & Input,IPCGGraphExecutionSource * ExecutionSource,FPCGGetFromCacheParams & OutCacheParams) const
```

AST · строки 1412–1434

```
1414 Если (!Cache || !Cache->IsEnabled())
1416   Возвращает false
1419 Объявляет — const UPCGSettingsInterface* SettingsInterface = Input.GetSettingsInterface(Node ? Node->GetSettingsInterface() : nullptr);
1420 Объявляет — const UPCGSettings* Settings = SettingsInterface ? SettingsInterface->GetSettings() : nullptr;
1421 Объявляет — const bool bCacheable = IsCacheableInstance(SettingsInterface);
1423 Записывает в OutCacheParams значение { .Node = Node, .Element = this, .ExecutionSource = ExecutionSource }
1425 Если (Settings && bCacheable)
1427   Вызывает GetDependenciesCrc(FPCGGetDependenciesCrcParams(&Input, Settings, ExecutionSource), OutCacheParams.Crc)
1428   Возвращает true
1430 Иначе
1432   Возвращает false
```

<a id="sym-570794"></a>

## IPCGElement::RetrieveResultsFromCache

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1436 · function

```
EPCGCachingStatus IPCGElement::RetrieveResultsFromCache(IPCGGraphCache * Cache,const FPCGGetFromCacheParams & InCacheParams,FPCGDataCollection & Output) const
```

AST · строки 1436–1446

```
1438 Вызывает check(Cache && Cache->IsEnabled() && InCacheParams.Crc.IsValid())
1440 Если (Cache->GetFromCache(InCacheParams, Output))
1442   Возвращает EPCGCachingStatus::Cached
1445 Возвращает EPCGCachingStatus::NotInCache
```

<a id="sym-570795"></a>

## IPCGElement::RetrieveResultsFromCache

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1448 · function

```
EPCGCachingStatus IPCGElement::RetrieveResultsFromCache(IPCGGraphCache * Cache,const UPCGNode * Node,const FPCGDataCollection & Input,IPCGGraphExecutionSource * ExecutionSource,FPCGDataCollection & Output,FPCGCrc * OutCrc) const
```

AST · строки 1448–1479

```
1450 Если (!Cache || !Cache->IsEnabled())
1452   Возвращает EPCGCachingStatus::NotInCache
1455 Объявляет — const UPCGSettingsInterface* SettingsInterface = Input.GetSettingsInterface(Node ? Node->GetSettingsInterface() : nullptr);
1456 Объявляет — const UPCGSettings* Settings = SettingsInterface ? SettingsInterface->GetSettings() : nullptr;
1457 Объявляет — const bool bCacheable = IsCacheableInstance(SettingsInterface);
1459 Объявляет — FPCGGetFromCacheParams Params = { .Node = Node, .Element = this, .ExecutionSource = ExecutionSource };
1461 Если (Settings && bCacheable)
1463   Вызывает GetDependenciesCrc(FPCGGetDependenciesCrcParams(&Input, Settings, ExecutionSource), Params.Crc)
1465   Если (OutCrc)
1467     Записывает в *OutCrc значение Params.Crc
1471 Если (Params.Crc.IsValid() && Cache->GetFromCache(Params, Output))
1473   Возвращает EPCGCachingStatus::Cached
1475 Иначе
1477   Возвращает EPCGCachingStatus::NotInCache
```

<a id="sym-570796"></a>

## IPCGElement::ReadbackGPUDataForOverrides

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1481 · function

```
bool IPCGElement::ReadbackGPUDataForOverrides(FPCGContext * Context) const
```

AST · строки 1481–1560

```
1483 Вызывает check(Context)
1485 Если (Context->InputData.TaggedData.IsEmpty())
1487   Возвращает true
1490 Объявляет — const UPCGSettings* OriginalSettings = Context->GetOriginalSettings<UPCGSettings>();
1492 Если (!OriginalSettings)
1494   Возвращает true
1497 Объявляет — const TArray<FPCGSettingsOverridableParam>& OverridableParams = OriginalSettings->OverridableParams();
1499 Если (OverridableParams.IsEmpty())
1501   Возвращает true
1504 Объявляет — bool bHasPendingReadbacks = false;
1507 Перебор — for (FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
1509   Объявляет — const UPCGProxyForGPUData* DataWithGPUSupport = Cast<UPCGProxyForGPUData>(TaggedData.Data);
1511   Если (DataWithGPUSupport && OverridableParams.ContainsByPredicate([&TaggedData](const FPCGSettingsOverridableParam& InOverridableParam) { return InOverridableParam.Label == TaggedData.Pin; }))
1513     Ветка препроцессора — #if WITH_EDITOR
1514       Если (Context->Node && Context->GetStack() && Context->ExecutionSource.IsValid())
1516         Вызывает Context->ExecutionSource->GetExecutionState().GetInspection().NotifyGPUToCPUReadback(Context->Node, Context->GetStack())
1521     Объявляет — UPCGProxyForGPUData::FReadbackResult Result = DataWithGPUSupport->GetCPUData(Context);
1523     Если (Result.bComplete)
1526       Вызывает ensure(Result.TaggedData.Data)
1527       Записывает в TaggedData.Data значение Result.TaggedData.Data
1528       Вызывает TaggedData.Tags.Append(Result.TaggedData.Tags)
1531       Записывает в Context->bInputDataModified значение true
1533     Иначе
1535       Записывает в bHasPendingReadbacks значение true
1540 Если (bHasPendingReadbacks)
1542   Записывает в Context->bIsPaused значение true
1545   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ContextHandle = Context->GetOrCreateHandle()]() { if (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin()) { if (FPCGContext* ContextPtr = SharedHandle->GetContext()) { ContextPtr->bIsPaused = false; } } })
1556   Возвращает false
1559 Возвращает true
```

<a id="sym-570797"></a>

## IPCGElement::ReadbackGPUDataForOverrides::__anon66f0d6471002

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1511 · function

```
IPCGElement::ReadbackGPUDataForOverrides::__anon66f0d6471002(const FPCGSettingsOverridableParam& InOverridableParam)
```

Лямбда AST · строки 1511–1511

```
1511 Захват лямбды — [&TaggedData]
1511 Возвращает InOverridableParam.Label == TaggedData.Pin
```

<a id="sym-570798"></a>

## IPCGElement::ReadbackGPUDataForOverrides::__anon66f0d6471102

Plugins/PCG/Source/PCG/Private/PCGElement.cpp, строка 1546 · function

```
IPCGElement::ReadbackGPUDataForOverrides::__anon66f0d6471102()
```

Лямбда AST · строки 1546–1554

```
1545 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
1547 Если (TSharedPtr<FPCGContextHandle> SharedHandle = ContextHandle.Pin())
1549   Если (FPCGContext* ContextPtr = SharedHandle->GetContext())
1551     Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-570799"></a>

## UPCGEngineSettings::GetCategoryName

Plugins/PCG/Source/PCG/Private/PCGEngineSettings.cpp, строка 12 · function

```
FName UPCGEngineSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("Plugins")
```

<a id="sym-570800"></a>

## UPCGEngineSettings::GetSectionText

Plugins/PCG/Source/PCG/Private/PCGEngineSettings.cpp, строка 18 · function

```
FText UPCGEngineSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "PCGEngineSettingsName", "PCG". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("PCGEngineSettingsName", "PCG")
```

<a id="sym-570801"></a>

## UPCGEngineSettings::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGEngineSettings.cpp, строка 24 · function

```
void UPCGEngineSettings::PostInitProperties()
```

AST · строки 24–35

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (IsTemplate())
30     Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/PCG.PCGEngineSettings"), *GEngineIni, ECVF_SetByProjectSetting)
34 Вызывает Super::PostInitProperties()
```

<a id="sym-570802"></a>

## PCGGraphUtils::ArePropertiesCompatible

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 79 · function

```
bool PCGGraphUtils::ArePropertiesCompatible(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FPropertyBagPropertyDesc * InTargetPropertyDesc)
```

AST · строки 79–82

```
81 Возвращает InSourcePropertyDesc && InTargetPropertyDesc && InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc)
```

<a id="sym-570803"></a>

## PCGGraphUtils::ArePropertiesIdentical

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 85 · function

```
bool PCGGraphUtils::ArePropertiesIdentical(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,const FInstancedPropertyBag & InTargetInstance)
```

AST · строки 85–101

```
87 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
89   Возвращает false
92 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
94   Возвращает false
97 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
98 Объявляет — const uint8* TargetValueAddress = InTargetInstance.GetValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
100 Возвращает InSourcePropertyDesc->CachedProperty->Identical(SourceValueAddress, TargetValueAddress)
```

<a id="sym-570804"></a>

## PCGGraphUtils::CopyPropertyValue

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 104 · function

```
void PCGGraphUtils::CopyPropertyValue(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,FInstancedPropertyBag & InTargetInstance)
```

AST · строки 104–121

```
106 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
108   Завершает вызов без значения
112 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
114   Завершает вызов без значения
117 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
118 Объявляет — uint8* TargetValueAddress = InTargetInstance.GetMutableValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
120 Вызывает InSourcePropertyDesc->CachedProperty->CopyCompleteValue(TargetValueAddress, SourceValueAddress)
```

<a id="sym-570805"></a>

## PCGGraphUtils::GetDefaultPropertyValueForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 125 · function

```
bool PCGGraphUtils::GetDefaultPropertyValueForEditor(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,FString & OutValueString)
```

AST · строки 125–134

```
127 Если (!InSourceInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty)
129   Возвращает false
132 Вызывает InSourcePropertyDesc->CachedProperty->ExportText_InContainer(0, OutValueString, InSourceInstance.GetValue().GetMemory(), InSourceInstance.GetValue().GetMemory(), nullptr, PPF_None)
133 Возвращает true
```

<a id="sym-570806"></a>

## PCGGraphUtils::NotifyTouchedNodes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 137 · function

```
EPCGChangeType PCGGraphUtils::NotifyTouchedNodes(const TSet<UPCGNode * > & InTouchedNodes,EPCGChangeType InChangeType)
```

AST · строки 137–164

```
139 Объявляет — EPCGChangeType FinalChangeType = EPCGChangeType::None;
142 Объявляет — TSet<UPCGNode*> FinalTouchedNodes = InTouchedNodes;
144 Перебор — for (UPCGNode* TouchedNode : InTouchedNodes)
146   Если (TouchedNode)
148     Объявляет — const EPCGChangeType NodeChangeType = InChangeType | TouchedNode->PropagateDynamicPinTypes(FinalTouchedNodes);
150     Обновляет FinalChangeType операцией |= с NodeChangeType
155 Ветка препроцессора — #if WITH_EDITOR
156   Перебор — for (UPCGNode* TouchedNode : FinalTouchedNodes)
158     Вызывает check(TouchedNode)
159     Вызывает TouchedNode->OnNodeChangedDelegate.Broadcast(TouchedNode, EPCGChangeType::Node | InChangeType)
163 Возвращает FinalChangeType
```

<a id="sym-570807"></a>

## UPCGGraphInterface::GetDisplayName

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 171 · function

```
FText UPCGGraphInterface::GetDisplayName() const
```

AST · строки 171–182

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Объявляет — TOptional<FText> OverrideTitle = GetTitleOverride();
175   Если (OverrideTitle.IsSet())
177     Возвращает OverrideTitle.GetValue()
181 Возвращает FText::FromString(FName::NameToDisplayString(GetName(), /*bIsBool=*/false))
```

<a id="sym-570808"></a>

## UPCGGraphInterface::IsStandaloneGraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 185 · function

```
bool UPCGGraphInterface::IsStandaloneGraph() const
```

AST · строки 185–188

```
187 Возвращает GetGraphUsage() != EPCGGraphUsage::Standard
```

<a id="sym-570809"></a>

## UPCGGraphInterface::GetGraphUsage

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 190 · function

```
EPCGGraphUsage UPCGGraphInterface::GetGraphUsage() const
```

AST · строки 190–193

```
192 Возвращает GetGraph() ? GetGraph()->GraphUsageContext : EPCGGraphUsage::Standard
```

<a id="sym-570810"></a>

## UPCGGraphInterface::GetUserParameterHierarchyRoot

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 195 · function

```
UObject * UPCGGraphInterface::GetUserParameterHierarchyRoot() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 195–198

```
197 Возвращает nullptr
```

<a id="sym-570811"></a>

## UPCGGraphInterface::IsStandaloneGraphAsset

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 200 · function

```
bool UPCGGraphInterface::IsStandaloneGraphAsset(const FAssetData & InAssetData)
```

AST · строки 200–203

```
202 Возвращает GetGraphUsage(InAssetData) != EPCGGraphUsage::Standard
```

<a id="sym-570812"></a>

## UPCGGraphInterface::GetGraphUsage

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 205 · function

```
EPCGGraphUsage UPCGGraphInterface::GetGraphUsage(const FAssetData & InAssetData)
```

AST с фрагментами · строки 205–242

```
207 Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(InAssetData.FastGetAsset(/*bLoad=*/false)))
209   Возвращает GraphInterface->GetGraphUsage()
211 Иначе
211   Если (InAssetData.IsInstanceOf<UPCGGraph>())
213     Объявляет — bool bTagValue = false;
214     Объявляет — FString TagStringValue;
218     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InAssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsStandaloneGraph), bTagValue) && bTagValue)
221     Возвращает EPCGGraphUsage::Asset
223     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (InAssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraph, GraphUsageContext), TagStringValue))
226     Объявляет — int64 UsageValue = StaticEnum<EPCGGraphUsage>()->GetValueByNameString(TagStringValue);
227     Возвращает UsageValue == INDEX_NONE ? EPCGGraphUsage::Standard : static_cast<EPCGGraphUsage>(UsageValue)
230   Иначе
230     Если (InAssetData.IsInstanceOf<UPCGGraphInstance>())
232       Объявляет — FSoftObjectPath GraphPath = FSoftObjectPath(InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph)));
233       Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
234       Объявляет — FAssetData GraphAssetData;
235       Если (AssetManager.GetAssetDataForPath(GraphPath, GraphAssetData))
237         Возвращает GetGraphUsage(GraphAssetData)
241 Возвращает EPCGGraphUsage::Standard
```

<a id="sym-570813"></a>

## UPCGGraphInterface::SetGraphParameter

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 245 · function

```
EPropertyBagResult UPCGGraphInterface::SetGraphParameter(const FName PropertyName,const uint64 Value,const UEnum * Enum)
```

AST · строки 245–256

```
247 Объявляет — FInstancedPropertyBag* UserParameters = GetMutableUserParametersStruct();
248 Вызывает check(UserParameters)
250 Объявляет — const EPropertyBagResult Result = FPCGGraphParameterExtension::SetGraphParameter(*UserParameters, PropertyName, Value, Enum);
251 Если (Result == EPropertyBagResult::Success)
253   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, PropertyName)
255 Возвращает Result
```

<a id="sym-570814"></a>

## UPCGGraphInterface::RenameUserParameter

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 259 · function

```
EPropertyBagAlterationResult UPCGGraphInterface::RenameUserParameter(const FName CurrentName,const FName NewName)
```

AST · строки 259–277

```
261 Объявляет — EPropertyBagAlterationResult Result = EPropertyBagAlterationResult::SourcePropertyNotFound;
262 Если (FInstancedPropertyBag* UserParametersStruct = GetMutableUserParametersStruct())
264   Если (UserParametersStruct->FindPropertyDescByName(CurrentName))
266     Вызывает Modify()
267     Записывает в Result значение UserParametersStruct->RenameProperty(CurrentName, NewName)
269     Если (Result == EPropertyBagAlterationResult::Success)
271       Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::PropertyRenamed, NewName)
276 Возвращает Result
```

<a id="sym-570815"></a>

## UPCGGraphInterface::UpdateArrayGraphParameter

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 280 · function

```
bool UPCGGraphInterface::UpdateArrayGraphParameter(const FName PropertyName,TFunctionRef<bool (FPropertyBagArrayRef & PropertyBagArrayRef)> Callback)
```

AST · строки 280–296

```
282 Объявляет — FInstancedPropertyBag* UserParameters = GetMutableUserParametersStruct();
283 Вызывает check(UserParameters)
285 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> Result = UserParameters->GetMutableArrayRef(PropertyName);
287 Если (!Result.HasError() && Result.HasValue() && Callback(Result.GetValue()))
289   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, PropertyName)
290   Возвращает true
292 Иначе
294   Возвращает false
```

<a id="sym-570816"></a>

## UPCGGraphInterface::UpdateSetGraphParameter

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 298 · function

```
bool UPCGGraphInterface::UpdateSetGraphParameter(const FName PropertyName,TFunctionRef<bool (FPropertyBagSetRef & PropertyBagSetRef)> Callback)
```

AST · строки 298–314

```
300 Объявляет — FInstancedPropertyBag* UserParameters = GetMutableUserParametersStruct();
301 Вызывает check(UserParameters)
303 Объявляет — TValueOrError<FPropertyBagSetRef, EPropertyBagResult> Result = UserParameters->GetMutableSetRef(PropertyName);
305 Если (!Result.HasError() && Result.HasValue() && Callback(Result.GetValue()))
307   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, PropertyName)
308   Возвращает true
310 Иначе
312   Возвращает false
```

<a id="sym-570817"></a>

## UPCGGraphInterface::IsInstance

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 316 · function

```
bool UPCGGraphInterface::IsInstance() const
```

AST · строки 316–319

```
318 Возвращает this != GetGraph()
```

<a id="sym-570818"></a>

## UPCGGraphInterface::IsEquivalent

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 321 · function

```
bool UPCGGraphInterface::IsEquivalent(const UPCGGraphInterface * Other) const
```

AST · строки 321–381

```
323 Если (this == Other)
325   Возвращает true
328 Объявляет — const UPCGGraph* OtherGraph = Other ? Other->GetGraph() : nullptr;
329 Объявляет — const UPCGGraph* ThisGraph = GetGraph();
331 Если (ThisGraph != OtherGraph)
333   Возвращает false
335 Иначе
335   Если (!ThisGraph && !OtherGraph)
337     Возвращает true
340 Объявляет — const FInstancedPropertyBag* OtherParameters = Other->GetUserParametersStruct();
341 Объявляет — const FInstancedPropertyBag* ThisParameters = this->GetUserParametersStruct();
342 Вызывает check(OtherParameters && ThisParameters)
344 Если (ThisParameters->GetNumPropertiesInBag() != OtherParameters->GetNumPropertiesInBag())
346   Возвращает false
349 Объявляет — const UPropertyBag* OtherPropertyBag = OtherParameters->GetPropertyBagStruct();
350 Объявляет — const UPropertyBag* ThisPropertyBag = ThisParameters->GetPropertyBagStruct();
352 Если (!ThisPropertyBag || !OtherPropertyBag)
354   Возвращает ThisPropertyBag == OtherPropertyBag
359 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> OtherParametersDescs = OtherPropertyBag->GetPropertyDescs();
360 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> ThisParametersDescs = ThisPropertyBag->GetPropertyDescs();
361 Вызывает check(OtherParametersDescs.Num() == ThisParametersDescs.Num())
364 Цикл — for (int32 i = 0; i < ThisParametersDescs.Num(); ++i)
366   Объявляет — const FPropertyBagPropertyDesc& ThisParametersDesc = ThisParametersDescs[i];
367   Объявляет — const FPropertyBagPropertyDesc& OtherParametersDesc = OtherParametersDescs[i];
369   Если (!PCGGraphUtils::ArePropertiesCompatible(&ThisParametersDesc, &OtherParametersDesc))
371     Возвращает false
374   Если (!PCGGraphUtils::ArePropertiesIdentical(&ThisParametersDesc, *ThisParameters, &OtherParametersDesc, *OtherParameters))
376     Возвращает false
380 Возвращает true
```

<a id="sym-570819"></a>

## UPCGGraphInterface::ConstructUserParametersData

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 383 · function

```
UPCGUserParametersData * UPCGGraphInterface::ConstructUserParametersData(FPCGContext * InContext) const
```

AST · строки 383–394

```
385 Объявляет — const FInstancedPropertyBag* UserParameters = GetUserParametersStruct();
386 Если (!UserParameters)
388   Возвращает nullptr
391 Объявляет — UPCGUserParametersData* UserParamData = FPCGContext::NewObject_AnyThread<UPCGUserParametersData>(InContext);
392 Записывает в UserParamData->UserParameters значение UserParameters->GetValue()
393 Возвращает UserParamData
```

<a id="sym-570820"></a>

## UPCGGraphInterface::VerifyAndUpdateIfGraphParameterValueChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 397 · function

```
bool UPCGGraphInterface::VerifyAndUpdateIfGraphParameterValueChanged(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 397–428

```
399 Объявляет — const FInstancedPropertyBag* UserParameters = GetUserParametersStruct();
400 Объявляет — const UPropertyBag* PropertyBag = UserParameters ? UserParameters->GetPropertyBagStruct() : nullptr;
402 Если (!PropertyBag)
404   Возвращает false
407 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetHead();
409 Цикл с условием — while (PropertyNode)
411   Если (PropertyNode->GetValue() && PropertyNode->GetValue()->GetOwnerStruct() == PropertyBag)
413     Выходит из ближайшего цикла или switch — break;
416   Записывает в PropertyNode значение PropertyNode->GetNextNode()
419 Если (PropertyNode && PropertyNode->GetValue())
421   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, PropertyNode->GetValue()->GetFName())
422   Возвращает true
424 Иначе
426   Возвращает false
```

<a id="sym-570821"></a>

## UPCGGraphInterface::VerifyIfGraphCustomizationChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 430 · function

```
bool UPCGGraphInterface::VerifyIfGraphCustomizationChanged(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 430–444

```
432 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetHead();
433 Цикл с условием — while (PropertyNode)
435   Если (PropertyNode->GetValue() && PropertyNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraph, GraphCustomization))
437     Возвращает true
440   Записывает в PropertyNode значение PropertyNode->GetNextNode()
443 Возвращает false
```

<a id="sym-570822"></a>

## UPCGGraphInterface::GetChangeTypeForGraphParameterChange

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 447 · function

```
EPCGChangeType UPCGGraphInterface::GetChangeTypeForGraphParameterChange(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 447–493

```
450 Если (InChangeType == EPCGGraphParameterEvent::PropertyMoved || InChangeType == EPCGGraphParameterEvent::Added || InChangeType == EPCGGraphParameterEvent::RemovedUnused || InChangeType == EPCGGraphParameterEvent::CategoryChanged)
455   Возвращает EPCGChangeType::Cosmetic
459 Если (InChangedPropertyName == NAME_None || InChangeType == EPCGGraphParameterEvent::RemovedUsed)
461   Возвращает EPCGChangeType::Settings
464 Объявляет — const UPCGGraph* Graph = GetGraph();
465 Объявляет — const FInstancedPropertyBag* UserParameters = GetUserParametersStruct();
466 Если (!ensure(Graph && UserParameters))
469   Возвращает EPCGChangeType::None
492 Возвращает EPCGChangeType::Settings
```

<a id="sym-570823"></a>

## UPCGGraph::UPCGGraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 499 · function

```
UPCGGraph::UPCGGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 499–549

```
500 Инициализирует — : Super(ObjectInitializer.DoNotCreateNestedDefaultSubobject({ TEXT("DefaultInputNode"), TEXT("DefaultNodeSettings") }).DoNotCreateNestedDefaultSubobject({ TEXT("DefaultOutputNode"), TEXT("DefaultNodeSettings") }))
502 Записывает в InputNode значение ObjectInitializer.CreateDefaultSubobject<UPCGNode>(this, TEXT("DefaultInputNode"))
503 Вызывает InputNode->SetFlags(RF_Transactional)
506 Объявляет — int NumAllocatedPins = 1;
507 Объявляет — auto PinAllocator = [&ObjectInitializer, &NumAllocatedPins](UPCGNode* Node) { FName DefaultPinName = TEXT("DefaultPin"); DefaultPinName.SetNumber(NumAllocatedPins++); return ObjectInitializer.CreateDefaultSubobject<UPCGPin>(Node, DefaultPinName); };
514 Объявляет — UPCGGraphInputOutputSettings* InputSettings = ObjectInitializer.CreateDefaultSubobject<UPCGGraphInputOutputSettings>(this, TEXT("DefaultInputNodeSettings"));
515 Вызывает InputSettings->SetInput(true)
516 Вызывает InputNode->SetSettingsInterface(InputSettings, /*bUpdatePins=*/false)
519 Вызывает InputNode->CreateDefaultPins(PinAllocator)
521 Записывает в OutputNode значение ObjectInitializer.CreateDefaultSubobject<UPCGNode>(this, TEXT("DefaultOutputNode"))
522 Вызывает OutputNode->SetFlags(RF_Transactional)
524 Объявляет — UPCGGraphInputOutputSettings* OutputSettings = ObjectInitializer.CreateDefaultSubobject<UPCGGraphInputOutputSettings>(this, TEXT("DefaultOutputNodeSettings"));
525 Вызывает OutputSettings->SetInput(false)
526 Вызывает OutputNode->SetSettingsInterface(OutputSettings, /*bUpdatePins=*/false)
529 Вызывает OutputNode->CreateDefaultPins(PinAllocator)
531 Ветка препроцессора — #if WITH_EDITOR
532   Записывает в OutputNode->PositionX значение 200
535 Ветка препроцессора — #if WITH_EDITOR
536   Вызывает InputNode->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
537   Вызывает OutputNode->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
548 Вызывает UserParameters.MigrateToNewBagStruct(UPropertyBag::GetOrCreateFromDescs({}))
```

<a id="sym-570824"></a>

## UPCGGraph::UPCGGraph::__anon6727194f0102

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 508 · function

```
UPCGGraph::UPCGGraph::__anon6727194f0102(UPCGNode* Node)
```

Лямбда AST · строки 508–512

```
507 Захват лямбды — [&ObjectInitializer, &NumAllocatedPins]
509 Объявляет — FName DefaultPinName = TEXT("DefaultPin");
510 Вызывает DefaultPinName.SetNumber(NumAllocatedPins++)
511 Возвращает ObjectInitializer.CreateDefaultSubobject<UPCGPin>(Node, DefaultPinName)
```

<a id="sym-570825"></a>

## UPCGGraph::PostLoad

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 551 · function

```
void UPCGGraph::PostLoad()
```

AST с фрагментами · строки 551–718

```
553 Вызывает Super::PostLoad()
555 Ветка препроцессора — #if WITH_EDITOR
556   Вызывает UE_LOG_CONTEXT("PCGGraph", FSoftObjectPath(this))
560   Вызывает InputNode->ConditionalPostLoad()
562   Если (!Cast<UPCGGraphInputOutputSettings>(InputNode->GetSettings()))
564     Вызывает InputNode->SetSettingsInterface(NewObject<UPCGGraphInputOutputSettings>(this, TEXT("DefaultInputNodeSettings")))
567   Вызывает Cast<UPCGGraphInputOutputSettings>(InputNode->GetSettings())->SetInput(true)
569   Вызывает OutputNode->ConditionalPostLoad()
571   Если (!Cast<UPCGGraphInputOutputSettings>(OutputNode->GetSettings()))
573     Вызывает OutputNode->SetSettingsInterface(NewObject<UPCGGraphInputOutputSettings>(this, TEXT("DefaultOutputNodeSettings")))
576   Вызывает Cast<UPCGGraphInputOutputSettings>(OutputNode->GetSettings())->SetInput(false)
581   Объявляет — bool bHasInvalidNode = false;
583   Цикл — for (int32 i = Nodes.Num() - 1; i >= 0; --i)
585     Если (!Nodes[i])
587       Вызывает UE_LOGF(LogPCG, Error, "Graph %ls has a node that doesn't exist anymore. Check if you are missing a plugin or if you saved an asset with an old settings that was removed/renamed.", *GetPathName())
588       Записывает в bHasInvalidNode значение true
589       Вызывает Nodes.RemoveAtSwap(i)
591     Иначе
593       Вызывает Nodes[i]->ConditionalPostLoad()
598   Цикл — for (int32 i = ExtraEditorNodes.Num() - 1; i >= 0; --i)
600     Если (!ExtraEditorNodes[i])
602       Вызывает UE_LOGF(LogPCG, Error, "Graph %ls has an extra non-PCG node that doesn't exist anymore. Check if you are missing a plugin or if you saved an asset with an old settings that was removed/renamed.", *GetPathName())
603       Вызывает ExtraEditorNodes.RemoveAtSwap(i)
605     Иначе
607       Вызывает ExtraEditorNodes[i]->ConditionalPostLoad()
610       Если (const UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(ExtraEditorNodes[i]))
612         Вызывает CommentNodes.Emplace_GetRef().InitializeFromCommentNode(*CommentNode)
613         Вызывает ExtraEditorNodes.RemoveAtSwap(i)
619   Объявляет — TArray<UPCGNode*> NodesCopy(Nodes);
620   Перебор — for (UPCGNode* Node : NodesCopy)
622     Вызывает Node->ApplyStructuralDeprecation()
626   Вызывает ForEachNode([](UPCGNode* InNode) { InNode->ApplyDeprecationBeforeUpdatePins(); return true; })
629   Объявляет — bool bQuiet = !PCGGraph::CVarEnableWarningOnPinDestructiveChangesInPostLoad.GetValueOnAnyThread();
630   Вызывает ForEachNode([bQuiet](UPCGNode* InNode) { InNode->UpdatePins(bQuiet); return true; })
633   Вызывает ForEachNode([](UPCGNode* InNode) { InNode->ApplyDeprecation(); return true; })
635   Вызывает InputNode->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
636   Вызывает OutputNode->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
640   Цикл — for (int32 i = Nodes.Num() - 1; i >= 0; --i)
642     Если (!Nodes[i]->GetSettings())
644       Вызывает Nodes.RemoveAtSwap(i)
649   Вызывает OnNodesAdded(static_cast<TArray<UPCGNode*>>(MutableView(Nodes)), /*bNotify=*/false)
651   Если (bHasInvalidNode || PCGGraph::CVarFixInvalidEdgesOnPostLoad.GetValueOnAnyThread())
653     Вызывает FixInvalidEdges()
656   Вызывает SetupEditorData()
658   Объявляет — int32 CustomVersion = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
659   Если (CustomVersion < FFortniteMainBranchObjectVersion::PCG_PropertyBagHierarchySupport)
661     Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
663       Если (UserParameterHierarchyRoot)
665         Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
667           Вызывает PCGEditorModule->TransferPropertyBagMetadataIntoHierarchy(this)
673   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (HiGenExponential != 0)
676   Записывает в HiGenGridSizeMultiplier значение static_cast<double>(1 << HiGenExponential)
679   Объявляет — auto UpdateGenerationRadius = [Multiplier = HiGenGridSizeMultiplier](double& Radius) { Radius = FMath::Min(Radius * Multiplier, PCGHiGenGrid::UnboundedGridSize() * FPCGRuntimeGenerationRadii::DefaultGenerationRadiusMultiplier); };
684   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius)
685   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius400)
686   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius800)
687   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius1600)
688   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius3200)
689   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius6400)
690   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius12800)
691   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius25600)
692   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius51200)
693   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius102400)
694   Вызывает UpdateGenerationRadius(GenerationRadii.GenerationRadius204800)
696   Записывает в HiGenExponential значение 0
699   Вызывает GenerationRadii.ApplyDeprecation()
701   Если (bIsEditorOnly)
703     Записывает в ShouldCook значение false
704     Записывает в bIsEditorOnly значение false
707   Если (bIsStandaloneGraph)
709     Если (GraphUsageContext == EPCGGraphUsage::Standard)
711       Записывает в GraphUsageContext значение EPCGGraphUsage::Asset
714     Записывает в bIsStandaloneGraph значение false
716   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-570826"></a>

## UPCGGraph::PostLoad::__anon6727194f0202

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 626 · function

```
UPCGGraph::PostLoad::__anon6727194f0202(UPCGNode* InNode)
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — []
626 Вызывает InNode->ApplyDeprecationBeforeUpdatePins()
626 Возвращает true
```

<a id="sym-570827"></a>

## UPCGGraph::PostLoad::__anon6727194f0302

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 630 · function

```
UPCGGraph::PostLoad::__anon6727194f0302(UPCGNode* InNode)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — [bQuiet]
630 Вызывает InNode->UpdatePins(bQuiet)
630 Возвращает true
```

<a id="sym-570828"></a>

## UPCGGraph::PostLoad::__anon6727194f0402

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 633 · function

```
UPCGGraph::PostLoad::__anon6727194f0402(UPCGNode* InNode)
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — []
633 Вызывает InNode->ApplyDeprecation()
633 Возвращает true
```

<a id="sym-570829"></a>

## UPCGGraph::PostLoad::__anon6727194f0502

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 680 · function

```
UPCGGraph::PostLoad::__anon6727194f0502(double& Radius)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — [Multiplier = HiGenGridSizeMultiplier]
681 Записывает в Radius значение FMath::Min(Radius * Multiplier, PCGHiGenGrid::UnboundedGridSize() * FPCGRuntimeGenerationRadii::DefaultGenerationRadiusMultiplier)
```

<a id="sym-570830"></a>

## UPCGGraph::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 720 · function

```
void UPCGGraph::PostInitProperties()
```

AST · строки 720–726

```
722 Вызывает Super::PostInitProperties()
723 Ветка препроцессора — #if WITH_EDITOR
724   Вызывает SetupEditorData()
```

<a id="sym-570831"></a>

## UPCGGraph::PostDuplicate

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 728 · function

```
void UPCGGraph::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 728–734

```
730 Вызывает Super::PostDuplicate(bDuplicateForPIE)
731 Ветка препроцессора — #if WITH_EDITOR
732   Вызывает SetupEditorData()
```

<a id="sym-570832"></a>

## UPCGGraph::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 736 · function

```
void UPCGGraph::PostEditImport()
```

AST · строки 736–742

```
738 Вызывает Super::PostEditImport()
739 Ветка препроцессора — #if WITH_EDITOR
740   Вызывает SetupEditorData()
```

<a id="sym-570833"></a>

## UPCGGraph::IsEditorOnly

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 744 · function

```
bool UPCGGraph::IsEditorOnly() const
```

AST · строки 744–784

```
746 Ветка препроцессора — #if WITH_EDITOR
747   Если (FPCGModule::IsEditorOnlyGeneration())
749     Возвращает true
754 Если (const UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
756   Возвращает EmbeddedParentGraph->IsEditorOnly()
759 Объявляет — bool bIsCurrentlyEditorOnly = (Super::IsEditorOnly() || !AnyPlatformShouldCook());
761 Если (!bIsCurrentlyEditorOnly)
763   Объявляет — auto IsSubgraphEditorOnly = [&bIsCurrentlyEditorOnly](UPCGNode* Node) { if (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node)) { if (const UPCGGraph* Subgraph = SubgraphNode->GetSubgraph()) { if (Subgraph->IsEditorOnly_Internal()) { bIsCurrentlyEditorOnly = true; return false; } } } return true; };
780   Вызывает ForEachNodeRecursively(IsSubgraphEditorOnly)
783 Возвращает bIsCurrentlyEditorOnly
```

<a id="sym-570834"></a>

## UPCGGraph::IsEditorOnly::__anon6727194f0602

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 764 · function

```
UPCGGraph::IsEditorOnly::__anon6727194f0602(UPCGNode* Node)
```

Лямбда AST · строки 764–778

```
763 Захват лямбды — [&bIsCurrentlyEditorOnly]
765 Если (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node))
767   Если (const UPCGGraph* Subgraph = SubgraphNode->GetSubgraph())
769     Если (Subgraph->IsEditorOnly_Internal())
771       Записывает в bIsCurrentlyEditorOnly значение true
772       Возвращает false
777 Возвращает true
```

<a id="sym-570835"></a>

## UPCGGraph::Serialize

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 786 · function

```
void UPCGGraph::Serialize(FArchive & Ar)
```

AST · строки 786–793

```
788 Вызывает LLM_SCOPE_BYTAG(PCG)
790 Вызывает Super::Serialize(Ar)
792 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-570836"></a>

## UPCGGraph::IsEditorOnly_Internal

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 795 · function

```
bool UPCGGraph::IsEditorOnly_Internal() const
```

AST · строки 795–803

```
797 Если (const UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
799   Возвращает EmbeddedParentGraph->IsEditorOnly_Internal()
802 Возвращает Super::IsEditorOnly() || !AnyPlatformShouldCook()
```

<a id="sym-570837"></a>

## UPCGGraph::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 805 · function

```
bool UPCGGraph::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 805–813

```
807 Если (!Super::NeedsLoadForTargetPlatform(TargetPlatform))
809   Возвращает false
812 Возвращает ShouldCookForPlatform(TargetPlatform)
```

<a id="sym-570838"></a>

## UPCGGraph::ShouldCookForPlatform

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 815 · function

```
bool UPCGGraph::ShouldCookForPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 815–827

```
817 Если (const UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
819   Возвращает EmbeddedParentGraph->ShouldCookForPlatform(TargetPlatform)
822 Ветка препроцессора — #if WITH_EDITOR || WITH_PREVIEW_PPX_DATA
823   Возвращает ShouldCook.GetValueForPlatform(TargetPlatform ? FName(*TargetPlatform->IniPlatformName()) : NAME_None)
824   Ветка препроцессора — #else
825     Возвращает ShouldCook.GetValue()
```

<a id="sym-570839"></a>

## UPCGGraph::Contains

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 829 · function

```
bool UPCGGraph::Contains(const UPCGGraph * InGraph) const
```

AST · строки 829–848

```
831 Объявляет — bool bContains = false;
832 Объявляет — auto ContainsSelectedGraph = [InGraph, &bContains](UPCGNode* Node) { if (UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node)) { if (InGraph == SubgraphNode->GetSubgraph()) { bContains = true; return false; // stop execution } } return true; };
846 Вызывает ForEachNodeRecursively(ContainsSelectedGraph)
847 Возвращает bContains
```

<a id="sym-570840"></a>

## UPCGGraph::Contains::__anon6727194f0702

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 833 · function

```
UPCGGraph::Contains::__anon6727194f0702(UPCGNode* Node)
```

Лямбда AST · строки 833–844

```
832 Захват лямбды — [InGraph, &bContains]
834 Если (UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node))
836   Если (InGraph == SubgraphNode->GetSubgraph())
838     Записывает в bContains значение true
839     Возвращает false
843 Возвращает true
```

<a id="sym-570841"></a>

## UPCGGraph::FindNodeWithSettings

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 850 · function

```
UPCGNode * UPCGGraph::FindNodeWithSettings(const UPCGSettingsInterface * InSettings,bool bRecursive) const
```

AST · строки 850–877

```
852 Объявляет — UPCGNode* NodeFound = nullptr;
854 Объявляет — auto FindNode = [&NodeFound, InSettings](UPCGNode* InNode) { if (InNode && InNode->GetSettingsInterface() == InSettings) { NodeFound = InNode; return false; // stop execution } else { return true; } };
867 Если (bRecursive)
869   Вызывает ForEachNodeRecursively(FindNode)
871 Иначе
873   Вызывает ForEachNode(FindNode)
876 Возвращает NodeFound
```

<a id="sym-570842"></a>

## UPCGGraph::FindNodeWithSettings::__anon6727194f0802

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 855 · function

```
UPCGGraph::FindNodeWithSettings::__anon6727194f0802(UPCGNode* InNode)
```

Лямбда AST · строки 855–865

```
854 Захват лямбды — [&NodeFound, InSettings]
856 Если (InNode && InNode->GetSettingsInterface() == InSettings)
858   Записывает в NodeFound значение InNode
859   Возвращает false
861 Иначе
863   Возвращает true
```

<a id="sym-570843"></a>

## UPCGGraph::FindNodesWithSettings

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 879 · function

```
TArray<UPCGNode * > UPCGGraph::FindNodesWithSettings(const TSubclassOf<UPCGSettingsInterface> InSettingsClass,bool bRecursive) const
```

AST · строки 879–904

```
881 Объявляет — TArray<UPCGNode*> Result;
883 Объявляет — auto FindNode = [&Result, InSettingsClass](UPCGNode* InNode) { if (InNode && InNode->GetSettingsInterface() && InNode->GetSettingsInterface()->GetClass() == InSettingsClass) { Result.AddUnique(InNode); } // Always return true so we never stop execution return true; };
894 Если (bRecursive)
896   Вызывает ForEachNodeRecursively(FindNode)
898 Иначе
900   Вызывает ForEachNode(FindNode)
903 Возвращает Result
```

<a id="sym-570844"></a>

## UPCGGraph::FindNodesWithSettings::__anon6727194f0902

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 884 · function

```
UPCGGraph::FindNodesWithSettings::__anon6727194f0902(UPCGNode* InNode)
```

Лямбда AST · строки 884–892

```
883 Захват лямбды — [&Result, InSettingsClass]
885 Если (InNode && InNode->GetSettingsInterface() && InNode->GetSettingsInterface()->GetClass() == InSettingsClass)
887   Вызывает Result.AddUnique(InNode)
891 Возвращает true
```

<a id="sym-570845"></a>

## UPCGGraph::FindNodeByTitleName

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 906 · function

```
UPCGNode * UPCGGraph::FindNodeByTitleName(FName NodeTitle,bool bRecursive,const TSubclassOf<const UPCGSettings> OptionalClass) const
```

AST · строки 906–932

```
908 Объявляет — UPCGNode* NodeFound = nullptr;
910 Объявляет — auto FindNode = [&NodeFound, NodeTitle, OptionalClass](UPCGNode* InNode) { const UPCGSettings* Settings = InNode ? InNode->GetSettings() : nullptr; if (Settings && (!OptionalClass || Settings->IsA(OptionalClass)) && InNode->NodeTitle == NodeTitle) { NodeFound = InNode; return false; // stop execution } return true; };
922 Если (bRecursive)
924   Вызывает ForEachNodeRecursively(FindNode)
926 Иначе
928   Вызывает ForEachNode(FindNode)
931 Возвращает NodeFound
```

<a id="sym-570846"></a>

## UPCGGraph::FindNodeByTitleName::__anon6727194f0a02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 911 · function

```
UPCGGraph::FindNodeByTitleName::__anon6727194f0a02(UPCGNode* InNode)
```

Лямбда AST · строки 911–920

```
910 Захват лямбды — [&NodeFound, NodeTitle, OptionalClass]
912 Объявляет — const UPCGSettings* Settings = InNode ? InNode->GetSettings() : nullptr;
913 Если (Settings && (!OptionalClass || Settings->IsA(OptionalClass)) && InNode->NodeTitle == NodeTitle)
915   Записывает в NodeFound значение InNode
916   Возвращает false
919 Возвращает true
```

<a id="sym-570847"></a>

## UPCGGraph::SetupEditorData

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 936 · function

```
void UPCGGraph::SetupEditorData()
```

AST · строки 936–952

```
938 Если (HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad) == false)
940   Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
942     Если (UserParameterHierarchyRoot == nullptr)
944       Записывает в UserParameterHierarchyRoot значение PCGEditorModule->CreatePropertyBagHierarchyRootObject(this)
946     Если (UserParameterHierarchyRoot)
948       Вызывает PCGEditorModule->ConnectPropertyBagHierarchyRootObjectModifyDelegate(this)
```

<a id="sym-570848"></a>

## UPCGGraph::BuildCachedPins

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 954 · function

```
FPCGAssetCachedPins UPCGGraph::BuildCachedPins() const
```

AST · строки 954–962

```
956 Объявляет — FPCGAssetCachedPins Pins;
957 Записывает в Pins.bHasCachedPins значение true
958 Записывает в Pins.InputPins значение DefaultInputPinProperties()
959 Записывает в Pins.OutputPins значение DefaultOutputPinProperties()
961 Возвращает Pins
```

<a id="sym-570849"></a>

## UPCGGraph::PreSave

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 964 · function

```
void UPCGGraph::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 964–1066

```
966 Вызывает Super::PreSave(ObjectSaveContext)
968 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
970   Вызывает PCGEditorModule->OnGraphPreSave(this, ObjectSaveContext)
974 Если (IsAsset())
976   Записывает в CachedPins значение BuildCachedPins()
980 Если (ObjectSaveContext.IsCooking() && ShouldCookForPlatform(ObjectSaveContext.GetTargetPlatform()) && !IsEditorOnly())
982   Объявляет — FPCGGraphCompiler GraphCompiler(/*bIsCooking=*/true);
985   Если (IsHierarchicalGenerationEnabled())
987     Объявляет — bool bHasUnbounded = true;
988     Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
989     Вызывает GetGridSizes(GridSizes, bHasUnbounded)
991     Перебор — for (uint32 GridSize : GridSizes)
993       Объявляет — FPCGStackContext StackContext;
994       Вызывает GraphCompiler.GetCompiledTasks(this, GridSize, StackContext)
997     Если (bHasUnbounded)
999       Объявляет — FPCGStackContext StackContext;
1000       Вызывает GraphCompiler.GetCompiledTasks(this, PCGHiGenGrid::UnboundedGridSize(), StackContext)
1006   Объявляет — FPCGStackContext StackContext;
1007   Вызывает GraphCompiler.GetCompiledTasks(this, PCGHiGenGrid::UninitializedGridSize(), StackContext)
1011   Объявляет — FPCGGraphCompilerCache& Cache = GraphCompiler.GetCache();
1012   Объявляет — TMap<uint32, TArray<FPCGGraphTask>>* CompiledTasks = Cache.TopGraphToTaskMap.Find(this);
1013   Объявляет — TMap<uint32, FPCGStackContext>* CompiledStackContexts = Cache.TopGraphToStackContextMap.Find(this);
1014   Объявляет — TMap<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>* CompiledComputeGraphs = Cache.TopGraphToComputeGraphMap.Find(this);
1016   Если (CookedCompilationData != nullptr)
1020     Вызывает CookedCompilationData->Tasks.Reset()
1021     Вызывает CookedCompilationData->StackContexts.Reset()
1022     Вызывает CookedCompilationData->ComputeGraphs.Reset()
1024   Иначе
1026     Записывает в CookedCompilationData значение NewObject<UPCGGraphCompilationData>(this)
1029   Если (ensure(CompiledTasks))
1031     Вызывает CookedCompilationData->Tasks.Reserve(CompiledTasks->Num())
1033     Перебор — for (TPair<uint32, TArray<FPCGGraphTask>>& Pair : *CompiledTasks)
1035       Перебор — for (FPCGGraphTask& GraphTask : Pair.Value)
1037         Вызывает GraphTask.PrepareForCook()
1040       Вызывает CookedCompilationData->Tasks.Emplace(Pair.Key, FPCGGraphTasks(std::move(Pair.Value)))
1044   Если (ensure(CompiledStackContexts))
1046     Вызывает CookedCompilationData->StackContexts.Reserve(CompiledStackContexts->Num())
1048     Перебор — for (TPair<uint32, FPCGStackContext>& Pair : *CompiledStackContexts)
1050       Вызывает CookedCompilationData->StackContexts.Emplace(Pair.Key, std::move(Pair.Value))
1056   Если (CompiledComputeGraphs)
1058     Вызывает CookedCompilationData->ComputeGraphs.Reserve(CompiledComputeGraphs->Num())
1060     Перебор — for (TPair<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>& Pair : *CompiledComputeGraphs)
1062       Вызывает CookedCompilationData->ComputeGraphs.Emplace(Pair.Key, FPCGComputeGraphs(std::move(Pair.Value)))
```

<a id="sym-570850"></a>

## UPCGGraph::DeclareConstructClasses

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1070 · function

```
void UPCGGraph::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1070–1074

```
1072 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1073 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UPCGPin::StaticClass()))
```

<a id="sym-570851"></a>

## UPCGGraph::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1077 · function

```
void UPCGGraph::BeginDestroy()
```

AST · строки 1077–1111

```
1079 Ветка препроцессора — #if WITH_EDITOR
1082   Вызывает OnNodesRemoved(static_cast<TArray<UPCGNode*>>(MutableView(Nodes)), /*bNotify=*/false)
1084   Если (OutputNode)
1086     Вызывает OutputNode->OnNodeChangedDelegate.RemoveAll(this)
1089   Если (InputNode)
1091     Вызывает InputNode->OnNodeChangedDelegate.RemoveAll(this)
1095   Если (FPCGModule::IsPCGModuleLoaded())
1097     Вызывает FPCGModule::GetPCGModuleChecked().NotifyGraphChanged(this, EPCGChangeType::Structural | EPCGChangeType::GenerationGrid)
1100   Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
1102     Если (UserParameterHierarchyRoot)
1104       Вызывает PCGEditorModule->GraphIsBeingDestroyed(this)
1110 Вызывает Super::BeginDestroy()
```

<a id="sym-570852"></a>

## UPCGGraph::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1113 · function

```
void UPCGGraph::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1113–1130

```
1115 Объявляет — UPCGGraph* This = CastChecked<UPCGGraph>(InThis);
1117 Перебор — for (TPair<FComputeGraphInstanceKey, TArray<TSharedPtr<FComputeGraphInstance>>>& Entry : This->AllComputeGraphInstances)
1119   Перебор — for (TSharedPtr<FComputeGraphInstance> Instance : Entry.Value)
1121     Вызывает Collector.AddPropertyReferences(FComputeGraphInstance::StaticStruct(), Instance.Get())
1125 Ветка препроцессора — #if WITH_EDITOR
1126   Вызывает Collector.AddReferencedObject(This->PCGEditorGraph, This)
1129 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-570853"></a>

## UPCGGraph::ContainsEmbeddedSubgraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1132 · function

```
bool UPCGGraph::ContainsEmbeddedSubgraph(UPCGGraph * InEmbeddedSubgraph) const
```

Возвращает результат EmbeddedSubgraphs.Contains с аргументами InEmbeddedSubgraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает EmbeddedSubgraphs.Contains(InEmbeddedSubgraph)
```

<a id="sym-570854"></a>

## UPCGGraph::DuplicateEmbeddedSubgraphs

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1137 · function

```
void UPCGGraph::DuplicateEmbeddedSubgraphs(const TArray<UPCGGraph * > & InEmbeddedSubgraphs,TMap<UPCGGraph *,UPCGGraph * > & OutDuplicatedGraphs)
```

AST · строки 1137–1189

```
1139 Вызывает check(OutDuplicatedGraphs.IsEmpty())
1142 Объявляет — TSet<UPCGGraph*> EmbeddedSubgraphsToCopy;
1143 Перебор — for (UPCGGraph* EmbeddedSubgraphToCopy : InEmbeddedSubgraphs)
1145   Объявляет — bool bAlreadySet = false;
1146   Вызывает EmbeddedSubgraphsToCopy.Add(EmbeddedSubgraphToCopy, &bAlreadySet)
1147   Если (!bAlreadySet)
1149     Вызывает EmbeddedSubgraphToCopy->ForEachNodeRecursively([&EmbeddedSubgraphsToCopy](UPCGNode* InNode) { if (UPCGBaseSubgraphSettings* RecursiveSubgraphSettings = Cast<UPCGBaseSubgraphSettings>(InNode->GetSettings())) { if (UPCGGraph* RecursiveSubgraph = RecursiveSubgraphSettings->GetSubgraph(); RecursiveSubgraph && RecursiveSubgraph->IsEmbeddedSubgraph()) { EmbeddedSubgraphsToCopy.Add(RecursiveSubgraph); } } return true; })
1164 Если (EmbeddedSubgraphsToCopy.IsEmpty())
1166   Завершает вызов без значения
1169 Вызывает Modify()
1172 Перебор — for (UPCGGraph* EmbeddedSubgraphToCopy : EmbeddedSubgraphsToCopy)
1174   Вызывает check(EmbeddedSubgraphToCopy->IsEmbeddedSubgraph())
1176   Объявляет — UPCGGraph* DuplicatedEmbeddedSubgraph = DuplicateObject<UPCGGraph>(EmbeddedSubgraphToCopy, this);
1177   Вызывает EmbeddedSubgraphs.Add(DuplicatedEmbeddedSubgraph)
1179   Вызывает check(DuplicatedEmbeddedSubgraph->GetEmbeddedParentGraph() == this)
1181   Вызывает OutDuplicatedGraphs.Add(EmbeddedSubgraphToCopy, DuplicatedEmbeddedSubgraph)
1185 Перебор — for (auto It : OutDuplicatedGraphs)
1187   Вызывает FArchiveReplaceObjectRef<UPCGGraph>(It.Value, OutDuplicatedGraphs)
```

<a id="sym-570855"></a>

## UPCGGraph::DuplicateEmbeddedSubgraphs::__anon6727194f0b02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1150 · function

```
UPCGGraph::DuplicateEmbeddedSubgraphs::__anon6727194f0b02(UPCGNode* InNode)
```

Лямбда AST · строки 1150–1160

```
1149 Захват лямбды — [&EmbeddedSubgraphsToCopy]
1151 Если (UPCGBaseSubgraphSettings* RecursiveSubgraphSettings = Cast<UPCGBaseSubgraphSettings>(InNode->GetSettings()))
1153   Если (UPCGGraph* RecursiveSubgraph = RecursiveSubgraphSettings->GetSubgraph(); RecursiveSubgraph && RecursiveSubgraph->IsEmbeddedSubgraph())
1155     Вызывает EmbeddedSubgraphsToCopy.Add(RecursiveSubgraph)
1159 Возвращает true
```

<a id="sym-570856"></a>

## UPCGGraph::GetDefaultGrid

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1191 · function

```
EPCGHiGenGrid UPCGGraph::GetDefaultGrid() const
```

AST · строки 1191–1200

```
1193 Если (UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
1195   Возвращает EmbeddedParentGraph->GetDefaultGrid()
1198 Вызывает ensure(IsHierarchicalGenerationEnabled())
1199 Возвращает HiGenGridSize
```

<a id="sym-570857"></a>

## UPCGGraph::GetDefaultGridSize

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1202 · function

```
uint32 UPCGGraph::GetDefaultGridSize() const
```

AST · строки 1202–1217

```
1204 Если (UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
1206   Возвращает EmbeddedParentGraph->GetDefaultGridSize()
1209 Если (IsHierarchicalGenerationEnabled() && PCGHiGenGrid::IsValidGrid(HiGenGridSize))
1211   Возвращает FMath::RoundToInt(PCGHiGenGrid::GridToGridSize(HiGenGridSize) * GetGridSizeMultiplier())
1213 Иначе
1215   Возвращает PCGHiGenGrid::UnboundedGridSize()
```

<a id="sym-570858"></a>

## UPCGGraph::IsHierarchicalGenerationEnabled

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1219 · function

```
bool UPCGGraph::IsHierarchicalGenerationEnabled() const
```

AST · строки 1219–1227

```
1221 Если (UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
1223   Возвращает EmbeddedParentGraph->IsHierarchicalGenerationEnabled()
1226 Возвращает bUseHierarchicalGeneration
```

<a id="sym-570859"></a>

## UPCGGraph::Use2DGrid

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1229 · function

```
bool UPCGGraph::Use2DGrid() const
```

AST · строки 1229–1237

```
1231 Если (UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
1233   Возвращает EmbeddedParentGraph->Use2DGrid()
1236 Возвращает bUse2DGrid
```

<a id="sym-570860"></a>

## UPCGGraph::RetrieveComputeGraphInstanceFromPool

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1239 · function

```
TSharedPtr<FComputeGraphInstance> UPCGGraph::RetrieveComputeGraphInstanceFromPool(const FComputeGraphInstanceKey & InKey,bool & bOutNewInstance) const
```

AST · строки 1239–1270

```
1241 Вызывает check(IsInGameThread())
1243 Объявляет — TSharedPtr<FComputeGraphInstance> Instance = nullptr;
1245 Если (PCGGraph::CVarEnableComputeGraphInstancePooling.GetValueOnGameThread())
1247   Объявляет — TArray<TSharedPtr<FComputeGraphInstance>>& Instances = AvailableComputeGraphInstances.FindOrAdd(InKey);
1249   Если (!Instances.IsEmpty())
1251     Записывает в Instance значение Instances.Pop(EAllowShrinking::No)
1252     Записывает в bOutNewInstance значение false
1254   Иначе
1257     Записывает в Instance значение MakeShared<FComputeGraphInstance>()
1258     Записывает в bOutNewInstance значение true
1260     Вызывает AllComputeGraphInstances.FindOrAdd(InKey).Add(Instance)
1263 Иначе
1265   Записывает в Instance значение MakeShared<FComputeGraphInstance>()
1266   Записывает в bOutNewInstance значение true
1269 Возвращает Instance
```

<a id="sym-570861"></a>

## UPCGGraph::ReturnComputeGraphInstanceToPool

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1272 · function

```
void UPCGGraph::ReturnComputeGraphInstanceToPool(const FComputeGraphInstanceKey & InKey,TSharedPtr<FComputeGraphInstance> InInstance) const
```

AST · строки 1272–1290

```
1274 Вызывает check(IsInGameThread())
1276 Если (PCGGraph::CVarEnableComputeGraphInstancePooling.GetValueOnGameThread())
1278   Объявляет — TArray<TSharedPtr<FComputeGraphInstance>>* AllInstances = AllComputeGraphInstances.Find(InKey);
1282   Объявляет — const bool bValidInstance = AllInstances && AllInstances->Contains(InInstance);
1284   Если (bValidInstance)
1286     Объявляет — TArray<TSharedPtr<FComputeGraphInstance>>& Instances = AvailableComputeGraphInstances.FindOrAdd(InKey);
1287     Вызывает Instances.Add(InInstance)
```

<a id="sym-570862"></a>

## UPCGGraph::AddNodeOfType

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1292 · function

```
UPCGNode * UPCGGraph::AddNodeOfType(TSubclassOf<class UPCGSettings> InSettingsClass,UPCGSettings * & OutDefaultNodeSettings)
```

AST · строки 1292–1310

```
1294 Объявляет — UPCGSettings* Settings = NewObject<UPCGSettings>(GetTransientPackage(), InSettingsClass, NAME_None, RF_Transactional);
1296 Если (!Settings)
1298   Возвращает nullptr
1301 Объявляет — UPCGNode* Node = AddNode(Settings);
1303 Если (Node)
1305   Вызывает Settings->Rename(nullptr, Node, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1308 Записывает в OutDefaultNodeSettings значение Settings
1309 Возвращает Node
```

<a id="sym-570863"></a>

## UPCGGraph::AddNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1312 · function

```
UPCGNode * UPCGGraph::AddNode(UPCGSettingsInterface * InSettingsInterface)
```

AST · строки 1312–1352

```
1314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGGraph::AddNode)
1315 Если (!InSettingsInterface || !InSettingsInterface->GetSettings())
1317   Возвращает nullptr
1320 Объявляет — UPCGNode* Node = InSettingsInterface->GetSettings()->CreateNode();
1322 Если (Node)
1324   Вызывает Node->SetFlags(RF_Transactional)
1326   Вызывает Modify()
1329   Вызывает Node->SetSettingsInterface(InSettingsInterface)
1332   Вызывает Node->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1334   Ветка препроцессора — #if WITH_EDITOR
1335     Объявляет — const FName DefaultNodeName = InSettingsInterface->GetSettings()->GetDefaultNodeName();
1336     Если (DefaultNodeName != NAME_None)
1338       Объявляет — const FName NodeName = MakeUniqueObjectName(this, UPCGNode::StaticClass(), DefaultNodeName);
1340       Вызывает Node->Rename(*NodeName.ToString(), nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1344     Вызывает Node->SetNodeTitle(NAME_None)
1347   Вызывает Nodes.Add(Node)
1348   Вызывает OnNodeAdded(Node)
1351 Возвращает Node
```

<a id="sym-570864"></a>

## UPCGGraph::AddNodeInstance

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1354 · function

```
UPCGNode * UPCGGraph::AddNodeInstance(UPCGSettings * InSettings)
```

AST · строки 1354–1373

```
1356 Если (!InSettings)
1358   Возвращает nullptr
1361 Объявляет — UPCGSettingsInstance* SettingsInstance = NewObject<UPCGSettingsInstance>();
1362 Вызывает SettingsInstance->SetSettings(InSettings)
1364 Объявляет — UPCGNode* Node = AddNode(SettingsInstance);
1366 Если (Node)
1368   Вызывает SettingsInstance->Rename(nullptr, Node, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1369   Вызывает SettingsInstance->SetFlags(RF_Transactional)
1372 Возвращает Node
```

<a id="sym-570865"></a>

## UPCGGraph::AddNodeCopy

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1375 · function

```
UPCGNode * UPCGGraph::AddNodeCopy(const UPCGSettings * InSettings,UPCGSettings * & DefaultNodeSettings)
```

AST · строки 1375–1392

```
1377 Если (!InSettings)
1379   Возвращает nullptr
1382 Объявляет — UPCGSettings* SettingsCopy = DuplicateObject(InSettings, nullptr);
1383 Объявляет — UPCGNode* NewNode = AddNode(SettingsCopy);
1385 Если (SettingsCopy)
1387   Вызывает SettingsCopy->Rename(nullptr, NewNode, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1390 Записывает в DefaultNodeSettings значение SettingsCopy
1391 Возвращает NewNode
```

<a id="sym-570866"></a>

## UPCGGraph::OnNodeAdded

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1394 · function

```
void UPCGGraph::OnNodeAdded(UPCGNode * InNode,bool bNotify)
```

AST · строки 1394–1397

```
1396 Вызывает OnNodesAdded(MakeArrayView<UPCGNode*>(&InNode, 1), bNotify)
```

<a id="sym-570867"></a>

## UPCGGraph::OnNodesAdded

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1399 · function

```
void UPCGGraph::OnNodesAdded(TArrayView<UPCGNode * > InNodes,bool bNotify)
```

AST · строки 1399–1422

```
1401 Ветка препроцессора — #if WITH_EDITOR
1402   Объявляет — EPCGChangeType ChangeType = EPCGChangeType::Structural;
1404   Перебор — for (UPCGNode* Node : InNodes)
1406     Если (Node)
1408       Вызывает Node->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
1410       Если (Node->GetSettings() && Node->GetSettings()->IsA<UPCGHiGenGridSizeSettings>())
1412         Обновляет ChangeType операцией |= с EPCGChangeType::GenerationGrid
1417   Если (bNotify)
1419     Вызывает NotifyGraphStructureChanged(ChangeType)
```

<a id="sym-570868"></a>

## UPCGGraph::OnNodeRemoved

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1424 · function

```
void UPCGGraph::OnNodeRemoved(UPCGNode * InNode,bool bNotify)
```

AST · строки 1424–1427

```
1426 Вызывает OnNodesRemoved(MakeArrayView<UPCGNode*>(&InNode, 1), bNotify)
```

<a id="sym-570869"></a>

## UPCGGraph::OnNodesRemoved

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1429 · function

```
void UPCGGraph::OnNodesRemoved(TArrayView<UPCGNode * > InNodes,bool bNotify)
```

AST · строки 1429–1449

```
1431 Ветка препроцессора — #if WITH_EDITOR
1432   Объявляет — bool bAnyGridSizeNodes = false;
1434   Перебор — for (UPCGNode* Node : InNodes)
1436     Если (Node)
1438       Вызывает Node->OnNodeChangedDelegate.RemoveAll(this)
1440       Обновляет bAnyGridSizeNodes операцией |= с !!Cast<UPCGHiGenGridSizeSettings>(Node->GetSettings())
1444   Если (bNotify)
1446     Вызывает NotifyGraphStructureChanged(bAnyGridSizeNodes ? (EPCGChangeType::Structural | EPCGChangeType::GenerationGrid) : EPCGChangeType::Structural)
```

<a id="sym-570870"></a>

## UPCGGraph::AddEdge

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1451 · function

```
UPCGNode * UPCGGraph::AddEdge(UPCGNode * From,const FName & FromPinLabel,UPCGNode * To,const FName & ToPinLabel)
```

AST · строки 1451–1455

```
1453 Вызывает AddLabeledEdge(From, FromPinLabel, To, ToPinLabel)
1454 Возвращает To
```

<a id="sym-570871"></a>

## UPCGGraph::AddLabeledEdge

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1457 · function

```
bool UPCGGraph::AddLabeledEdge(UPCGNode * From,const FName & FromPinLabel,UPCGNode * To,const FName & ToPinLabel)
```

AST · строки 1457–1508

```
1459 Если (!From || !To)
1461   Вызывает UE_LOGF(LogPCG, Error, "Invalid edge nodes")
1462   Возвращает false
1465 Объявляет — UPCGPin* FromPin = From->GetOutputPin(FromPinLabel);
1467 Если (!FromPin)
1469   Вызывает UE_LOGF(LogPCG, Error, "From node %ls does not have the %ls label", *From->GetName(), *FromPinLabel.ToString())
1470   Возвращает false
1473 Объявляет — UPCGPin* ToPin = To->GetInputPin(ToPinLabel);
1475 Если (!ToPin)
1477   Вызывает UE_LOGF(LogPCG, Error, "To node %ls does not have the %ls label", *To->GetName(), *ToPinLabel.ToString())
1478   Возвращает false
1481 Ветка препроцессора — #if WITH_EDITOR
1482   Вызывает DisableNotificationsForEditor()
1485 Объявляет — TSet<UPCGNode*> TouchedNodes;
1488 Вызывает FromPin->AddEdgeTo(ToPin, &TouchedNodes)
1490 Объявляет — bool bToPinBrokeOtherEdges = false;
1493 Если (!ToPin->AllowsMultipleConnections())
1495   Записывает в bToPinBrokeOtherEdges значение ToPin->BreakAllIncompatibleEdges(&TouchedNodes)
1498 Объявляет — const EPCGChangeType ChangeType = PCGGraphUtils::NotifyTouchedNodes(TouchedNodes, EPCGChangeType::Structural) | EPCGChangeType::Edge;
1500 Ветка препроцессора — #if WITH_EDITOR
1502   Вызывает EnableNotificationsForEditor()
1504   Вызывает NotifyGraphStructureChanged(ChangeType)
1507 Возвращает bToPinBrokeOtherEdges
```

<a id="sym-570872"></a>

## UPCGGraph::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1510 · function

```
TArray<FPCGPinProperties> UPCGGraph::DefaultInputPinProperties() const
```

AST · строки 1510–1513

```
1512 Возвращает InputNode ? CastChecked<UPCGGraphInputOutputSettings>(InputNode->GetSettings())->OutputPinProperties() : TArray<FPCGPinProperties>()
```

<a id="sym-570873"></a>

## UPCGGraph::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1515 · function

```
TArray<FPCGPinProperties> UPCGGraph::DefaultOutputPinProperties() const
```

AST · строки 1515–1518

```
1517 Возвращает OutputNode ? CastChecked<UPCGGraphInputOutputSettings>(OutputNode->GetSettings())->InputPinProperties() : TArray<FPCGPinProperties>()
```

<a id="sym-570874"></a>

## UPCGGraph::GetAllEdges

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1520 · function

```
TArray<UPCGEdge * > UPCGGraph::GetAllEdges() const
```

AST · строки 1520–1539

```
1522 Объявляет — TArray<UPCGEdge*> AllEdges;
1524 Объявляет — auto GatherInputEdgesFromNode = [&AllEdges](const UPCGNode* Node) { for (const UPCGPin* InPin : Node->InputPins) { AllEdges.Append(InPin->Edges); } };
1533 Вызывает GatherInputEdgesFromNode(OutputNode)
1534 Перебор — for (const UPCGNode* Node : Nodes)
1536   Вызывает GatherInputEdgesFromNode(Node)
1538 Возвращает AllEdges
```

<a id="sym-570875"></a>

## UPCGGraph::GetAllEdges::__anon6727194f0c02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1525 · function

```
UPCGGraph::GetAllEdges::__anon6727194f0c02(const UPCGNode* Node)
```

Лямбда AST · строки 1525–1530

```
1524 Захват лямбды — [&AllEdges]
1526 Перебор — for (const UPCGPin* InPin : Node->InputPins)
1528   Вызывает AllEdges.Append(InPin->Edges)
```

<a id="sym-570876"></a>

## UPCGGraph::ReconstructNewNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1541 · function

```
TObjectPtr<UPCGNode> UPCGGraph::ReconstructNewNode(const UPCGNode * InNode)
```

AST · строки 1541–1551

```
1543 Объявляет — UPCGSettings* NewSettings = nullptr;
1544 Объявляет — TObjectPtr<UPCGNode> NewNode = AddNodeCopy(InNode->GetSettings(), NewSettings);
1546 Ветка препроцессора — #if WITH_EDITOR
1547   Вызывает InNode->TransferEditorProperties(NewNode)
1550 Возвращает NewNode
```

<a id="sym-570877"></a>

## UPCGGraph::Contains

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1553 · function

```
bool UPCGGraph::Contains(UPCGNode * Node) const
```

AST · строки 1553–1556

```
1555 Возвращает Node == InputNode || Node == OutputNode || Nodes.Contains(Node)
```

<a id="sym-570878"></a>

## UPCGGraph::AddNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1558 · function

```
void UPCGGraph::AddNode(UPCGNode * InNode)
```

AST · строки 1558–1561

```
1560 Вызывает AddNodes_Internal(MakeArrayView<UPCGNode*>(&InNode, 1))
```

<a id="sym-570879"></a>

## UPCGGraph::AddNodes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1563 · function

```
void UPCGGraph::AddNodes(TArray<UPCGNode * > & InNodes)
```

Передаёт управление AddNodes_Internal с аргументами InNodes. Сам вызов записан как отдельная инструкция.

AST · строки 1563–1566

```
1565 Вызывает AddNodes_Internal(InNodes)
```

<a id="sym-570880"></a>

## UPCGGraph::AddNodes_Internal

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1568 · function

```
void UPCGGraph::AddNodes_Internal(TArrayView<UPCGNode * > InNodes)
```

AST · строки 1568–1595

```
1570 Если (InNodes.IsEmpty())
1572   Завершает вызов без значения
1575 Вызывает Modify()
1577 Перебор — for (UPCGNode* Node : InNodes)
1579   Вызывает check(Node)
1580   Вызывает Node->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1582   Ветка препроцессора — #if WITH_EDITOR
1583     Объявляет — const FName DefaultNodeName = Node->GetSettings()->GetDefaultNodeName();
1584     Если (DefaultNodeName != NAME_None)
1586       Объявляет — FName NodeName = MakeUniqueObjectName(this, UPCGNode::StaticClass(), DefaultNodeName);
1587       Вызывает Node->Rename(*NodeName.ToString(), nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1591   Вызывает Nodes.Add(Node)
1594 Вызывает OnNodesAdded(InNodes)
```

<a id="sym-570881"></a>

## UPCGGraph::RemoveNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1597 · function

```
void UPCGGraph::RemoveNode(UPCGNode * InNode)
```

AST · строки 1597–1600

```
1599 Вызывает RemoveNodes_Internal(MakeArrayView<UPCGNode*>(&InNode, 1))
```

<a id="sym-570882"></a>

## UPCGGraph::RemoveNodes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1602 · function

```
void UPCGGraph::RemoveNodes(TArray<UPCGNode * > & InNodes)
```

Передаёт управление RemoveNodes_Internal с аргументами InNodes. Сам вызов записан как отдельная инструкция.

AST · строки 1602–1605

```
1604 Вызывает RemoveNodes_Internal(InNodes)
```

<a id="sym-570883"></a>

## UPCGGraph::RemoveNodes_Internal

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1607 · function

```
void UPCGGraph::RemoveNodes_Internal(TArrayView<UPCGNode * > InNodes)
```

AST · строки 1607–1655

```
1609 Если (InNodes.IsEmpty())
1611   Завершает вызов без значения
1614 Вызывает Modify()
1616 Ветка препроцессора — #if WITH_EDITOR
1617   Вызывает DisableNotificationsForEditor()
1620 Объявляет — TSet<UPCGNode*> TouchedNodes;
1622 Перебор — for (UPCGNode* Node : InNodes)
1624   Вызывает check(Node)
1626   Перебор — for (UPCGPin* InputPin : Node->InputPins)
1628     Вызывает InputPin->BreakAllEdges(&TouchedNodes)
1631   Перебор — for (UPCGPin* OutputPin : Node->OutputPins)
1633     Вызывает OutputPin->BreakAllEdges(&TouchedNodes)
1637   Вызывает TouchedNodes.Remove(Node)
1640   Вызывает Node->Modify()
1643   Вызывает Node->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
1645   Вызывает Nodes.Remove(Node)
1648 Ветка препроцессора — #if WITH_EDITOR
1649   Вызывает EnableNotificationsForEditor()
1652 Вызывает PCGGraphUtils::NotifyTouchedNodes(TouchedNodes, EPCGChangeType::Structural)
1654 Вызывает OnNodesRemoved(InNodes)
```

<a id="sym-570884"></a>

## UPCGGraph::RemoveEdge

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1657 · function

```
bool UPCGGraph::RemoveEdge(UPCGNode * From,const FName & FromLabel,UPCGNode * To,const FName & ToLabel)
```

AST · строки 1657–1691

```
1659 Если (!From || !To)
1661   Вызывает UE_LOGF(LogPCG, Error, "Invalid from/to node in RemoveEdge")
1662   Возвращает false
1665 Ветка препроцессора — #if WITH_EDITOR
1666   Вызывает DisableNotificationsForEditor()
1669 Объявляет — UPCGPin* OutPin = From->GetOutputPin(FromLabel);
1670 Объявляет — UPCGPin* InPin = To->GetInputPin(ToLabel);
1672 Объявляет — TSet<UPCGNode*> TouchedNodes;
1673 Если (OutPin)
1675   Вызывает OutPin->BreakEdgeTo(InPin, &TouchedNodes)
1678 Объявляет — const EPCGChangeType ChangeType = PCGGraphUtils::NotifyTouchedNodes(TouchedNodes, EPCGChangeType::Structural) | EPCGChangeType::Edge;
1680 Ветка препроцессора — #if WITH_EDITOR
1682   Вызывает EnableNotificationsForEditor()
1684   Если (TouchedNodes.Num() > 0)
1686     Вызывает NotifyGraphStructureChanged(ChangeType)
1690 Возвращает TouchedNodes.Num() > 0
```

<a id="sym-570885"></a>

## UPCGGraph::ForEachNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1693 · function

```
bool UPCGGraph::ForEachNode(TFunctionRef<bool (UPCGNode *)> Action) const
```

AST · строки 1693–1710

```
1695 Если (!Action(InputNode) || !Action(OutputNode))
1698   Возвращает false
1701 Перебор — for (UPCGNode* Node : Nodes)
1703   Если (!Action(Node))
1705     Возвращает false
1709 Возвращает true
```

<a id="sym-570886"></a>

## UPCGGraph::ForEachNodeRecursively

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1712 · function

```
bool UPCGGraph::ForEachNodeRecursively(TFunctionRef<bool (UPCGNode *)> Action) const
```

AST · строки 1712–1716

```
1714 Объявляет — TSet<const UPCGGraph*> VisitedGraphs;
1715 Возвращает ForEachNodeRecursively_Internal(Action, VisitedGraphs)
```

<a id="sym-570887"></a>

## UPCGGraph::ForEachNodeRecursively_Internal

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1718 · function

```
bool UPCGGraph::ForEachNodeRecursively_Internal(TFunctionRef<bool (UPCGNode *)> Action,TSet<const UPCGGraph * > & VisitedGraphs) const
```

AST · строки 1718–1745

```
1720 Вызывает check(!VisitedGraphs.Contains(this))
1721 Вызывает VisitedGraphs.Add(this)
1723 Объявляет — auto RecursiveCall = [&Action, &VisitedGraphs](UPCGNode* Node) -> bool { if (!Action(Node)) { return false; } if (UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node)) { if (const UPCGGraph* Subgraph = SubgraphNode->GetSubgraph()) { if (!VisitedGraphs.Contains(Subgraph)) { return Subgraph->ForEachNodeRecursively_Internal(Action, VisitedGraphs); } } } return true; };
1744 Возвращает ForEachNode(RecursiveCall)
```

<a id="sym-570888"></a>

## UPCGGraph::ForEachNodeRecursively_Internal::__anon6727194f0d02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1724 · function

```
bool UPCGGraph::ForEachNodeRecursively_Internal::__anon6727194f0d02(UPCGNode* Node)
```

Лямбда AST · строки 1724–1742

```
1723 Захват лямбды — [&Action, &VisitedGraphs]
1725 Если (!Action(Node))
1727   Возвращает false
1730 Если (UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node))
1732   Если (const UPCGGraph* Subgraph = SubgraphNode->GetSubgraph())
1734     Если (!VisitedGraphs.Contains(Subgraph))
1736       Возвращает Subgraph->ForEachNodeRecursively_Internal(Action, VisitedGraphs)
1741 Возвращает true
```

<a id="sym-570889"></a>

## UPCGGraph::RemoveInboundEdges

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1747 · function

```
bool UPCGGraph::RemoveInboundEdges(UPCGNode * InNode,const FName & InboundLabel)
```

AST · строки 1747–1774

```
1749 Вызывает check(InNode)
1750 Объявляет — TSet<UPCGNode*> TouchedNodes;
1752 Ветка препроцессора — #if WITH_EDITOR
1753   Вызывает DisableNotificationsForEditor()
1756 Если (UPCGPin* InputPin = InNode->GetInputPin(InboundLabel))
1758   Вызывает InputPin->BreakAllEdges(&TouchedNodes)
1761 Объявляет — const EPCGChangeType ChangeType = PCGGraphUtils::NotifyTouchedNodes(TouchedNodes, EPCGChangeType::Structural);
1763 Ветка препроцессора — #if WITH_EDITOR
1765   Вызывает EnableNotificationsForEditor()
1767   Если (TouchedNodes.Num() > 0)
1769     Вызывает NotifyGraphStructureChanged(ChangeType)
1773 Возвращает TouchedNodes.Num() > 0
```

<a id="sym-570890"></a>

## UPCGGraph::RemoveOutboundEdges

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1776 · function

```
bool UPCGGraph::RemoveOutboundEdges(UPCGNode * InNode,const FName & OutboundLabel)
```

AST · строки 1776–1804

```
1778 Вызывает check(InNode)
1780 Объявляет — TSet<UPCGNode*> TouchedNodes;
1782 Ветка препроцессора — #if WITH_EDITOR
1783   Вызывает DisableNotificationsForEditor()
1786 Если (UPCGPin* OutputPin = InNode->GetOutputPin(OutboundLabel))
1788   Вызывает OutputPin->BreakAllEdges(&TouchedNodes)
1791 Объявляет — const EPCGChangeType ChangeType = PCGGraphUtils::NotifyTouchedNodes(TouchedNodes, EPCGChangeType::Structural);
1793 Ветка препроцессора — #if WITH_EDITOR
1795   Вызывает EnableNotificationsForEditor()
1797   Если (TouchedNodes.Num() > 0)
1799     Вызывает NotifyGraphStructureChanged(ChangeType)
1803 Возвращает TouchedNodes.Num() > 0
```

<a id="sym-570891"></a>

## UPCGGraph::ForceNotificationForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1807 · function

```
void UPCGGraph::ForceNotificationForEditor(EPCGChangeType ChangeType)
```

AST · строки 1807–1817

```
1810 Вызывает NotifyGraphChanged(ChangeType)
1812 Если (bUserPausedNotificationsInGraphEditor)
1814   Вызывает EnableNotificationsForEditor()
1815   Вызывает DisableNotificationsForEditor()
```

<a id="sym-570892"></a>

## UPCGGraph::PreNodeUndo

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1819 · function

```
void UPCGGraph::PreNodeUndo(UPCGNode * InPCGNode)
```

AST · строки 1819–1825

```
1821 Если (InPCGNode)
1823   Вызывает InPCGNode->OnNodeChangedDelegate.RemoveAll(this)
```

<a id="sym-570893"></a>

## UPCGGraph::PostNodeUndo

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1827 · function

```
void UPCGGraph::PostNodeUndo(UPCGNode * InPCGNode)
```

AST · строки 1827–1833

```
1829 Если (InPCGNode)
1831   Вызывает InPCGNode->OnNodeChangedDelegate.AddUObject(this, &UPCGGraph::OnNodeChanged)
```

<a id="sym-570894"></a>

## UPCGGraph::GetGridSizes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1836 · function

```
void UPCGGraph::GetGridSizes(PCGHiGenGrid::FSizeArray & OutGridSizes,bool & bOutHasUnbounded) const
```

AST · строки 1836–1847

```
1838 Объявляет — PCG::TScopeLock Lock(CachedGridInfoLock);
1840 Если (!CachedGridInfo)
1842   Вызывает CacheGridSizesInternalNoLock()
1845 Записывает в OutGridSizes значение CachedGridInfo->GridSizes
1846 Записывает в bOutHasUnbounded значение CachedGridInfo->bHasUnbounded
```

<a id="sym-570895"></a>

## UPCGGraph::CacheGridSizesInternalNoLock

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1849 · function

```
void UPCGGraph::CacheGridSizesInternalNoLock() const
```

AST · строки 1849–1895

```
1851 Объявляет — FGridInfo GridInfo;
1853 Записывает в GridInfo.bHasUnbounded значение HiGenGridSize == EPCGHiGenGrid::Unbounded
1855 Объявляет — const uint32 GraphDefaultGridSize = GetDefaultGridSize();
1856 Если (!IsHierarchicalGenerationEnabled())
1858   Если (PCGHiGenGrid::IsValidGridSize(GetDefaultGridSize()))
1860     Вызывает GridInfo.GridSizes.AddUnique(GraphDefaultGridSize)
1863 Иначе
1865   Объявляет — bool bHasUninitialized = false;
1866   Перебор — for (const UPCGNode* Node : Nodes)
1868     Объявляет — const uint32 GridSize = GetNodeGenerationGridSize(Node, GraphDefaultGridSize);
1869     Если (PCGHiGenGrid::IsValidGridSize(GridSize))
1871       Вызывает GridInfo.GridSizes.AddUnique(GridSize)
1873     Иначе
1873       Если (GridSize == PCGHiGenGrid::UnboundedGridSize())
1875         Записывает в GridInfo.bHasUnbounded значение true
1877       Иначе
1877         Если (GridSize == PCGHiGenGrid::UninitializedGridSize())
1880           Записывает в bHasUninitialized значение true
1884   Если (bHasUninitialized)
1887     Вызывает GridInfo.GridSizes.AddUnique(GraphDefaultGridSize)
1891   Вызывает GridInfo.GridSizes.Sort([](const uint32& A, const uint32& B) { return A > B; })
1894 Записывает в CachedGridInfo значение MoveTemp(GridInfo)
```

<a id="sym-570896"></a>

## UPCGGraph::CacheGridSizesInternalNoLock::__anon6727194f0e02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1891 · function

```
UPCGGraph::CacheGridSizesInternalNoLock::__anon6727194f0e02(const uint32& A, const uint32& B)
```

Лямбда AST · строки 1891–1891

```
1891 Захват лямбды — []
1891 Возвращает A > B
```

<a id="sym-570897"></a>

## UPCGGraph::GetParentGridSizes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1897 · function

```
void UPCGGraph::GetParentGridSizes(const uint32 InChildGridSize,PCGHiGenGrid::FSizeArray & OutParentGridSizes) const
```

AST · строки 1897–1942

```
1899 Если (!PCGHiGenGrid::IsValidGridSize(InChildGridSize))
1902   Завершает вызов без значения
1905 Объявляет — PCG::TScopeLock Lock(CachedGridInfoLock);
1907 Если (const PCGHiGenGrid::FSizeArray* FoundGridSizeInfo = ChildGridSizeToParentGridSizes.Find(InChildGridSize))
1909   Записывает в OutParentGridSizes значение *FoundGridSizeInfo
1910   Завершает вызов без значения
1914 Если (IsHierarchicalGenerationEnabled())
1917   Объявляет — const uint32 DefaultGridSize = GetDefaultGridSize();
1919   Перебор — for (const UPCGNode* Node : Nodes)
1921     Если (Node)
1923       Объявляет — PCGHiGenGrid::FSizeArray NodeAllGridSizes = CalculateNodeGridSizesRecursiveNoLock(Node, DefaultGridSize);
1925       Если (!NodeAllGridSizes.IsEmpty() && NodeAllGridSizes.Last() == InChildGridSize)
1927         Перебор — for (uint32 GridSize : NodeAllGridSizes)
1929           Вызывает OutParentGridSizes.AddUnique(GridSize)
1935   Вызывает OutParentGridSizes.Remove(InChildGridSize)
1938   Вызывает OutParentGridSizes.Sort([](const uint32& A, const uint32& B) { return A > B; })
1941 Вызывает ChildGridSizeToParentGridSizes.Add(InChildGridSize, OutParentGridSizes)
```

<a id="sym-570898"></a>

## UPCGGraph::GetParentGridSizes::__anon6727194f0f02

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1938 · function

```
UPCGGraph::GetParentGridSizes::__anon6727194f0f02(const uint32& A, const uint32& B)
```

Лямбда AST · строки 1938–1938

```
1938 Захват лямбды — []
1938 Возвращает A > B
```

<a id="sym-570899"></a>

## UPCGGraph::GetGridGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1944 · function

```
double UPCGGraph::GetGridGenerationRadiusFromGrid(uint32 Grid) const
```

AST · строки 1944–1948

```
1946 Объявляет — const EPCGHiGenGrid UnscaledGrid = PCGHiGenGrid::ScaledGridSizeToGrid(Grid, GetGridSizeMultiplier());
1947 Возвращает GenerationRadii.GetGenerationRadiusFromGrid(UnscaledGrid)
```

<a id="sym-570900"></a>

## UPCGGraph::GetGridCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1950 · function

```
double UPCGGraph::GetGridCleanupRadiusFromGrid(uint32 Grid) const
```

AST · строки 1950–1954

```
1952 Объявляет — const EPCGHiGenGrid UnscaledGrid = PCGHiGenGrid::ScaledGridSizeToGrid(Grid, GetGridSizeMultiplier());
1953 Возвращает GenerationRadii.GetCleanupRadiusFromGrid(UnscaledGrid)
```

<a id="sym-570901"></a>

## UPCGGraph::UseActorComponentlessGeneration

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1956 · function

```
bool UPCGGraph::UseActorComponentlessGeneration() const
```

AST · строки 1956–1959

```
1958 Возвращает bUseActorComponentlessGeneration && PCGGraph::CVarEnableActorComponentlessGeneration.GetValueOnAnyThread()
```

<a id="sym-570902"></a>

## UPCGGraph::DisableNotificationsForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1962 · function

```
void UPCGGraph::DisableNotificationsForEditor()
```

AST · строки 1962–1966

```
1964 Вызывает check(GraphChangeNotificationsDisableCounter >= 0)
1965 Операция — ++GraphChangeNotificationsDisableCounter
```

<a id="sym-570903"></a>

## UPCGGraph::EnableNotificationsForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1968 · function

```
void UPCGGraph::EnableNotificationsForEditor()
```

AST · строки 1968–1979

```
1970 Вызывает check(GraphChangeNotificationsDisableCounter > 0)
1971 Операция — --GraphChangeNotificationsDisableCounter
1973 Если (GraphChangeNotificationsDisableCounter == 0 && bDelayedChangeNotification)
1975   Вызывает NotifyGraphChanged(DelayedChangeType)
1976   Записывает в bDelayedChangeNotification значение false
1977   Записывает в DelayedChangeType значение EPCGChangeType::None
```

<a id="sym-570904"></a>

## UPCGGraph::ToggleUserPausedNotificationsForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1981 · function

```
void UPCGGraph::ToggleUserPausedNotificationsForEditor()
```

AST · строки 1981–1993

```
1983 Если (bUserPausedNotificationsInGraphEditor)
1985   Вызывает EnableNotificationsForEditor()
1987 Иначе
1989   Вызывает DisableNotificationsForEditor()
1992 Записывает в bUserPausedNotificationsInGraphEditor значение !bUserPausedNotificationsInGraphEditor
```

<a id="sym-570905"></a>

## UPCGGraph::SetExtraEditorNodes

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 1995 · function

```
void UPCGGraph::SetExtraEditorNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

AST · строки 1995–2003

```
1997 Вызывает ExtraEditorNodes.Empty()
1999 Перебор — for (const UObject* Node : InNodes)
2001   Вызывает ExtraEditorNodes.Add(DuplicateObject(Node, this))
```

<a id="sym-570906"></a>

## UPCGGraph::RemoveCommentNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2005 · function

```
void UPCGGraph::RemoveCommentNode(const FGuid & InNodeGUID)
```

AST · строки 2005–2008

```
2007 Вызывает CommentNodes.RemoveAll([InNodeGUID](const FPCGGraphCommentNodeData& NodeData) { return InNodeGUID == NodeData.GUID; })
```

<a id="sym-570907"></a>

## UPCGGraph::RemoveCommentNode::__anon6727194f1002

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2007 · function

```
UPCGGraph::RemoveCommentNode::__anon6727194f1002(const FPCGGraphCommentNodeData& NodeData)
```

Лямбда AST · строки 2007–2007

```
2007 Захват лямбды — [InNodeGUID]
2007 Возвращает InNodeGUID == NodeData.GUID
```

<a id="sym-570908"></a>

## UPCGGraph::RemoveExtraEditorNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2010 · function

```
void UPCGGraph::RemoveExtraEditorNode(const UObject * InNode)
```

AST · строки 2010–2013

```
2012 Вызывает ExtraEditorNodes.Remove(const_cast<UObject*>(InNode))
```

<a id="sym-570909"></a>

## UPCGGraph::EnableInspection

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2015 · function

```
void UPCGGraph::EnableInspection(const FPCGStack & InInspectedStack)
```

AST · строки 2015–2020

```
2017 Объявляет — PCG::TUniqueScopeLock WriteLock(InspectionStateLock);
2018 Записывает в bIsInspecting значение true
2019 Записывает в InspectedStack значение InInspectedStack
```

<a id="sym-570910"></a>

## UPCGGraph::DisableInspection

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2022 · function

```
void UPCGGraph::DisableInspection()
```

AST · строки 2022–2027

```
2024 Объявляет — PCG::TUniqueScopeLock WriteLock(InspectionStateLock);
2025 Записывает в bIsInspecting значение false
2026 Записывает в InspectedStack значение FPCGStack()
```

<a id="sym-570911"></a>

## UPCGGraph::GetInspectedStack

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2029 · function

```
FPCGStack UPCGGraph::GetInspectedStack() const
```

AST · строки 2029–2033

```
2031 Объявляет — PCG::TSharedScopeLock ReadLock(InspectionStateLock);
2032 Возвращает InspectedStack
```

<a id="sym-570912"></a>

## UPCGGraph::IsSameInspectedStack

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2035 · function

```
bool UPCGGraph::IsSameInspectedStack(const FPCGStack & InOtherStack) const
```

AST · строки 2035–2039

```
2037 Объявляет — PCG::TSharedScopeLock ReadLock(InspectionStateLock);
2038 Возвращает bIsInspecting && InspectedStack == InOtherStack
```

<a id="sym-570913"></a>

## UPCGGraph::PrimeGraphCompilationCache

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2041 · function

```
bool UPCGGraph::PrimeGraphCompilationCache()
```

AST · строки 2041–2057

```
2043 Объявляет — UPCGSubsystem* Subsystem = UPCGSubsystem::GetActiveEditorInstance();
2044 Объявляет — FPCGGraphCompiler* GraphCompiler = Subsystem ? Subsystem->GetGraphCompiler() : nullptr;
2046 Если (!GraphCompiler)
2048   Возвращает false
2051 Объявляет — FPCGStackContext StackContext;
2052 Вызывает GraphCompiler->GetCompiledTasks(this, PCGHiGenGrid::UninitializedGridSize(), StackContext, /*bIsTopGraph=*/true)
2054 Вызывает UE_LOGF(LogPCG, Verbose, "UPCGGraph::PrimeGraphCompilationCache '%ls' %u", *this->GetName(), PCGHiGenGrid::UninitializedGridSize())
2056 Возвращает true
```

<a id="sym-570914"></a>

## UPCGGraph::Recompile

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2059 · function

```
bool UPCGGraph::Recompile()
```

AST · строки 2059–2074

```
2061 Объявляет — UPCGSubsystem* Subsystem = UPCGSubsystem::GetActiveEditorInstance();
2062 Объявляет — FPCGGraphCompiler* GraphCompiler = Subsystem ? Subsystem->GetGraphCompiler() : nullptr;
2064 Если (!GraphCompiler)
2066   Возвращает true
2069 Объявляет — const bool bChanged = GraphCompiler->Recompile(this, PCGHiGenGrid::UninitializedGridSize(), /*bIsTopGraph=*/true);
2071 Вызывает UE_LOGF(LogPCG, Verbose, "UPCGGraph::Recompile '%ls' grid: %u changed: %d", *this->GetName(), PCGHiGenGrid::UninitializedGridSize(), bChanged ? 1 : 0)
2073 Возвращает bChanged
```

<a id="sym-570915"></a>

## UPCGGraph::OnPCGQualityLevelChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2076 · function

```
void UPCGGraph::OnPCGQualityLevelChanged()
```

AST · строки 2076–2095

```
2081 Перебор — for (UPCGNode* Node : Nodes)
2083   Если (!Node)
2085     Переходит к следующей итерации — continue;
2088   Объявляет — const UPCGSettings* Settings = Node->GetSettings();
2090   Если (Settings && (Settings->IsA<UPCGQualityBranchSettings>() || Settings->IsA<UPCGQualitySelectSettings>()))
2092     Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic)
```

<a id="sym-570916"></a>

## UPCGGraph::GetChangeTrackingIgnoredClasses

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2097 · function

```
const TArray<TSubclassOf<UObject>> & UPCGGraph::GetChangeTrackingIgnoredClasses() const
```

Границы Ctags · строки 2097–2105

```
2099 Если (UPCGGraph* EmbeddedParentGraph = GetEmbeddedParentGraph())
2101   Возвращает EmbeddedParentGraph->GetChangeTrackingIgnoredClasses()
2104 Возвращает ChangeTrackingIgnoredClasses
```

<a id="sym-570917"></a>

## UPCGGraph::GetTrackedSelectionKeysToSettings

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2107 · function

```
FPCGSelectionKeyToSettingsMap UPCGGraph::GetTrackedSelectionKeysToSettings() const
```

AST · строки 2107–2114

```
2109 Объявляет — FPCGSelectionKeyToSettingsMap TagsToSettings;
2110 Объявляет — TArray<TObjectPtr<const UPCGGraph>> VisitedGraphs;
2112 Вызывает GetTrackedSelectionKeysToSettings(TagsToSettings, VisitedGraphs)
2113 Возвращает TagsToSettings
```

<a id="sym-570918"></a>

## UPCGGraph::GetTrackedSelectionKeysToSettings

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2116 · function

```
void UPCGGraph::GetTrackedSelectionKeysToSettings(FPCGSelectionKeyToSettingsMap & OutTagsToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 2116–2151

```
2118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGGraph::GetTrackedSelectionKeysToSettings)
2120 Если (OutVisitedGraphs.Contains(this))
2122   Завершает вызов без значения
2125 Вызывает OutVisitedGraphs.Emplace(this)
2127 Перебор — for (const UPCGNode* Node : Nodes)
2129   Объявляет — const UPCGSettings* Settings = Node ? Node->GetSettings() : nullptr;
2131   Если (Settings && Settings->bEnabled)
2133     Вызывает Settings->GetStaticTrackedKeys(OutTagsToSettings, OutVisitedGraphs)
2139 Перебор — for (auto& It : OutTagsToSettings)
2141   Объявляет — const FPCGSelectionKey& Key = It.Key;
2142   Объявляет — TArray<FPCGSettingsAndCulling>& SettingsAndCullingArray = It.Value;
2143   Если (Key.ActorFilter == EPCGActorFilter::Self || Key.ActorFilter == EPCGActorFilter::Original)
2145     Перебор — for (FPCGSettingsAndCulling& SettingsAndCullingPair : SettingsAndCullingArray)
2147       Записывает в SettingsAndCullingPair.Value значение false
```

<a id="sym-570919"></a>

## UPCGGraph::UpdateTrackedSelectionKeys

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2153 · function

```
bool UPCGGraph::UpdateTrackedSelectionKeys(FPCGSelectionKeyToSettingsMap & InExistingKeys,FPCGSelectionKeyToSettingsMap & InOutUpdatedKeys,TArray<FPCGSelectionKey> * OptionalChangedKeys) const
```

AST · строки 2153–2197

```
2155 Объявляет — int32 FoundKeys = 0;
2157 Вызывает InOutUpdatedKeys.Append(GetTrackedSelectionKeysToSettings())
2163 Перебор — for (const TPair<FPCGSelectionKey, TArray<FPCGSettingsAndCulling>>& It : InOutUpdatedKeys)
2165   Объявляет — const FPCGSelectionKey& Key = It.Key;
2168   Объявляет — const bool bShouldCull = PCGSettings::IsKeyCulled(It.Value);
2169   Объявляет — const TArray<FPCGSettingsAndCulling>* OldSettingsAndCulling = InExistingKeys.Find(It.Key);
2170   Объявляет — const bool OldCulling = OldSettingsAndCulling && PCGSettings::IsKeyCulled(*OldSettingsAndCulling);
2171   Объявляет — const bool bNewKeyOrCullChanged = !OldSettingsAndCulling || (OldCulling != bShouldCull);
2173   Вызывает InExistingKeys.Remove(Key)
2175   Если (!bNewKeyOrCullChanged)
2177     Операция — ++FoundKeys
2179   Иначе
2179     Если (OptionalChangedKeys)
2181       Вызывает OptionalChangedKeys->Add(Key)
2186 Если (OptionalChangedKeys)
2188   Вызывает OptionalChangedKeys->Reserve(OptionalChangedKeys->Num() + InExistingKeys.Num())
2190   Перебор — for (const TPair<FPCGSelectionKey, TArray<FPCGSettingsAndCulling>>& It : InExistingKeys)
2192     Вызывает OptionalChangedKeys->Add(It.Key)
2196 Возвращает InOutUpdatedKeys.Num() != FoundKeys || !InExistingKeys.IsEmpty()
```

<a id="sym-570920"></a>

## UPCGGraph::NotifyGraphStructureChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2199 · function

```
void UPCGGraph::NotifyGraphStructureChanged(EPCGChangeType ChangeType,bool bForce)
```

AST · строки 2199–2223

```
2201 Объявляет — bool bExecutionAffected = true;
2203 Если (PCGGraph::CVarRecompileGraphOnChange.GetValueOnAnyThread())
2207   Если (!bForce && !(ChangeType & EPCGChangeType::Settings))
2209     Записывает в bExecutionAffected значение Recompile()
2212   Если (!bExecutionAffected)
2215     Обновляет ChangeType операцией &= с ~(EPCGChangeType::Structural | EPCGChangeType::GenerationGrid | EPCGChangeType::Node | EPCGChangeType::Edge)
2218     Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
2222 Вызывает NotifyGraphChanged(ChangeType)
```

<a id="sym-570921"></a>

## UPCGGraph::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2225 · function

```
void UPCGGraph::NotifyGraphChanged(EPCGChangeType ChangeType)
```

AST · строки 2225–2295

```
2227 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGGraph::NotifyGraphChanged)
2229 Объявляет — const bool bNonCosmeticChange = (ChangeType & ~(EPCGChangeType::Cosmetic | EPCGChangeType::GraphCustomization)) != EPCGChangeType::None;
2231 Если (bNonCosmeticChange)
2235   Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToGridSizeLock);
2236   Вызывает NodeToGridSize.Reset()
2237   Вызывает NodeToAllGridSizes.Reset()
2241   Объявляет — PCG::TScopeLock Lock(CachedGridInfoLock);
2242   Вызывает CachedGridInfo.Reset()
2243   Вызывает ChildGridSizeToParentGridSizes.Reset()
2247   Вызывает check(IsInGameThread())
2248   Вызывает AvailableComputeGraphInstances.Empty(AvailableComputeGraphInstances.Num())
2249   Вызывает AllComputeGraphInstances.Empty(AllComputeGraphInstances.Num())
2252 Если (GraphChangeNotificationsDisableCounter > 0)
2254   Записывает в bDelayedChangeNotification значение true
2255   Обновляет DelayedChangeType операцией |= с ChangeType
2256   Завершает вызов без значения
2260 Если (bIsNotifying)
2262   Завершает вызов без значения
2265 Записывает в bIsNotifying значение true
2268 Объявляет — const bool bNotifySubsystem = ((ChangeType & (EPCGChangeType::Structural | EPCGChangeType::Edge)) != EPCGChangeType::None);
2269 Если (bNotifySubsystem)
2271   Вызывает FPCGModule::GetPCGModuleChecked().NotifyGraphChanged(this, ChangeType)
2274 Если (bNonCosmeticChange)
2278   Объявляет — const UObject* Outer = GetOuter();
2279   Если (!Outer || !(Outer->IsA<UPCGComponent>() || Outer->IsA<UPCGSubgraphSettings>()))
2281     Объявляет — FPropertyChangedEvent EmptyEvent{ nullptr };
2282     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, EmptyEvent)
2287 Если (UPCGGraph* Parent = GetEmbeddedParentGraph())
2289   Вызывает Parent->NotifyGraphChanged(ChangeType)
2292 Вызывает OnGraphChangedDelegate.Broadcast(this, ChangeType)
2294 Записывает в bIsNotifying значение false
```

<a id="sym-570922"></a>

## UPCGGraph::NotifyGraphParametersChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2297 · function

```
void UPCGGraph::NotifyGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 2297–2309

```
2299 Если (bIsNotifying)
2301   Завершает вызов без значения
2304 Записывает в bIsNotifying значение true
2305 Вызывает OnGraphParametersChangedDelegate.Broadcast(this, InChangeType, InChangedPropertyName)
2306 Записывает в bIsNotifying значение false
2308 Вызывает NotifyGraphChanged(GetChangeTypeForGraphParameterChange(InChangeType, InChangedPropertyName))
```

<a id="sym-570923"></a>

## UPCGGraph::OnNodeChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2311 · function

```
void UPCGGraph::OnNodeChanged(UPCGNode * InNode,EPCGChangeType ChangeType)
```

AST · строки 2311–2333

```
2313 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGGraph::OnNodeChanged)
2315 Если (!!(ChangeType & EPCGChangeType::Structural))
2318   Если (Cast<UPCGHiGenGridSizeSettings>(InNode->GetSettings()))
2320     Обновляет ChangeType операцией |= с EPCGChangeType::GenerationGrid
2322     Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToGridSizeLock);
2323     Вызывает NodeToGridSize.Reset()
2324     Вызывает NodeToAllGridSizes.Reset()
2325     Вызывает ChildGridSizeToParentGridSizes.Reset()
2329 Если ((ChangeType & ~EPCGChangeType::Cosmetic) != EPCGChangeType::None)
2331   Вызывает NotifyGraphStructureChanged(ChangeType)
```

<a id="sym-570924"></a>

## UPCGGraph::OnUserParameterHierarchyModified

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2335 · function

```
void UPCGGraph::OnUserParameterHierarchyModified()
```

AST · строки 2335–2338

```
2337 Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::CategoryChanged, GET_MEMBER_NAME_CHECKED(UPCGGraph, UserParameters))
```

<a id="sym-570925"></a>

## UPCGGraph::PreEditChange

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2340 · function

```
void UPCGGraph::PreEditChange(FProperty * InProperty)
```

AST · строки 2340–2354

```
2342 Вызывает Super::PreEditChange(InProperty)
2344 Если (!InProperty)
2346   Завершает вызов без значения
2349 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraph, UserParameters))
2352   Записывает в PreviousPropertyBag значение UserParameters.GetPropertyBagStruct()
```

<a id="sym-570926"></a>

## UPCGGraph::PostEditChangeChainProperty

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2356 · function

```
void UPCGGraph::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 2356–2491

```
2358 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
2360 Если (!PropertyChangedEvent.Property)
2362   Завершает вызов без значения
2365 Объявляет — const FProperty* EditedProperty = PropertyChangedEvent.Property;
2366 Объявляет — const FName EditedPropertyName = EditedProperty->GetFName();
2368 Объявляет — const FEditPropertyChain::TDoubleLinkedListNode* HeadPropertyNode = PropertyChangedEvent.PropertyChain.GetHead();
2369 Объявляет — const FProperty* HeadProperty = HeadPropertyNode ? HeadPropertyNode->GetValue() : nullptr;
2371 Если (!HeadProperty)
2373   Завершает вызов без значения
2376 Объявляет — const FName HeadPropertyName = HeadProperty->GetFName();
2378 Объявляет — bool bHiGenSettingsChanged = false;
2380 Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, bLandscapeUsesMetadata) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, bHasDefaultConstructedInputs))
2383   Вызывает NotifyGraphChanged(EPCGChangeType::Input)
2385 Иначе
2385   Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, UserParameters))
2388     Если (EditedProperty != HeadProperty)
2390       Вызывает VerifyAndUpdateIfGraphParameterValueChanged(PropertyChangedEvent)
2393     Иначе
2395       Объявляет — EPCGGraphParameterEvent ChangeType = EPCGGraphParameterEvent::None;
2396       Объявляет — const int32 NumberOfUserParametersPreEdit = PreviousPropertyBag ? PreviousPropertyBag->GetPropertyDescs().Num() : 0;
2397       Объявляет — const int32 NumberOfUserParametersPostEdit = UserParameters.GetNumPropertiesInBag();
2398       Объявляет — FName ChangedPropertyName = NAME_None;
2400       Если (NumberOfUserParametersPostEdit > NumberOfUserParametersPreEdit)
2402         Записывает в ChangeType значение EPCGGraphParameterEvent::Added
2404       Иначе
2404         Если (NumberOfUserParametersPostEdit < NumberOfUserParametersPreEdit)
2407           Записывает в ChangeType значение EPCGGraphParameterEvent::RemovedUnused
2409         Иначе
2409           Если (PreviousPropertyBag)
2411             Цикл — for (int32 i = 0; i < NumberOfUserParametersPostEdit; ++i)
2413               Объявляет — const FPropertyBagPropertyDesc& PreDesc = PreviousPropertyBag->GetPropertyDescs()[i];
2414               Объявляет — const FPropertyBagPropertyDesc& PostDesc = UserParameters.GetPropertyBagStruct()->GetPropertyDescs()[i];
2417               Если (PreDesc.ID != PostDesc.ID)
2419                 Записывает в ChangeType значение EPCGGraphParameterEvent::PropertyMoved
2420                 Выходит из ближайшего цикла или switch — break;
2423               Иначе
2423                 Если (PreDesc.Name != PostDesc.Name)
2425                   Записывает в ChangeType значение EPCGGraphParameterEvent::PropertyRenamed
2426                   Записывает в ChangedPropertyName значение PostDesc.Name
2427                   Выходит из ближайшего цикла или switch — break;
2430                 Иначе
2430                   Если (!PostDesc.CompatibleType(PreDesc))
2432                     Записывает в ChangeType значение EPCGGraphParameterEvent::PropertyTypeModified
2433                     Записывает в ChangedPropertyName значение PostDesc.Name
2434                     Выходит из ближайшего цикла или switch — break;
2437               Если (PreDesc.MetaData != PostDesc.MetaData)
2439                 Записывает в ChangeType значение EPCGGraphParameterEvent::MetadataModified
2440                 Записывает в ChangedPropertyName значение PostDesc.Name
2441                 Выходит из ближайшего цикла или switch — break;
2446       Если (ChangeType != EPCGGraphParameterEvent::None)
2448         Вызывает OnGraphParametersChanged(ChangeType, ChangedPropertyName)
2452   Иначе
2452     Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, HiGenGridSize) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, bUseHierarchicalGeneration) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, bUse2DGrid) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, bUseActorComponentlessGeneration))
2457       Записывает в bHiGenSettingsChanged значение true
2459     Иначе
2459       Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, HiGenGridSizeMultiplier))
2461         Записывает в HiGenGridSizeMultiplier значение PCGHiGenGrid::SanitizeGridSizeMultiplier(HiGenGridSizeMultiplier)
2463         Записывает в bHiGenSettingsChanged значение true
2465       Иначе
2465         Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, Title) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bOverrideTitle) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, Color) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bOverrideColor) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, GraphUsageContext) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, Category) || HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, Description))
2473           Вызывает NotifyGraphChanged(EPCGChangeType::Cosmetic | EPCGChangeType::GraphCustomization)
2475         Иначе
2475           Если (HeadPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraph, GenerationRadii))
2477             Вызывает GenerationRadii.ComputeHash()
2479           Иначе
2479             Если (VerifyIfGraphCustomizationChanged(PropertyChangedEvent))
2481               Вызывает NotifyGraphChanged(EPCGChangeType::GraphCustomization)
2484 Если (bHiGenSettingsChanged)
2487   Вызывает NotifyGraphChanged(EPCGChangeType::Structural | EPCGChangeType::GenerationGrid)
2490 Записывает в PreviousPropertyBag значение nullptr
```

<a id="sym-570927"></a>

## UPCGGraph::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2493 · function

```
void UPCGGraph::PostEditUndo()
```

AST · строки 2493–2500

```
2496 Если (UserParameters.GetNumPropertiesInBag() > 0)
2498   Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::UndoRedo, NAME_None)
```

<a id="sym-570928"></a>

## UPCGGraph::AddNewEmbeddedSubgraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2502 · function

```
UPCGGraph * UPCGGraph::AddNewEmbeddedSubgraph()
```

AST · строки 2502–2513

```
2504 Вызывает check(SupportsEmbeddedSubgraphs())
2506 Вызывает Modify()
2507 Объявляет — UPCGGraph* EmbeddedSubgraph = NewObject<UPCGGraph>(this, GetEmbeddedSubgraphClass(), NAME_None, RF_Transactional);
2508 Записывает в EmbeddedSubgraph->bOverrideTitle значение true
2509 Записывает в EmbeddedSubgraph->Title значение FText::FromName(EmbeddedSubgraph->GetFName())
2510 Вызывает EmbeddedSubgraphs.Add(EmbeddedSubgraph)
2511 Вызывает NotifyGraphChanged(EPCGChangeType::Structural | EPCGChangeType::GraphCustomization)
2512 Возвращает EmbeddedSubgraph
```

<a id="sym-570929"></a>

## UPCGGraph::DeleteEmbeddedSubgraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2515 · function

```
void UPCGGraph::DeleteEmbeddedSubgraph(UPCGGraph * InEmbeddedSubgraph)
```

AST · строки 2515–2529

```
2517 Вызывает check(SupportsEmbeddedSubgraphs())
2519 Если (int32 Index = EmbeddedSubgraphs.Find(InEmbeddedSubgraph); Index != INDEX_NONE)
2521   Вызывает Modify()
2522   Вызывает EmbeddedSubgraphs.RemoveAt(Index)
2524   Вызывает InEmbeddedSubgraph->Modify()
2525   Вызывает InEmbeddedSubgraph->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2526   Вызывает InEmbeddedSubgraph->MarkAsGarbage()
2527   Вызывает NotifyGraphChanged(EPCGChangeType::Structural | EPCGChangeType::GraphCustomization)
```

<a id="sym-570930"></a>

## UPCGGraph::FixInvalidEdges

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2531 · function

```
void UPCGGraph::FixInvalidEdges()
```

AST · строки 2531–2573

```
2533 Объявляет — auto ValidatePins = [this](const TArray<TObjectPtr<UPCGPin>>& Pins, bool bPinsAreInputs) { for (UPCGPin* Pin : Pins) { if (!Pin) { continue; } for (int32 i = Pin->Edges.Num() - 1; i >= 0; --i) { UPCGPin* OtherPin = Pin->Edges[i] ? (bPinsAreInputs ? Pin->Edges[i]->InputPin : Pin->Edges[i]->OutputPin) : nullptr; UPCGNode* ConnectedNode = OtherPin ? OtherPin->Node.Get() : nullptr; // Remove trivially invalid edges. if (!ensure(OtherPin && OtherPin->Node)) { UE_LOGF(LogPCG, Error, "Removed edge to a missing pin or pin that has no node, from graph '%ls'.", *GetFName().ToString()); Pin->Edges.RemoveAt(i); } else if (!ConnectedNode || (GetInputNode() != ConnectedNode && GetOutputNode() != ConnectedNode && !Nodes.Contains(ConnectedNode))) { // Remove edges to nodes that are not present in the graph. UE_LOGF(LogPCG, Error, "Removed edge to a node '%ls' that is not registered in graph '%ls'.", ConnectedNode ? *ConnectedNode->GetFName().ToString() : TEXT("NULL"), *GetFName().ToString()); Pin->Edges.RemoveAt(i); } } } };
2567 Вызывает ForEachNode([&ValidatePins](UPCGNode* InNode) { ValidatePins(InNode->GetInputPins(), /*bPinsAreInputs=*/true); ValidatePins(InNode->GetOutputPins(), /*bPinsAreInputs=*/false); return true; })
```

<a id="sym-570931"></a>

## UPCGGraph::FixInvalidEdges::__anon6727194f1102

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2534 · function

```
UPCGGraph::FixInvalidEdges::__anon6727194f1102(const TArray<TObjectPtr<UPCGPin>>& Pins, bool bPinsAreInputs)
```

Лямбда AST · строки 2534–2565

```
2533 Захват лямбды — [this]
2535 Перебор — for (UPCGPin* Pin : Pins)
2537   Если (!Pin)
2539     Переходит к следующей итерации — continue;
2542   Цикл — for (int32 i = Pin->Edges.Num() - 1; i >= 0; --i)
2544     Объявляет — UPCGPin* OtherPin = Pin->Edges[i] ? (bPinsAreInputs ? Pin->Edges[i]->InputPin : Pin->Edges[i]->OutputPin) : nullptr;
2545     Объявляет — UPCGNode* ConnectedNode = OtherPin ? OtherPin->Node.Get() : nullptr;
2548     Если (!ensure(OtherPin && OtherPin->Node))
2550       Вызывает UE_LOGF(LogPCG, Error, "Removed edge to a missing pin or pin that has no node, from graph '%ls'.", *GetFName().ToString())
2552       Вызывает Pin->Edges.RemoveAt(i)
2554     Иначе
2554       Если (!ConnectedNode || (GetInputNode() != ConnectedNode && GetOutputNode() != ConnectedNode && !Nodes.Contains(ConnectedNode)))
2557         Вызывает UE_LOGF(LogPCG, Error, "Removed edge to a node '%ls' that is not registered in graph '%ls'.", ConnectedNode ? *ConnectedNode->GetFName().ToString() : TEXT("NULL"), *GetFName().ToString())
2561         Вызывает Pin->Edges.RemoveAt(i)
```

<a id="sym-570932"></a>

## UPCGGraph::FixInvalidEdges::__anon6727194f1202

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2568 · function

```
UPCGGraph::FixInvalidEdges::__anon6727194f1202(UPCGNode* InNode)
```

Лямбда AST · строки 2568–2572

```
2567 Захват лямбды — [&ValidatePins]
2569 Вызывает ValidatePins(InNode->GetInputPins(), /*bPinsAreInputs=*/true)
2570 Вызывает ValidatePins(InNode->GetOutputPins(), /*bPinsAreInputs=*/false)
2571 Возвращает true
```

<a id="sym-570933"></a>

## UPCGGraph::UserParametersCanRemoveProperty

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2575 · function

```
bool UPCGGraph::UserParametersCanRemoveProperty(FGuid InPropertyID,FName InPropertyName)
```

AST · строки 2575–2604

```
2578 Перебор — for (const UPCGNode* Node : Nodes)
2580   Если (!Node)
2582     Переходит к следующей итерации — continue;
2585   Если (const UPCGUserParameterGetSettings* Settings = Cast<UPCGUserParameterGetSettings>(Node->GetSettings()))
2587     Если (Settings->PropertyGuid == InPropertyID)
2590       Объявляет — FText RemoveCheckMessage = FText::Format(LOCTEXT("UserParametersRemoveCheck", "Property {0} is in use in the graph. Are you sure you want to remove it?"), FText::FromName(InPropertyName));
2591       Объявляет — FSuppressableWarningDialog::FSetupInfo Info(RemoveCheckMessage, LOCTEXT("UserParametersRemoveCheck_Message", "Remove property"), "UserParametersRemove");
2592       Записывает в Info.ConfirmText значение FCoreTexts::Get().Yes
2593       Записывает в Info.CancelText значение FCoreTexts::Get().No
2594       Объявляет — FSuppressableWarningDialog AddLevelWarning(Info);
2595       Если (AddLevelWarning.ShowModal() == FSuppressableWarningDialog::Cancel)
2597         Возвращает false
2603 Возвращает true
```

<a id="sym-570934"></a>

## UPCGGraph::UserParametersIsPinTypeAccepted

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2606 · function

```
bool UPCGGraph::UserParametersIsPinTypeAccepted(FEdGraphPinType InPinType,bool bIsChild)
```

AST · строки 2606–2610

```
2609 Возвращает InPinType.PinCategory != TEXT("text") && InPinType.PinCategory != TEXT("interface")
```

<a id="sym-570935"></a>

## UPCGGraph::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2613 · function

```
void UPCGGraph::OnGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 2613–2676

```
2615 Если (InChangeType == EPCGGraphParameterEvent::RemovedUsed || InChangeType == EPCGGraphParameterEvent::RemovedUnused || InChangeType == EPCGGraphParameterEvent::PropertyRenamed || InChangeType == EPCGGraphParameterEvent::PropertyTypeModified)
2621   Объявляет — TArray<UPCGNode*> NodesToRemove;
2623   Перебор — for (UPCGNode* Node : Nodes)
2625     Если (!Node)
2627       Переходит к следующей итерации — continue;
2630     Если (UPCGUserParameterGetSettings* Settings = Cast<UPCGUserParameterGetSettings>(Node->GetSettings()))
2632       Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = UserParameters.FindPropertyDescByID(Settings->PropertyGuid);
2633       Если (!PropertyDesc)
2635         Вызывает NodesToRemove.Add(Node)
2637       Иначе
2637         Если (Settings->PropertyName != PropertyDesc->Name)
2639           Объявляет — const FName OldName = Settings->PropertyName;
2640           Вызывает Settings->UpdatePropertyName(PropertyDesc->Name)
2641           Записывает в Node->NodeTitle значение PropertyDesc->Name
2643           Вызывает Node->RenameOutputPin(OldName, PropertyDesc->Name)
2646       Если (InChangeType == EPCGGraphParameterEvent::PropertyTypeModified)
2649         Ветка препроцессора — #if WITH_EDITOR
2650           Объявляет — EPCGChangeType PinsChange = Node->UpdatePins();
2651           Если (PinsChange != EPCGChangeType::None)
2653             Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, PinsChange)
2655           Ветка препроцессора — #else // WITH_EDITOR
2656             Вызывает Node->UpdatePins()
2662   Если (!NodesToRemove.IsEmpty())
2664     Вызывает Modify()
2666     Перебор — for (UPCGNode* Node : NodesToRemove)
2668       Вызывает RemoveNode(Node)
2673 Ветка препроцессора — #if WITH_EDITOR
2674   Вызывает NotifyGraphParametersChanged(InChangeType, InChangedPropertyName)
```

<a id="sym-570936"></a>

## UPCGGraph::UpdateUserParametersStruct

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2678 · function

```
void UPCGGraph::UpdateUserParametersStruct(TFunctionRef<void (FInstancedPropertyBag &)> Callback)
```

AST · строки 2678–2683

```
2680 Вызывает Callback(UserParameters)
2682 Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::GraphPostLoad, NAME_None)
```

<a id="sym-570937"></a>

## UPCGGraph::GetMutableUserParametersStruct

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2685 · function

```
FInstancedPropertyBag * UPCGGraph::GetMutableUserParametersStruct()
```

Применяет унарный оператор & к UserParameters и возвращает результат.

AST · строки 2685–2688

```
2687 Возвращает &UserParameters
```

<a id="sym-570938"></a>

## UPCGGraph::GetNodeGenerationGridSize

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2690 · function

```
uint32 UPCGGraph::GetNodeGenerationGridSize(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

AST · строки 2690–2704

```
2693 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToGridSizeLock);
2694 Если (const uint32* CachedGridSize = NodeToGridSize.Find(InNode))
2696   Возвращает *CachedGridSize
2701 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToGridSizeLock);
2702 Возвращает CalculateNodeGridSizeRecursive_Unsafe(InNode, InDefaultGridSize)
```

<a id="sym-570939"></a>

## UPCGGraph::AnyPlatformShouldCook

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2706 · function

```
bool UPCGGraph::AnyPlatformShouldCook() const
```

AST · строки 2706–2726

```
2708 Ветка препроцессора — #if WITH_EDITOR || WITH_PREVIEW_PPX_DATA
2709   Если (ShouldCook.Default)
2711     Возвращает true
2714   Перебор — for (const auto& Pair : ShouldCook.PerPlatform)
2716     Если (Pair.Value)
2718       Возвращает true
2722   Возвращает false
2723   Ветка препроцессора — #else
2724     Возвращает ShouldCook.GetValue()
```

<a id="sym-570940"></a>

## UPCGGraph::CalculateNodeGridSizeRecursive_Unsafe

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2728 · function

```
uint32 UPCGGraph::CalculateNodeGridSizeRecursive_Unsafe(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

AST · строки 2728–2771

```
2730 Если (const uint32* CachedGridSize = NodeToGridSize.Find(InNode))
2732   Возвращает *CachedGridSize
2735 Объявляет — uint32 GridSize = InDefaultGridSize;
2737 Объявляет — const UPCGHiGenGridSizeSettings* GridSizeSettings = Cast<UPCGHiGenGridSizeSettings>(InNode->GetSettings());
2738 Если (GridSizeSettings && GridSizeSettings->bEnabled)
2740   Записывает в GridSize значение FMath::Min(GridSize, GridSizeSettings->GetScaledGridSize())
2742 Иначе
2745   Перебор — for (const UPCGPin* Pin : InNode->GetInputPins())
2747     Если (Pin)
2749       Перебор — for (const UPCGEdge* Edge : Pin->Edges)
2751         Объявляет — const UPCGPin* OtherPin = Edge ? Edge->InputPin.Get() : nullptr;
2752         Если (OtherPin && OtherPin->Node.Get())
2754           Объявляет — const uint32 InputGridSize = CalculateNodeGridSizeRecursive_Unsafe(OtherPin->Node, InDefaultGridSize);
2755           Если (PCGHiGenGrid::IsValidGridSize(InputGridSize))
2757             Записывает в GridSize значение FMath::Min(GridSize, InputGridSize)
2765 Если (GridSize != PCGHiGenGrid::UninitializedGridSize())
2767   Вызывает NodeToGridSize.Add(InNode, GridSize)
2770 Возвращает GridSize
```

<a id="sym-570941"></a>

## UPCGGraph::CalculateNodeGridSizesRecursiveNoLock

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2773 · function

```
PCGHiGenGrid::FSizeArray UPCGGraph::CalculateNodeGridSizesRecursiveNoLock(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

AST · строки 2773–2816

```
2775 Если (!InNode)
2777   Возвращает {}
2780 Если (const PCGHiGenGrid::FSizeArray* CachedGridSizes = NodeToAllGridSizes.Find(InNode))
2782   Возвращает *CachedGridSizes
2785 Объявляет — PCGHiGenGrid::FSizeArray AllGridSizes;
2787 Объявляет — const uint32 NodeGridSize = CalculateNodeGridSizeRecursive_Unsafe(InNode, InDefaultGridSize);
2788 Вызывает AllGridSizes.AddUnique(NodeGridSize)
2790 Перебор — for (const UPCGPin* Pin : InNode->GetInputPins())
2792   Если (Pin)
2794     Перебор — for (const UPCGEdge* Edge : Pin->Edges)
2796       Объявляет — const UPCGPin* OtherPin = Edge ? Edge->InputPin.Get() : nullptr;
2797       Если (OtherPin && OtherPin->Node.Get())
2799         Объявляет — PCGHiGenGrid::FSizeArray InputGridSizes = CalculateNodeGridSizesRecursiveNoLock(OtherPin->Node.Get(), InDefaultGridSize);
2801         Перебор — for (uint32 GridSize : InputGridSizes)
2803           Вызывает AllGridSizes.AddUnique(GridSize)
2811 Вызывает AllGridSizes.Sort([](const uint32& A, const uint32& B) { return A > B; })
2813 Вызывает NodeToAllGridSizes.Add(InNode, AllGridSizes)
2815 Возвращает AllGridSizes
```

<a id="sym-570942"></a>

## UPCGGraph::CalculateNodeGridSizesRecursiveNoLock::__anon6727194f1302

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2811 · function

```
UPCGGraph::CalculateNodeGridSizesRecursiveNoLock::__anon6727194f1302(const uint32& A, const uint32& B)
```

Лямбда AST · строки 2811–2811

```
2811 Захват лямбды — []
2811 Возвращает A > B
```

<a id="sym-570943"></a>

## UPCGGraph::AddUserParameters

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2818 · function

```
EPropertyBagAlterationResult UPCGGraph::AddUserParameters(const TArray<FPropertyBagPropertyDesc> & InDescs,const UPCGGraph * InOptionalOriginalGraph)
```

AST · строки 2818–2839

```
2820 Выбор ветви — switch (const EPropertyBagAlterationResult Result = UserParameters.AddProperties(InDescs))
2822   Ветка EPropertyBagAlterationResult::Success
2823     Выходит из ближайшего цикла или switch — break;
2824   Ветка default
2825     Возвращает Result
2828 Если (InOptionalOriginalGraph)
2830   Если (const FInstancedPropertyBag* OriginalPropertyBag = InOptionalOriginalGraph->GetUserParametersStruct())
2832     Вызывает UserParameters.CopyMatchingValuesByID(*OriginalPropertyBag)
2836 Вызывает OnGraphParametersChanged(EPCGGraphParameterEvent::MultiplePropertiesAdded, NAME_None)
2838 Возвращает EPropertyBagAlterationResult::Success
```

<a id="sym-570944"></a>

## UPCGGraph::SetHiddenFlagInputNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2842 · function

```
void UPCGGraph::SetHiddenFlagInputNode(bool bHidden)
```

AST · строки 2842–2849

```
2844 Если (InputNode && InputNode->bHidden != bHidden)
2846   Вызывает InputNode->Modify()
2847   Записывает в InputNode->bHidden значение bHidden
```

<a id="sym-570945"></a>

## UPCGGraph::SetHiddenFlagOutputNode

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2851 · function

```
void UPCGGraph::SetHiddenFlagOutputNode(bool bHidden)
```

AST · строки 2851–2858

```
2853 Если (OutputNode && OutputNode->bHidden != bHidden)
2855   Вызывает OutputNode->Modify()
2856   Записывает в OutputNode->bHidden значение bHidden
```

<a id="sym-570946"></a>

## UPCGGraphInstance::PostLoad

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2865 · function

```
void UPCGGraphInstance::PostLoad()
```

AST · строки 2865–2879

```
2867 Вызывает Super::PostLoad()
2869 Если (Graph)
2871   Вызывает Graph->ConditionalPostLoad()
2874 Вызывает RefreshParameters(EPCGGraphParameterEvent::GraphPostLoad)
2876 Ветка препроцессора — #if WITH_EDITOR
2877   Вызывает SetupCallbacks()
```

<a id="sym-570947"></a>

## UPCGGraphInstance::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2881 · function

```
bool UPCGGraphInstance::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

AST · строки 2881–2890

```
2883 Если (!Super::NeedsLoadForTargetPlatform(TargetPlatform))
2885   Возвращает false
2888 Объявляет — const UPCGGraph* PCGGraph = GetGraph();
2889 Возвращает !PCGGraph || PCGGraph->NeedsLoadForTargetPlatform(TargetPlatform)
```

<a id="sym-570948"></a>

## UPCGGraphInstance::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2892 · function

```
void UPCGGraphInstance::BeginDestroy()
```

AST · строки 2892–2899

```
2894 Ветка препроцессора — #if WITH_EDITOR
2895   Вызывает TeardownCallbacks()
2898 Вызывает Super::BeginDestroy()
```

<a id="sym-570949"></a>

## UPCGGraphInstance::PostDuplicate

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2901 · function

```
void UPCGGraphInstance::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 2901–2908

```
2903 Вызывает Super::PostDuplicate(bDuplicateForPIE)
2905 Ветка препроцессора — #if WITH_EDITOR
2906   Вызывает SetupCallbacks()
```

<a id="sym-570950"></a>

## UPCGGraphInstance::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2910 · function

```
void UPCGGraphInstance::PostEditImport()
```

AST · строки 2910–2917

```
2912 Вызывает Super::PostEditImport()
2914 Ветка препроцессора — #if WITH_EDITOR
2915   Вызывает SetupCallbacks()
```

<a id="sym-570951"></a>

## UPCGGraphInstance::PreEditChange

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2920 · function

```
void UPCGGraphInstance::PreEditChange(FProperty * InProperty)
```

AST · строки 2920–2935

```
2922 Вызывает Super::PreEditChange(InProperty)
2924 Если (!InProperty)
2926   Завершает вызов без значения
2930 Если (InProperty->GetOwnerClass() == UPCGGraphInstance::StaticClass() && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph))
2932   Записывает в PreGraphCache значение Graph
2933   Вызывает TeardownCallbacks()
```

<a id="sym-570952"></a>

## UPCGGraphInstance::PostEditChangeChainProperty

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2937 · function

```
void UPCGGraphInstance::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 2937–2988

```
2939 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
2941 Если (!PropertyChangedEvent.Property)
2943   Завершает вызов без значения
2946 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
2949 Если (PropertyChangedEvent.Property->GetOwnerClass() == UPCGGraphInstance::StaticClass() && PropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph))
2952   Если (Graph && !CanGraphInterfaceBeSet(Graph))
2954     Вызывает UE_LOGF(LogPCG, Error, "Attempting to assign %ls would cause infinite recursion in the graph instance hierarchy, this is not allowed.", *Graph->GetPathName())
2955     Записывает в Graph значение PreGraphCache.Get()
2958   Вызывает SetupCallbacks()
2961   Если (Graph != PreGraphCache || (!Graph && !PreGraphCache.IsExplicitlyNull()))
2963     Вызывает OnGraphParametersChanged(Graph, EPCGGraphParameterEvent::GraphChanged, NAME_None)
2967   Записывает в PreGraphCache значение nullptr
2969 Иначе
2969   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FPCGOverrideInstancedPropertyBag, PropertiesIDsOverridden))
2973     Вызывает OnGraphParametersChanged(Graph, EPCGGraphParameterEvent::UndoRedo, NAME_None)
2975   Иначе
2975     Если (VerifyIfGraphCustomizationChanged(PropertyChangedEvent))
2977       Вызывает OnGraphChangedDelegate.Broadcast(this, EPCGChangeType::GraphCustomization)
2979     Иначе
2979       Если (VerifyAndUpdateIfGraphParameterValueChanged(PropertyChangedEvent))
2983       Иначе
2986         Вызывает OnGraphChangedDelegate.Broadcast(this, EPCGChangeType::Cosmetic)
```

<a id="sym-570953"></a>

## UPCGGraphInstance::PreEditUndo

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2990 · function

```
void UPCGGraphInstance::PreEditUndo()
```

AST · строки 2990–2997

```
2992 Вызывает Super::PreEditUndo()
2994 Вызывает TeardownCallbacks()
2996 Записывает в PreGraphCache значение Graph
```

<a id="sym-570954"></a>

## UPCGGraphInstance::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 2999 · function

```
void UPCGGraphInstance::PostEditUndo()
```

AST · строки 2999–3007

```
3001 Вызывает Super::PostEditUndo()
3003 Вызывает SetupCallbacks()
3006 Вызывает NotifyGraphParametersChanged(EPCGGraphParameterEvent::GraphChanged, NAME_None)
```

<a id="sym-570955"></a>

## UPCGGraphInstance::OnGraphChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3009 · function

```
void UPCGGraphInstance::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 3009–3027

```
3011 Если (InGraph == Graph)
3013   Если (ChangeType != EPCGChangeType::Cosmetic)
3017     Объявляет — const UObject* Outer = GetOuter();
3018     Если (!Outer || !(Outer->IsA<UPCGComponent>() || Outer->IsA<UPCGSubgraphSettings>()))
3020       Объявляет — FPropertyChangedEvent EmptyEvent{ nullptr };
3021       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, EmptyEvent)
3025   Вызывает OnGraphChangedDelegate.Broadcast(this, ChangeType)
```

<a id="sym-570956"></a>

## UPCGGraphInstance::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3029 · function

```
bool UPCGGraphInstance::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3029–3049

```
3031 Объявляет — UPCGComponent* Component = Cast<UPCGComponent>(GetOuter());
3032 Объявляет — AActor* ComponentOwner = Component ? Component->GetOwner() : nullptr;
3034 Если (ComponentOwner && ComponentOwner->IsInLevelInstance() && !ComponentOwner->IsInEditLevelInstance())
3036   Возвращает false
3040 Если (InProperty && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph))
3042   Если (Component)
3044     Возвращает !Component->IsLocalComponent()
3048 Возвращает true
```

<a id="sym-570957"></a>

## UPCGGraphInstance::TeardownCallbacks

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3051 · function

```
void UPCGGraphInstance::TeardownCallbacks()
```

AST · строки 3051–3063

```
3053 Если (FPCGContext::IsInitializingSettings())
3055   Завершает вызов без значения
3058 Если (Graph)
3060   Вызывает Graph->OnGraphChangedDelegate.RemoveAll(this)
3061   Вызывает Graph->OnGraphParametersChangedDelegate.RemoveAll(this)
```

<a id="sym-570958"></a>

## UPCGGraphInstance::GetGraphToolData

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3065 · function

```
TOptional<FPCGGraphToolData> UPCGGraphInstance::GetGraphToolData() const
```

AST · строки 3065–3075

```
3067 Объявляет — TOptional<FPCGGraphToolData> GraphToolData = GetGraph() ? GetGraph()->GetGraphToolData() : TOptional<FPCGGraphToolData>();
3069 Если (GraphToolData.IsSet())
3071   Вызывает GraphToolData->ApplyOverrides(ToolDataOverrides)
3074 Возвращает GraphToolData
```

<a id="sym-570959"></a>

## UPCGGraphInstance::SetupCallbacks

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3077 · function

```
void UPCGGraphInstance::SetupCallbacks()
```

AST · строки 3077–3089

```
3079 Если (FPCGContext::IsInitializingSettings())
3081   Завершает вызов без значения
3084 Если (Graph && !Graph->OnGraphChangedDelegate.IsBoundToObject(this))
3086   Вызывает Graph->OnGraphChangedDelegate.AddUObject(this, &UPCGGraphInstance::OnGraphChanged)
3087   Вызывает Graph->OnGraphParametersChangedDelegate.AddUObject(this, &UPCGGraphInstance::OnGraphParametersChanged)
```

<a id="sym-570960"></a>

## UPCGGraphInstance::SetGraph

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3092 · function

```
void UPCGGraphInstance::SetGraph(UPCGGraphInterface * InGraph)
```

AST · строки 3092–3126

```
3094 Если (InGraph && !CanGraphInterfaceBeSet(InGraph))
3096   Вызывает UE_LOGF(LogPCG, Error, "Attempting to assign %ls would cause infinite recursion in the graph instance hierarchy, this is not allowed.", *InGraph->GetPathName())
3097   Завершает вызов без значения
3100 Если (InGraph == Graph)
3103   Завершает вызов без значения
3106 Вызывает Modify()
3108 Ветка препроцессора — #if WITH_EDITOR
3109   Вызывает TeardownCallbacks()
3112 Записывает в Graph значение InGraph
3114 Ветка препроцессора — #if WITH_EDITOR
3115   Вызывает SetupCallbacks()
3118 Ветка препроцессора — #if WITH_EDITOR
3119   Вызывает OnGraphParametersChanged(Graph, EPCGGraphParameterEvent::GraphChanged, NAME_None)
3120   Ветка препроцессора — #else
3124     Вызывает RefreshParameters(EPCGGraphParameterEvent::GraphChanged, NAME_None)
```

<a id="sym-570961"></a>

## UPCGGraphInstance::CreateInstance

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3128 · function

```
TObjectPtr<UPCGGraphInterface> UPCGGraphInstance::CreateInstance(UObject * InOwner,UPCGGraphInterface * InGraph)
```

AST · строки 3128–3139

```
3130 Если (!InOwner || !InGraph)
3132   Возвращает nullptr
3135 Объявляет — TObjectPtr<UPCGGraphInstance> GraphInstance = NewObject<UPCGGraphInstance>(InOwner, MakeUniqueObjectName(InOwner, UPCGGraphInstance::StaticClass(), InGraph->GetFName()), RF_Transactional | RF_Public);
3136 Вызывает GraphInstance->SetGraph(InGraph)
3138 Возвращает GraphInstance
```

<a id="sym-570962"></a>

## UPCGGraphInstance::NotifyGraphParametersChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3142 · function

```
void UPCGGraphInstance::NotifyGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 3142–3148

```
3144 Вызывает OnGraphParametersChangedDelegate.Broadcast(this, InChangeType, InChangedPropertyName)
3147 Вызывает OnGraphChanged(Graph, GetChangeTypeForGraphParameterChange(InChangeType, InChangedPropertyName))
```

<a id="sym-570963"></a>

## UPCGGraphInstance::GetTitleOverride

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3150 · function

```
TOptional<FText> UPCGGraphInstance::GetTitleOverride() const
```

AST · строки 3150–3153

```
3152 Возвращает (!bOverrideTitle && Graph) ? Graph->GetTitleOverride() : UPCGGraphInterface::GetTitleOverride()
```

<a id="sym-570964"></a>

## UPCGGraphInstance::GetColorOverride

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3155 · function

```
TOptional<FLinearColor> UPCGGraphInstance::GetColorOverride() const
```

AST · строки 3155–3158

```
3157 Возвращает (!bOverrideColor && Graph) ? Graph->GetColorOverride() : UPCGGraphInterface::GetColorOverride()
```

<a id="sym-570965"></a>

## UPCGGraphInstance::GetUserParameterHierarchyRoot

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3160 · function

```
UObject * UPCGGraphInstance::GetUserParameterHierarchyRoot() const
```

AST · строки 3160–3163

```
3162 Возвращает Graph ? Graph->GetUserParameterHierarchyRoot() : nullptr
```

<a id="sym-570966"></a>

## UPCGGraphInstance::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3166 · function

```
void UPCGGraphInstance::OnGraphParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 3166–3184

```
3168 Если (InGraph != Graph && InGraph != this)
3170   Завершает вызов без значения
3173 Объявляет — EPCGGraphParameterEvent ChangeType = InChangeType;
3174 Если (InGraph == Graph && InChangeType == EPCGGraphParameterEvent::ValueModifiedLocally)
3177   Записывает в ChangeType значение EPCGGraphParameterEvent::ValueModifiedByParent
3180 Вызывает RefreshParameters(ChangeType, InChangedPropertyName)
3181 Ветка препроцессора — #if WITH_EDITOR
3182   Вызывает NotifyGraphParametersChanged(ChangeType, InChangedPropertyName)
```

<a id="sym-570967"></a>

## UPCGGraphInstance::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3186 · function

```
void UPCGGraphInstance::OnGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

Передаёт управление OnGraphParametersChanged с аргументами this, InChangeType, InChangedPropertyName. Сам вызов записан как отдельная инструкция.

AST · строки 3186–3189

```
3188 Вызывает OnGraphParametersChanged(this, InChangeType, InChangedPropertyName)
```

<a id="sym-570968"></a>

## UPCGGraphInstance::GetMutableUserParametersStruct

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3191 · function

```
FInstancedPropertyBag * UPCGGraphInstance::GetMutableUserParametersStruct()
```

Применяет унарный оператор & к ParametersOverrides.Parameters и возвращает результат.

AST · строки 3191–3194

```
3193 Возвращает &ParametersOverrides.Parameters
```

<a id="sym-570969"></a>

## UPCGGraphInstance::RefreshParameters

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3196 · function

```
void UPCGGraphInstance::RefreshParameters(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 3196–3220

```
3198 Если (!Graph)
3200   Если (ParametersOverrides.IsValid())
3202     Вызывает Modify()
3205   Вызывает ParametersOverrides.Reset()
3207 Иначе
3209   Объявляет — const FInstancedPropertyBag* ParentUserParameters = Graph->GetUserParametersStruct();
3213   Вызывает Modify(/*bAlwaysMarkDirty=*/false)
3215   Если (ParametersOverrides.RefreshParameters(ParentUserParameters, InChangeType, InChangedPropertyName))
3217     Вызывает MarkPackageDirty()
```

<a id="sym-570970"></a>

## UPCGGraphInstance::UpdatePropertyOverride

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3222 · function

```
void UPCGGraphInstance::UpdatePropertyOverride(const FProperty * InProperty,bool bMarkAsOverridden)
```

AST · строки 3222–3239

```
3224 Если (!Graph || !InProperty)
3226   Завершает вызов без значения
3229 Вызывает Modify()
3231 Объявляет — const FInstancedPropertyBag* ParentUserParameters = Graph->GetUserParametersStruct();
3232 Если (ParametersOverrides.UpdatePropertyOverride(InProperty, bMarkAsOverridden, ParentUserParameters))
3234   Ветка препроцессора — #if WITH_EDITOR
3236     Вызывает NotifyGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, InProperty->GetFName())
```

<a id="sym-570971"></a>

## UPCGGraphInstance::CopyParameterOverrides

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3241 · function

```
void UPCGGraphInstance::CopyParameterOverrides(UPCGGraphInterface * InGraph)
```

AST · строки 3241–3261

```
3244 Если (!InGraph || GetGraph() != InGraph->GetGraph())
3246   Завершает вызов без значения
3250 Если (const UPCGGraphInstance* OtherGraphInstance = Cast<UPCGGraphInstance>(InGraph))
3252   Записывает в ParametersOverrides.PropertiesIDsOverridden значение OtherGraphInstance->ParametersOverrides.PropertiesIDsOverridden
3254 Иначе
3256   Вызывает ParametersOverrides.PropertiesIDsOverridden.Reset()
3260 Вызывает ParametersOverrides.Parameters.CopyMatchingValuesByID(*InGraph->GetUserParametersStruct())
```

<a id="sym-570972"></a>

## UPCGGraphInstance::ResetPropertyToDefault

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3263 · function

```
void UPCGGraphInstance::ResetPropertyToDefault(const FProperty * InProperty)
```

AST · строки 3263–3280

```
3265 Если (!IsPropertyOverridden(InProperty))
3267   Завершает вызов без значения
3270 Вызывает Modify()
3272 Объявляет — bool bValueChanged = ParametersOverrides.ResetPropertyToDefault(InProperty, Graph->GetUserParametersStruct());
3274 Ветка препроцессора — #if WITH_EDITOR
3275   Если (bValueChanged)
3277     Вызывает NotifyGraphParametersChanged(EPCGGraphParameterEvent::ValueModifiedLocally, InProperty->GetFName())
```

<a id="sym-570973"></a>

## UPCGGraphInstance::IsPropertyOverriddenAndNotDefault

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3282 · function

```
bool UPCGGraphInstance::IsPropertyOverriddenAndNotDefault(const FProperty * InProperty) const
```

AST · строки 3282–3285

```
3284 Возвращает Graph ? ParametersOverrides.IsPropertyOverriddenAndNotDefault(InProperty, Graph->GetUserParametersStruct()) : false
```

<a id="sym-570974"></a>

## UPCGGraphInstance::GetDefaultPropertyValueForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3289 · function

```
FString UPCGGraphInstance::GetDefaultPropertyValueForEditor(const FProperty * InProperty,bool & bIsDifferent) const
```

AST · строки 3289–3299

```
3291 Записывает в bIsDifferent значение false
3293 Если (!IsPropertyOverridden(InProperty))
3295   Возвращает {}
3298 Возвращает ParametersOverrides.GetDefaultPropertyValueForEditor(InProperty, Graph->GetUserParametersStruct(), bIsDifferent)
```

<a id="sym-570975"></a>

## UPCGGraphInstance::ExportOverriddenPropertyIdsChangeForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3301 · function

```
FString UPCGGraphInstance::ExportOverriddenPropertyIdsChangeForEditor(const FProperty * InProperty,bool bMarkAsOverridden,bool & bIsDifferent) const
```

AST · строки 3301–3334

```
3303 Объявляет — TSet<FGuid> CopyOfPropertyIDsOverridden;
3304 Записывает в bIsDifferent значение false
3306 Если (const FPropertyBagPropertyDesc* PropertyDesc = ParametersOverrides.Parameters.FindPropertyDescByName(InProperty->GetFName()))
3308   Если (bMarkAsOverridden && !ParametersOverrides.PropertiesIDsOverridden.Contains(PropertyDesc->ID))
3310     Записывает в CopyOfPropertyIDsOverridden значение ParametersOverrides.PropertiesIDsOverridden
3311     Вызывает CopyOfPropertyIDsOverridden.Add(PropertyDesc->ID)
3312     Записывает в bIsDifferent значение true
3314   Иначе
3314     Если (!bMarkAsOverridden && ParametersOverrides.PropertiesIDsOverridden.Contains(PropertyDesc->ID))
3316       Записывает в CopyOfPropertyIDsOverridden значение ParametersOverrides.PropertiesIDsOverridden
3317       Вызывает CopyOfPropertyIDsOverridden.Remove(PropertyDesc->ID)
3318       Записывает в bIsDifferent значение true
3322 Если (bIsDifferent)
3324   Объявляет — const FProperty* PropertyIDsOverriddenProperty = FPCGOverrideInstancedPropertyBag::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FPCGOverrideInstancedPropertyBag, PropertiesIDsOverridden));
3325   Вызывает check(PropertyIDsOverriddenProperty)
3326   Объявляет — FString Result{};
3327   Вызывает PropertyIDsOverriddenProperty->ExportTextItem_Direct(Result, &CopyOfPropertyIDsOverridden, nullptr, nullptr, PPF_None)
3328   Возвращает Result
3330 Иначе
3332   Возвращает FString{}
```

<a id="sym-570976"></a>

## UPCGGraphInstance::IsGraphParameterOverridden

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3337 · function

```
bool UPCGGraphInstance::IsGraphParameterOverridden(const FName PropertyName) const
```

AST · строки 3337–3340

```
3339 Возвращает (ParametersOverrides.Parameters.FindPropertyDescByName(PropertyName) != nullptr)
```

<a id="sym-570977"></a>

## UPCGGraphInstance::CanGraphInterfaceBeSet

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3342 · function

```
bool UPCGGraphInstance::CanGraphInterfaceBeSet(const UPCGGraphInterface * GraphInterface) const
```

AST · строки 3342–3357

```
3344 Если (GraphInterface == this)
3346   Возвращает false
3349 Объявляет — const UPCGGraphInstance* GraphInstance = Cast<const UPCGGraphInstance>(GraphInterface);
3351 Если (!GraphInstance)
3353   Возвращает true
3356 Возвращает CanGraphInterfaceBeSet(GraphInstance->Graph)
```

<a id="sym-570978"></a>

## FPCGOverrideInstancedPropertyBag::RefreshParameters

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3359 · function

```
bool FPCGOverrideInstancedPropertyBag::RefreshParameters(const FInstancedPropertyBag * ParentUserParameters,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 3359–3500

```
3361 Вызывает check(ParentUserParameters)
3363 Объявляет — bool bWasModified = false;
3365 Если (!ParentUserParameters->IsValid())
3367   Вызывает Reset()
3368   Возвращает true
3371 Выбор ветви — switch (InChangeType)
3373   Ветка EPCGGraphParameterEvent::GraphChanged
3376     Записывает в bWasModified значение true
3378     Записывает в Parameters значение *ParentUserParameters
3379     Вызывает PropertiesIDsOverridden.Reset()
3380     Ветка препроцессора — #if WITH_EDITOR
3382       Вызывает PCGDelegates::OnInstancedPropertyBagLayoutChanged.Broadcast(Parameters)
3384     Выходит из ближайшего цикла или switch — break;
3386   Ветка EPCGGraphParameterEvent::Added
3387   Ветка EPCGGraphParameterEvent::RemovedUnused
3388   Ветка EPCGGraphParameterEvent::RemovedUsed
3389   Ветка EPCGGraphParameterEvent::PropertyRenamed
3390   Ветка EPCGGraphParameterEvent::PropertyMoved
3391   Ветка EPCGGraphParameterEvent::CategoryChanged
3392   Ветка EPCGGraphParameterEvent::PropertyTypeModified
3394     Записывает в bWasModified значение true
3395     Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InChangedPropertyName);
3397     Если (ThisPropertyDesc)
3399       Вызывает UpdatePropertyOverride(ThisPropertyDesc->CachedProperty, false, ParentUserParameters)
3402     Вызывает MigrateToNewBagInstance(*ParentUserParameters)
3403     Ветка препроцессора — #if WITH_EDITOR
3405       Вызывает PCGDelegates::OnInstancedPropertyBagLayoutChanged.Broadcast(Parameters)
3407     Выходит из ближайшего цикла или switch — break;
3409   Ветка EPCGGraphParameterEvent::MetadataModified
3411     Вызывает MigrateToNewBagInstance(*ParentUserParameters)
3412     Ветка препроцессора — #if WITH_EDITOR
3414       Вызывает PCGDelegates::OnInstancedPropertyBagLayoutChanged.Broadcast(Parameters)
3416     Выходит из ближайшего цикла или switch — break;
3418   Ветка EPCGGraphParameterEvent::ValueModifiedByParent
3420     Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByName(InChangedPropertyName);
3421     Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InChangedPropertyName);
3423     Вызывает check(InChangedPropertyName != NAME_None)
3424     Вызывает check(OriginalPropertyDesc)
3426     Если (!PCGGraphUtils::ArePropertiesCompatible(OriginalPropertyDesc, ThisPropertyDesc))
3428       Записывает в bWasModified значение true
3429       Вызывает MigrateToNewBagInstance(*ParentUserParameters)
3431     Иначе
3431       Если (!IsPropertyOverridden(ThisPropertyDesc->CachedProperty))
3434         Записывает в bWasModified значение true
3435         Вызывает PCGGraphUtils::CopyPropertyValue(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters)
3437     Выходит из ближайшего цикла или switch — break;
3439   Ветка EPCGGraphParameterEvent::ValueModifiedLocally
3441     Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByName(InChangedPropertyName);
3442     Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InChangedPropertyName);
3444     Вызывает check(InChangedPropertyName != NAME_None)
3445     Вызывает check(OriginalPropertyDesc)
3447     Если (!PCGGraphUtils::ArePropertiesCompatible(OriginalPropertyDesc, ThisPropertyDesc))
3449       Записывает в bWasModified значение true
3450       Вызывает MigrateToNewBagInstance(*ParentUserParameters)
3452     Иначе
3455       Если (!PCGGraphUtils::ArePropertiesIdentical(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters))
3457         Записывает в bWasModified значение true
3458         Вызывает UpdatePropertyOverride(ThisPropertyDesc->CachedProperty, true, ParentUserParameters)
3461     Выходит из ближайшего цикла или switch — break;
3465   Ветка EPCGGraphParameterEvent::GraphPostLoad
3466   Ветка EPCGGraphParameterEvent::MultiplePropertiesAdded
3467   Ветка EPCGGraphParameterEvent::UndoRedo
3470     Если (Parameters.GetPropertyBagStruct() != ParentUserParameters->GetPropertyBagStruct())
3472       Записывает в bWasModified значение true
3473       Вызывает MigrateToNewBagInstance(*ParentUserParameters)
3476     Если (Parameters.GetPropertyBagStruct() == nullptr)
3478       Возвращает bWasModified
3482     Перебор — for (const FPropertyBagPropertyDesc& ThisPropertyDesc : Parameters.GetPropertyBagStruct()->GetPropertyDescs())
3484       Если (!IsPropertyOverridden(ThisPropertyDesc.CachedProperty))
3486         Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByID(ThisPropertyDesc.ID);
3488         Если (!PCGGraphUtils::ArePropertiesIdentical(OriginalPropertyDesc, *ParentUserParameters, &ThisPropertyDesc, Parameters))
3490           Записывает в bWasModified значение true
3491           Вызывает PCGGraphUtils::CopyPropertyValue(OriginalPropertyDesc, *ParentUserParameters, &ThisPropertyDesc, Parameters)
3495     Выходит из ближайшего цикла или switch — break;
3499 Возвращает bWasModified
```

<a id="sym-570979"></a>

## FPCGOverrideInstancedPropertyBag::UpdatePropertyOverride

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3502 · function

```
bool FPCGOverrideInstancedPropertyBag::UpdatePropertyOverride(const FProperty * InProperty,bool bMarkAsOverridden,const FInstancedPropertyBag * ParentUserParameters)
```

AST · строки 3502–3528

```
3504 Если (!InProperty)
3506   Возвращает false
3509 Если (const FPropertyBagPropertyDesc* PropertyDesc = Parameters.FindPropertyDescByName(InProperty->GetFName()))
3511   Если (bMarkAsOverridden)
3513     Вызывает PropertiesIDsOverridden.Add(PropertyDesc->ID)
3515   Иначе
3517     Вызывает PropertiesIDsOverridden.Remove(PropertyDesc->ID)
3522 Если (!bMarkAsOverridden)
3524   Возвращает ResetPropertyToDefault(InProperty, ParentUserParameters)
3527 Возвращает false
```

<a id="sym-570980"></a>

## FPCGOverrideInstancedPropertyBag::ResetPropertyToDefault

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3530 · function

```
bool FPCGOverrideInstancedPropertyBag::ResetPropertyToDefault(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters)
```

AST · строки 3530–3547

```
3532 Вызывает check(ParentUserParameters)
3534 Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByName(InProperty->GetFName());
3535 Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InProperty->GetFName());
3537 Если (OriginalPropertyDesc && ThisPropertyDesc)
3539   Если (!PCGGraphUtils::ArePropertiesIdentical(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters))
3541     Вызывает PCGGraphUtils::CopyPropertyValue(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters)
3542     Возвращает true
3546 Возвращает false
```

<a id="sym-570981"></a>

## FPCGOverrideInstancedPropertyBag::GetDefaultPropertyValueForEditor

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3550 · function

```
FString FPCGOverrideInstancedPropertyBag::GetDefaultPropertyValueForEditor(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters,bool & bIsDifferent) const
```

AST · строки 3550–3572

```
3552 Записывает в bIsDifferent значение false
3553 Вызывает check(ParentUserParameters)
3555 Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByName(InProperty->GetFName());
3556 Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InProperty->GetFName());
3558 Если (OriginalPropertyDesc && ThisPropertyDesc)
3560   Если (!PCGGraphUtils::ArePropertiesIdentical(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters))
3562     Объявляет — FString OutValueString;
3563     Если (PCGGraphUtils::GetDefaultPropertyValueForEditor(OriginalPropertyDesc, *ParentUserParameters, OutValueString))
3565       Записывает в bIsDifferent значение true
3566       Возвращает OutValueString
3571 Возвращает {}
```

<a id="sym-570982"></a>

## FPCGOverrideInstancedPropertyBag::IsPropertyOverridden

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3575 · function

```
bool FPCGOverrideInstancedPropertyBag::IsPropertyOverridden(const FProperty * InProperty) const
```

AST · строки 3575–3584

```
3577 Если (!InProperty)
3579   Возвращает false
3582 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Parameters.FindPropertyDescByName(InProperty->GetFName());
3583 Возвращает PropertyDesc && PropertiesIDsOverridden.Contains(PropertyDesc->ID)
```

<a id="sym-570983"></a>

## FPCGOverrideInstancedPropertyBag::IsPropertyOverriddenAndNotDefault

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3586 · function

```
bool FPCGOverrideInstancedPropertyBag::IsPropertyOverriddenAndNotDefault(const FProperty * InProperty,const FInstancedPropertyBag * ParentUserParameters) const
```

AST · строки 3586–3601

```
3588 Вызывает check(ParentUserParameters)
3590 Объявляет — const FPropertyBagPropertyDesc* OriginalPropertyDesc = ParentUserParameters->FindPropertyDescByName(InProperty->GetFName());
3591 Объявляет — const FPropertyBagPropertyDesc* ThisPropertyDesc = Parameters.FindPropertyDescByName(InProperty->GetFName());
3593 Если (OriginalPropertyDesc && ThisPropertyDesc && PropertiesIDsOverridden.Contains(ThisPropertyDesc->ID))
3595   Возвращает !PCGGraphUtils::ArePropertiesIdentical(OriginalPropertyDesc, *ParentUserParameters, ThisPropertyDesc, Parameters)
3597 Иначе
3599   Возвращает false
```

<a id="sym-570984"></a>

## FPCGOverrideInstancedPropertyBag::Reset

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3603 · function

```
void FPCGOverrideInstancedPropertyBag::Reset()
```

AST · строки 3603–3607

```
3605 Вызывает Parameters.Reset()
3606 Вызывает PropertiesIDsOverridden.Reset()
```

<a id="sym-570985"></a>

## FPCGOverrideInstancedPropertyBag::MigrateToNewBagInstance

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3609 · function

```
void FPCGOverrideInstancedPropertyBag::MigrateToNewBagInstance(const FInstancedPropertyBag & NewBagInstance)
```

AST · строки 3609–3643

```
3612 Объявляет — TMap<FGuid, FPropertyBagPropertyDesc> IdToDescMap;
3613 Если (Parameters.GetPropertyBagStruct())
3615   Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : Parameters.GetPropertyBagStruct()->GetPropertyDescs())
3617     Вызывает IdToDescMap.Emplace(PropertyDesc.ID, PropertyDesc)
3621 Вызывает Parameters.MigrateToNewBagInstance(NewBagInstance)
3623 Если (NewBagInstance.GetPropertyBagStruct() == nullptr)
3625   Завершает вызов без значения
3629 Объявляет — TArray<FGuid> OverriddenParametersCopy = PropertiesIDsOverridden.Array();
3630 Перебор — for (const FGuid PropertyId: OverriddenParametersCopy)
3632   Объявляет — const FPropertyBagPropertyDesc* NewPropertyDesc = NewBagInstance.FindPropertyDescByID(PropertyId);
3633   Объявляет — const FPropertyBagPropertyDesc* OldPropertyDesc = IdToDescMap.Find(PropertyId);
3635   Объявляет — const bool bTypeHasChanged = NewPropertyDesc && OldPropertyDesc && (NewPropertyDesc->ValueType != OldPropertyDesc->ValueType || NewPropertyDesc->ValueTypeObject != OldPropertyDesc->ValueTypeObject);
3637   Если (!NewPropertyDesc || bTypeHasChanged)
3639     Вызывает PropertiesIDsOverridden.Remove(PropertyId)
3640     Переходит к следующей итерации — continue;
```

<a id="sym-570986"></a>

## UPCGGraphInstance::GraphAssetFilter

Plugins/PCG/Source/PCG/Private/PCGGraph.cpp, строка 3645 · function

```
bool UPCGGraphInstance::GraphAssetFilter(const FAssetData & AssetData) const
```

AST · строки 3645–3660

```
3647 Ветка препроцессора — #if WITH_EDITOR
3648   Если (UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(GetOuter()))
3650     Возвращает SubgraphSettings->SubgraphAssetFilter(AssetData)
3653   Иначе
3655     Возвращает false
3657   Ветка препроцессора — #else
3658     Возвращает false
```

<a id="sym-570987"></a>

## FPCGInspectionData::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 18 · function

```
void FPCGInspectionData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 18–24

```
20 Если (Data)
22   Вызывает Data->AddReferences(Collector)
```

<a id="sym-570988"></a>

## FPCGInspectionData::GetReferencerName

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 26 · function

```
FString FPCGInspectionData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPCGInspectionData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("FPCGInspectionData")
```

<a id="sym-570989"></a>

## FPCGGraphExecutionInspection::IsInspecting

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 31 · function

```
bool FPCGGraphExecutionInspection::IsInspecting() const
```

Результат определяет оператор > для левого операнда InspectionCounter и правого операнда 0.

AST · строки 31–34

```
33 Возвращает InspectionCounter > 0
```

<a id="sym-570990"></a>

## FPCGGraphExecutionInspection::EnableInspection

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 36 · function

```
void FPCGGraphExecutionInspection::EnableInspection()
```

AST · строки 36–44

```
38 Если (!ensure(InspectionCounter >= 0))
40   Записывает в InspectionCounter значение 0
43 Операция — InspectionCounter++
```

<a id="sym-570991"></a>

## FPCGGraphExecutionInspection::DisableInspection

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 46 · function

```
void FPCGGraphExecutionInspection::DisableInspection()
```

AST · строки 46–57

```
48 Если (ensure(InspectionCounter > 0))
50   Операция — InspectionCounter--
53 Если (InspectionCounter == 0)
55   Вызывает ClearInspectionData(/*bClearPerNodeExecutionData=*/false)
```

<a id="sym-570992"></a>

## FPCGGraphExecutionInspection::NotifyNodeExecuted

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 61 · function

```
void FPCGGraphExecutionInspection::NotifyNodeExecuted(const UPCGNode * InNode,const FPCGStack * InStack,const PCGUtils::FCallTime * InTimer,bool bNodeUsedCache)
```

AST · строки 61–78

```
63 Если (!ensure(InStack && InNode))
65   Завершает вызов без значения
69 Объявляет — PCGUtils::FCallTime Timer;
70 Если (InTimer && !bNodeUsedCache)
72   Записывает в Timer значение *InTimer
75 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksInWhichNodeExecutedLock);
76 Вызывает NodeToStacksInWhichNodeExecuted.FindOrAdd(InNode).Add(FNodeExecutedNotificationData(*InStack, MoveTemp(Timer)))
77 Операция — ++ExecutedStacksGeneration
```

<a id="sym-570993"></a>

## FPCGGraphExecutionInspection::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 80 · function

```
TMap<TObjectKey<const UPCGNode>,TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>> FPCGGraphExecutionInspection::GetExecutedNodeStacks() const
```

AST · строки 80–84

```
82 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
83 Возвращает NodeToStacksInWhichNodeExecuted
```

<a id="sym-570994"></a>

## FPCGGraphExecutionInspection::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 86 · function

```
TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData> FPCGGraphExecutionInspection::GetExecutedNodeStacks(const UPCGNode * InNode) const
```

AST · строки 86–96

```
88 Объявляет — TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData> ExecutedStacks;
89 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
90 Если (const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>* FoundStacks = NodeToStacksInWhichNodeExecuted.Find(InNode))
92   Записывает в ExecutedStacks значение *FoundStacks
95 Возвращает ExecutedStacks
```

<a id="sym-570995"></a>

## FPCGGraphExecutionInspection::ForEachExecutedNodeStack

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 98 · function

```
void FPCGGraphExecutionInspection::ForEachExecutedNodeStack(TFunctionRef<bool (const UPCGNode *,const TSet<FNodeExecutedNotificationData> &)> Callback) const
```

AST · строки 98–111

```
100 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
101 Перебор — for (const auto& [NodeKey, NotificationDataSet] : NodeToStacksInWhichNodeExecuted)
103   Если (const UPCGNode* Node = NodeKey.ResolveObjectPtr())
105     Если (!Callback(Node, NotificationDataSet))
107       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-570996"></a>

## FPCGGraphExecutionInspection::ForEachExecutedNodeStack

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 113 · function

```
void FPCGGraphExecutionInspection::ForEachExecutedNodeStack(const UPCGNode * InNode,TFunctionRef<void (const TSet<FNodeExecutedNotificationData> &)> Callback) const
```

AST · строки 113–120

```
115 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
116 Если (const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>* FoundStacks = NodeToStacksInWhichNodeExecuted.Find(InNode))
118   Вызывает Callback(*FoundStacks)
```

<a id="sym-570997"></a>

## FPCGGraphExecutionInspection::GetExecutedStacksGeneration

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 122 · function

```
uint64 FPCGGraphExecutionInspection::GetExecutedStacksGeneration() const
```

AST · строки 122–126

```
124 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
125 Возвращает ExecutedStacksGeneration
```

<a id="sym-570998"></a>

## FPCGGraphExecutionInspection::ClearExecutedNodeData

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 128 · function

```
void FPCGGraphExecutionInspection::ClearExecutedNodeData()
```

AST · строки 128–136

```
130 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksInWhichNodeExecutedLock);
131 Если (!NodeToStacksInWhichNodeExecuted.IsEmpty())
133   Вызывает NodeToStacksInWhichNodeExecuted.Reset()
134   Операция — ++ExecutedStacksGeneration
```

<a id="sym-570999"></a>

## FPCGGraphExecutionInspection::GetNodeInactivePinMask

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 140 · function

```
uint64 FPCGGraphExecutionInspection::GetNodeInactivePinMask(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 140–153

```
142 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStackToInactivePinMaskLock);
144 Если (const TMap<const FPCGStack, uint64>* StackToMask = NodeToStackToInactivePinMask.Find(InNode))
146   Если (const uint64* Mask = StackToMask->Find(Stack))
148     Возвращает *Mask
152 Возвращает 0
```

<a id="sym-571000"></a>

## FPCGGraphExecutionInspection::NotifyNodeDynamicInactivePins

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 155 · function

```
void FPCGGraphExecutionInspection::NotifyNodeDynamicInactivePins(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactivePinBitmask) const
```

AST · строки 155–165

```
157 Если (!ensure(InStack && InNode))
159   Завершает вызов без значения
162 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStackToInactivePinMaskLock);
163 Объявляет — TMap<const FPCGStack, uint64>& StackToInactivePinMask = NodeToStackToInactivePinMask.FindOrAdd(InNode);
164 Записывает в StackToInactivePinMask.FindOrAdd(*InStack) значение InactivePinBitmask
```

