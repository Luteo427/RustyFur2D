# Записи 943001–944000

[По модулям](README.md) · [Предыдущий том](symbols-0943.md) · [Следующий том](symbols-0945.md)

<a id="sym-943001"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1554 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValue(FHttpOperation & Operation,const FValueWithId & Value,const FOnValueComplete & OnComplete)
```

Границы Ctags · строки 1554–1636

```
1556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_GetPackage_GetValues_OnResponse)
1558 Объявляет — FRequestTimer RequestTimer(RequestStats);
1559 Вызывает Operation.GetStats(RequestStats)
1561 Объявляет — bool bHit = false;
1562 Объявляет — FCompressedBuffer CompressedBuffer;
1563 Если (Operation.GetErrorCode() == EHttpErrorCode::None && Operation.GetStatusCode() == 200)
1565   Выбор ветви — switch (Operation.GetContentType())
1567     Ветка EHttpMediaType::Any
1568     Ветка EHttpMediaType::CompressedBinary
1569       Записывает в CompressedBuffer значение FCompressedBuffer::FromCompressed(Operation.GetBody())
1570       Записывает в bHit значение true
1571       Выходит из ближайшего цикла или switch — break;
1572     Ветка EHttpMediaType::Binary
1573       Записывает в CompressedBuffer значение FValue::Compress(Operation.GetBody()).GetData()
1574       Записывает в bHit значение true
1575       Выходит из ближайшего цикла или switch — break;
1576     Ветка default
1577       Выходит из ближайшего цикла или switch — break;
1580   Объявляет — TUniqueLock Lock(RequestStats.Mutex.Get());
1581   Обновляет RequestStats.LogicalReadSize операцией += с CompressedBuffer.GetRawSize()
1584 Вызывает RequestTimer.Stop()
1586 Если (bHit)
1588   Если (FAnsiStringView ReceivedHashStr = Operation.GetHeader("X-Jupiter-IoHash"); !ReceivedHashStr.IsEmpty())
1590     Объявляет — FIoHash ReceivedHash(ReceivedHashStr);
1591     Объявляет — FIoHash ComputedHash = FIoHash::HashBuffer(Operation.GetBody().GetView());
1592     Если (ReceivedHash != ComputedHash)
1594       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls received hash %ls when expected hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<32>(Value.GetId()), *WriteToString<48>(ComputedHash), *WriteToString<48>(ReceivedHash), *WriteToString<96>(Key), *Name)
1598       Вызывает OnComplete({ Value, EStatus::Error })
1599       Завершает вызов без значения
1603   Если (CompressedBuffer.GetRawHash() == Value.GetRawHash() && CompressedBuffer.GetRawSize() == Value.GetRawSize())
1605     Вызывает OnComplete({FValueWithId(Value.GetId(), MoveTemp(CompressedBuffer)), EStatus::Ok})
1607   Иначе
1609     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name)
1613     Вызывает OnComplete({Value, EStatus::Error})
1616 Иначе
1616   Если (Operation.GetErrorCode() == EHttpErrorCode::Canceled)
1618     Вызывает OnComplete({Value, EStatus::Canceled})
1620   Иначе
1622     Если (Operation.GetErrorCode() != EHttpErrorCode::None)
1624       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss due to error or retry exhaustion on value %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<32>(Value.GetId()), *WriteToString<96>(Key), *Name)
1627     Иначе
1629       Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name)
1634     Вызывает OnComplete({Value, EStatus::Error})
```

<a id="sym-943002"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::RecordStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1638 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::RecordStats(EStatus Status)
```

Границы Ctags · строки 1638–1646

```
1640 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
1641 Записывает в RequestStats.Status значение Status
1642 Если (CacheStore.StoreStats)
1644   Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-943003"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::New

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1663 · function

```
TRefCountPtr<FGetValueOp> UE::DerivedData::FHttpCacheStore::FGetValueOp::New(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

AST · строки 1663–1666

```
1665 Возвращает new FGetValueOp(CacheStore, Owner, Name)
```

<a id="sym-943004"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::Get

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1668 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::Get(const FCacheKey & Key,ECachePolicy Policy,FOnComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943012)

<a id="sym-943005"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::ReadStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1670 · function

```
const FRequestStats & UE::DerivedData::FHttpCacheStore::FGetValueOp::ReadStats() const
```

Границы Ctags · строки 1670–1670

```
1670 Возвращает RequestStats
```

<a id="sym-943006"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::EditStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1671 · function

```
FRequestStats & UE::DerivedData::FHttpCacheStore::FGetValueOp::EditStats()
```

Границы Ctags · строки 1671–1671

```
1671 Возвращает RequestStats
```

<a id="sym-943007"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::FGetValueOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1674 · prototype

```
UE::DerivedData::FHttpCacheStore::FGetValueOp::FGetValueOp(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0944.md#sym-943011)

<a id="sym-943008"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1676 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef(TUniquePtr<FHttpOperation> && Operation)
```

[Разбор связанной реализации](symbols-0944.md#sym-943014)

<a id="sym-943009"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1677 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGetRef(FHttpOperation & Operation)
```

[Разбор связанной реализации](symbols-0944.md#sym-943016)

<a id="sym-943010"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGet

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1678 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGet(FResponse && Response)
```

[Разбор связанной реализации](symbols-0944.md#sym-943017)

<a id="sym-943011"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::FGetValueOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1689 · function

```
UE::DerivedData::FHttpCacheStore::FGetValueOp::FGetValueOp(FHttpCacheStore & InCacheStore,IRequestOwner & InOwner,const FSharedString & InName)
```

Выполняет присваивание RequestStats.Name из Name. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1689–1695

```
1694 Записывает в RequestStats.Name значение Name
```

<a id="sym-943012"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::Get

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1697 · function

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::Get(const FCacheKey & InKey,ECachePolicy InPolicy,FOnComplete && InOnComplete)
```

Границы Ctags · строки 1697–1710

```
1699 Объявляет — FRequestTimer RequestTimer(RequestStats);
1701 Записывает в Key значение InKey
1702 Записывает в Policy значение InPolicy
1703 Записывает в OnComplete значение MoveTemp(InOnComplete)
1705 Вызывает RequestTimer.Stop()
1706 Вызывает CacheStore.WaitForHttpOperationAsync(Owner, EOperationCategory::GetRef, [Self = TRefCountPtr(this)](TUniquePtr<FHttpOperation>&& Operation) { Self->BeginGetRef(MoveTemp(Operation)); })
```

<a id="sym-943013"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::Get::__anon6a2b26561202

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1707 · function

```
UE::DerivedData::FHttpCacheStore::FGetValueOp::Get::__anon6a2b26561202(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 1707–1709

```
1706 Захват лямбды — [Self = TRefCountPtr(this)]
1708 Вызывает Self->BeginGetRef(MoveTemp(Operation))
```

<a id="sym-943014"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1712 · function

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef(TUniquePtr<FHttpOperation> && Operation)
```

Границы Ctags · строки 1712–1752

```
1714 Если (UNLIKELY(!Operation))
1716   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with failed with canceled request for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1718   Вызывает EndGet({Name, Key, {}, EStatus::Canceled})
1719   Завершает вызов без значения
1722 Объявляет — FRequestTimer RequestTimer(RequestStats);
1724 Объявляет — const bool bSkipData = EnumHasAnyFlags(Policy, ECachePolicy::SkipData);
1726 Объявляет — TAnsiStringBuilder<64> Bucket;
1727 Вызывает Algo::Transform(Key.Bucket.ToString(), AppendChars(Bucket), FCharAnsi::ToLower)
1729 Объявляет — FHttpOperation& LocalOperation = *Operation;
1730 Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), CacheStore.Namespace, '/', Bucket, '/', Key.Hash))
1731 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*CacheStore.UnixSocketPath))
1732 Вызывает LocalOperation.SetMethod(EHttpMethod::Get)
1733 Если (bSkipData)
1735   Вызывает LocalOperation.AddAcceptType(EHttpMediaType::CbObject)
1737 Иначе
1739   Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("Accept"), ANSITEXTVIEW("application/x-jupiter-inline"))
1741 Если (TUniqueLock Lock(CacheStore.OverwriteKeysMutex); CacheStore.OverwriteKeys.Contains(Key))
1743   Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-Force-Consistent-Read"), ANSITEXTVIEW("true"))
1745 Вызывает LocalOperation.SetExpectedStatusCodes({404})
1747 Вызывает RequestTimer.Stop()
1748 Вызывает LocalOperation.SendAsync(Owner, [Self = TRefCountPtr(this), Operation = MoveTemp(Operation)]() mutable { Self->EndGetRef(*Operation); })
```

<a id="sym-943015"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef::__anon6a2b26561302

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1749 · function

```
UE::DerivedData::FHttpCacheStore::FGetValueOp::BeginGetRef::__anon6a2b26561302()
```

Лямбда AST · строки 1749–1751

```
1748 Захват лямбды — [Self = TRefCountPtr(this), Operation = MoveTemp(Operation)]
1750 Вызывает Self->EndGetRef(*Operation)
```

<a id="sym-943016"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1754 · function

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGetRef(FHttpOperation & Operation)
```

Границы Ctags · строки 1754–1851

```
1756 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_GetValue_EndGetRef)
1758 Вызывает Operation.GetStats(RequestStats)
1760 Если (const EHttpErrorCode ErrorCode = Operation.GetErrorCode(); ErrorCode != EHttpErrorCode::None)
1762   Если (ErrorCode != EHttpErrorCode::Canceled)
1764     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss due to error or retry exhaustion for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1767   Возвращает EndGet({Name, Key, {}, ErrorCode == EHttpErrorCode::Canceled ? EStatus::Canceled : EStatus::Error})
1770 Объявляет — const int32 StatusCode = Operation.GetStatusCode();
1771 Если (StatusCode < 200 || StatusCode > 204)
1773   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with failed HTTP request for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1775   Возвращает EndGet({Name, Key, {}, EStatus::Error})
1778 Объявляет — FSharedBuffer Body = Operation.GetBody();
1780 Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
1782   Если (FAnsiStringView ReceivedHashStr = Operation.GetHeader("X-Jupiter-IoHash"); !ReceivedHashStr.IsEmpty())
1784     Объявляет — FRequestTimer RequestTimer(RequestStats);
1785     Объявляет — FIoHash ReceivedHash(ReceivedHashStr);
1786     Объявляет — FIoHash ComputedHash = FIoHash::HashBuffer(Body.GetView());
1787     Если (ReceivedHash != ComputedHash)
1789       Вызывает RequestTimer.Stop()
1790       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value reference received hash %ls when expected hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<48>(ComputedHash), *WriteToString<48>(ReceivedHash), *WriteToString<96>(Key), *Name)
1794       Возвращает EndGet({ Name, Key, {}, EStatus::Error })
1798   Если (ValidateCompactBinary(Body, ECbValidateMode::Default) != ECbValidateError::None)
1800     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1802     Возвращает EndGet({Name, Key, {}, EStatus::Error})
1805   Объявляет — const FCbObjectView Object = FCbObject(Body);
1806   Объявляет — const FIoHash RawHash = Object["RawHash"].AsHash();
1807   Объявляет — const uint64 RawSize = Object["RawSize"].AsUInt64(MAX_uint64);
1808   Если (RawHash.IsZero() || RawSize == MAX_uint64)
1810     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1812     Возвращает EndGet({Name, Key, {}, EStatus::Error})
1815   Вызывает EndGet({Name, Key, FValue(RawHash, RawSize), EStatus::Ok})
1817 Иначе
1819   Объявляет — FCompressedBuffer CompressedBuffer = FCompressedBuffer::FromCompressed(Body);
1821   Если (FAnsiStringView ReceivedHashStr = Operation.GetHeader("X-Jupiter-InlinePayloadHash"); !ReceivedHashStr.IsEmpty())
1823     Объявляет — FRequestTimer RequestTimer(RequestStats);
1824     Объявляет — FIoHash ReceivedHash(ReceivedHashStr);
1825     Объявляет — FIoHash ComputedHash = FIoHash::HashBuffer(Body.GetView());
1826     Если (ReceivedHash != ComputedHash)
1828       Вызывает RequestTimer.Stop()
1829       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value received hash %ls when expected hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<48>(ComputedHash), *WriteToString<48>(ReceivedHash), *WriteToString<96>(Key), *Name)
1833       Возвращает EndGet({Name, Key, {}, EStatus::Error})
1837   Если (!CompressedBuffer)
1839     Записывает в CompressedBuffer значение FCompressedBuffer::Compress(Body)
1842   Если (!CompressedBuffer)
1844     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1846     Возвращает EndGet({Name, Key, {}, EStatus::Error})
1849   Вызывает EndGet({Name, Key, FValue(CompressedBuffer), EStatus::Ok})
```

<a id="sym-943017"></a>

## UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGet

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1853 · function

```
void UE::DerivedData::FHttpCacheStore::FGetValueOp::EndGet(FResponse && Response)
```

Границы Ctags · строки 1853–1865

```
1855 Обновляет RequestStats.LogicalReadSize операцией += с Response.Value.GetRawSize()
1856 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
1857 Записывает в RequestStats.Status значение Response.Status
1859 Объявляет — FOnComplete LocalOnComplete = MoveTemp(OnComplete);
1860 Вызывает LocalOnComplete(MoveTemp(Response))
1861 Если (CacheStore.StoreStats)
1863   Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-943018"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::New

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1876 · function

```
TRefCountPtr<TExistsBatchOp> UE::DerivedData::FHttpCacheStore::TExistsBatchOp::New(FHttpCacheStore & CacheStore,IRequestOwner & Owner)
```

AST · строки 1876–1879

```
1878 Возвращает new TExistsBatchOp(CacheStore, Owner)
```

<a id="sym-943019"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1881 · prototype

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists(TConstArrayView<RequestType> Requests,FOnComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943027)

<a id="sym-943020"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::TExistsBatchOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1884 · prototype

```
UE::DerivedData::FHttpCacheStore::TExistsBatchOp::TExistsBatchOp(FHttpCacheStore & CacheStore,IRequestOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943024)

<a id="sym-943021"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1886 · prototype

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists(TUniquePtr<FHttpOperation> && Operation,FCbFieldIterator && Body)
```

[Разбор связанной реализации](symbols-0944.md#sym-943029)

<a id="sym-943022"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1887 · prototype

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndExists(FHttpOperation & Operation)
```

[Разбор связанной реализации](symbols-0944.md#sym-943032)

<a id="sym-943023"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1889 · prototype

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndRequest(const RequestType & Request,FCbObjectView ResponseView,EStatus Status)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1989](symbols-0944.md#sym-943029) · [строка 2053](symbols-0944.md#sym-943032)

<a id="sym-943024"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::TExistsBatchOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1899 · function

```
UE::DerivedData::FHttpCacheStore::TExistsBatchOp::TExistsBatchOp(FHttpCacheStore & InCacheStore,IRequestOwner & InOwner)
```

Границы Ctags · строки 1899–1903

```
1902 Пустое тело функции.
```

<a id="sym-943025"></a>

## UE::DerivedData::PolicyHasAnyFlags

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1905 · function

```
bool UE::DerivedData::PolicyHasAnyFlags(ECachePolicy Policy,ECachePolicy Contains)
```

Возвращает результат EnumHasAnyFlags с аргументами Policy, Contains. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1905–1908

```
1907 Возвращает EnumHasAnyFlags(Policy, Contains)
```

<a id="sym-943026"></a>

## UE::DerivedData::PolicyHasAnyFlags

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1910 · function

```
bool UE::DerivedData::PolicyHasAnyFlags(const FCacheRecordPolicy & Policy,ECachePolicy Contains)
```

AST · строки 1910–1913

```
1912 Возвращает EnumHasAnyFlags(Policy.GetRecordPolicy(), Contains)
```

<a id="sym-943027"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1916 · function

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists(TConstArrayView<RequestType> InRequests,FOnComplete && InOnComplete)
```

Границы Ctags · строки 1916–1977

```
1918 Объявляет — FRequestTimer RequestTimer(RequestStats);
1920 Записывает в OnComplete значение MoveTemp(InOnComplete)
1922 Вызывает Requests.Empty(InRequests.Num())
1923 Перебор — for (const RequestType& Request : InRequests)
1925   Если (!CacheStore.IsUsable())
1927     Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped exists check of %ls from '%ls' because this cache store is not available", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
1930     Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
1931     Переходит к следующей итерации — continue;
1934   Если (!PolicyHasAnyFlags(Request.Policy, ECachePolicy::QueryRemote))
1936     Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped exists check of %ls from '%ls' due to cache policy", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
1938     Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
1939     Переходит к следующей итерации — continue;
1942   Вызывает Requests.Emplace(Request)
1945 Если (Requests.IsEmpty())
1947   Завершает вызов без значения
1950 Объявляет — FCbWriter BodyWriter;
1951 Вызывает BodyWriter.BeginObject()
1952 Вызывает BodyWriter.BeginArray(ANSITEXTVIEW("ops"))
1953 Объявляет — uint32 OpIndex = 0;
1954 Перебор — for (const RequestType& Request : Requests)
1956   Вызывает BodyWriter.BeginObject()
1957   Вызывает BodyWriter.AddInteger(ANSITEXTVIEW("opId"), OpIndex)
1958   Вызывает BodyWriter.AddString(ANSITEXTVIEW("op"), ANSITEXTVIEW("GET"))
1959   Объявляет — const FCacheKey& Key = Request.Key;
1960   Объявляет — TAnsiStringBuilder<64> Bucket;
1961   Вызывает Algo::Transform(Key.Bucket.ToString(), AppendChars(Bucket), FCharAnsi::ToLower)
1962   Вызывает BodyWriter.AddString(ANSITEXTVIEW("bucket"), Bucket)
1963   Вызывает BodyWriter.AddString(ANSITEXTVIEW("key"), LexToString(Key.Hash))
1964   Вызывает BodyWriter.AddBool(ANSITEXTVIEW("resolveAttachments"), true)
1965   Вызывает BodyWriter.EndObject()
1966   Операция — ++OpIndex
1968 Вызывает BodyWriter.EndArray()
1969 Вызывает BodyWriter.EndObject()
1970 Объявляет — FCbFieldIterator Body = BodyWriter.Save();
1972 Вызывает RequestTimer.Stop()
1973 Вызывает CacheStore.WaitForHttpOperationAsync(Owner, EOperationCategory::Exists, [Self = TRefCountPtr(this), Body = MoveTemp(Body)](TUniquePtr<FHttpOperation>&& Operation) mutable { Self->BeginExists(MoveTemp(Operation), MoveTemp(Body)); })
```

<a id="sym-943028"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists::__anon6a2b26561402

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1974 · function

```
UE::DerivedData::FHttpCacheStore::TExistsBatchOp::Exists::__anon6a2b26561402(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 1974–1976

```
1973 Захват лямбды — [Self = TRefCountPtr(this), Body = MoveTemp(Body)]
1975 Вызывает Self->BeginExists(MoveTemp(Operation), MoveTemp(Body))
```

<a id="sym-943029"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1980 · function

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists(TUniquePtr<FHttpOperation> && Operation,FCbFieldIterator && Body)
```

Границы Ctags · строки 1980–2018

```
1982 Если (UNLIKELY(!Operation))
1984   Перебор — for (const RequestType& Request : Requests)
1986     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with canceled request for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
1988     Записывает в RequestStats.Bucket значение Request.Key.Bucket
1989     Вызывает EndRequest(Request, {}, EStatus::Canceled)
1991   Завершает вызов без значения
1994 Объявляет — FRequestTimer RequestTimer(RequestStats);
1996 Объявляет — FHttpOperation& LocalOperation = *Operation;
1997 Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), CacheStore.Namespace))
1998 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*CacheStore.UnixSocketPath))
1999 Вызывает LocalOperation.SetMethod(EHttpMethod::Post)
2000 Вызывает LocalOperation.SetContentType(EHttpMediaType::CbObject)
2001 Вызывает LocalOperation.AddAcceptType(EHttpMediaType::CbObject)
2002 Вызывает LocalOperation.SetBody(FCompositeBuffer(Body.GetOuterBuffer()))
2003 Объявляет — const auto HasOverwriteKey = [this](const RequestType& Request) { TUniqueLock Lock(CacheStore.OverwriteKeysMutex); return CacheStore.OverwriteKeys.Contains(Request.Key); };
2008 Если (Algo::AnyOf(Requests, HasOverwriteKey))
2010   Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-Force-Consistent-Read"), ANSITEXTVIEW("true"))
2013 Вызывает RequestTimer.Stop()
2014 Вызывает LocalOperation.SendAsync(Owner, [Self = TRefCountPtr(this), Operation = MoveTemp(Operation)]() mutable { Self->EndExists(*Operation); })
```

<a id="sym-943030"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists::__anon6a2b26561502

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2004 · function

```
UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists::__anon6a2b26561502(const RequestType& Request)
```

Лямбда AST · строки 2004–2007

```
2003 Захват лямбды — [this]
2005 Объявляет — TUniqueLock Lock(CacheStore.OverwriteKeysMutex);
2006 Возвращает CacheStore.OverwriteKeys.Contains(Request.Key)
```

<a id="sym-943031"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists::__anon6a2b26561602

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2015 · function

```
UE::DerivedData::FHttpCacheStore::TExistsBatchOp::BeginExists::__anon6a2b26561602()
```

Лямбда AST · строки 2015–2017

```
2014 Захват лямбды — [Self = TRefCountPtr(this), Operation = MoveTemp(Operation)]
2016 Вызывает Self->EndExists(*Operation)
```

<a id="sym-943032"></a>

## UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2021 · function

```
void UE::DerivedData::FHttpCacheStore::TExistsBatchOp::EndExists(FHttpOperation & Operation)
```

Границы Ctags с фрагментами · строки 2021–2133

```
2023 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_ExistsBatch_EndExists)
2024 Операция — ON_SCOPE_EXIT { // OnComplete may be called multiple times in the span of EndExists, but by the time this method finishes, it will never be used and can be destroyed OnComplete.Reset(); }
2030 Объявляет — FRequestTimer RequestTimer(RequestStats);
2032 Вызывает Operation.GetStats(RequestStats)
2035 Обновляет RequestStats.PhysicalReadSize операцией /= с Requests.Num()
2036 Обновляет RequestStats.PhysicalWriteSize операцией /= с Requests.Num()
2037 Записывает в RequestStats.MainThreadTime значение FMonotonicTimeSpan::FromSeconds(RequestStats.MainThreadTime.ToSeconds() / Requests.Num())
2038 Записывает в RequestStats.OtherThreadTime значение FMonotonicTimeSpan::FromSeconds(RequestStats.OtherThreadTime.ToSeconds() / Requests.Num())
2039 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
2040 Записывает в RequestStats.Op значение ERequestOp::Get
2042 Если (const EHttpErrorCode ErrorCode = Operation.GetErrorCode(); ErrorCode != EHttpErrorCode::None)
2044   Вызывает RequestTimer.Stop()
2045   Перебор — for (const RequestType& Request : Requests)
2047     Если (ErrorCode != EHttpErrorCode::Canceled)
2049       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with failed HTTP request due to error or retry exhaustion on record for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2052     Записывает в RequestStats.Bucket значение Request.Key.Bucket
2053     Вызывает EndRequest(Request, {}, EStatus::Error)
2055   Завершает вызов без значения
2058 Объявляет — const int32 OverallStatusCode = Operation.GetStatusCode();
2059 Если (OverallStatusCode < 200 || OverallStatusCode > 204)
2061   Вызывает RequestTimer.Stop()
2062   Перебор — for (const RequestType& Request : Requests)
2064     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with failed non-success status code for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2066     Записывает в RequestStats.Bucket значение Request.Key.Bucket
2067     Вызывает EndRequest(Request, {}, EStatus::Error)
2069   Завершает вызов без значения
2072 Объявляет — FMemoryView ResponseView = Operation.GetBody();
2073 Если (ValidateCompactBinary(ResponseView, ECbValidateMode::Default) != ECbValidateError::None)
2075   Вызывает RequestTimer.Stop()
2076   Перебор — for (const RequestType& Request : Requests)
2078     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache miss with corrupt response for %ls from '%ls'.", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2080     Записывает в RequestStats.Bucket значение Request.Key.Bucket
2081     Вызывает EndRequest(Request, {}, EStatus::Error)
2083   Завершает вызов без значения
2086 Вызывает RequestTimer.Stop()
2088 Объявляет — const FCbObjectView ResponseObject(ResponseView.GetData());
2089 Объявляет — const FCbArrayView Results = ResponseObject[ANSITEXTVIEW("results")].AsArrayView();
2091 Если (Results.Num() != Requests.Num())
2093   Вызывает UE_LOG(LogDerivedDataCache, Log, TEXT("%s: Cache exists returned unexpected quantity of results (expected %d, got %" UINT64_FMT ")."), *CacheStore.NodeName, Requests.Num(), Results.Num())
2096   Перебор — for (const RequestType& Request : Requests)
2098     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid response for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2100     Записывает в RequestStats.Bucket значение Request.Key.Bucket
2101     Вызывает EndRequest(Request, {}, EStatus::Error)
2103   Завершает вызов без значения
2106 Перебор — for (FCbFieldView ResultField : Results)
2108   Объявляет — const FCbObjectView ResultObject = ResultField.AsObjectView();
2109   Объявляет — const uint32 OpId = ResultObject[ANSITEXTVIEW("opId")].AsUInt32();
2110   Объявляет — const int32 StatusCode = ResultObject[ANSITEXTVIEW("statusCode")].AsInt32();
2111   Объявляет — const FCbObjectView ResponseItemView = ResultObject[ANSITEXTVIEW("response")].AsObjectView();
2113   Если (OpId >= (uint32)Requests.Num())
2115     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Encountered invalid opId %d while querying %d values", *CacheStore.NodeName, OpId, Requests.Num())
2117     Переходит к следующей итерации — continue;
2120   Объявляет — const RequestType& Request = Requests[int32(OpId)];
2121   Записывает в RequestStats.Bucket значение Request.Key.Bucket
2123   Если (StatusCode < 200 || StatusCode > 204)
2125     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with unsuccessful response code %d for %ls from '%ls'", *CacheStore.NodeName, StatusCode, *WriteToString<96>(Request.Key), *Request.Name)
2127     Вызывает EndRequest(Request, {}, EStatus::Error)
2128     Переходит к следующей итерации — continue;
2131   Вызывает EndRequest(Request, ResponseItemView, EStatus::Ok)
```

<a id="sym-943033"></a>

## UE::DerivedData::FHttpCacheStore::FExistsRecordBatchOp::EndRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2136 · function

```
void UE::DerivedData::FHttpCacheStore::FExistsRecordBatchOp::EndRequest(const FCacheGetRequest & Request,const FCbObjectView ResponseView,EStatus Status)
```

Границы Ctags · строки 2136–2158

```
2138 Объявляет — FOptionalCacheRecord Record;
2139 Если (Status == EStatus::Ok && ResponseView && !LoadFromCompactBinary(ResponseView.AsFieldView(), Record))
2141   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache miss with record load failure for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2143   Записывает в Status значение EStatus::Error
2146 Записывает в RequestStats.Type значение ERequestType::Record
2147 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
2148 Записывает в RequestStats.Status значение Status
2149 Если (Record.IsNull())
2151   Записывает в Record значение FCacheRecord(Request.Key)
2153 Вызывает OnComplete({Request.Name, MoveTemp(Record).Get(), Request.UserData, Status})
2154 Если (CacheStore.StoreStats)
2156   Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-943034"></a>

## UE::DerivedData::FHttpCacheStore::FExistsValueBatchOp::EndRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2161 · function

```
void UE::DerivedData::FHttpCacheStore::FExistsValueBatchOp::EndRequest(const FCacheGetValueRequest & Request,const FCbObjectView ResponseView,EStatus Status)
```

Границы Ctags · строки 2161–2188

```
2163 Объявляет — FValue Value;
2164 Если (Status == EStatus::Ok && ResponseView)
2166   Объявляет — const FIoHash RawHash = ResponseView[ANSITEXTVIEW("RawHash")].AsHash();
2167   Объявляет — const uint64 RawSize = ResponseView[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64);
2168   Если (RawHash.IsZero() || RawSize == MAX_uint64)
2170     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2172     Записывает в Status значение EStatus::Error
2174   Иначе
2176     Записывает в Value значение FValue(RawHash, RawSize)
2180 Записывает в RequestStats.Type значение ERequestType::Value
2181 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
2182 Записывает в RequestStats.Status значение Status
2183 Вызывает OnComplete({Request.Name, Request.Key, Value, Request.UserData, Status})
2184 Если (CacheStore.StoreStats)
2186   Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-943035"></a>

## UE::DerivedData::FHttpCacheStore::FExistsChunkBatchOp::EndRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2191 · function

```
void UE::DerivedData::FHttpCacheStore::FExistsChunkBatchOp::EndRequest(const FCacheGetChunkRequest & Request,const FCbObjectView ResponseView,EStatus Status)
```

Границы Ctags · строки 2191–2270

```
2193 Если (Request.Id.IsValid())
2195   Объявляет — FValueWithId Value;
2196   Объявляет — FOptionalCacheRecord Record;
2197   Если (Status == EStatus::Ok && ResponseView && !LoadFromCompactBinary(ResponseView.AsFieldView(), Record))
2199     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache miss with record load failure for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2201     Записывает в Status значение EStatus::Error
2203   Иначе
2203     Если (Record.IsValid())
2205       Записывает в Value значение Record.Get().GetValue(Request.Id)
2206       Если (!Value || Value.GetRawHash().IsZero())
2208         Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with missing/invalid value %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<24>(Request.Id), *WriteToString<96>(Request.Key), *Request.Name)
2210         Записывает в Status значение EStatus::Error
2212       Иначе
2212         Если (!Request.RawHash.IsZero() && Request.RawHash != Value.GetRawHash())
2214           Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with mismatched value %ls received hash %ls when expected hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<24>(Request.Id), *WriteToString<40>(Value.GetRawHash()), *WriteToString<40>(Request.RawHash), *WriteToString<96>(Request.Key), *Request.Name)
2216           Вызывает Value.Reset()
2217           Записывает в Status значение EStatus::Error
2221   Объявляет — const uint64 LogicalRawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
2222   Объявляет — const uint64 ResponseRawSize = FMath::Min(Value.GetRawSize() - LogicalRawOffset, Request.RawSize);
2224   Записывает в RequestStats.Type значение ERequestType::Record
2225   Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
2226   Записывает в RequestStats.Status значение Status
2227   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, ResponseRawSize, Value.GetRawHash(), {}, Request.UserData, Status})
2228   Если (CacheStore.StoreStats)
2230     Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
2233 Иначе
2235   Объявляет — FValue Value;
2236   Если (Status == EStatus::Ok && ResponseView)
2238     Объявляет — const FIoHash RawHash = ResponseView[ANSITEXTVIEW("RawHash")].AsHash();
2239     Объявляет — const uint64 RawSize = ResponseView[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64);
2240     Если (RawHash.IsZero() || RawSize == MAX_uint64)
2242       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<24>(Request.Id), *WriteToString<96>(Request.Key), *Request.Name)
2244       Записывает в Status значение EStatus::Error
2246     Иначе
2246       Если (!Request.RawHash.IsZero() && Request.RawHash != RawHash)
2248         Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with mismatched value received hash %ls when expected hash %ls for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<40>(RawHash), *WriteToString<40>(Request.RawHash), *WriteToString<96>(Request.Key), *Request.Name)
2250         Записывает в Status значение EStatus::Error
2252       Иначе
2254         Записывает в Value значение FValue(RawHash, RawSize)
2258   Объявляет — const uint64 LogicalRawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
2259   Объявляет — const uint64 ResponseRawSize = FMath::Min(Value.GetRawSize() - LogicalRawOffset, Request.RawSize);
2261   Записывает в RequestStats.Type значение ERequestType::Value
2262   Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
2263   Записывает в RequestStats.Status значение Status
2264   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, ResponseRawSize, Value.GetRawHash(), {}, Request.UserData, Status})
2265   Если (CacheStore.StoreStats)
2267     Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-943036"></a>

## UE::DerivedData::FHttpCacheStore::FHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2274 · function

```
UE::DerivedData::FHttpCacheStore::FHttpCacheStore(const FHttpCacheStoreParams & Params,ICacheStoreOwner & Owner)
```

AST · строки 2274–2403

```
2275 Инициализирует — : NodeName(Params.Name) , Domain(Params.Host) , Namespace(Params.Namespace) , OAuthProvider(Params.OAuthProvider) , OAuthClientId(Params.OAuthClientId) , OAuthSecret(Params.OAuthSecret) , OAuthScope(Params.OAuthScope) , OAuthProviderIdentifier(Params.OAuthProviderIdentifier) , OAuthAccessToken(Params.OAuthAccessToken) , HttpVersion(Params.HttpVersion) , UnixSocketPath(Params.UnixSocketPath) , AuthScheme(Params.AuthScheme) , StoreOwner(Owner) , bReadOnly(Params.bReadOnly) , bWriteOnly(Params.bWriteOnly) , bBypassProxy(Params.bBypassProxy)
2292 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_Construct)
2295 Цикл с условием — while (Domain.RemoveFromEnd(TEXT("/")))
2295   Операция — ;
2297 Записывает в EffectiveDomain значение WriteToAnsiString<128>(Domain)
2299 Объявляет — TAnsiStringBuilder<256> ResolvedHost;
2300 Объявляет — double ResolvedLatency;
2301 Объявляет — FHttpHostBuilder HostBuilder;
2302 Вызывает HostBuilder.AddFromString(EffectiveDomain)
2303 Если (!Params.DiscoveryHost.IsEmpty())
2305   Объявляет — TAnsiStringBuilder<256> DiscoveryHost;
2306   Вызывает DiscoveryHost.Append(Params.DiscoveryHost)
2307   Вызывает AcquireAccessToken()
2308   Вызывает HostBuilder.AddFromEndpoint(DiscoveryHost, WriteToAnsiString<1024>(*Access))
2310 Если (HostBuilder.ResolveHost(/* Warning timeout */ 1.0, 4.0 /* Max duration timeout*/, ResolvedHost, ResolvedLatency))
2312   Записывает в EffectiveDomain значение ResolvedHost
2314 Иначе
2317   Записывает в EffectiveDomain значение ResolvedHost
2319   Объявляет — FString HostCandidates = HostBuilder.GetHostCandidatesString();
2320   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Unable to resolve best host candidate to use, most likely none of the suggested hosts was reachable. Attempted hosts were: '%ls' .", *NodeName, *HostCandidates)
2323 Объявляет — TAnsiStringBuilder<256> ResolvedDomain;
2324 Если (Params.bResolveHostCanonicalName && TryResolveCanonicalHost(EffectiveDomain, ResolvedDomain))
2327   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Pinned to %s based on DNS canonical name.", *NodeName, *ResolvedDomain)
2329   Записывает в EffectiveDomain значение ResolvedDomain
2332 Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Using session id %ls.", *NodeName, *WriteToString<64>(FApp::GetSessionObjectId()))
2334 Ветка препроцессора — #if WITH_SSL
2335   Если (!Params.HostPinnedPublicKeys.IsEmpty() && EffectiveDomain.StartsWith(ANSITEXTVIEW("https://")))
2337     Вызывает FSslModule::Get().GetCertificateManager().SetPinnedPublicKeys(FString(GetDomainFromUri(EffectiveDomain)), Params.HostPinnedPublicKeys)
2339   Если (!Params.OAuthPinnedPublicKeys.IsEmpty() && OAuthProvider.StartsWith(TEXT("https://")))
2341     Вызывает FSslModule::Get().GetCertificateManager().SetPinnedPublicKeys(FString(GetDomainFromUri(WriteToAnsiString<256>(OAuthProvider))), Params.OAuthPinnedPublicKeys)
2345 Объявляет — constexpr uint32 MaxTotalConnections = 8;
2346 Объявляет — FHttpConnectionPoolParams ConnectionPoolParams;
2347 Записывает в ConnectionPoolParams.MaxConnections значение MaxTotalConnections
2348 Записывает в ConnectionPoolParams.MinConnections значение MaxTotalConnections
2349 Записывает в ConnectionPool значение IHttpManager::Get().CreateConnectionPool(ConnectionPoolParams)
2351 Объявляет — FHttpClientParams ClientParams = GetDefaultClientParams();
2353 Объявляет — THttpUniquePtr<IHttpClient> Client = ConnectionPool->CreateClient(ClientParams);
2354 Объявляет — FHealthCheckOp HealthCheck(*this, *Client, StoreOwner);
2355 Если (AcquireAccessToken(Client.Get()) && HealthCheck.IsReady())
2358   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_GETBLOBS_REQUEST_POOL_SIZE
2359   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_GETBLOBS_REQUEST_POOL_SIZE
2360   Вызывает GetBlobsRequestQueue.Initialize(*ConnectionPool, ClientParams)
2366   Записывает в ClientParams.LowSpeedLimit значение 1
2367   Записывает в ClientParams.LowSpeedTime значение 60
2368   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_GETREF_REQUEST_POOL_SIZE
2369   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_GETREF_REQUEST_POOL_SIZE
2370   Вызывает GetRefRequestQueue.Initialize(*ConnectionPool, ClientParams)
2371   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_EXISTS_REQUEST_POOL_SIZE
2372   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_EXISTS_REQUEST_POOL_SIZE
2373   Вызывает ExistsRequestQueue.Initialize(*ConnectionPool, ClientParams)
2374   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_PUTREF_REQUEST_POOL_SIZE
2375   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_PUTREF_REQUEST_POOL_SIZE
2376   Вызывает PutRefRequestQueue.Initialize(*ConnectionPool, ClientParams)
2377   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_PUTBLOBS_REQUEST_POOL_SIZE
2378   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_PUTBLOBS_REQUEST_POOL_SIZE
2379   Вызывает PutBlobsRequestQueue.Initialize(*ConnectionPool, ClientParams)
2380   Записывает в ClientParams.MaxRequests значение UE_HTTPDDC_PUTFINALIZE_REQUEST_POOL_SIZE
2381   Записывает в ClientParams.MinRequests значение UE_HTTPDDC_PUTFINALIZE_REQUEST_POOL_SIZE
2382   Вызывает PutFinalizeRequestQueue.Initialize(*ConnectionPool, ClientParams)
2384   Записывает в bIsUsable значение true
2386   Объявляет — ECacheStoreFlags Flags = ECacheStoreFlags::Remote;
2387   Обновляет Flags операцией |= с Params.bWriteOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Query
2388   Обновляет Flags операцией |= с Params.bReadOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Store
2389   Объявляет — TStringBuilder<256> Path(InPlace, ResolvedHost, TEXTVIEW(" ("), Namespace, TEXTVIEW(")"));
2390   Вызывает StoreOwner.Add(NodeName, this, Flags)
2391   Записывает в StoreStats значение StoreOwner.CreateStats(this, Flags, TEXTVIEW("Unreal Cloud DDC"), Params.Name, Path)
2393   Вызывает StoreStats->SetAttribute(TEXTVIEW("Domain"), Domain)
2394   Вызывает StoreStats->SetAttribute(TEXTVIEW("ResolvedDomain"), WriteToString<128>(ResolvedHost))
2395   Вызывает StoreStats->SetAttribute(TEXTVIEW("EffectiveDomain"), WriteToString<128>(EffectiveDomain))
2396   Вызывает StoreStats->SetAttribute(TEXTVIEW("Namespace"), Namespace)
2397   Вызывает StoreStats->SetAttribute(TEXTVIEW("LoginAttempts"), WriteToString<16>(LoginAttempts))
2398   Вызывает StoreStats->SetAttribute(TEXTVIEW("InteractiveLoginAttempts"), WriteToString<16>(InteractiveLoginAttempts))
2399   Вызывает StoreStats->SetAttribute(TEXTVIEW("FailedLoginAttempts"), WriteToString<16>(FailedLoginAttempts))
2402 Записывает в AnyInstance значение this
```

<a id="sym-943037"></a>

## UE::DerivedData::FHttpCacheStore::~FHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2405 · function

```
UE::DerivedData::FHttpCacheStore::~FHttpCacheStore()
```

AST · строки 2405–2421

```
2407 Если (RefreshAccessTokenHandle.IsValid())
2409   Вызывает FTSTicker::RemoveTicker(RefreshAccessTokenHandle)
2412 Если (StoreStats)
2414   Вызывает StoreOwner.DestroyStats(StoreStats)
2417 Если (AnyInstance == this)
2419   Записывает в AnyInstance значение nullptr
```

<a id="sym-943038"></a>

## UE::DerivedData::HttpVersionFromString

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2424 · function

```
bool UE::DerivedData::HttpVersionFromString(EHttpVersion & OutVersion,const TStringView<CharType> String)
```

AST · строки 2424–2452

```
2426 Объявляет — const auto ConvertedString = StringCast<UTF8CHAR, 16>(String.GetData(), String.Len());
2427 Если (ConvertedString == UTF8TEXTVIEW("none"))
2429   Записывает в OutVersion значение EHttpVersion::None
2431 Иначе
2431   Если (ConvertedString == UTF8TEXTVIEW("http1.0"))
2433     Записывает в OutVersion значение EHttpVersion::V1_0
2435   Иначе
2435     Если (ConvertedString == UTF8TEXTVIEW("http1.1"))
2437       Записывает в OutVersion значение EHttpVersion::V1_1
2439     Иначе
2439       Если (ConvertedString == UTF8TEXTVIEW("http2"))
2441         Записывает в OutVersion значение EHttpVersion::V2
2443       Иначе
2443         Если (ConvertedString == UTF8TEXTVIEW("http2-only"))
2445           Записывает в OutVersion значение EHttpVersion::V2Only
2447         Иначе
2449           Возвращает false
2451 Возвращает true
```

<a id="sym-943039"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2454 · function

```
bool UE::DerivedData::TryLexFromString(EHttpVersion & OutVersion,FUtf8StringView String)
```

Возвращает результат HttpVersionFromString с аргументами OutVersion, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2454–2454

```
2454 Возвращает HttpVersionFromString(OutVersion, String)
```

<a id="sym-943040"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2455 · function

```
bool UE::DerivedData::TryLexFromString(EHttpVersion & OutVersion,FWideStringView String)
```

Возвращает результат HttpVersionFromString с аргументами OutVersion, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2455–2455

```
2455 Возвращает HttpVersionFromString(OutVersion, String)
```

<a id="sym-943041"></a>

## UE::DerivedData::FHttpCacheStore::GetDefaultClientParams

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2457 · function

```
FHttpClientParams UE::DerivedData::FHttpCacheStore::GetDefaultClientParams() const
```

AST · строки 2457–2474

```
2459 Объявляет — FHttpClientParams ClientParams;
2460 Записывает в ClientParams.DnsCacheTimeout значение 15
2461 Записывает в ClientParams.ConnectTimeoutMs значение 3 * 1000
2462 Записывает в ClientParams.LowSpeedLimit значение 1024
2463 Записывает в ClientParams.LowSpeedTime значение 10
2464 Записывает в ClientParams.TlsLevel значение EHttpTlsLevel::All
2465 Записывает в ClientParams.bFollowRedirects значение true
2466 Записывает в ClientParams.bFollow302Post значение true
2467 Записывает в ClientParams.bBypassProxy значение bBypassProxy
2469 Объявляет — EHttpVersion HttpVersionEnum = EHttpVersion::V2;
2470 Вызывает TryLexFromString(HttpVersionEnum, HttpVersion)
2471 Записывает в ClientParams.Version значение HttpVersionEnum
2473 Возвращает ClientParams
```

<a id="sym-943042"></a>

## UE::DerivedData::FHttpCacheStore::AcquireAccessToken

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2476 · function

```
bool UE::DerivedData::FHttpCacheStore::AcquireAccessToken(IHttpClient * Client)
```

AST с фрагментами · строки 2476–2617

```
2478 Если (Domain.StartsWith(TEXT("http://localhost")))
2480   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Skipping authorization for connection to localhost.", *NodeName)
2481   Возвращает true
2484 Операция — ON_SCOPE_EXIT { if (StoreStats) { StoreStats->SetAttribute(TEXTVIEW("LoginAttempts"), WriteToString<16>(LoginAttempts)); StoreStats->SetAttribute(TEXTVIEW("InteractiveLoginAttempts"), WriteToString<16>(InteractiveLoginAttempts)); StoreStats->SetAttribute(TEXTVIEW("FailedLoginAttempts"), WriteToString<16>(FailedLoginAttempts)); } }
2494 Операция — LoginAttempts++
2497 Если (FailedLoginAttempts > UE_HTTPDDC_MAX_FAILED_LOGIN_ATTEMPTS)
2499   Возвращает false
2502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_AcquireAccessToken)
2506 Объявляет — const uint32 WantsToUpdateTokenSerial = Access ? Access->GetSerial() : 0;
2508 Объявляет — FScopeLock Lock(&AccessCs);
2511 Если (Access && Access->GetSerial() > WantsToUpdateTokenSerial)
2513   Возвращает true
2516 Если (!OAuthAccessToken.IsEmpty())
2518   Вызывает SetAccessTokenAndUnlock(Lock, OAuthAccessToken)
2519   Возвращает true
2522 Если (!OAuthSecret.IsEmpty())
2524   Объявляет — THttpUniquePtr<IHttpClient> LocalClient;
2525   Если (!Client)
2527     Записывает в LocalClient значение ConnectionPool->CreateClient(GetDefaultClientParams())
2528     Записывает в Client значение LocalClient.Get()
2531   Объявляет — FHttpRequestParams RequestParams;
2532   Записывает в RequestParams.bIgnoreMaxRequests значение true
2533   Объявляет — FHttpOperation Operation(Client->TryCreateRequest(RequestParams), StoreOwner);
2534   Вызывает Operation.SetUri(StringCast<ANSICHAR>(*OAuthProvider))
2536   Если (OAuthProvider.StartsWith(TEXT("http://localhost")))
2539     Вызывает Operation.Send()
2541   Иначе
2543     Объявляет — TUtf8StringBuilder<256> OAuthFormData;
2544     Операция — OAuthFormData << ANSITEXTVIEW("client_id=") << OAuthClientId << ANSITEXTVIEW("&scope=") << OAuthScope << ANSITEXTVIEW("&grant_type=client_credentials") << ANSITEXTVIEW("&client_secret=") << OAuthSecret
2550     Вызывает Operation.SetMethod(EHttpMethod::Post)
2551     Вызывает Operation.SetContentType(EHttpMediaType::FormUrlEncoded)
2552     Вызывает Operation.SetBody(FCompositeBuffer(FSharedBuffer::MakeView(MakeMemoryView(OAuthFormData))))
2553     Вызывает Operation.Send()
2556   Если (Operation.GetStatusCode() == 200)
2558     Если (TSharedPtr<FJsonObject> ResponseObject = Operation.GetBodyAsJson())
2560       Объявляет — FString AccessTokenString;
2561       Объявляет — double ExpiryTimeSeconds = 0.0;
2562       Если (ResponseObject->TryGetStringField(TEXT("access_token"), AccessTokenString) && ResponseObject->TryGetNumberField(TEXT("expires_in"), ExpiryTimeSeconds))
2565         Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Logged in to HTTP DDC services. Expires in %.0f seconds.", *NodeName, ExpiryTimeSeconds)
2567         Вызывает SetAccessTokenAndUnlock(Lock, AccessTokenString, ExpiryTimeSeconds)
2568         Возвращает true
2573   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to log in to HTTP services with request %ls.", *NodeName, *WriteToString<256>(Operation))
2574   Операция — FailedLoginAttempts++
2575   Возвращает false
2578 Если (!OAuthProviderIdentifier.IsEmpty())
2580   Объявляет — FString AccessTokenString;
2581   Объявляет — FDateTime TokenExpiresAt;
2582   Объявляет — bool bWasInteractiveLogin = false;
2584   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
2585   Объявляет — EDesktopLoginInteractionLevel InteractionLevel = FApp::IsUnattended() ? EDesktopLoginInteractionLevel::TimeLimited : EDesktopLoginInteractionLevel::Interactive;
2586   Если (DesktopPlatform && DesktopPlatform->GetOidcAccessToken(FPaths::RootDir(), FPaths::GetProjectFilePath(), OAuthProviderIdentifier, InteractionLevel, GWarn, AccessTokenString, TokenExpiresAt, bWasInteractiveLogin))
2588     Если (bWasInteractiveLogin)
2590       Операция — InteractiveLoginAttempts++
2593     Объявляет — const double ExpiryTimeSeconds = (TokenExpiresAt - FDateTime::UtcNow()).GetTotalSeconds();
2594     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: OidcToken: Logged in to HTTP DDC services. Expires at %ls which is in %.0f seconds.", *NodeName, *TokenExpiresAt.ToString(), ExpiryTimeSeconds)
2597     Вызывает SetAccessTokenAndUnlock(Lock, AccessTokenString, ExpiryTimeSeconds)
2598     Возвращает true
2600   Иначе
2600     Если (DesktopPlatform)
2602       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: OidcToken: Failed to log in to HTTP services.", *NodeName)
2603       Операция — FailedLoginAttempts++
2604       Возвращает false
2606     Иначе
2608       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: OidcToken: Use of OAuthProviderIdentifier requires that the target depend on DesktopPlatform.", *NodeName)
2609       Операция — FailedLoginAttempts++
2610       Возвращает false
2614 Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: No available configuration to acquire an access token.", *NodeName)
2615 Операция — FailedLoginAttempts++
2616 Возвращает false
```

<a id="sym-943043"></a>

## UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2619 · function

```
void UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock(FScopeLock & Lock,FStringView Token,double RefreshDelay)
```

AST · строки 2619–2665

```
2622 Объявляет — FTSTicker::FDelegateHandle ExpiredRefreshAccessTokenHandle = MoveTemp(RefreshAccessTokenHandle);
2623 Вызывает RefreshAccessTokenHandle.Reset()
2625 Если (!Access)
2627   Записывает в Access значение MakeUnique<FHttpAccessToken>()
2629 Вызывает Access->SetToken(AuthScheme, Token)
2631 Объявляет — constexpr double RefreshGracePeriod = 20.0f;
2632 Если (RefreshDelay > RefreshGracePeriod)
2635   Если (!IsRunningCommandlet())
2637     Записывает в RefreshAccessTokenHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float DeltaTime) { AcquireAccessToken(); return false; } ), float(FMath::Min(RefreshDelay - RefreshGracePeriod, MAX_flt)))
2647   Записывает в RefreshAccessTokenTime значение FPlatformTime::Seconds() + RefreshDelay - RefreshGracePeriod * 0.5f
2649 Иначе
2651   Записывает в RefreshAccessTokenTime значение 0.0
2655 Записывает в FailedLoginAttempts значение 0
2660 Вызывает Lock.Unlock()
2661 Если (ExpiredRefreshAccessTokenHandle.IsValid())
2663   Вызывает FTSTicker::RemoveTicker(MoveTemp(ExpiredRefreshAccessTokenHandle))
```

<a id="sym-943044"></a>

## UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock::__anon6a2b26561702

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2639 · function

```
UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock::__anon6a2b26561702(float DeltaTime)
```

Лямбда AST · строки 2639–2642

```
2638 Захват лямбды — [this]
2640 Вызывает AcquireAccessToken()
2641 Возвращает false
```

<a id="sym-943045"></a>

## UE::DerivedData::FHttpCacheStore::PickRequestQueue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2667 · function

```
FHttpRequestQueue & UE::DerivedData::FHttpCacheStore::PickRequestQueue(EOperationCategory Category)
```

Границы Ctags · строки 2667–2687

```
2669 Выбор ветви — switch (Category)
2671   Ветка EOperationCategory::GetRef
2672     Возвращает GetRefRequestQueue
2673   Ветка EOperationCategory::GetBlobs
2674     Возвращает GetBlobsRequestQueue
2675   Ветка EOperationCategory::Exists
2676     Возвращает ExistsRequestQueue
2677   Ветка EOperationCategory::PutRef
2678     Возвращает PutRefRequestQueue
2679   Ветка EOperationCategory::PutBlobs
2680     Возвращает PutBlobsRequestQueue
2681   Ветка EOperationCategory::PutFinalize
2682     Возвращает PutFinalizeRequestQueue
2683   Ветка default
2684     Вызывает checkNoEntry()
2685     Возвращает GetBlobsRequestQueue
```

<a id="sym-943046"></a>

## UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2689 · function

```
void UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync(IRequestOwner & Owner,EOperationCategory Category,TUniqueFunction<void (TUniquePtr<FHttpOperation> &&)> && OnOperation)
```

AST · строки 2689–2711

```
2691 Вызывает WaitForHttpRequestAsync(Owner, Category, [this, OnOperation = MoveTemp(OnOperation)](THttpUniquePtr<IHttpRequest>&& Request) { if (UNLIKELY(!Request)) { OnOperation({}); return; } if (Access && RefreshAccessTokenTime > 0.0 && RefreshAccessTokenTime < FPlatformTime::Seconds()) { AcquireAccessToken(); } if (Access) { Request->AddHeader(ANSITEXTVIEW("Authorization"), WriteToAnsiString<1024>(*Access)); } OnOperation(MakeUnique<FHttpOperation>(MoveTemp(Request), StoreOwner)); })
```

<a id="sym-943047"></a>

## UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync::__anon6a2b26561802

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2692 · function

```
UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync::__anon6a2b26561802(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 2692–2710

```
2691 Захват лямбды — [this, OnOperation = MoveTemp(OnOperation)]
2693 Если (UNLIKELY(!Request))
2695   Вызывает OnOperation({})
2696   Завершает вызов без значения
2699 Если (Access && RefreshAccessTokenTime > 0.0 && RefreshAccessTokenTime < FPlatformTime::Seconds())
2701   Вызывает AcquireAccessToken()
2704 Если (Access)
2706   Вызывает Request->AddHeader(ANSITEXTVIEW("Authorization"), WriteToAnsiString<1024>(*Access))
2709 Вызывает OnOperation(MakeUnique<FHttpOperation>(MoveTemp(Request), StoreOwner))
```

<a id="sym-943048"></a>

## UE::DerivedData::FHttpCacheStore::WaitForHttpRequestAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2713 · function

```
void UE::DerivedData::FHttpCacheStore::WaitForHttpRequestAsync(IRequestOwner & Owner,EOperationCategory Category,TUniqueFunction<void (THttpUniquePtr<IHttpRequest> &&)> && OnRequest)
```

AST · строки 2713–2718

```
2715 Объявляет — FHttpRequestParams Params;
2716 Объявляет — FHttpRequestQueue& RequestQueue = PickRequestQueue(Category);
2717 Вызывает RequestQueue.CreateRequestAsync(Owner, Params, MoveTemp(OnRequest))
```

<a id="sym-943049"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2720 · function

```
void UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync(IRequestOwner & Owner,const FCachePutRequest & Request,FOnCachePutComplete && OnComplete)
```

AST · строки 2720–2825

```
2722 Объявляет — const FCacheKey& Key = Request.Record.GetKey();
2724 Если (bReadOnly)
2726   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%ls' because this cache store is read-only", *NodeName, *WriteToString<96>(Key), *Request.Name)
2729   Возвращает OnComplete(Request.MakeResponse(EStatus::Error))
2733 Объявляет — const ECachePolicy RecordPolicy = Request.Policy.GetRecordPolicy();
2734 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::StoreRemote))
2736   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%ls' due to cache policy", *NodeName, *WriteToString<96>(Key), *Request.Name)
2738   Возвращает OnComplete(Request.MakeResponse(EStatus::Error))
2741 Объявляет — TRefCountPtr<FPutPackageOp> Op = FPutPackageOp::New(*this, Owner, Request.Name);
2743 Объявляет — FCbPackage Package;
2745 Объявляет — FRequestStats& RequestStats = Op->EditStats();
2746 Записывает в RequestStats.Bucket значение Key.Bucket
2747 Записывает в RequestStats.Type значение ERequestType::Record
2748 Записывает в RequestStats.Op значение ERequestOp::Put
2750 Объявляет — FRequestTimer RequestTimer(RequestStats);
2751 Записывает в Package значение Request.Record.Save()
2754 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::QueryRemote))
2757   Объявляет — TUniqueLock Lock(OverwriteKeysMutex);
2758   Вызывает OverwriteKeys.Add(Key)
2761 Вызывает Op->Put(Key, Request.Policy, MoveTemp(Package), [this, Op, Request, OnComplete = MoveTemp(OnComplete)](FPutPackageOp::FResponse&& OpResponse) mutable { if (OpResponse.Status == EStatus::Ok) { if (const FCbObject& Meta = Request.Record.GetMeta()) { Op->EditStats().LogicalWriteSize += Meta.GetSize(); } } TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize); FCachePutResponse Response = Request.MakeResponse(OpResponse.Status); if (FOptionalCacheRecord ExistingRecord; OpResponse.ExistingObject && LoadFromCompactBinary(OpResponse.ExistingObject.AsFieldView(), ExistingRecord)) { // Report puts of non-deterministic records by ignoring known-non-deterministic values. const auto MakeValueTuple = [&Request](const FValueWithId& Value) -> TTuple<FValueId, FIoHash> { return !EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? MakeTuple(Value.GetId(), Value.GetRawHash()) : TTuple<FValueId, FIoHash>{}; }; if (!Algo::CompareBy(ExistingRecord.Get().GetValues(), Request.Record.GetValues(), MakeValueTuple)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic record for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Record.GetKey()), *Request.Name); } // Compare the whole record to check whether the record from the cache needs to be returned. if (!Algo::Compare(ExistingRecord.Get().GetValues(), Request.Record.GetValues())) { Response.Record = ExistingRecord.Get(); } // Compare the metadata to check whether the metadata from the cache needs to be returned. if (!ExistingRecord.Get().GetMeta().Equals(Response.Record.GetMeta())) { Response.Record = FCacheRecord::CreateByMove(Response.Record.GetKey(), CopyTemp(ExistingRecord.Get().GetMeta()), TArray<FValueWithId>(Response.Record.GetValues())); } } if (EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::SkipData) || Algo::AllOf(Response.Record.GetValues(), [&Request](const FValueWithId& Value) { return Value.HasData() || EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData); })) { return OnComplete(MoveTemp(Response)); } IRequestOwner& Owner = Op->GetOwner(); FRequestBarrier Barrier(Owner); const FCacheRecordPolicy Policy = Request.Policy.Transform([](ECachePolicy P) { return P | ECachePolicy::Query; }); GetCacheRecordAsync(Owner, Request.Name, Request.Record.GetKey(), Policy, Request.UserData, [OnComplete = MoveTemp(OnComplete)](FCacheGetResponse&& Response) { PRAGMA_DISABLE_DEPRECATION_WARNINGS; OnComplete({Response.Name, Response.Record.GetKey(), Response.Record, Response.UserData, Response.Status}); PRAGMA_ENABLE_DEPRECATION_WARNINGS; }); })
```

<a id="sym-943050"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2762 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902(FPutPackageOp::FResponse&& OpResponse)
```

Лямбда AST · строки 2762–2824

```
2761 Захват лямбды — [this, Op, Request, OnComplete = MoveTemp(OnComplete)]
2763 Если (OpResponse.Status == EStatus::Ok)
2765   Если (const FCbObject& Meta = Request.Record.GetMeta())
2767     Обновляет Op->EditStats().LogicalWriteSize операцией += с Meta.GetSize()
2771 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize)
2772 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize)
2774 Объявляет — FCachePutResponse Response = Request.MakeResponse(OpResponse.Status);
2776 Если (FOptionalCacheRecord ExistingRecord; OpResponse.ExistingObject && LoadFromCompactBinary(OpResponse.ExistingObject.AsFieldView(), ExistingRecord))
2779   Объявляет — const auto MakeValueTuple = [&Request](const FValueWithId& Value) -> TTuple<FValueId, FIoHash> { return !EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? MakeTuple(Value.GetId(), Value.GetRawHash()) : TTuple<FValueId, FIoHash>{}; };
2785   Если (!Algo::CompareBy(ExistingRecord.Get().GetValues(), Request.Record.GetValues(), MakeValueTuple))
2787     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic record for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
2792   Если (!Algo::Compare(ExistingRecord.Get().GetValues(), Request.Record.GetValues()))
2794     Записывает в Response.Record значение ExistingRecord.Get()
2798   Если (!ExistingRecord.Get().GetMeta().Equals(Response.Record.GetMeta()))
2800     Записывает в Response.Record значение FCacheRecord::CreateByMove(Response.Record.GetKey(), CopyTemp(ExistingRecord.Get().GetMeta()), TArray<FValueWithId>(Response.Record.GetValues()))
2805 Если (EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::SkipData) || Algo::AllOf(Response.Record.GetValues(), [&Request](const FValueWithId& Value) { return Value.HasData() || EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData); }))
2811   Возвращает OnComplete(MoveTemp(Response))
2814 Объявляет — IRequestOwner& Owner = Op->GetOwner();
2815 Объявляет — FRequestBarrier Barrier(Owner);
2816 Объявляет — const FCacheRecordPolicy Policy = Request.Policy.Transform([](ECachePolicy P) { return P | ECachePolicy::Query; });
2817 Вызывает GetCacheRecordAsync(Owner, Request.Name, Request.Record.GetKey(), Policy, Request.UserData, [OnComplete = MoveTemp(OnComplete)](FCacheGetResponse&& Response) { PRAGMA_DISABLE_DEPRECATION_WARNINGS; OnComplete({Response.Name, Response.Record.GetKey(), Response.Record, Response.UserData, Response.Status}); PRAGMA_ENABLE_DEPRECATION_WARNINGS; })
```

<a id="sym-943051"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561a02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2780 · function

```
TTuple<FValueId,FIoHash> UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561a02(const FValueWithId& Value)
```

Лямбда AST · строки 2780–2784

```
2779 Захват лямбды — [&Request]
2781 Возвращает !EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? MakeTuple(Value.GetId(), Value.GetRawHash()) : TTuple<FValueId, FIoHash>{}
```

<a id="sym-943052"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561b02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2807 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561b02(const FValueWithId& Value)
```

Лямбда AST · строки 2807–2809

```
2806 Захват лямбды — [&Request]
2808 Возвращает Value.HasData() || EnumHasAnyFlags(Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData)
```

<a id="sym-943053"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561c02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2816 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561c02(ECachePolicy P)
```

Лямбда AST · строки 2816–2816

```
2816 Захват лямбды — []
2816 Возвращает P | ECachePolicy::Query
```

<a id="sym-943054"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561d02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2819 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync::__anon6a2b26561902::__anon6a2b26561d02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 2819–2823

```
2818 Захват лямбды — [OnComplete = MoveTemp(OnComplete)]
2820 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2821 Вызывает OnComplete({Response.Name, Response.Record.GetKey(), Response.Record, Response.UserData, Response.Status})
2822 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-943055"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheValueAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2827 · function

```
void UE::DerivedData::FHttpCacheStore::PutCacheValueAsync(IRequestOwner & Owner,const FCachePutValueRequest & Request,FOnCachePutValueComplete && OnComplete)
```

AST · строки 2827–2896

```
2829 Если (bReadOnly)
2831   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%ls' because this cache store is read-only", *NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2834   Возвращает OnComplete(Request.MakeResponse(EStatus::Error))
2838 Если (!EnumHasAnyFlags(Request.Policy, ECachePolicy::StoreRemote))
2840   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%ls' due to cache policy", *NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2842   Возвращает OnComplete(Request.MakeResponse(EStatus::Error))
2845 Объявляет — TRefCountPtr<FPutPackageOp> Op = FPutPackageOp::New(*this, Owner, Request.Name);
2847 Объявляет — FCbPackage Package;
2849 Объявляет — FRequestStats& RequestStats = Op->EditStats();
2850 Записывает в RequestStats.Bucket значение Request.Key.Bucket
2851 Записывает в RequestStats.Type значение ERequestType::Value
2852 Записывает в RequestStats.Op значение ERequestOp::Put
2854 Объявляет — FRequestTimer RequestTimer(RequestStats);
2856 Объявляет — FCbWriter Writer;
2857 Вызывает SaveToCompactBinary(Writer, Request.Value, [&Package](FCbAttachment&& Attachment) { Package.AddAttachment(MoveTemp(Attachment)); })
2858 Вызывает Package.SetObject(Writer.Save().AsObject())
2861 Если (!EnumHasAnyFlags(Request.Policy, ECachePolicy::QueryRemote))
2864   Объявляет — TUniqueLock Lock(OverwriteKeysMutex);
2865   Вызывает OverwriteKeys.Add(Request.Key)
2868 Вызывает Op->Put(Request.Key, Request.Policy, MoveTemp(Package), [this, Op, Request, OnComplete = MoveTemp(OnComplete)](FPutPackageOp::FResponse&& OpResponse) mutable { TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize); FCachePutValueResponse Response = Request.MakeResponse(OpResponse.Status); if (FValue ExistingValue; OpResponse.ExistingObject && LoadFromCompactBinary(OpResponse.ExistingObject.AsFieldView(), ExistingValue)) { UE_CLOGF(!EnumHasAnyFlags(Request.Policy, ECachePolicy::NonDeterministic), LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic value for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Key), *Request.Name); Response.Value = ExistingValue; } if (EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData) || Response.Value.HasData()) { return OnComplete(MoveTemp(Response)); } IRequestOwner& Owner = Op->GetOwner(); FRequestBarrier Barrier(Owner); GetCacheValueAsync(Owner, Request.Name, Request.Key, Request.Policy | ECachePolicy::Query, ERequestOp::Put, Request.UserData, [OnComplete = MoveTemp(OnComplete)](FCacheGetValueResponse&& Response) { OnComplete({Response.Name, Response.Key, Response.Value, Response.UserData, Response.Status}); }); })
```

<a id="sym-943056"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561e02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2857 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561e02(FCbAttachment&& Attachment)
```

Лямбда AST · строки 2857–2857

```
2857 Захват лямбды — [&Package]
2857 Вызывает Package.AddAttachment(MoveTemp(Attachment))
```

<a id="sym-943057"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561f02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2869 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561f02(FPutPackageOp::FResponse&& OpResponse)
```

Лямбда AST · строки 2869–2895

```
2868 Захват лямбды — [this, Op, Request, OnComplete = MoveTemp(OnComplete)]
2870 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize)
2871 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize)
2873 Объявляет — FCachePutValueResponse Response = Request.MakeResponse(OpResponse.Status);
2875 Если (FValue ExistingValue; OpResponse.ExistingObject && LoadFromCompactBinary(OpResponse.ExistingObject.AsFieldView(), ExistingValue))
2877   Вызывает UE_CLOGF(!EnumHasAnyFlags(Request.Policy, ECachePolicy::NonDeterministic), LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic value for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Key), *Request.Name)
2880   Записывает в Response.Value значение ExistingValue
2883 Если (EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData) || Response.Value.HasData())
2885   Возвращает OnComplete(MoveTemp(Response))
2888 Объявляет — IRequestOwner& Owner = Op->GetOwner();
2889 Объявляет — FRequestBarrier Barrier(Owner);
2890 Вызывает GetCacheValueAsync(Owner, Request.Name, Request.Key, Request.Policy | ECachePolicy::Query, ERequestOp::Put, Request.UserData, [OnComplete = MoveTemp(OnComplete)](FCacheGetValueResponse&& Response) { OnComplete({Response.Name, Response.Key, Response.Value, Response.UserData, Response.Status}); })
```

<a id="sym-943058"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561f02::__anon6a2b26562002

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2892 · function

```
UE::DerivedData::FHttpCacheStore::PutCacheValueAsync::__anon6a2b26561f02::__anon6a2b26562002(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 2892–2894

```
2891 Захват лямбды — [OnComplete = MoveTemp(OnComplete)]
2893 Вызывает OnComplete({Response.Name, Response.Key, Response.Value, Response.UserData, Response.Status})
```

<a id="sym-943059"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheValueAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2898 · function

```
void UE::DerivedData::FHttpCacheStore::GetCacheValueAsync(IRequestOwner & Owner,FSharedString Name,const FCacheKey & Key,ECachePolicy Policy,ERequestOp RequestOp,uint64 UserData,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 2898–2938

```
2907 Если (!IsUsable())
2909   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%ls' because this cache store is not available", *NodeName, *WriteToString<96>(Key), *Name)
2912   Вызывает OnComplete({Name, Key, {}, UserData, EStatus::Error})
2913   Завершает вызов без значения
2917 Если (!EnumHasAnyFlags(Policy, ECachePolicy::QueryRemote))
2919   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%ls' due to cache policy", *NodeName, *WriteToString<96>(Key), *Name)
2921   Вызывает OnComplete({Name, Key, {}, UserData, EStatus::Error})
2922   Завершает вызов без значения
2925 Объявляет — TRefCountPtr<FGetValueOp> Op = FGetValueOp::New(*this, Owner, Name);
2927 Объявляет — FRequestStats& RequestStats = Op->EditStats();
2928 Записывает в RequestStats.Bucket значение Key.Bucket
2929 Записывает в RequestStats.Type значение ERequestType::Value
2930 Записывает в RequestStats.Op значение RequestOp
2932 Вызывает Op->Get(Key, Policy, [Op, UserData, OnComplete = MoveTemp(OnComplete)](FGetValueOp::FResponse&& Response) { TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize); OnComplete({Response.Name, Response.Key, MoveTemp(Response.Value), UserData, Response.Status}); })
```

<a id="sym-943060"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheValueAsync::__anon6a2b26562102

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2933 · function

```
UE::DerivedData::FHttpCacheStore::GetCacheValueAsync::__anon6a2b26562102(FGetValueOp::FResponse&& Response)
```

Лямбда AST · строки 2933–2937

```
2932 Захват лямбды — [Op, UserData, OnComplete = MoveTemp(OnComplete)]
2934 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize)
2935 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize)
2936 Вызывает OnComplete({Response.Name, Response.Key, MoveTemp(Response.Value), UserData, Response.Status})
```

<a id="sym-943061"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2940 · function

```
void UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync(IRequestOwner & Owner,const FSharedString & Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,uint64 UserData,FOnCacheGetComplete && OnComplete)
```

AST · строки 2940–2969

```
2948 Объявляет — TRefCountPtr<FGetRecordOp> Op = FGetRecordOp::New(*this, Owner, Name);
2950 Объявляет — FRequestStats& RequestStats = Op->EditStats();
2951 Записывает в RequestStats.Bucket значение Key.Bucket
2952 Записывает в RequestStats.Type значение ERequestType::Record
2953 Записывает в RequestStats.Op значение ERequestOp::Get
2955 Вызывает Op->GetRecord(Key, Policy, [Op, Name, UserData, OnComplete = MoveTemp(OnComplete)](FGetRecordOp::FRecordResponse&& Response) { if (Response.Status == EStatus::Ok) { if (const FCbObject& Meta = Response.Record.GetMeta()) { Op->EditStats().LogicalReadSize += Meta.GetSize(); } } Op->RecordStats(Response.Status); TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize); OnComplete({Name, MoveTemp(Response.Record), UserData, Response.Status}); })
```

<a id="sym-943062"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync::__anon6a2b26562202

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2956 · function

```
UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync::__anon6a2b26562202(FGetRecordOp::FRecordResponse&& Response)
```

Лямбда AST · строки 2956–2968

```
2955 Захват лямбды — [Op, Name, UserData, OnComplete = MoveTemp(OnComplete)]
2957 Если (Response.Status == EStatus::Ok)
2959   Если (const FCbObject& Meta = Response.Record.GetMeta())
2961     Обновляет Op->EditStats().LogicalReadSize операцией += с Meta.GetSize()
2964 Вызывает Op->RecordStats(Response.Status)
2965 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op->ReadStats().PhysicalReadSize)
2966 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op->ReadStats().PhysicalWriteSize)
2967 Вызывает OnComplete({Name, MoveTemp(Response.Record), UserData, Response.Status})
```

<a id="sym-943063"></a>

## UE::DerivedData::FHttpCacheStore::FinishChunkRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 2971 · function

```
void UE::DerivedData::FHttpCacheStore::FinishChunkRequest(const FCacheGetChunkRequest & Request,EStatus Status,const FValue & Value,FCompressedBufferReader & ValueReader,const TSharedRef<FOnCacheGetChunkComplete> & SharedOnComplete)
```

AST · строки 2971–3014

```
2978 Если (Status == EStatus::Ok)
2980   Если (Request.RawHash.IsZero() || Request.RawHash == Value.GetRawHash())
2982     Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
2983     Объявляет — const uint64 RawSize = FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize);
2984     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
2986     Объявляет — FSharedBuffer Buffer;
2987     Объявляет — const bool bExistsOnly = EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
2988     Если (!bExistsOnly)
2990       Записывает в Buffer значение ValueReader.Decompress(RawOffset, RawSize)
2992     Объявляет — const EStatus ChunkStatus = bExistsOnly || Buffer.GetSize() == RawSize ? EStatus::Ok : EStatus::Error;
2993     Если (ChunkStatus == EStatus::Ok)
2995       Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
2997     Вызывает SharedOnComplete.Get()({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, Value.GetRawHash(), MoveTemp(Buffer), Request.UserData, ChunkStatus})
3000   Иначе
3002     Вызывает UE_LOGFMT(LogDerivedDataCache, Verbose, "{Cache}: Cache miss with mismatched value {Id} received hash {ReceivedHash} when expected hash {RawHash} for {Key} from '{Name}'", NodeName, Request.Id, Value.GetRawHash(), Request.RawHash, Request.Key, Request.Name)
3005     Вызывает SharedOnComplete.Get()(Request.MakeResponse(EStatus::Error))
3008 Иначе
3010   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss for %ls from '%ls'", *NodeName, *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
3012   Вызывает SharedOnComplete.Get()(Request.MakeResponse(Status))
```

<a id="sym-943064"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3016 · function

```
void UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync(IRequestOwner & Owner,const FCacheGetChunkRequest * StartRequest,const FCacheGetChunkRequest * EndRequest,TSharedRef<FOnCacheGetChunkComplete> & SharedOnComplete)
```

AST · строки 3016–3143

```
3022 Если ((StartRequest == nullptr) || (StartRequest >= EndRequest))
3024   Завершает вызов без значения
3027 Объявляет — ECachePolicy GroupPolicy = ECachePolicy::SkipData | ECachePolicy::SkipMeta;
3028 Объявляет — TArray<FCacheGetChunkRequest> RequestGroup;
3029 Вызывает RequestGroup.Reserve(static_cast<int>(EndRequest - StartRequest))
3030 Цикл — for (const FCacheGetChunkRequest* Request = StartRequest; Request != EndRequest; ++Request)
3032   Вызывает RequestGroup.Add(*Request)
3033   Записывает в GroupPolicy значение CombineCachePolicy(GroupPolicy, Request->Policy)
3036 Если (StartRequest->Id.IsValid())
3039   Объявляет — TRefCountPtr<FGetRecordOp> Op = FGetRecordOp::New(*this, Owner, StartRequest->Name);
3041   Вызывает Op->GetRecordOnly(StartRequest->Key, GroupPolicy, [this, Op = TRefCountPtr(Op), RequestGroup = MoveTemp(RequestGroup), SharedOnComplete](FGetRecordOp::FRecordResponse&& Response) mutable { auto RecordStats = [](FGetRecordOp& Op, FCacheBucket Bucket, EStatus Status) { FRequestStats& RequestStats = Op.EditStats(); RequestStats.Type = ERequestType::Record; RequestStats.Bucket = Bucket; RequestStats.Op = ERequestOp::GetChunk; Op.RecordStats(Status); TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op.ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op.ReadStats().PhysicalWriteSize); }; if (Response.Status == EStatus::Ok) { // Get Values on the record FRequestTimer RequestTimer(Op->EditStats()); TArray<FValueWithId> RequiredGets; TArray<TArray<FCacheGetChunkRequest>> RequiredGetRequests; FCompressedBufferReader NullReader; for (const FCacheGetChunkRequest& Request : RequestGroup) { const FValueWithId& Value = Response.Record.GetValue(Request.Id); if (!Value || !EnumHasAnyFlags(Request.Policy, ECachePolicy::Query) || EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData)) { const EStatus Status = Value ? Response.Status : EStatus::Error; FinishChunkRequest(Request, Status, Value, NullReader, SharedOnComplete); } else { const bool bAlreadyRequiredGet = !RequiredGets.IsEmpty() && RequiredGets.Last() == Value; if (!bAlreadyRequiredGet) { RequiredGets.Emplace(Value); RequiredGetRequests.AddDefaulted(); } RequiredGetRequests.Last().Add(Request); } } int32 PendingValues = RequiredGets.Num(); Op->PrepareForPendingValues(PendingValues); RequestTimer.Stop(); if (PendingValues == 0) { RecordStats(*Op, RequestGroup[0].Key.Bucket, Response.Status); return; } Op->GetValues(RequiredGets, [this, RecordStats, Op = TRefCountPtr(Op), ChunkRequestsForValues = MoveTemp(RequiredGetRequests), SharedOnComplete](FGetRecordOp::FValueResponse&& Response) { int FoundRequestsIndex = Algo::BinarySearchBy(ChunkRequestsForValues, Response.Value.GetId(), [](const TArray<FCacheGetChunkRequest>& ChunkRequests) { check(!ChunkRequests.IsEmpty()); return ChunkRequests[0].Id; }); check(FoundRequestsIndex != INDEX_NONE); const TArray<FCacheGetChunkRequest>& ChunkRequests = ChunkRequestsForValues[FoundRequestsIndex]; FCompressedBufferReader ValueReader(Response.Value.GetData()); if (Op->FinishPendingValueFetch(Response.Value, false)) { RecordStats(*Op, ChunkRequests[0].Key.Bucket, Op->GetFailedValues() > 0 ? EStatus::Error : EStatus::Ok); } for (const FCacheGetChunkRequest& ChunkRequest : ChunkRequests) { FinishChunkRequest(ChunkRequest, Response.Status, Response.Value, ValueReader, SharedOnComplete); } }); } else { FCompressedBufferReader NullReader; FValue DummyValue; for (const FCacheGetChunkRequest& Request : RequestGroup) { FinishChunkRequest(Request, Response.Status, DummyValue, NullReader, SharedOnComplete); } RecordStats(*Op, RequestGroup[0].Key.Bucket, Response.Status); } })
3131 Иначе
3134   Вызывает GetCacheValueAsync(Owner, StartRequest->Name, StartRequest->Key, GroupPolicy, ERequestOp::GetChunk, 0, [this, RequestGroup = MoveTemp(RequestGroup), SharedOnComplete](FCacheGetValueResponse&& Response) { FCompressedBufferReader ValueReader(Response.Value.GetData()); for (const FCacheGetChunkRequest& Request : RequestGroup) { FinishChunkRequest(Request, Response.Status, Response.Value, ValueReader, SharedOnComplete); } })
```

<a id="sym-943065"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3042 · function

```
UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302(FGetRecordOp::FRecordResponse&& Response)
```

Лямбда AST · строки 3042–3129

```
3041 Захват лямбды — [this, Op = TRefCountPtr(Op), RequestGroup = MoveTemp(RequestGroup), SharedOnComplete]
3043 Объявляет — auto RecordStats = [](FGetRecordOp& Op, FCacheBucket Bucket, EStatus Status) { FRequestStats& RequestStats = Op.EditStats(); RequestStats.Type = ERequestType::Record; RequestStats.Bucket = Bucket; RequestStats.Op = ERequestOp::GetChunk; Op.RecordStats(Status); TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op.ReadStats().PhysicalReadSize); TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op.ReadStats().PhysicalWriteSize); };
3054 Если (Response.Status == EStatus::Ok)
3057   Объявляет — FRequestTimer RequestTimer(Op->EditStats());
3059   Объявляет — TArray<FValueWithId> RequiredGets;
3060   Объявляет — TArray<TArray<FCacheGetChunkRequest>> RequiredGetRequests;
3061   Объявляет — FCompressedBufferReader NullReader;
3062   Перебор — for (const FCacheGetChunkRequest& Request : RequestGroup)
3064     Объявляет — const FValueWithId& Value = Response.Record.GetValue(Request.Id);
3065     Если (!Value || !EnumHasAnyFlags(Request.Policy, ECachePolicy::Query) || EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData))
3067       Объявляет — const EStatus Status = Value ? Response.Status : EStatus::Error;
3068       Вызывает FinishChunkRequest(Request, Status, Value, NullReader, SharedOnComplete)
3070     Иначе
3072       Объявляет — const bool bAlreadyRequiredGet = !RequiredGets.IsEmpty() && RequiredGets.Last() == Value;
3074       Если (!bAlreadyRequiredGet)
3076         Вызывает RequiredGets.Emplace(Value)
3077         Вызывает RequiredGetRequests.AddDefaulted()
3080       Вызывает RequiredGetRequests.Last().Add(Request)
3084   Объявляет — int32 PendingValues = RequiredGets.Num();
3085   Вызывает Op->PrepareForPendingValues(PendingValues)
3087   Вызывает RequestTimer.Stop()
3089   Если (PendingValues == 0)
3091     Вызывает RecordStats(*Op, RequestGroup[0].Key.Bucket, Response.Status)
3092     Завершает вызов без значения
3095   Вызывает Op->GetValues(RequiredGets, [this, RecordStats, Op = TRefCountPtr(Op), ChunkRequestsForValues = MoveTemp(RequiredGetRequests), SharedOnComplete](FGetRecordOp::FValueResponse&& Response) { int FoundRequestsIndex = Algo::BinarySearchBy(ChunkRequestsForValues, Response.Value.GetId(), [](const TArray<FCacheGetChunkRequest>& ChunkRequests) { check(!ChunkRequests.IsEmpty()); return ChunkRequests[0].Id; }); check(FoundRequestsIndex != INDEX_NONE); const TArray<FCacheGetChunkRequest>& ChunkRequests = ChunkRequestsForValues[FoundRequestsIndex]; FCompressedBufferReader ValueReader(Response.Value.GetData()); if (Op->FinishPendingValueFetch(Response.Value, false)) { RecordStats(*Op, ChunkRequests[0].Key.Bucket, Op->GetFailedValues() > 0 ? EStatus::Error : EStatus::Ok); } for (const FCacheGetChunkRequest& ChunkRequest : ChunkRequests) { FinishChunkRequest(ChunkRequest, Response.Status, Response.Value, ValueReader, SharedOnComplete); } })
3118 Иначе
3120   Объявляет — FCompressedBufferReader NullReader;
3121   Объявляет — FValue DummyValue;
3122   Перебор — for (const FCacheGetChunkRequest& Request : RequestGroup)
3124     Вызывает FinishChunkRequest(Request, Response.Status, DummyValue, NullReader, SharedOnComplete)
3127   Вызывает RecordStats(*Op, RequestGroup[0].Key.Bucket, Response.Status)
```

<a id="sym-943066"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562402

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3044 · function

```
UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562402(FGetRecordOp& Op, FCacheBucket Bucket, EStatus Status)
```

Лямбда AST · строки 3044–3052

```
3043 Захват лямбды — []
3045 Объявляет — FRequestStats& RequestStats = Op.EditStats();
3046 Записывает в RequestStats.Type значение ERequestType::Record
3047 Записывает в RequestStats.Bucket значение Bucket
3048 Записывает в RequestStats.Op значение ERequestOp::GetChunk
3049 Вызывает Op.RecordStats(Status)
3050 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesReceived, Op.ReadStats().PhysicalReadSize)
3051 Вызывает TRACE_COUNTER_ADD(HttpDDC_BytesSent, Op.ReadStats().PhysicalWriteSize)
```

<a id="sym-943067"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562502

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3096 · function

```
UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562502(FGetRecordOp::FValueResponse&& Response)
```

Лямбда AST · строки 3096–3116

```
3095 Захват лямбды — [this, RecordStats, Op = TRefCountPtr(Op), ChunkRequestsForValues = MoveTemp(RequiredGetRequests), SharedOnComplete]
3097 Объявляет — int FoundRequestsIndex = Algo::BinarySearchBy(ChunkRequestsForValues, Response.Value.GetId(), [](const TArray<FCacheGetChunkRequest>& ChunkRequests) { check(!ChunkRequests.IsEmpty()); return ChunkRequests[0].Id; });
3103 Вызывает check(FoundRequestsIndex != INDEX_NONE)
3104 Объявляет — const TArray<FCacheGetChunkRequest>& ChunkRequests = ChunkRequestsForValues[FoundRequestsIndex];
3105 Объявляет — FCompressedBufferReader ValueReader(Response.Value.GetData());
3107 Если (Op->FinishPendingValueFetch(Response.Value, false))
3109   Вызывает RecordStats(*Op, ChunkRequests[0].Key.Bucket, Op->GetFailedValues() > 0 ? EStatus::Error : EStatus::Ok)
3112 Перебор — for (const FCacheGetChunkRequest& ChunkRequest : ChunkRequests)
3114   Вызывает FinishChunkRequest(ChunkRequest, Response.Status, Response.Value, ValueReader, SharedOnComplete)
```

<a id="sym-943068"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562502::__anon6a2b26562602

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3098 · function

```
UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562302::__anon6a2b26562502::__anon6a2b26562602(const TArray<FCacheGetChunkRequest>& ChunkRequests)
```

Лямбда AST · строки 3098–3101

```
3097 Захват лямбды — []
3099 Вызывает check(!ChunkRequests.IsEmpty())
3100 Возвращает ChunkRequests[0].Id
```

<a id="sym-943069"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562702

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3135 · function

```
UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync::__anon6a2b26562702(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 3135–3141

```
3134 Захват лямбды — [this, RequestGroup = MoveTemp(RequestGroup), SharedOnComplete]
3136 Объявляет — FCompressedBufferReader ValueReader(Response.Value.GetData());
3137 Перебор — for (const FCacheGetChunkRequest& Request : RequestGroup)
3139   Вызывает FinishChunkRequest(Request, Response.Status, Response.Value, ValueReader, SharedOnComplete)
```

<a id="sym-943070"></a>

## UE::DerivedData::FHttpCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3145 · function

```
void UE::DerivedData::FHttpCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3145–3148

```
3147 Вызывает checkNoEntry()
```

<a id="sym-943071"></a>

## UE::DerivedData::FHttpCacheStore::Put

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3150 · function

```
void UE::DerivedData::FHttpCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 3150–3171

```
3155 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_Put)
3156 Вызывает TRACE_COUNTER_ADD(HttpDDC_Put, Requests.Num())
3158 Объявляет — FRequestBarrier Barrier(Owner);
3159 Объявляет — TSharedRef<FOnCachePutComplete> SharedOnComplete = MakeShared<FOnCachePutComplete>(MoveTemp(OnComplete));
3160 Перебор — for (const FCachePutRequest& Request : Requests)
3162   Вызывает PutCacheRecordAsync(Owner, Request, [SharedOnComplete](FCachePutResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_PutHit); } SharedOnComplete.Get()(MoveTemp(Response)); })
```

<a id="sym-943072"></a>

## UE::DerivedData::FHttpCacheStore::Put::__anon6a2b26562802

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3163 · function

```
UE::DerivedData::FHttpCacheStore::Put::__anon6a2b26562802(FCachePutResponse&& Response)
```

Лямбда AST · строки 3163–3169

```
3162 Захват лямбды — [SharedOnComplete]
3164 Если (Response.Status == EStatus::Ok)
3166   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_PutHit)
3168 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943073"></a>

## UE::DerivedData::FHttpCacheStore::Get

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3173 · function

```
void UE::DerivedData::FHttpCacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 3173–3226

```
3178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_Get)
3179 Вызывает TRACE_COUNTER_ADD(HttpDDC_Get, Requests.Num())
3181 Объявляет — const auto HasSkipData = [](const FCacheGetRequest& Request) { return EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::SkipData); };
3183 Объявляет — TArray<FCacheGetRequest, TInlineAllocator<16>> ExistRequests;
3184 Перебор — for (const FCacheGetRequest& Request : Requests)
3186   Если (HasSkipData(Request))
3188     Вызывает ExistRequests.Emplace(Request)
3192 Объявляет — FRequestBarrier Barrier(Owner);
3193 Объявляет — TSharedRef<FOnCacheGetComplete> SharedOnComplete = MakeShared<FOnCacheGetComplete>(MoveTemp(OnComplete));
3194 Если (!ExistRequests.IsEmpty())
3196   Объявляет — TRefCountPtr<FExistsRecordBatchOp> Op = FExistsRecordBatchOp::New(*this, Owner);
3197   Вызывает Op->Exists(ExistRequests, [this, SharedOnComplete](FCacheGetResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_GetHit); UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Record.GetKey()), *Response.Name); } SharedOnComplete.Get()(MoveTemp(Response)); })
3209 Перебор — for (const FCacheGetRequest& Request : Requests)
3211   Если (!HasSkipData(Request))
3213     Вызывает GetCacheRecordAsync(Owner, Request.Name, Request.Key, Request.Policy, Request.UserData, [this, SharedOnComplete](FCacheGetResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_GetHit); UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Record.GetKey()), *Response.Name); } SharedOnComplete.Get()(MoveTemp(Response)); })
```

<a id="sym-943074"></a>

## UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562902

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3181 · function

```
UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562902(const FCacheGetRequest& Request)
```

Лямбда AST · строки 3181–3181

```
3181 Захват лямбды — []
3181 Возвращает EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::SkipData)
```

<a id="sym-943075"></a>

## UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562a02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3198 · function

```
UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562a02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 3198–3206

```
3197 Захват лямбды — [this, SharedOnComplete]
3199 Если (Response.Status == EStatus::Ok)
3201   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
3202   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Record.GetKey()), *Response.Name)
3205 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943076"></a>

## UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562b02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3215 · function

```
UE::DerivedData::FHttpCacheStore::Get::__anon6a2b26562b02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 3215–3223

```
3214 Захват лямбды — [this, SharedOnComplete]
3216 Если (Response.Status == EStatus::Ok)
3218   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
3219   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Record.GetKey()), *Response.Name)
3222 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943077"></a>

## UE::DerivedData::FHttpCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3228 · function

```
void UE::DerivedData::FHttpCacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 3228–3249

```
3233 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_PutValue)
3234 Вызывает TRACE_COUNTER_ADD(HttpDDC_Put, Requests.Num())
3236 Объявляет — FRequestBarrier Barrier(Owner);
3237 Объявляет — TSharedRef<FOnCachePutValueComplete> SharedOnComplete = MakeShared<FOnCachePutValueComplete>(MoveTemp(OnComplete));
3238 Перебор — for (const FCachePutValueRequest& Request : Requests)
3240   Вызывает PutCacheValueAsync(Owner, Request, [SharedOnComplete](FCachePutValueResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_PutHit); } SharedOnComplete.Get()(MoveTemp(Response)); })
```

<a id="sym-943078"></a>

## UE::DerivedData::FHttpCacheStore::PutValue::__anon6a2b26562c02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3241 · function

```
UE::DerivedData::FHttpCacheStore::PutValue::__anon6a2b26562c02(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 3241–3247

```
3240 Захват лямбды — [SharedOnComplete]
3242 Если (Response.Status == EStatus::Ok)
3244   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_PutHit)
3246 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943079"></a>

## UE::DerivedData::FHttpCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3251 · function

```
void UE::DerivedData::FHttpCacheStore::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 3251–3317

```
3256 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_GetValue)
3257 Вызывает TRACE_COUNTER_ADD(HttpDDC_Get, Requests.Num())
3259 Объявляет — const auto HasSkipData = [](const FCacheGetValueRequest& Request) { return EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData); };
3261 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<16>> ExistRequests;
3262 Перебор — for (const FCacheGetValueRequest& Request : Requests)
3264   Если (HasSkipData(Request))
3266     Вызывает ExistRequests.Emplace(Request)
3270 Объявляет — FRequestBarrier Barrier(Owner);
3271 Объявляет — TSharedRef<FOnCacheGetValueComplete> SharedOnComplete = MakeShared<FOnCacheGetValueComplete>(MoveTemp(OnComplete));
3272 Если (!ExistRequests.IsEmpty())
3274   Объявляет — TRefCountPtr<FExistsValueBatchOp> Op = FExistsValueBatchOp::New(*this, Owner);
3275   Вызывает Op->Exists(ExistRequests, [this, SharedOnComplete](FCacheGetValueResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_GetHit); UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name); } SharedOnComplete.Get()(MoveTemp(Response)); })
3287 Перебор — for (const FCacheGetValueRequest& Request : Requests)
3289   Если (!HasSkipData(Request))
3291     Вызывает GetCacheValueAsync(Owner, Request.Name, Request.Key, Request.Policy, ERequestOp::Get, Request.UserData, [this, Policy = Request.Policy, SharedOnComplete](FCacheGetValueResponse&& Response) { if (Response.Status == EStatus::Ok && EnumHasAnyFlags(Policy, ECachePolicy::Query) && !EnumHasAnyFlags(Policy, ECachePolicy::SkipData) && !Response.Value.HasData()) { Response.Status = EStatus::Error; // With inline fetching, expect we will always have a value we can use. // Even SkipData/Exists can rely on the blob existing if the ref is reported to exist. UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache miss due to inlining failure for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name); } if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_GetHit); UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name); } SharedOnComplete.Get()(MoveTemp(Response)); })
```

<a id="sym-943080"></a>

## UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562d02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3259 · function

```
UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562d02(const FCacheGetValueRequest& Request)
```

Лямбда AST · строки 3259–3259

```
3259 Захват лямбды — []
3259 Возвращает EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData)
```

<a id="sym-943081"></a>

## UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562e02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3276 · function

```
UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562e02(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 3276–3284

```
3275 Захват лямбды — [this, SharedOnComplete]
3277 Если (Response.Status == EStatus::Ok)
3279   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
3280   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name)
3283 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943082"></a>

## UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562f02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3293 · function

```
UE::DerivedData::FHttpCacheStore::GetValue::__anon6a2b26562f02(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 3293–3314

```
3292 Захват лямбды — [this, Policy = Request.Policy, SharedOnComplete]
3294 Если (Response.Status == EStatus::Ok && EnumHasAnyFlags(Policy, ECachePolicy::Query) && !EnumHasAnyFlags(Policy, ECachePolicy::SkipData) && !Response.Value.HasData())
3299   Записывает в Response.Status значение EStatus::Error
3302   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache miss due to inlining failure for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name)
3306 Если (Response.Status == EStatus::Ok)
3308   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
3309   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name)
3313 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943083"></a>

## UE::DerivedData::FHttpCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3319 · function

```
void UE::DerivedData::FHttpCacheStore::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 3319–3394

```
3324 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_GetChunks)
3325 Вызывает TRACE_COUNTER_ADD(HttpDDC_Get, Requests.Num())
3327 Если (Requests.IsEmpty())
3329   Завершает вызов без значения
3332 Объявляет — const auto HasSkipData = [](const FCacheGetChunkRequest& Request) { return EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData); };
3334 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<16>> ExistRequests;
3335 Перебор — for (const FCacheGetChunkRequest& Request : Requests)
3337   Если (HasSkipData(Request))
3339     Вызывает ExistRequests.Emplace(Request)
3343 Объявляет — FRequestBarrier Barrier(Owner);
3344 Объявляет — TSharedRef<FOnCacheGetChunkComplete> SharedOnComplete = MakeShared<FOnCacheGetChunkComplete>(MoveTemp(OnComplete));
3345 Если (!ExistRequests.IsEmpty())
3347   Объявляет — TRefCountPtr<FExistsChunkBatchOp> Op = FExistsChunkBatchOp::New(*this, Owner);
3348   Вызывает Op->Exists(ExistRequests, [this, SharedOnComplete](FCacheGetChunkResponse&& Response) { if (Response.Status == EStatus::Ok) { TRACE_COUNTER_INCREMENT(HttpDDC_GetHit); UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name); } SharedOnComplete.Get()(MoveTemp(Response)); })
3361 Если (ExistRequests.Num() != Requests.Num())
3370   Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<16>> SortedRequests;
3371   Вызывает SortedRequests.Reserve(Requests.Num() - ExistRequests.Num())
3372   Перебор — for (const FCacheGetChunkRequest& Request : Requests)
3374     Если (!HasSkipData(Request))
3376       Вызывает SortedRequests.Emplace(Request)
3379   Вызывает SortedRequests.StableSort(TChunkLess())
3381   Объявляет — const FCacheGetChunkRequest* PendingGroupStartRequest = &SortedRequests[0];
3383   Перебор — for (const FCacheGetChunkRequest& Request : SortedRequests)
3385     Объявляет — const bool bMatchesExistingGroup = PendingGroupStartRequest != nullptr && PendingGroupStartRequest->Key == Request.Key && PendingGroupStartRequest->Id.IsValid() == Request.Id.IsValid();
3386     Если (!bMatchesExistingGroup)
3388       Вызывает GetChunkGroupAsync(Owner, PendingGroupStartRequest, &Request, SharedOnComplete)
3389       Записывает в PendingGroupStartRequest значение &Request
3392   Вызывает GetChunkGroupAsync(Owner, PendingGroupStartRequest, SortedRequests.GetData() + SortedRequests.Num(), SharedOnComplete)
```

<a id="sym-943084"></a>

## UE::DerivedData::FHttpCacheStore::GetChunks::__anon6a2b26563002

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3332 · function

```
UE::DerivedData::FHttpCacheStore::GetChunks::__anon6a2b26563002(const FCacheGetChunkRequest& Request)
```

Лямбда AST · строки 3332–3332

```
3332 Захват лямбды — []
3332 Возвращает EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData)
```

<a id="sym-943085"></a>

## UE::DerivedData::FHttpCacheStore::GetChunks::__anon6a2b26563102

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3349 · function

```
UE::DerivedData::FHttpCacheStore::GetChunks::__anon6a2b26563102(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 3349–3357

```
3348 Захват лямбды — [this, SharedOnComplete]
3350 Если (Response.Status == EStatus::Ok)
3352   Вызывает TRACE_COUNTER_INCREMENT(HttpDDC_GetHit)
3353   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *NodeName, *WriteToString<96>(Response.Key), *Response.Name)
3356 Вызывает SharedOnComplete.Get()(MoveTemp(Response))
```

<a id="sym-943086"></a>

## UE::DerivedData::RegisterInheritedCommandLineArg

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3396 · function

```
void UE::DerivedData::RegisterInheritedCommandLineArg(const FStringView ArgName)
```

Передаёт управление FCommandLine::RegisterArgument с аргументами ArgName, ECommandLineArgumentFlags::EditorContext | ECommandLineArgumentFlags::CommandletContext | ECommandLineArgumentFlags::Inherit. Сам вызов записан как отдельная инструкция.

AST · строки 3396–3399

```
3398 Вызывает FCommandLine::RegisterArgument(ArgName, ECommandLineArgumentFlags::EditorContext | ECommandLineArgumentFlags::CommandletContext | ECommandLineArgumentFlags::Inherit)
```

<a id="sym-943087"></a>

## UE::DerivedData::ParseConfigParamWithOverrides

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3401 · function

```
FString UE::DerivedData::ParseConfigParamWithOverrides(const TCHAR * NodeName,const TCHAR * Config,const TCHAR * ParamName,FStringView ExistingValue,bool bIsSecret)
```

AST · строки 3401–3424

```
3403 Объявляет — FString OutValue(ExistingValue);
3404 Объявляет — FString OverrideName;
3405 Вызывает FParse::Value(Config, *WriteToString<32>(ParamName, TEXT("=")), OutValue)
3406 Если (FParse::Value(Config, *WriteToString<32>(TEXT("Env"), ParamName, TEXT("Override=")), OverrideName))
3408   Объявляет — FString ParamEnv = FPlatformMisc::GetEnvironmentVariable(*OverrideName);
3409   Если (!ParamEnv.IsEmpty())
3411     Записывает в OutValue значение ParamEnv
3412     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found environment override for %ls %ls=%ls", NodeName, ParamName, *OverrideName, bIsSecret ? TEXT("{SECRET}") : *ParamEnv)
3415 Если (FParse::Value(Config, *WriteToString<32>(TEXT("CommandLine"), ParamName, TEXT("Override=")), OverrideName))
3417   Если (FParse::Value(FCommandLine::Get(), *WriteToString<32>(OverrideName, TEXT("=")), OutValue))
3419     Вызывает RegisterInheritedCommandLineArg(OverrideName)
3420     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found command line override for %ls %ls=%ls", NodeName, ParamName, *OverrideName, bIsSecret ? TEXT("{SECRET}") : *OutValue)
3423 Возвращает OutValue
```

<a id="sym-943088"></a>

## UE::DerivedData::FHttpCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3426 · function

```
void UE::DerivedData::FHttpCacheStoreParams::Parse(const TCHAR * NodeName,const TCHAR * Config)
```

AST · строки 3426–3558

```
3428 Записывает в Name значение NodeName
3430 Объявляет — FString ServerId;
3431 Если (FParse::Value(Config, TEXT("ServerID="), ServerId))
3433   Объявляет — FString ServerEntry;
3434   Объявляет — const TCHAR* ServerSection = TEXT("StorageServers");
3435   Объявляет — const TCHAR* FallbackServerSection = TEXT("HordeStorageServers");
3436   Если (GConfig->GetString(ServerSection, *ServerId, ServerEntry, GEngineIni))
3438     Вызывает Parse(NodeName, *ServerEntry)
3440   Иначе
3440     Если (GConfig->GetString(FallbackServerSection, *ServerId, ServerEntry, GEngineIni))
3442       Вызывает Parse(NodeName, *ServerEntry)
3444     Иначе
3446       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Using ServerID=%ls which was not found in [%ls]", NodeName, *ServerId, ServerSection)
3450 Объявляет — FString OverrideName;
3453 Записывает в Host значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("Host"), Host, /*bIsSecret*/false)
3455 Вызывает FParse::Value(Config, TEXT("DiscoveryHost="), DiscoveryHost)
3457 Вызывает FParse::Value(Config, TEXT("HostPinnedPublicKeys="), HostPinnedPublicKeys)
3459 Вызывает FParse::Bool(Config, TEXT("ResolveHostCanonicalName="), bResolveHostCanonicalName)
3462 Записывает в HttpVersion значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("HttpVersion"), HttpVersion, /*bIsSecret*/false)
3465 Записывает в UnixSocketPath значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("UnixSocketPath"), UnixSocketPath, /*bIsSecret*/false)
3469 Если (Namespace.IsEmpty())
3471   Вызывает FParse::Value(Config, TEXT("Namespace="), Namespace)
3473 Вызывает FParse::Value(Config, TEXT("StructuredNamespace="), Namespace)
3476 Записывает в OAuthProvider значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("OAuthProvider"), OAuthProvider, /*bIsSecret*/false)
3478 Вызывает FParse::Value(Config, TEXT("OAuthClientId="), OAuthClientId)
3480 Записывает в OAuthSecret значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("OAuthSecret"), OAuthSecret, /*bIsSecret*/true)
3483 Если (OAuthSecret.StartsWith(TEXT("file://")))
3485   Объявляет — TStringBuilder<256> FilePath;
3486   Операция — FilePath << MakeStringView(OAuthSecret).RightChop(TEXTVIEW("file://").Len())
3487   Если (!FFileHelper::LoadFileToString(OAuthSecret, *FilePath))
3489     Вызывает OAuthSecret.Empty()
3490     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to read OAuth secret file: %ls", NodeName, *FilePath)
3494 Вызывает FParse::Value(Config, TEXT("OAuthScope="), OAuthScope)
3497 Записывает в OAuthProviderIdentifier значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("OAuthProviderIdentifier"), OAuthProviderIdentifier, /*bIsSecret*/false)
3502 Если (!FParse::Value(Config, TEXT("OAuthAccessToken="), OAuthAccessToken))
3504   Если (FParse::Value(Config, TEXT("OAuthAccess="), OAuthAccessToken))
3506     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Deprecated parameter 'OAuthAccess' found.  Please use 'OAuthAccessToken' instead.", NodeName)
3509 Если (FParse::Value(Config, TEXT("EnvOAuthAccessTokenOverride="), OverrideName))
3511   Объявляет — FString AccessToken = FPlatformMisc::GetEnvironmentVariable(*OverrideName);
3512   Если (!AccessToken.IsEmpty())
3514     Записывает в OAuthAccessToken значение AccessToken
3516     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found environment override for OAuthAccess %ls={SECRET}", NodeName, *OverrideName)
3519 Иначе
3519   Если (FParse::Value(Config, TEXT("OAuthAccessTokenEnvOverride="), OverrideName))
3521     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Deprecated parameter 'OAuthAccessTokenEnvOverride' found.  Please use 'EnvOAuthAccessTokenOverride' instead.", NodeName)
3522     Объявляет — FString AccessToken = FPlatformMisc::GetEnvironmentVariable(*OverrideName);
3523     Если (!AccessToken.IsEmpty())
3525       Записывает в OAuthAccessToken значение AccessToken
3527       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found OAuth access token in %ls.", NodeName, *OverrideName)
3530 Если (FParse::Value(Config, TEXT("CommandLineOAuthAccessTokenOverride="), OverrideName))
3532   Если (FParse::Value(FCommandLine::Get(), *WriteToString<32>(OverrideName, TEXT("=")), OAuthAccessToken))
3534     Вызывает RegisterInheritedCommandLineArg(OverrideName)
3535     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found command line override for OAuthAccess %ls={SECRET}", NodeName, *OverrideName)
3540 Вызывает FParse::Value(Config, TEXT("AuthScheme="), AuthScheme)
3541 Если (AuthScheme.IsEmpty())
3543   Записывает в AuthScheme значение "Bearer"
3546 Вызывает FParse::Value(Config, TEXT("OAuthPinnedPublicKeys="), OAuthPinnedPublicKeys)
3549 Вызывает LexFromString(bReadOnly, ParseConfigParamWithOverrides(NodeName, Config, TEXT("ReadOnly"), ::LexToString(bReadOnly), /*bIsSecret*/false))
3550 Вызывает LexFromString(bWriteOnly, ParseConfigParamWithOverrides(NodeName, Config, TEXT("WriteOnly"), ::LexToString(bWriteOnly), /*bIsSecret*/false))
3552 Если (bReadOnly && bWriteOnly)
3554   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Both ReadOnly and WriteOnly specified.  This cache store will be inactive.", NodeName)
3557 Вызывает FParse::Bool(Config, TEXT("BypassProxy="), bBypassProxy)
```

<a id="sym-943089"></a>

## UE::DerivedData::CreateHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3560 · function

```
ILegacyCacheStore * UE::DerivedData::CreateHttpCacheStore(const TCHAR * NodeName,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 3560–3642

```
3562 Объявляет — FHttpCacheStoreParams Params;
3563 Вызывает Params.Parse(NodeName, Config)
3565 Объявляет — bool bValidParams = true;
3567 Если (Params.Host.IsEmpty())
3569   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Missing required parameter 'Host'", NodeName)
3570   Записывает в bValidParams значение false
3572 Иначе
3572   Если (Params.Host == TEXTVIEW("None"))
3574     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because Host is set to 'None'", NodeName)
3575     Записывает в bValidParams значение false
3578 Если (Params.Namespace.IsEmpty())
3580   Записывает в Params.Namespace значение FApp::GetProjectName()
3581   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Missing required parameter 'StructuredNamespace', falling back to '%ls'", NodeName, *Params.Namespace)
3584 Если (bValidParams && (!Params.Host.StartsWith(TEXT("http://localhost")) || !Params.Host.StartsWith(TEXT("https://localhost"))))
3586   Объявляет — bool bValidOAuthAccessToken = !Params.OAuthAccessToken.IsEmpty();
3588   Объявляет — bool bValidOAuthProviderIdentifier = !Params.OAuthProviderIdentifier.IsEmpty();
3590   Объявляет — bool bValidOAuthProvider = !Params.OAuthProvider.IsEmpty();
3591   Если (bValidOAuthProvider)
3593     Если (!Params.OAuthProvider.StartsWith(TEXT("http://")) && !Params.OAuthProvider.StartsWith(TEXT("https://")))
3596       Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: OAuth provider '%ls' must be a complete URI including the scheme.", NodeName, *Params.OAuthProvider)
3597       Записывает в bValidParams значение false
3601     Если (!Params.OAuthProvider.StartsWith(TEXT("http://localhost")))
3603       Если (Params.OAuthClientId.IsEmpty())
3605         Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Missing required parameter 'OAuthClientId'", NodeName)
3606         Записывает в bValidOAuthProvider значение false
3607         Записывает в bValidParams значение false
3610       Если (Params.OAuthSecret.IsEmpty())
3612         Вызывает UE_CLOGF(!bValidOAuthAccessToken && !bValidOAuthProviderIdentifier, LogDerivedDataCache, Error, "%ls: Missing required parameter 'OAuthSecret'", NodeName)
3614         Записывает в bValidOAuthProvider значение false
3619   Если (!bValidOAuthAccessToken && !bValidOAuthProviderIdentifier && !bValidOAuthProvider)
3621     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: At least one OAuth configuration must be provided and valid. " "Options are 'OAuthProvider', 'OAuthProviderIdentifier', and 'OAuthAccessTokenEnvOverride'", NodeName)
3623     Записывает в bValidParams значение false
3627 Если (Params.OAuthScope.IsEmpty())
3629   Записывает в Params.OAuthScope значение TEXTVIEW("cache_access")
3632 Если (bValidParams)
3634   Если (TUniquePtr<FHttpCacheStore> Store = MakeUnique<FHttpCacheStore>(Params, Owner); Store->IsUsable())
3636     Возвращает Store.Release()
3638   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to contact the service (%ls), will not use it.", NodeName, *Params.Host)
3641 Возвращает nullptr
```

<a id="sym-943090"></a>

## UE::DerivedData::GetAnyHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 3644 · function

```
ILegacyCacheStore * UE::DerivedData::GetAnyHttpCacheStore(FString & OutDomain,FString & OutAccessToken,FString & OutNamespace)
```

AST · строки 3644–3657

```
3649 Если (FHttpCacheStore* HttpBackend = FHttpCacheStore::GetAny())
3651   Записывает в OutDomain значение HttpBackend->GetDomain()
3652   Записывает в OutAccessToken значение HttpBackend->GetAccessToken()
3653   Записывает в OutNamespace значение HttpBackend->GetNamespace()
3654   Возвращает HttpBackend
3656 Возвращает nullptr
```

<a id="sym-943091"></a>

## UE::DerivedData::FMemoryCacheStore::FMemoryCacheStore

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 26 · prototype

```
UE::DerivedData::FMemoryCacheStore::FMemoryCacheStore(IMemoryCacheStore * & OutCache,const TCHAR * InName,const TCHAR * InConfig,ICacheStoreOwner & InOwner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943101)

<a id="sym-943092"></a>

## UE::DerivedData::FMemoryCacheStore::Put

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 35 · prototype

```
void UE::DerivedData::FMemoryCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943105)

<a id="sym-943093"></a>

## UE::DerivedData::FMemoryCacheStore::Get

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 39 · prototype

```
void UE::DerivedData::FMemoryCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943108)

<a id="sym-943094"></a>

## UE::DerivedData::FMemoryCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 43 · prototype

```
void UE::DerivedData::FMemoryCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943111)

<a id="sym-943095"></a>

## UE::DerivedData::FMemoryCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 47 · prototype

```
void UE::DerivedData::FMemoryCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943112)

<a id="sym-943096"></a>

## UE::DerivedData::FMemoryCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 51 · prototype

```
void UE::DerivedData::FMemoryCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943114)

<a id="sym-943097"></a>

## UE::DerivedData::FMemoryCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 58 · prototype

```
void UE::DerivedData::FMemoryCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0944.md#sym-943104)

<a id="sym-943098"></a>

## UE::DerivedData::FMemoryCacheStore::Delete

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 62 · prototype

```
void UE::DerivedData::FMemoryCacheStore::Delete(const FCacheKey & Key,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0944.md#sym-943109)

<a id="sym-943099"></a>

## UE::DerivedData::FMemoryCacheStore::DeleteValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 63 · prototype

```
void UE::DerivedData::FMemoryCacheStore::DeleteValue(const FCacheKey & Key,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0944.md#sym-943113)

<a id="sym-943100"></a>

## UE::DerivedData::FMemoryCacheStore::Disable

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 65 · prototype

```
void UE::DerivedData::FMemoryCacheStore::Disable()
```

[Разбор связанной реализации](symbols-0944.md#sym-943103)

<a id="sym-943101"></a>

## UE::DerivedData::FMemoryCacheStore::FMemoryCacheStore

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 118 · function

```
UE::DerivedData::FMemoryCacheStore::FMemoryCacheStore(IMemoryCacheStore * & OutCache,const TCHAR * InName,const TCHAR * InConfig,ICacheStoreOwner & InOwner)
```

AST с фрагментами · строки 118–155

```
123 Инициализирует — : Name(InName) , StoreOwner(InOwner) , MaxCacheSize(0) , bDisabled(false) , CurrentCacheSize(0) , bMaxSizeExceeded(false) , bCanBeDisabled(FParse::Param(InConfig, TEXT("Boot")))
131 Записывает в OutCache значение this
134 Объявляет — int64 SignedMaxCacheSize = -1;
135 Вызывает FParse::Value(InConfig, TEXT("MaxCacheSize="), SignedMaxCacheSize)
136 Объявляет — const int64 MaxSupportedCacheSize = 2048;
137 Записывает в MaxCacheSize значение FMath::Min(SignedMaxCacheSize, MaxSupportedCacheSize)
138 Вызывает UE_CLOG(SignedMaxCacheSize >= 0, LogDerivedDataCache, Display, TEXT("%s: Max Cache Size: %" INT64_FMT " MB"), *Name, SignedMaxCacheSize)
139 Записывает в MaxCacheSize значение SignedMaxCacheSize < 0 ? 0 : SignedMaxCacheSize * 1024 * 1024
141 Объявляет — ECacheStoreFlags Flags = ECacheStoreFlags::Local | ECacheStoreFlags::Query;
142 Если (!FParse::Param(InConfig, TEXT("ReadOnly")))
144   Обновляет Flags операцией |= с ECacheStoreFlags::Store
146 Если (FParse::Param(InConfig, TEXT("StopGetStore")))
148   Обновляет Flags операцией |= с ECacheStoreFlags::StopGetStore
150 Вызывает StoreOwner.Add(Name, this, Flags)
151 Если (!FParse::Param(InConfig, TEXT("NoStats")))
153   Записывает в StoreStats значение StoreOwner.CreateStats(this, Flags, TEXTVIEW("Memory"), Name)
```

<a id="sym-943102"></a>

## UE::DerivedData::FMemoryCacheStore::~FMemoryCacheStore

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 157 · function

```
UE::DerivedData::FMemoryCacheStore::~FMemoryCacheStore()
```

AST · строки 157–165

```
159 Записывает в bShuttingDown значение true
160 Вызывает Disable()
161 Если (StoreStats)
163   Вызывает StoreOwner.DestroyStats(StoreStats)
```

<a id="sym-943103"></a>

## UE::DerivedData::FMemoryCacheStore::Disable

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 167 · function

```
void UE::DerivedData::FMemoryCacheStore::Disable()
```

AST · строки 167–175

```
169 Вызывает check(bCanBeDisabled || bShuttingDown)
170 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
171 Записывает в bDisabled значение true
172 Вызывает CacheRecords.Empty()
173 Вызывает CacheValues.Empty()
174 Записывает в CurrentCacheSize значение 0
```

<a id="sym-943104"></a>

## UE::DerivedData::FMemoryCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 177 · function

```
void UE::DerivedData::FMemoryCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает checkNoEntry()
```

<a id="sym-943105"></a>

## UE::DerivedData::FMemoryCacheStore::Put

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 182 · function

```
void UE::DerivedData::FMemoryCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST с фрагментами · строки 182–380

```
187 Если (bDisabled)
189   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
192 Перебор — for (const FCachePutRequest& Request : Requests)
194   Объявляет — FCacheRecord ResponseRecord = Request.Record;
195   Объявляет — EStatus Status = EStatus::Error;
196   Операция — ON_SCOPE_EXIT { PRAGMA_DISABLE_DEPRECATION_WARNINGS
199   Вызывает OnComplete({Request.Name, Request.Record.GetKey(), ApplySkipPolicy(ResponseRecord, Request.Policy), Request.UserData, Status})
200   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
201 Операция — ;
203 Объявляет — const FCacheRecord& Record = Request.Record;
204 Объявляет — const FCacheKey& Key = Record.GetKey();
205 Объявляет — const TConstArrayView<FValueWithId> Values = Record.GetValues();
207 Объявляет — FRequestStats RequestStats;
208 Записывает в RequestStats.Name значение Request.Name
209 Записывает в RequestStats.Bucket значение Key.Bucket
210 Записывает в RequestStats.Type значение ERequestType::Record
211 Записывает в RequestStats.Op значение ERequestOp::Put
212 Операция — ON_SCOPE_EXIT { RequestStats.Latency = RequestStats.EndTime - RequestStats.StartTime
215 Записывает в RequestStats.Status значение Status
216 Если (StoreStats)
218   Вызывает StoreStats->AddRequest(RequestStats)
```

<a id="sym-943106"></a>

## UE::DerivedData::FMemoryCacheStore::Put::__anon3246e6ef0102

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 229 · function

```
FCacheRecordComponents & UE::DerivedData::FMemoryCacheStore::Put::__anon3246e6ef0102()
```

Лямбда AST · строки 229–236

```
228 Захват лямбды — [this, &Key, &bHasExisting]
230 Если (FCacheRecordComponents* Existing = CacheRecords.Find(Key))
232   Записывает в bHasExisting значение true
233   Возвращает *Existing
235 Возвращает CacheRecords.Add(Key)
```

<a id="sym-943107"></a>

## UE::DerivedData::FMemoryCacheStore::Put::__anon3246e6ef0202

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 282 · function

```
UE::DerivedData::FMemoryCacheStore::Put::__anon3246e6ef0202(const FValue& Value)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Возвращает Value.GetData().GetCompressedSize()
```

<a id="sym-943108"></a>

## UE::DerivedData::FMemoryCacheStore::Get

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 382 · function

```
void UE::DerivedData::FMemoryCacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST с фрагментами · строки 382–470

```
387 Если (bDisabled)
389   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
392 Перебор — for (const FCacheGetRequest& Request : Requests)
394   Объявляет — const FCacheKey& Key = Request.Key;
395   Объявляет — const FCacheRecordPolicy& Policy = Request.Policy;
396   Объявляет — FCacheRecordComponents Components;
397   Объявляет — EStatus Status = EStatus::Error;
399   Объявляет — FRequestStats RequestStats;
400   Записывает в RequestStats.Name значение Request.Name
401   Записывает в RequestStats.Bucket значение Key.Bucket
402   Записывает в RequestStats.Type значение ERequestType::Record
403   Записывает в RequestStats.Op значение ERequestOp::Get
404   Операция — ON_SCOPE_EXIT { RequestStats.Latency = RequestStats.EndTime - RequestStats.StartTime
407   Записывает в RequestStats.Status значение Status
408   Если (StoreStats)
410     Вызывает StoreStats->AddRequest(RequestStats)
412 Операция — ;
414 Объявляет — FRequestTimer RequestTimer(RequestStats);
416 Если (FReadScopeLock ScopeLock(SynchronizationObject); const FCacheRecordComponents* FoundComponents = CacheRecords.Find(Key))
418   Если (!FoundComponents->Values.IsEmpty())
420     Записывает в Status значение EStatus::Ok
421     Записывает в Components значение *FoundComponents
425 Объявляет — FCacheRecordBuilder Builder(Request.Key);
427 Если (Status == EStatus::Ok)
429   Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
431   Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta) && Components.Meta)
433     Вызывает Builder.SetMeta(CopyTemp(Components.Meta))
434     Обновляет RequestStats.LogicalReadSize операцией += с Components.Meta.GetSize()
435     Обновляет RequestStats.PhysicalReadSize операцией += с Components.Meta.GetSize()
438   Перебор — for (const FValueWithId& Value : Components.Values)
440     Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Value.GetId());
441     Если (!EnumHasAnyFlags(ValuePolicy, ECachePolicy::QueryLocal))
443       Вызывает Builder.AddValue(Value.RemoveData())
444       Переходит к следующей итерации — continue;
446     Если (!Value.HasData())
448       Записывает в Status значение EStatus::Error
449       Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
451         Записывает в Builder значение FCacheRecordBuilder(Request.Key)
452         Выходит из ближайшего цикла или switch — break;
455     Если (EnumHasAnyFlags(ValuePolicy, ECachePolicy::SkipData))
457       Вызывает Builder.AddValue(Value.RemoveData())
459     Иначе
461       Вызывает Builder.AddValue(Value)
462       Вызывает RequestStats.AddLogicalRead(Value)
463       Обновляет RequestStats.PhysicalReadSize операцией += с Value.GetData().GetCompressedSize()
468 Вызывает OnComplete({Request.Name, Builder.Build(), Request.UserData, Status})
```

<a id="sym-943109"></a>

## UE::DerivedData::FMemoryCacheStore::Delete

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 472 · function

```
void UE::DerivedData::FMemoryCacheStore::Delete(const FCacheKey & Key,const FSharedString & DebugName)
```

AST · строки 472–482

```
474 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
475 Объявляет — FCacheRecordComponents Components;
476 Если (CacheRecords.RemoveAndCopyValue(Key, Components))
478   Обновляет CurrentCacheSize операцией -= с Components.Meta.GetSize() + Algo::TransformAccumulate(Components.Values, [](const FValue& Value) { return Value.GetData().GetCompressedSize(); }, uint64(0))
480   Записывает в bMaxSizeExceeded значение false
```

<a id="sym-943110"></a>

## UE::DerivedData::FMemoryCacheStore::Delete::__anon3246e6ef0302

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 479 · function

```
UE::DerivedData::FMemoryCacheStore::Delete::__anon3246e6ef0302(const FValue& Value)
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — []
479 Возвращает Value.GetData().GetCompressedSize()
```

<a id="sym-943111"></a>

## UE::DerivedData::FMemoryCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 484 · function

```
void UE::DerivedData::FMemoryCacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST с фрагментами · строки 484–569

```
489 Если (bDisabled)
491   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
494 Перебор — for (const FCachePutValueRequest& Request : Requests)
496   Объявляет — FValue ResponseValue = Request.Value;
497   Объявляет — EStatus Status = EStatus::Error;
498   Операция — ON_SCOPE_EXIT { OnComplete({Request.Name, Request.Key, ApplySkipPolicy(ResponseValue, Request.Policy), Request.UserData, Status}); }
503   Объявляет — const FCacheKey& Key = Request.Key;
504   Объявляет — const FValue& Value = Request.Value;
506   Объявляет — FRequestStats RequestStats;
507   Записывает в RequestStats.Name значение Request.Name
508   Записывает в RequestStats.Bucket значение Key.Bucket
509   Записывает в RequestStats.Type значение ERequestType::Value
510   Записывает в RequestStats.Op значение ERequestOp::Put
511   Операция — ON_SCOPE_EXIT { RequestStats.Latency = RequestStats.EndTime - RequestStats.StartTime
514   Записывает в RequestStats.Status значение Status
515   Если (StoreStats)
517     Вызывает StoreStats->AddRequest(RequestStats)
519 Операция — ;
521 Объявляет — FRequestTimer RequestTimer(RequestStats);
523 Объявляет — const bool bReplaceExisting = !EnumHasAnyFlags(Request.Policy, ECachePolicy::QueryLocal);
525 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
526 Объявляет — FValue* const ExistingValue = CacheValues.Find(Key);
528 Если (ExistingValue && !bReplaceExisting)
530   Записывает в ResponseValue значение *ExistingValue
531   Записывает в Status значение EStatus::Ok
532   Переходит к следующей итерации — continue;
535 Объявляет — const int64 ExistingValueSize = ExistingValue ? ExistingValue->GetData().GetCompressedSize() : 0;
536 Объявляет — const int64 RequiredSize = Value.HasData() ? Value.GetData().GetCompressedSize() - ExistingValueSize : 0;
538 Если (MaxCacheSize > 0 && (CurrentCacheSize + RequiredSize) > MaxCacheSize)
540   Вызывает UE_CLOG(!bMaxSizeExceeded, LogDerivedDataCache, Display, TEXT("Failed to cache data. Maximum cache size reached. " "CurrentSize %" UINT64_FMT " KiB / MaxSize: %" UINT64_FMT " KiB"), CurrentCacheSize / 1024, MaxCacheSize / 1024)
544   Записывает в bMaxSizeExceeded значение true
545   Переходит к следующей итерации — continue;
548 Обновляет CurrentCacheSize операцией += с RequiredSize
549 Если (!Value.HasData())
551   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put missing data for put of %ls from '%ls'", *Name, *WriteToString<96>(Key), *Request.Name)
553   Переходит к следующей итерации — continue;
555 Иначе
555   Если (ExistingValue)
557     Записывает в *ExistingValue значение Value
559   Иначе
561     Вызывает CacheValues.Add(Key, Value)
564 Вызывает RequestStats.AddLogicalWrite(Value)
565 Обновляет RequestStats.PhysicalWriteSize операцией += с Value.GetData().GetCompressedSize()
567 Записывает в Status значение EStatus::Ok
```

<a id="sym-943112"></a>

## UE::DerivedData::FMemoryCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 571 · function

```
void UE::DerivedData::FMemoryCacheStore::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST с фрагментами · строки 571–620

```
576 Если (bDisabled)
578   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
581 Перебор — for (const FCacheGetValueRequest& Request : Requests)
583   Объявляет — const FCacheKey& Key = Request.Key;
584   Объявляет — const bool bExistsOnly = EnumHasAllFlags(Request.Policy, ECachePolicy::SkipData);
586   Объявляет — FValue Value;
587   Объявляет — EStatus Status = EStatus::Error;
589   Объявляет — FRequestStats RequestStats;
590   Записывает в RequestStats.Name значение Request.Name
591   Записывает в RequestStats.Bucket значение Key.Bucket
592   Записывает в RequestStats.Type значение ERequestType::Value
593   Записывает в RequestStats.Op значение ERequestOp::Get
594   Операция — ON_SCOPE_EXIT { RequestStats.Latency = RequestStats.EndTime - RequestStats.StartTime
597   Записывает в RequestStats.Status значение Status
598   Если (StoreStats)
600     Вызывает StoreStats->AddRequest(RequestStats)
602 Операция — ;
604 Объявляет — FRequestTimer RequestTimer(RequestStats);
606 Если (bExistsOnly && bCanBeDisabled)
609 Иначе
609   Если (FReadScopeLock ScopeLock(SynchronizationObject); const FValue* CacheValue = CacheValues.Find(Key))
611     Записывает в Status значение EStatus::Ok
612     Записывает в Value значение !bExistsOnly ? *CacheValue : CacheValue->RemoveData()
615 Вызывает RequestStats.AddLogicalRead(Value)
616 Обновляет RequestStats.PhysicalReadSize операцией += с Value.GetData().GetCompressedSize()
618 Вызывает OnComplete({Request.Name, Request.Key, MoveTemp(Value), Request.UserData, Status})
```

<a id="sym-943113"></a>

## UE::DerivedData::FMemoryCacheStore::DeleteValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 622 · function

```
void UE::DerivedData::FMemoryCacheStore::DeleteValue(const FCacheKey & Key,const FSharedString & DebugName)
```

AST · строки 622–631

```
624 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
625 Объявляет — FValue Value;
626 Если (CacheValues.RemoveAndCopyValue(Key, Value))
628   Обновляет CurrentCacheSize операцией -= с Value.GetData().GetCompressedSize()
629   Записывает в bMaxSizeExceeded значение false
```

<a id="sym-943114"></a>

## UE::DerivedData::FMemoryCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 633 · function

```
void UE::DerivedData::FMemoryCacheStore::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST с фрагментами · строки 633–731

```
638 Если (bDisabled)
640   Возвращает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
643 Объявляет — bool bHasValue = false;
644 Объявляет — FValue Value;
645 Объявляет — FValueId ValueId;
646 Объявляет — FCacheKey ValueKey;
647 Объявляет — FCompressedBufferReader Reader;
648 Перебор — for (const FCacheGetChunkRequest& Request : Requests)
650   Объявляет — FRequestStats RequestStats;
651   Записывает в RequestStats.Name значение Request.Name
652   Записывает в RequestStats.Bucket значение Request.Key.Bucket
653   Записывает в RequestStats.Type значение Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record
654   Записывает в RequestStats.Op значение ERequestOp::GetChunk
655   Операция — ON_SCOPE_EXIT { RequestStats.Latency = RequestStats.EndTime - RequestStats.StartTime
658   Если (StoreStats)
660     Вызывает StoreStats->AddRequest(RequestStats)
662 Операция — ;
664 Объявляет — FRequestTimer RequestTimer(RequestStats);
666 Объявляет — bool bProcessHit = false;
667 Объявляет — const bool bExistsOnly = EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
668 Если (bHasValue && (ValueKey == Request.Key) && (ValueId == Request.Id) && (bExistsOnly || Reader.HasSource()))
671   Записывает в bProcessHit значение true
673 Иначе
675   Объявляет — FReadScopeLock ScopeLock(SynchronizationObject);
676   Если (Request.Id.IsValid())
678     Если (const FCacheRecordComponents* Components = CacheRecords.Find(Request.Key))
680       Если (const int32 ValueIndex = Algo::BinarySearchBy(Components->Values, Request.Id, &FValueWithId::GetId); ValueIndex != INDEX_NONE)
682         Объявляет — const FValueWithId& ValueWithId = Components->Values[ValueIndex];
683         Записывает в bHasValue значение ValueWithId.IsValid()
684         Вызывает Reader.ResetSource()
685         Вызывает Value.Reset()
686         Записывает в Value значение ValueWithId
687         Записывает в ValueId значение Request.Id
688         Записывает в ValueKey значение Request.Key
689         Вызывает Reader.SetSource(Value.GetData())
690         Записывает в bProcessHit значение true
694   Иначе
696     Если (const FValue* ExistingValue = CacheValues.Find(Request.Key))
698       Записывает в bHasValue значение true
699       Вызывает Reader.ResetSource()
700       Вызывает Value.Reset()
701       Записывает в Value значение *ExistingValue
702       Вызывает ValueId.Reset()
703       Записывает в ValueKey значение Request.Key
704       Вызывает Reader.SetSource(Value.GetData())
705       Записывает в bProcessHit значение true
710 Если (bProcessHit && (Request.RawHash.IsZero() || Request.RawHash == Value.GetRawHash()))
712   Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
713   Объявляет — const uint64 RawSize = FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize);
714   Объявляет — FSharedBuffer Buffer;
715   Если (Value.HasData() && !bExistsOnly)
717     Записывает в Buffer значение Reader.Decompress(RawOffset, RawSize)
718     Обновляет RequestStats.LogicalReadSize операцией += с Buffer.GetSize()
720   Объявляет — const EStatus Status = bExistsOnly || Buffer ? EStatus::Ok : EStatus::Error;
721   Записывает в RequestStats.Status значение Status
722   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, Value.GetRawHash(), MoveTemp(Buffer), Request.UserData, Status})
725 Иначе
727   Записывает в RequestStats.Status значение EStatus::Error
728   Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
```

<a id="sym-943115"></a>

## UE::DerivedData::CreateMemoryCacheStore

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 733 · function

```
void UE::DerivedData::CreateMemoryCacheStore(IMemoryCacheStore * & OutCache,const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 733–736

```
735 Операция — new FMemoryCacheStore(OutCache, Name, Config, Owner)
```

<a id="sym-943116"></a>

## UE::DerivedData::CreateMemoryCacheStore

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.cpp, строка 738 · function

```
ILegacyCacheStore * UE::DerivedData::CreateMemoryCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 738–743

```
740 Объявляет — IMemoryCacheStore* Cache = nullptr;
741 Вызывает CreateMemoryCacheStore(Cache, Name, Config, Owner)
742 Возвращает Cache
```

<a id="sym-943117"></a>

## UE::DerivedData::IMemoryCacheStore::Delete

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.h, строка 13 · prototype

```
void UE::DerivedData::IMemoryCacheStore::Delete(const FCacheKey & Key,const FSharedString & Name)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943118"></a>

## UE::DerivedData::IMemoryCacheStore::DeleteValue

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.h, строка 14 · prototype

```
void UE::DerivedData::IMemoryCacheStore::DeleteValue(const FCacheKey & Key,const FSharedString & Name)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943119"></a>

## UE::DerivedData::IMemoryCacheStore::Disable

Source/Developer/DerivedDataCache/Private/MemoryCacheStore.h, строка 16 · prototype

```
void UE::DerivedData::IMemoryCacheStore::Disable()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943120"></a>

## UE::DerivedData::FPakFileCacheStore::FPakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 48 · prototype

```
UE::DerivedData::FPakFileCacheStore::FPakFileCacheStore(const TCHAR * InName,const TCHAR * InCachePath,bool bInWriting,ICacheStoreOwner * InOwner=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-943121"></a>

## UE::DerivedData::FPakFileCacheStore::~FPakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 49 · prototype

```
UE::DerivedData::FPakFileCacheStore::~FPakFileCacheStore()
```

[Разбор связанной реализации](symbols-0944.md#sym-943153)

<a id="sym-943122"></a>

## UE::DerivedData::FPakFileCacheStore::Close

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 51 · prototype

```
void UE::DerivedData::FPakFileCacheStore::Close()
```

[Разбор связанной реализации](symbols-0944.md#sym-943154)

<a id="sym-943123"></a>

## UE::DerivedData::FPakFileCacheStore::IsWritable

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 53 · function

```
bool UE::DerivedData::FPakFileCacheStore::IsWritable() const
```

AST · строки 53–53

```
53 Возвращает bWriting && !bClosed
```

<a id="sym-943124"></a>

## UE::DerivedData::FPakFileCacheStore::CachedDataProbablyExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 55 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::CachedDataProbablyExists(const TCHAR * CacheKey)
```

[Разбор связанной реализации](symbols-0944.md#sym-943155)

<a id="sym-943125"></a>

## UE::DerivedData::FPakFileCacheStore::GetCachedData

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 56 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::GetCachedData(const TCHAR * CacheKey,TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0944.md#sym-943156)

<a id="sym-943126"></a>

## UE::DerivedData::FPakFileCacheStore::PutCachedData

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 57 · prototype

```
void UE::DerivedData::FPakFileCacheStore::PutCachedData(const TCHAR * CacheKey,TArrayView<const uint8> InData,bool bPutEvenIfExists)
```

[Разбор связанной реализации](symbols-0944.md#sym-943157)

<a id="sym-943127"></a>

## UE::DerivedData::FPakFileCacheStore::SaveCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 63 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::SaveCache()
```

[Разбор связанной реализации](symbols-0944.md#sym-943158)

Комментарий исходника

```
Save the cache to disk
@return	true if file was saved successfully
```

<a id="sym-943128"></a>

## UE::DerivedData::FPakFileCacheStore::LoadCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 69 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::LoadCache(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0944.md#sym-943159)

Комментарий исходника

```
Load the cache to disk	 * @param	Filename	Filename to load
@return	true if file was loaded successfully
```

<a id="sym-943129"></a>

## UE::DerivedData::FPakFileCacheStore::MergeCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 75 · prototype

```
void UE::DerivedData::FPakFileCacheStore::MergeCache(IPakFileCacheStore * OtherPak)
```

[Разбор связанной реализации](symbols-0944.md#sym-943160)

Комментарий исходника

```
Merges another cache file into this one.
@return true on success
```

<a id="sym-943130"></a>

## UE::DerivedData::FPakFileCacheStore::GetFilename

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 77 · function

```
const FString & UE::DerivedData::FPakFileCacheStore::GetFilename() const
```

Границы Ctags · строки 77–80

```
79 Возвращает CachePath
```

<a id="sym-943131"></a>

## UE::DerivedData::FPakFileCacheStore::Put

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 84 · prototype

```
void UE::DerivedData::FPakFileCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943163)

<a id="sym-943132"></a>

## UE::DerivedData::FPakFileCacheStore::Get

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 89 · prototype

```
void UE::DerivedData::FPakFileCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943164)

<a id="sym-943133"></a>

## UE::DerivedData::FPakFileCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 94 · prototype

```
void UE::DerivedData::FPakFileCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943165)

<a id="sym-943134"></a>

## UE::DerivedData::FPakFileCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 99 · prototype

```
void UE::DerivedData::FPakFileCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943166)

<a id="sym-943135"></a>

## UE::DerivedData::FPakFileCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 104 · prototype

```
void UE::DerivedData::FPakFileCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943167)

<a id="sym-943136"></a>

## UE::DerivedData::FPakFileCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 111 · prototype

```
void UE::DerivedData::FPakFileCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0944.md#sym-943162)

<a id="sym-943137"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheRecord

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 114 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheRecord(FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943168)

<a id="sym-943138"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 116 · prototype

```
FOptionalCacheRecord UE::DerivedData::FPakFileCacheStore::GetCacheRecordOnly(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943171)

<a id="sym-943139"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 121 · prototype

```
FOptionalCacheRecord UE::DerivedData::FPakFileCacheStore::GetCacheRecord(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943172)

<a id="sym-943140"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 128 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheValue(FStringView Name,const FCacheKey & Key,const FValue & Value,ECachePolicy Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943173)

<a id="sym-943141"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 130 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheValueOnly(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943175)

<a id="sym-943142"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 131 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheValue(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943176)

<a id="sym-943143"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 133 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheContent(FStringView Name,const FCompressedBuffer & Content,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943177)

<a id="sym-943144"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 135 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943179)

<a id="sym-943145"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 136 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheContent(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943180)

<a id="sym-943146"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 144 · prototype

```
void UE::DerivedData::FPakFileCacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943181)

<a id="sym-943147"></a>

## UE::DerivedData::FPakFileCacheStore::SaveFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 154 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::SaveFile(FStringView Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> WriteFunction)
```

[Разбор связанной реализации](symbols-0944.md#sym-943202)

<a id="sym-943148"></a>

## UE::DerivedData::FPakFileCacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 155 · prototype

```
FSharedBuffer UE::DerivedData::FPakFileCacheStore::LoadFile(FStringView Path,FStringView DebugName,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943203)

<a id="sym-943149"></a>

## UE::DerivedData::FPakFileCacheStore::OpenFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 156 · prototype

```
TUniquePtr<FArchive> UE::DerivedData::FPakFileCacheStore::OpenFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943204)

<a id="sym-943150"></a>

## UE::DerivedData::FPakFileCacheStore::FileExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 157 · prototype

```
bool UE::DerivedData::FPakFileCacheStore::FileExists(FStringView Path,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943205)

<a id="sym-943151"></a>

## UE::DerivedData::FPakFileCacheStore::FCacheValue::FCacheValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 167 · function

```
UE::DerivedData::FPakFileCacheStore::FCacheValue::FCacheValue(int64 InOffset,int64 InSize,uint32 InCrc)
```

AST · строки 167–172

```
168 Инициализирует — : Offset(InOffset) , Size(InSize) , Crc(InCrc)
171 Пустое тело функции.
```

<a id="sym-943152"></a>

## UE::DerivedData::FPakFileCacheStore::FPakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 205 · function

```
UE::DerivedData::FPakFileCacheStore::FPakFileCacheStore(const TCHAR * InName,const TCHAR * const InCachePath,const bool bInWriting,ICacheStoreOwner * const InOwner)
```

AST с фрагментами · строки 205–252

```
206 Инициализирует — : bWriting(bInWriting) , bClosed(false) , CachePath(InCachePath) , StoreOwner(InOwner)
211 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
212 Если (bWriting)
214   Вызывает PlatformFile.CreateDirectoryTree(*FPaths::GetPath(CachePath))
215   Вызывает FileHandle.Reset(PlatformFile.OpenWrite(*CachePath, /*bAppend*/ false, /*bAllowRead*/ true))
216   Если (!FileHandle)
218     Вызывает UE_LOGF(LogDerivedDataCache, Fatal, "%ls: Failed to open pak cache for writing.", *CachePath)
219     Записывает в bClosed значение true
221   Иначе
223     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Opened pak cache for writing.", *CachePath)
226 Иначе
228   Вызывает FileHandle.Reset(PlatformFile.OpenRead(*CachePath))
229   Если (!FileHandle)
231     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to open pak cache for reading.", *CachePath)
233   Иначе
233     Если (!LoadCache(*CachePath))
235       Вызывает FileHandle.Reset()
236       Вызывает CacheItems.Empty()
237       Записывает в bClosed значение true
239     Иначе
241       Вызывает UE_LOG(LogDerivedDataCache, Display, TEXT("%s: Opened pak cache for reading. (%" INT64_FMT " MiB)"), *CachePath, FileHandle->Size() / 1024 / 1024)
246 Если (StoreOwner)
248   Объявляет — const ECacheStoreFlags Flags = ECacheStoreFlags::Local | (bWriting ? ECacheStoreFlags::Store : ECacheStoreFlags::Query | ECacheStoreFlags::StopStore);
249   Вызывает StoreOwner->Add({InName}, this, Flags)
250   Записывает в StoreStats значение StoreOwner->CreateStats(this, Flags, TEXT("Pak File"), InName, CachePath)
```

<a id="sym-943153"></a>

## UE::DerivedData::FPakFileCacheStore::~FPakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 254 · function

```
UE::DerivedData::FPakFileCacheStore::~FPakFileCacheStore()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Close()
```

<a id="sym-943154"></a>

## UE::DerivedData::FPakFileCacheStore::Close

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 259 · function

```
void UE::DerivedData::FPakFileCacheStore::Close()
```

AST · строки 259–289

```
261 Если (StoreOwner)
263   Вызывает StoreOwner->WaitForIdle()
266 Если (!bClosed)
268   Если (bWriting)
270     Вызывает SaveCache()
272   Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
273   Вызывает FileHandle.Reset()
274   Вызывает CacheItems.Empty()
275   Записывает в bClosed значение true
280 Если (ICacheStoreOwner* Owner = StoreOwner)
282   Записывает в StoreOwner значение nullptr
283   Вызывает Owner->DestroyStats(StoreStats)
284   Записывает в StoreStats значение nullptr
286   Вызывает Owner->RemoveNotSafe(this)
```

<a id="sym-943155"></a>

## UE::DerivedData::FPakFileCacheStore::CachedDataProbablyExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 291 · function

```
bool UE::DerivedData::FPakFileCacheStore::CachedDataProbablyExists(const TCHAR * CacheKey)
```

AST с фрагментами · строки 291–305

```
293 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = UsageStats.TimeProbablyExists())
293 Операция — ;
294 Если (bClosed)
296   Возвращает false
298 Объявляет — FReadScopeLock ScopeLock(SynchronizationObject);
299 Объявляет — bool Result = CacheItems.Contains(FString(CacheKey));
300 Если (Result)
302   Вызывает COOK_STAT(Timer.AddHit(0))
304 Возвращает Result
```

<a id="sym-943156"></a>

## UE::DerivedData::FPakFileCacheStore::GetCachedData

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 307 · function

```
bool UE::DerivedData::FPakFileCacheStore::GetCachedData(const TCHAR * CacheKey,TArray<uint8> & OutData)
```

AST с фрагментами · строки 307–361

```
309 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = UsageStats.TimeGet())
309 Операция — ;
310 Если (bClosed)
312   Возвращает false
314 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
315 Если (FCacheValue* Item = CacheItems.Find(FString(CacheKey)))
317   Вызывает check(FileHandle)
318   Операция — ON_SCOPE_EXIT { if (bWriting) { FileHandle->SeekFromEnd(); } }
325   Если (Item->Size >= MAX_int32)
327     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Pak file, %ls exceeds 2 GiB limit.", *CachePath, CacheKey)
329   Иначе
329     Если (!FileHandle->Seek(Item->Offset))
331       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Pak file, bad seek.", *CachePath)
333     Иначе
335       Вызывает check(Item->Size)
336       Вызывает check(!OutData.Num())
337       Вызывает OutData.AddUninitialized(int32(Item->Size))
338       Если (!FileHandle->Read(OutData.GetData(), int64(Item->Size)))
340         Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Pak file, bad read.", *CachePath)
342       Иначе
342         Если (uint32 TestCrc = FCrc::MemCrc_DEPRECATED(OutData.GetData(), int32(Item->Size)); TestCrc != Item->Crc)
344           Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Pak file, bad crc.", *CachePath)
346         Иначе
348           Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit on %ls", *CachePath, CacheKey)
349           Вызывает check(OutData.Num())
350           Вызывает COOK_STAT(Timer.AddHit(OutData.Num()))
351           Возвращает true
355 Иначе
357   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss on %ls", *CachePath, CacheKey)
359 Вызывает OutData.Empty()
360 Возвращает false
```

<a id="sym-943157"></a>

## UE::DerivedData::FPakFileCacheStore::PutCachedData

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 363 · function

```
void UE::DerivedData::FPakFileCacheStore::PutCachedData(const TCHAR * CacheKey,TArrayView<const uint8> InData,bool bPutEvenIfExists)
```

AST с фрагментами · строки 363–425

```
365 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = UsageStats.TimePut())
365 Операция — ;
366 Если (bWriting && !bClosed)
368   Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
369   Объявляет — FString Key(CacheKey);
370   Объявляет — TOptional<uint32> Crc;
371   Вызывает check(InData.Num())
372   Вызывает check(Key.Len())
373   Вызывает check(FileHandle)
375   Если (bPutEvenIfExists)
377     Если (FCacheValue* Item = CacheItems.Find(FString(CacheKey)))
383       Если (Item->Size == InData.Num())
385         Вызывает COOK_STAT(Timer.AddHit(InData.Num()))
386         Записывает в Crc значение FCrc::MemCrc_DEPRECATED(InData.GetData(), InData.Num())
387         Если (Crc.GetValue() != Item->Crc)
389           Объявляет — int64 Offset = FileHandle->Tell();
390           Вызывает FileHandle->Seek(Item->Offset)
391           Вызывает FileHandle->Write(InData.GetData(), InData.Num())
392           Записывает в Item->Crc значение Crc.GetValue()
393           Вызывает FileHandle->Seek(Offset)
395         Завершает вызов без значения
398       Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("%s: Repeated put of %s with different sized contents. Multiple contents will be in the file, " "but only the last will be in the index. This has wasted %" INT64_FMT " bytes in the file."), *CachePath, CacheKey, Item->Size)
402       Вызывает CacheItems.Remove(Key)
406   Объявляет — int64 Offset = FileHandle->Tell();
407   Если (Offset < 0)
409     Вызывает CacheItems.Empty()
410     Вызывает FileHandle.Reset()
411     Вызывает UE_LOGF(LogDerivedDataCache, Fatal, "%ls: Could not write pak file... out of disk space?", *CachePath)
413   Иначе
415     Вызывает COOK_STAT(Timer.AddHit(InData.Num()))
416     Если (!Crc.IsSet())
418       Записывает в Crc значение FCrc::MemCrc_DEPRECATED(InData.GetData(), InData.Num())
420     Вызывает FileHandle->Write(InData.GetData(), InData.Num())
421     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Put %ls", *CachePath, CacheKey)
422     Вызывает CacheItems.Add(Key, FCacheValue(Offset, InData.Num(), Crc.GetValue()))
```

<a id="sym-943158"></a>

## UE::DerivedData::FPakFileCacheStore::SaveCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 427 · function

```
bool UE::DerivedData::FPakFileCacheStore::SaveCache()
```

AST · строки 427–471

```
429 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
430 Вызывает check(FileHandle)
431 Объявляет — int64 IndexOffset = FileHandle->Tell();
432 Вызывает check(IndexOffset >= 0)
433 Объявляет — uint32 NumItems = uint32(CacheItems.Num());
434 Вызывает check(IndexOffset > 0 || !NumItems)
435 Объявляет — TArray<uint8> IndexBuffer;
437 Объявляет — FMemoryWriter Saver(IndexBuffer);
438 Объявляет — uint32 NumProcessed = 0;
439 Цикл — for (TMap<FString, FCacheValue>::TIterator It(CacheItems); It; ++It )
441   Объявляет — FCacheValue& Value = It.Value();
442   Вызывает check(It.Key().Len())
443   Вызывает check(Value.Size)
444   Вызывает check(Value.Offset >= 0 && Value.Offset < IndexOffset)
445   Операция — Saver << It.Key()
446   Операция — Saver << Value.Offset
447   Операция — Saver << Value.Size
448   Операция — Saver << Value.Crc
449   Операция — NumProcessed++
451 Вызывает check(NumProcessed == NumItems)
453 Объявляет — uint32 IndexCrc = FCrc::MemCrc_DEPRECATED(IndexBuffer.GetData(), IndexBuffer.Num());
454 Объявляет — uint32 SizeIndex = uint32(IndexBuffer.Num());
456 Объявляет — uint32 Magic = PakCache_Magic;
457 Объявляет — TArray<uint8> Buffer;
458 Объявляет — FMemoryWriter Saver(Buffer);
459 Операция — Saver << Magic
460 Операция — Saver << IndexCrc
461 Операция — Saver << NumItems
462 Операция — Saver << SizeIndex
463 Вызывает Saver.Serialize(IndexBuffer.GetData(), IndexBuffer.Num())
464 Операция — Saver << Magic
465 Операция — Saver << IndexOffset
466 Вызывает FileHandle->Write(Buffer.GetData(), Buffer.Num())
467 Вызывает CacheItems.Empty()
468 Вызывает FileHandle.Reset()
469 Записывает в bClosed значение true
470 Возвращает true
```

<a id="sym-943159"></a>

## UE::DerivedData::FPakFileCacheStore::LoadCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 473 · function

```
bool UE::DerivedData::FPakFileCacheStore::LoadCache(const TCHAR * InFilename)
```

AST · строки 473–567

```
475 Вызывает check(FileHandle)
476 Объявляет — int64 FileSize = FileHandle->Size();
477 Вызывает check(FileSize >= 0)
478 Если (FileSize < sizeof(int64) + sizeof(uint32) * 5)
480   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (short).", InFilename)
481   Возвращает false
483 Объявляет — int64 IndexOffset = -1;
484 Объявляет — int64 Trailer = -1;
486 Объявляет — TArray<uint8> Buffer;
487 Объявляет — const int64 SeekPos = FileSize - int64(sizeof(int64) + sizeof(uint32));
488 Вызывает FileHandle->Seek(SeekPos)
489 Записывает в Trailer значение FileHandle->Tell()
490 Если (Trailer != SeekPos)
492   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad seek).", InFilename)
493   Возвращает false
495 Вызывает check(Trailer >= 0 && Trailer < FileSize)
496 Вызывает Buffer.AddUninitialized(sizeof(int64) + sizeof(uint32))
497 Вызывает FileHandle->Read(Buffer.GetData(), int64(sizeof(int64)+sizeof(uint32)))
498 Объявляет — FMemoryReader Loader(Buffer);
499 Объявляет — uint32 Magic = 0;
500 Операция — Loader << Magic
501 Операция — Loader << IndexOffset
502 Если (Magic != PakCache_Magic || IndexOffset < 0 || IndexOffset + int64(sizeof(uint32) * 4) > Trailer)
504   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad footer).", InFilename)
505   Возвращает false
508 Объявляет — uint32 IndexCrc = 0;
509 Объявляет — uint32 NumIndex = 0;
510 Объявляет — uint32 SizeIndex = 0;
512 Объявляет — TArray<uint8> Buffer;
513 Вызывает FileHandle->Seek(IndexOffset)
514 Если (FileHandle->Tell() != IndexOffset)
516   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad seek index).", InFilename)
517   Возвращает false
519 Вызывает Buffer.AddUninitialized(sizeof(uint32) * 4)
520 Вызывает FileHandle->Read(Buffer.GetData(), sizeof(uint32) * 4)
521 Объявляет — FMemoryReader Loader(Buffer);
522 Объявляет — uint32 Magic = 0;
523 Операция — Loader << Magic
524 Операция — Loader << IndexCrc
525 Операция — Loader << NumIndex
526 Операция — Loader << SizeIndex
527 Если (Magic != PakCache_Magic || (SizeIndex != 0 && NumIndex == 0) || (SizeIndex == 0 && NumIndex != 0))
529   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad index header).", InFilename)
530   Возвращает false
532 Если (IndexOffset + sizeof(uint32) * 4 + SizeIndex != Trailer)
534   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad index size).", InFilename)
535   Возвращает false
539 Объявляет — TArray<uint8> Buffer;
540 Вызывает Buffer.AddUninitialized(SizeIndex)
541 Вызывает FileHandle->Read(Buffer.GetData(), SizeIndex)
542 Объявляет — FMemoryReader Loader(Buffer);
543 Цикл с условием — while (Loader.Tell() < SizeIndex)
545   Объявляет — FString Key;
546   Объявляет — int64 Offset = 0;
547   Объявляет — int64 Size = 0;
548   Объявляет — uint32 Crc = 0;
549   Операция — Loader << Key
550   Операция — Loader << Offset
551   Операция — Loader << Size
552   Операция — Loader << Crc
553   Если (!Key.Len() || Offset < 0 || Offset >= IndexOffset || !Size)
555     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad index entry).", InFilename)
556     Возвращает false
558   Вызывает CacheItems.Add(Key, FCacheValue(Offset, Size, Crc))
560 Если (CacheItems.Num() != NumIndex)
562   Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Pak cache was corrupted (bad index count).", InFilename)
563   Возвращает false
566 Возвращает true
```

<a id="sym-943160"></a>

## UE::DerivedData::FPakFileCacheStore::MergeCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 569 · function

```
void UE::DerivedData::FPakFileCacheStore::MergeCache(IPakFileCacheStore * OtherPakInterface)
```

AST · строки 569–598

```
571 Объявляет — FPakFileCacheStore* OtherPak = static_cast<FPakFileCacheStore*>(OtherPakInterface);
574 Объявляет — TArray<FString> KeyNames;
575 Вызывает OtherPak->CacheItems.GenerateKeyArray(KeyNames)
578 Объявляет — TArray<FString> CopyKeyNames;
579 Перебор — for(const FString& KeyName : KeyNames)
581   Если (!CachedDataProbablyExists(*KeyName))
583     Вызывает CopyKeyNames.Add(KeyName)
586 Вызывает UE_LOGF(LogDerivedDataCache, Display, "Merging %d entries (%d skipped).", CopyKeyNames.Num(), KeyNames.Num() - CopyKeyNames.Num())
589 Объявляет — TArray<uint8> Buffer;
590 Перебор — for(const FString& CopyKeyName : CopyKeyNames)
592   Вызывает Buffer.Reset()
593   Если (OtherPak->FPakFileCacheStore::GetCachedData(*CopyKeyName, Buffer))
595     Вызывает FPakFileCacheStore::PutCachedData(*CopyKeyName, Buffer, false)
```

<a id="sym-943161"></a>

## UE::DerivedData::IPakFileCacheStore::SortAndCopy

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 600 · function

```
bool UE::DerivedData::IPakFileCacheStore::SortAndCopy(const FString & InputFilename,const FString & OutputFilename)
```

AST с фрагментами · строки 600–637

```
603 Объявляет — FPakFileCacheStore InputPak(TEXT("Input"), *InputFilename, false);
604 Если (InputPak.bClosed)
604   Возвращает false
606 Объявляет — FPakFileCacheStore OutputPak(TEXT("Output"), *OutputFilename, true);
607 Если (OutputPak.bClosed)
607   Возвращает false
610 Объявляет — TArray<FString> KeyNames;
611 Вызывает InputPak.CacheItems.GenerateKeyArray(KeyNames)
612 Вызывает KeyNames.Sort()
615 Объявляет — TArray<uint8> Buffer;
616 Объявляет — TArray<uint32> KeySizes;
617 Цикл — for (int KeyIndex = 0; KeyIndex < KeyNames.Num(); KeyIndex++)
619   Вызывает Buffer.Reset()
621   Если (InputPak.GetCachedData(*KeyNames[KeyIndex], Buffer))
623     Вызывает OutputPak.PutCachedData(*KeyNames[KeyIndex], Buffer, false)
625   Вызывает KeySizes.Add(Buffer.Num())
629 Объявляет — FStringOutputDevice Output;
630 Вызывает Output.Logf(TEXT("Asset,Size" LINE_TERMINATOR_ANSI))
631 Цикл — for(int KeyIndex = 0; KeyIndex < KeyNames.Num(); KeyIndex++)
633   Вызывает Output.Logf(TEXT("%s,%d" LINE_TERMINATOR_ANSI), *KeyNames[KeyIndex], KeySizes[KeyIndex])
635 Вызывает FFileHelper::SaveStringToFile(Output, *FPaths::Combine(*FPaths::GetPath(OutputFilename), *(FPaths::GetBaseFilename(OutputFilename) + TEXT(".csv"))))
636 Возвращает true
```

<a id="sym-943162"></a>

## UE::DerivedData::FPakFileCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 639 · function

```
void UE::DerivedData::FPakFileCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает checkNoEntry()
```

<a id="sym-943163"></a>

## UE::DerivedData::FPakFileCacheStore::Put

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 644 · function

```
void UE::DerivedData::FPakFileCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 644–675

```
649 Перебор — for (const FCachePutRequest& Request : Requests)
651   Объявляет — bool bOk;
652   Объявляет — FRequestStats RequestStats;
653   Записывает в RequestStats.Name значение Request.Name
654   Записывает в RequestStats.Bucket значение Request.Record.GetKey().Bucket
655   Записывает в RequestStats.Type значение ERequestType::Record
656   Записывает в RequestStats.Op значение ERequestOp::Put
658   Объявляет — const FCacheRecord& Record = Request.Record;
659   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_Put)
660   Объявляет — FRequestTimer RequestTimer(RequestStats);
661   Записывает в bOk значение PutCacheRecord(Request.Name, Record, Request.Policy, RequestStats)
662   Если (bOk)
664     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CachePath, *WriteToString<96>(Record.GetKey()), *Request.Name)
668   Записывает в RequestStats.Status значение bOk ? EStatus::Ok : EStatus::Error
669   Если (StoreStats)
671     Вызывает StoreStats->AddRequest(RequestStats)
673   Вызывает OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error))
```

<a id="sym-943164"></a>

## UE::DerivedData::FPakFileCacheStore::Get

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 677 · function

```
void UE::DerivedData::FPakFileCacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 677–712

```
682 Перебор — for (const FCacheGetRequest& Request : Requests)
684   Объявляет — EStatus Status = EStatus::Error;
685   Объявляет — FOptionalCacheRecord Record;
686   Объявляет — FRequestStats RequestStats;
687   Записывает в RequestStats.Name значение Request.Name
688   Записывает в RequestStats.Bucket значение Request.Key.Bucket
689   Записывает в RequestStats.Type значение ERequestType::Record
690   Записывает в RequestStats.Op значение ERequestOp::Get
692   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_Get)
693   Объявляет — FRequestTimer RequestTimer(RequestStats);
694   Если ((Record = GetCacheRecord(Request.Name, Request.Key, Request.Policy, Status, RequestStats)))
696     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
699   Иначе
701     Записывает в Record значение FCacheRecord(Request.Key)
704   Вызывает RequestStats.AddLogicalRead(Record.Get())
705   Записывает в RequestStats.Status значение Status
706   Если (StoreStats)
708     Вызывает StoreStats->AddRequest(RequestStats)
710   Вызывает OnComplete({Request.Name, MoveTemp(Record).Get(), Request.UserData, Status})
```

<a id="sym-943165"></a>

## UE::DerivedData::FPakFileCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 714 · function

```
void UE::DerivedData::FPakFileCacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 714–744

```
719 Перебор — for (const FCachePutValueRequest& Request : Requests)
721   Объявляет — bool bOk;
722   Объявляет — FRequestStats RequestStats;
723   Записывает в RequestStats.Name значение Request.Name
724   Записывает в RequestStats.Bucket значение Request.Key.Bucket
725   Записывает в RequestStats.Type значение ERequestType::Value
726   Записывает в RequestStats.Op значение ERequestOp::Put
728   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_PutValue)
729   Объявляет — FRequestTimer RequestTimer(RequestStats);
730   Записывает в bOk значение PutCacheValue(Request.Name, Request.Key, Request.Value, Request.Policy, RequestStats)
731   Если (bOk)
733     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
737   Записывает в RequestStats.Status значение bOk ? EStatus::Ok : EStatus::Error
738   Если (StoreStats)
740     Вызывает StoreStats->AddRequest(RequestStats)
742   Вызывает OnComplete(Request.MakeResponse(bOk ? EStatus::Ok : EStatus::Error))
```

<a id="sym-943166"></a>

## UE::DerivedData::FPakFileCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 746 · function

```
void UE::DerivedData::FPakFileCacheStore::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 746–778

```
751 Перебор — for (const FCacheGetValueRequest& Request : Requests)
753   Объявляет — bool bOk;
754   Объявляет — FValue Value;
755   Объявляет — FRequestStats RequestStats;
756   Записывает в RequestStats.Name значение Request.Name
757   Записывает в RequestStats.Bucket значение Request.Key.Bucket
758   Записывает в RequestStats.Type значение ERequestType::Value
759   Записывает в RequestStats.Op значение ERequestOp::Get
761   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_GetValue)
762   Объявляет — FRequestTimer RequestTimer(RequestStats);
763   Записывает в bOk значение GetCacheValue(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
764   Если (bOk)
766     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
770   Вызывает RequestStats.AddLogicalRead(Value)
771   Записывает в RequestStats.Status значение bOk ? EStatus::Ok : EStatus::Error
772   Если (StoreStats)
774     Вызывает StoreStats->AddRequest(RequestStats)
776   Вызывает OnComplete({Request.Name, Request.Key, Value, Request.UserData, bOk ? EStatus::Ok : EStatus::Error})
```

<a id="sym-943167"></a>

## UE::DerivedData::FPakFileCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 780 · function

```
void UE::DerivedData::FPakFileCacheStore::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 780–874

```
785 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<16>> SortedRequests(Requests);
786 Вызывает SortedRequests.StableSort(TChunkLess())
788 Объявляет — bool bHasValue = false;
789 Объявляет — FValue Value;
790 Объявляет — FValueId ValueId;
791 Объявляет — FCacheKey ValueKey;
792 Объявляет — TUniquePtr<FArchive> ValueAr;
793 Объявляет — FCompressedBufferReader ValueReader;
794 Объявляет — FOptionalCacheRecord Record;
795 Перебор — for (const FCacheGetChunkRequest& Request : SortedRequests)
797   Объявляет — EStatus Status = EStatus::Error;
798   Объявляет — FSharedBuffer Buffer;
799   Объявляет — uint64 RawSize = 0;
800   Объявляет — FRequestStats RequestStats;
801   Записывает в RequestStats.Name значение Request.Name
802   Записывает в RequestStats.Bucket значение Request.Key.Bucket
803   Записывает в RequestStats.Type значение Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record
804   Записывает в RequestStats.Op значение ECacheStoreRequestOp::GetChunk
806   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_Get)
807   Объявляет — FRequestTimer RequestTimer(RequestStats);
808   Объявляет — const bool bExistsOnly = EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
809   Если (!(bHasValue && ValueKey == Request.Key && ValueId == Request.Id) || ValueReader.HasSource() < !bExistsOnly)
811     Вызывает ValueReader.ResetSource()
812     Вызывает ValueAr.Reset()
813     Записывает в ValueKey значение {}
814     Вызывает ValueId.Reset()
815     Вызывает Value.Reset()
816     Записывает в bHasValue значение false
817     Если (Request.Id.IsValid())
819       Если (!(Record && Record.Get().GetKey() == Request.Key))
821         Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::None);
822         Вызывает PolicyBuilder.AddValuePolicy(Request.Id, Request.Policy)
823         Вызывает Record.Reset()
824         Записывает в Record значение GetCacheRecordOnly(Request.Name, Request.Key, PolicyBuilder.Build(), RequestStats)
826       Если (Record)
828         Если (const FValueWithId& ValueWithId = Record.Get().GetValue(Request.Id))
830           Записывает в bHasValue значение true
831           Записывает в Value значение ValueWithId
832           Записывает в ValueId значение Request.Id
833           Записывает в ValueKey значение Request.Key
834           Вызывает GetCacheContent(Request.Name, Request.Key, ValueId, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
838     Иначе
840       Записывает в ValueKey значение Request.Key
841       Записывает в bHasValue значение GetCacheValueOnly(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
842       Если (bHasValue)
844         Вызывает GetCacheContent(Request.Name, Request.Key, Request.Id, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
848   Если (bHasValue)
850     Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
851     Записывает в RawSize значение FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize)
852     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
854     Если (!bExistsOnly)
856       Записывает в Buffer значение ValueReader.Decompress(RawOffset, RawSize)
857       Обновляет RequestStats.LogicalReadSize операцией += с Buffer.GetSize()
859     Объявляет — const bool bRawHashMatches = Request.RawHash.IsZero() || Request.RawHash == Value.GetRawHash();
860     Записывает в Status значение bRawHashMatches && (bExistsOnly || Buffer.GetSize() == RawSize) ? EStatus::Ok : EStatus::Error
861     Вызывает UE_CLOGFMT(!bRawHashMatches, LogDerivedDataCache, Verbose, "{Cache}: Cache miss with mismatched value {Id} received hash {ReceivedHash} when expected hash {RawHash} for {Key} from '{Name}'", CachePath, Request.Id, Value.GetRawHash(), Request.RawHash, Request.Key, Request.Name)
866   Записывает в RequestStats.Status значение Status
867   Если (StoreStats)
869     Вызывает StoreStats->AddRequest(RequestStats)
871   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, Value.GetRawHash(), MoveTemp(Buffer), Request.UserData, Status})
```

<a id="sym-943168"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheRecord

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 876 · function

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheRecord(const FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

AST · строки 876–941

```
882 Если (!bWriting || bClosed)
884   Возвращает false
887 Объявляет — const FCacheKey& Key = Record.GetKey();
888 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
891 Если (!EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::StoreLocal))
893   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
895   Возвращает false
898 Объявляет — TStringBuilder<256> Path;
899 Вызывает FPathViews::Append(Path, TEXT("Buckets"), Key)
902 Объявляет — bool bReplaceExisting = !EnumHasAnyFlags(RecordPolicy, ECachePolicy::QueryLocal);
903 Объявляет — bool bSavePackage = bReplaceExisting;
904 Если (!bReplaceExisting)
906   Обновляет bSavePackage операцией |= с !FileExists(Path, Stats)
910 Объявляет — FCbPackage Package = Record.Save();
911 Объявляет — TArray<FCompressedBuffer, TInlineAllocator<8>> ExternalContent;
912 Вызывает Algo::Transform(Package.GetAttachments(), ExternalContent, &FCbAttachment::AsCompressedBinary)
913 Записывает в Package значение FCbPackage(Package.GetObject())
916 Перебор — for (FCompressedBuffer& Content : ExternalContent)
918   Если (!PutCacheContent(Name, Content, Stats))
920     Возвращает false
925 Объявляет — const auto WritePackage = [&Package](FArchive& Ar) { Package.Save(Ar); };
926 Если (bSavePackage)
928   Если (!SaveFile(Path, Name, Stats, WritePackage))
930     Возвращает false
932   Если (const FCbObject& Meta = Record.GetMeta())
934     Обновляет Stats.LogicalWriteSize операцией += с Meta.GetSize()
936   Обновляет Stats.LogicalWriteSize операцией += с Algo::TransformAccumulate(Package.GetAttachments(), [](const FCbAttachment& Attachment) { return Attachment.AsCompressedBinary().GetRawSize(); }, uint64(0))
940 Возвращает true
```

<a id="sym-943169"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheRecord::__anonc9c607720202

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 925 · function

```
UE::DerivedData::FPakFileCacheStore::PutCacheRecord::__anonc9c607720202(FArchive& Ar)
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — [&Package]
925 Вызывает Package.Save(Ar)
```

<a id="sym-943170"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheRecord::__anonc9c607720302

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 937 · function

```
UE::DerivedData::FPakFileCacheStore::PutCacheRecord::__anonc9c607720302(const FCbAttachment& Attachment)
```

Лямбда AST · строки 937–937

```
937 Захват лямбды — []
937 Возвращает Attachment.AsCompressedBinary().GetRawSize()
```

<a id="sym-943171"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 943 · function

```
FOptionalCacheRecord UE::DerivedData::FPakFileCacheStore::GetCacheRecordOnly(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

AST · строки 943–1005

```
949 Если (bClosed)
951   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' because this cache store is not available", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
954   Возвращает FOptionalCacheRecord()
958 Если (!EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::QueryLocal))
960   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
962   Возвращает FOptionalCacheRecord()
965 Объявляет — TStringBuilder<256> Path;
966 Вызывает FPathViews::Append(Path, TEXT("Buckets"), Key)
969 Объявляет — FSharedBuffer Buffer = LoadFile(Path, Name, Stats);
970 Если (Buffer.IsNull())
972   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing record for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
974   Возвращает FOptionalCacheRecord()
978 Если (ValidateCompactBinaryPackage(Buffer, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
980   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
982   Возвращает FOptionalCacheRecord()
986 Объявляет — FOptionalCacheRecord Record;
988 Объявляет — FCbPackage Package;
989 Если (FCbFieldIterator It = FCbFieldIterator::MakeRange(Buffer); !Package.TryLoad(It))
991   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with package load failure for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
993   Возвращает Record
995 Записывает в Record значение FCacheRecord::Load(Package)
996 Если (Record.IsNull())
998   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with record load failure for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1000   Возвращает Record
1004 Возвращает Record
```

<a id="sym-943172"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1007 · function

```
FOptionalCacheRecord UE::DerivedData::FPakFileCacheStore::GetCacheRecord(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

AST · строки 1007–1053

```
1014 Объявляет — FOptionalCacheRecord Record = GetCacheRecordOnly(Name, Key, Policy, Stats);
1015 Если (Record.IsNull())
1017   Записывает в OutStatus значение EStatus::Error
1018   Возвращает Record
1021 Записывает в OutStatus значение EStatus::Ok
1023 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
1025 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
1026 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta))
1028   Вызывает RecordBuilder.SetMeta(FCbObject(Record.Get().GetMeta()))
1031 Перебор — for (const FValueWithId& Value : Record.Get().GetValues())
1033   Объявляет — const FValueId& Id = Value.GetId();
1034   Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Id);
1035   Объявляет — FValue Content;
1036   Если (GetCacheContent(Name, Key, Id, Value, ValuePolicy, Content, Stats))
1038     Вызывает RecordBuilder.AddValue(Id, MoveTemp(Content))
1040   Иначе
1040     Если (EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
1042       Записывает в OutStatus значение EStatus::Error
1043       Вызывает RecordBuilder.AddValue(Value)
1045     Иначе
1047       Записывает в OutStatus значение EStatus::Error
1048       Возвращает FOptionalCacheRecord()
1052 Возвращает RecordBuilder.Build()
```

<a id="sym-943173"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1055 · function

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheValue(const FStringView Name,const FCacheKey & Key,const FValue & Value,const ECachePolicy Policy,FRequestStats & Stats)
```

AST · строки 1055–1123

```
1062 Если (!bWriting || bClosed)
1064   Возвращает false
1068 Если (!EnumHasAnyFlags(Policy, ECachePolicy::StoreLocal))
1070   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1072   Возвращает false
1076 Объявляет — bool bValueExists = false;
1077 Объявляет — TStringBuilder<256> Path;
1078 Вызывает FPathViews::Append(Path, TEXT("Buckets"), Key)
1079 Объявляет — const bool bReplaceExisting = !EnumHasAnyFlags(Policy, ECachePolicy::QueryLocal);
1080 Если (!bReplaceExisting)
1082   Записывает в bValueExists значение FileExists(Path, Stats)
1086 Если (!bValueExists)
1088   Объявляет — FCbWriter Writer;
1089   Вызывает Writer.BeginObject()
1090   Вызывает Writer.AddBinaryAttachment("RawHash", Value.GetRawHash())
1091   Вызывает Writer.AddInteger("RawSize", Value.GetRawSize())
1092   Вызывает Writer.EndObject()
1094   Объявляет — FCbPackage Package(Writer.Save().AsObject());
1095   Если (!Value.HasData())
1098     Если (!GetCacheContentExists(Key, Value.GetRawHash(), Stats))
1100       Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Failed due to missing data for put of %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1102       Возвращает false
1105   Иначе
1108     Если (!PutCacheContent(Name, Value.GetData(), Stats))
1110       Возвращает false
1115   Объявляет — const auto WritePackage = [&Package](FArchive& Ar) { Package.Save(Ar); };
1116   Если (!SaveFile(Path, Name, Stats, WritePackage))
1118     Возвращает false
1122 Возвращает true
```

<a id="sym-943174"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheValue::__anonc9c607720402

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1115 · function

```
UE::DerivedData::FPakFileCacheStore::PutCacheValue::__anonc9c607720402(FArchive& Ar)
```

Лямбда AST · строки 1115–1115

```
1115 Захват лямбды — [&Package]
1115 Вызывает Package.Save(Ar)
```

<a id="sym-943175"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1125 · function

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheValueOnly(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 1125–1188

```
1132 Если (bClosed)
1134   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' because this cache store is not available", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1137   Возвращает false
1141 Если (!EnumHasAnyFlags(Policy, ECachePolicy::QueryLocal))
1143   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1145   Возвращает false
1148 Объявляет — TStringBuilder<256> Path;
1149 Вызывает FPathViews::Append(Path, TEXT("Buckets"), Key)
1152 Объявляет — FSharedBuffer Buffer = LoadFile(Path, Name, Stats);
1153 Если (Buffer.IsNull())
1155   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1157   Возвращает false
1160 Если (ValidateCompactBinary(Buffer, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
1162   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1164   Возвращает false
1167 Объявляет — FCbPackage Package;
1168 Если (FCbFieldIterator It = FCbFieldIterator::MakeRange(Buffer); !Package.TryLoad(It))
1170   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with package load failure for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1172   Возвращает false
1175 Объявляет — const FCbObjectView Object = Package.GetObject();
1176 Объявляет — const FIoHash RawHash = Object["RawHash"].AsHash();
1177 Объявляет — const uint64 RawSize = Object["RawSize"].AsUInt64(MAX_uint64);
1178 Если (RawHash.IsZero() || RawSize == MAX_uint64)
1180   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1182   Возвращает false
1185 Записывает в OutValue значение FValue(RawHash, RawSize)
1187 Возвращает true
```

<a id="sym-943176"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1190 · function

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheValue(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 1190–1198

```
1197 Возвращает GetCacheValueOnly(Name, Key, Policy, OutValue, Stats) && GetCacheContent(Name, Key, {}, OutValue, Policy, OutValue, Stats)
```

<a id="sym-943177"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1200 · function

```
bool UE::DerivedData::FPakFileCacheStore::PutCacheContent(const FStringView Name,const FCompressedBuffer & Content,FRequestStats & Stats)
```

AST · строки 1200–1214

```
1202 Объявляет — const FIoHash& RawHash = Content.GetRawHash();
1203 Объявляет — TStringBuilder<256> Path;
1204 Вызывает FPathViews::Append(Path, TEXT("Content"), RawHash)
1205 Если (!FileExists(Path, Stats))
1207   Если (!SaveFile(Path, Name, Stats, [&Content](FArchive& Ar) { Content.Save(Ar); }))
1209     Возвращает false
1211   Обновляет Stats.LogicalWriteSize операцией += с Content.GetRawSize()
1213 Возвращает true
```

<a id="sym-943178"></a>

## UE::DerivedData::FPakFileCacheStore::PutCacheContent::__anonc9c607720502

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1207 · function

```
UE::DerivedData::FPakFileCacheStore::PutCacheContent::__anonc9c607720502(FArchive& Ar)
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — [&Content]
1207 Вызывает Content.Save(Ar)
```

<a id="sym-943179"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1216 · function

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats)
```

AST · строки 1216–1221

```
1218 Объявляет — TStringBuilder<256> Path;
1219 Вызывает FPathViews::Append(Path, TEXT("Buckets"), Key)
1220 Возвращает FileExists(Path, Stats)
```

<a id="sym-943180"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1223 · function

```
bool UE::DerivedData::FPakFileCacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 1223–1279

```
1232 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
1234   Записывает в OutValue значение Value.RemoveData()
1235   Возвращает true
1238 Если (Value.HasData())
1240   Записывает в OutValue значение ApplySkipPolicy(Value, Policy)
1241   Возвращает true
1244 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
1246 Объявляет — TStringBuilder<256> Path;
1247 Вызывает FPathViews::Append(Path, TEXT("Content"), RawHash)
1248 Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
1250   Если (FileExists(Path, Stats))
1252     Записывает в OutValue значение Value
1253     Возвращает true
1256 Иначе
1258   Если (FSharedBuffer CompressedData = LoadFile(Path, Name, Stats))
1260     Если (FCompressedBuffer CompressedBuffer = FCompressedBuffer::FromCompressed(MoveTemp(CompressedData)); CompressedBuffer && CompressedBuffer.GetRawHash() == RawHash)
1263       Записывает в OutValue значение FValue(MoveTemp(CompressedBuffer))
1264       Возвращает true
1266     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1270     Возвращает false
1274 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1278 Возвращает false
```

<a id="sym-943181"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1281 · function

```
void UE::DerivedData::FPakFileCacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats)
```

AST · строки 1281–1362

```
1291 Операция — class FStatsArchive final : TUniquePtr<FArchive>, public FArchiveProxy { public: FStatsArchive(FArchive& InArchive, FRequestStats& InStats) : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats) { } void Serialize(void* V, int64 Length) final { Stats.PhysicalReadSize += uint64(Length); FArchiveProxy::Serialize(V, Length); } private: FRequestStats& Stats; }
1311 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
1313   Завершает вызов без значения
1316 Если (Value.HasData())
1318   Если (!EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
1320     Вызывает Reader.SetSource(Value.GetData())
1322   Вызывает OutArchive.Reset()
1323   Завершает вызов без значения
1326 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
1328 Объявляет — TStringBuilder<256> Path;
1329 Вызывает FPathViews::Append(Path, TEXT("Content"), RawHash)
1330 Если (EnumHasAllFlags(Policy, ECachePolicy::SkipData))
1332   Если (FileExists(Path, Stats))
1334     Завершает вызов без значения
1337 Иначе
1339   Записывает в OutArchive значение OpenFile(Path, Name, Stats)
1340   Если (OutArchive)
1342     Вызывает OutArchive.Reset(new FStatsArchive(*OutArchive.Release(), Stats))
1343     Вызывает Reader.SetSource(*OutArchive)
1344     Если (Reader.GetRawHash() == RawHash)
1346       Завершает вызов без значения
1348     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1352     Вызывает Reader.ResetSource()
1353     Вызывает OutArchive.Reset()
1354     Завершает вызов без значения
1358 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
```

<a id="sym-943182"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent::FStatsArchive::FStatsArchive

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1294 · function

```
UE::DerivedData::FPakFileCacheStore::GetCacheContent::FStatsArchive::FStatsArchive(FArchive & InArchive,FRequestStats & InStats)
```

AST · строки 1294–1299

```
1295 Инициализирует — : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats)
1298 Пустое тело функции.
```

<a id="sym-943183"></a>

## UE::DerivedData::FPakFileCacheStore::GetCacheContent::FStatsArchive::Serialize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1301 · function

```
void UE::DerivedData::FPakFileCacheStore::GetCacheContent::FStatsArchive::Serialize(void * V,int64 Length)
```

AST · строки 1301–1305

```
1303 Обновляет Stats.PhysicalReadSize операцией += с uint64(Length)
1304 Вызывает FArchiveProxy::Serialize(V, Length)
```

<a id="sym-943184"></a>

## UE::DerivedData::FCrcBuilder::Update

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1367 · function

```
void UE::DerivedData::FCrcBuilder::Update(const void * Data,uint64 Size)
```

AST · строки 1367–1375

```
1369 Цикл с условием — while (Size > 0)
1371   Объявляет — const int32 CrcSize = int32(FMath::Min<uint64>(Size, MAX_int32));
1372   Записывает в Crc значение FCrc::MemCrc_DEPRECATED(Data, CrcSize, Crc)
1373   Обновляет Size операцией -= с CrcSize
```

<a id="sym-943185"></a>

## UE::DerivedData::FCrcBuilder::Finalize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1377 · function

```
uint32 UE::DerivedData::FCrcBuilder::Finalize()
```

AST · строки 1377–1380

```
1379 Возвращает Crc
```

<a id="sym-943186"></a>

## UE::DerivedData::FPakWriterArchive::FPakWriterArchive

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1389 · function

```
UE::DerivedData::FPakWriterArchive::FPakWriterArchive(IFileHandle & InHandle,FStringView InPath)
```

AST · строки 1389–1395

```
1390 Инициализирует — : Handle(InHandle) , Path(InPath)
1393 Вызывает SetIsSaving(true)
1394 Вызывает SetIsPersistent(true)
```

<a id="sym-943187"></a>

## UE::DerivedData::FPakWriterArchive::GetArchiveName

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1397 · function

```
FString UE::DerivedData::FPakWriterArchive::GetArchiveName() const
```

Возвращает результат FString с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1397–1397

```
1397 Возвращает FString(Path)
```

<a id="sym-943188"></a>

## UE::DerivedData::FPakWriterArchive::TotalSize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1398 · function

```
int64 UE::DerivedData::FPakWriterArchive::TotalSize()
```

Возвращает результат Handle.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1398–1398

```
1398 Возвращает Handle.Size()
```

<a id="sym-943189"></a>

## UE::DerivedData::FPakWriterArchive::Tell

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1399 · function

```
int64 UE::DerivedData::FPakWriterArchive::Tell()
```

AST · строки 1399–1399

```
1399 Вызывает unimplemented()
1399 Возвращает 0
```

<a id="sym-943190"></a>

## UE::DerivedData::FPakWriterArchive::Seek

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1400 · function

```
void UE::DerivedData::FPakWriterArchive::Seek(int64 InPos)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1400–1400

```
1400 Вызывает unimplemented()
```

<a id="sym-943191"></a>

## UE::DerivedData::FPakWriterArchive::Flush

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1401 · function

```
void UE::DerivedData::FPakWriterArchive::Flush()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1401–1401

```
1401 Вызывает unimplemented()
```

<a id="sym-943192"></a>

## UE::DerivedData::FPakWriterArchive::Close

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1402 · function

```
bool UE::DerivedData::FPakWriterArchive::Close()
```

AST · строки 1402–1402

```
1402 Вызывает unimplemented()
1402 Возвращает false
```

<a id="sym-943193"></a>

## UE::DerivedData::FPakWriterArchive::Serialize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1404 · function

```
void UE::DerivedData::FPakWriterArchive::Serialize(void * V,int64 Length)
```

AST · строки 1404–1410

```
1406 Если (!Handle.Write(static_cast<uint8*>(V), Length))
1408   Вызывает SetError()
```

<a id="sym-943194"></a>

## UE::DerivedData::FPakReaderArchive::FPakReaderArchive

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1420 · function

```
UE::DerivedData::FPakReaderArchive::FPakReaderArchive(IFileHandle & InHandle,FStringView InPath)
```

AST · строки 1420–1426

```
1421 Инициализирует — : Handle(InHandle) , Path(InPath)
1424 Вызывает SetIsLoading(true)
1425 Вызывает SetIsPersistent(true)
```

<a id="sym-943195"></a>

## UE::DerivedData::FPakReaderArchive::GetArchiveName

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1428 · function

```
FString UE::DerivedData::FPakReaderArchive::GetArchiveName() const
```

Возвращает результат FString с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1428–1428

```
1428 Возвращает FString(Path)
```

<a id="sym-943196"></a>

## UE::DerivedData::FPakReaderArchive::TotalSize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1429 · function

```
int64 UE::DerivedData::FPakReaderArchive::TotalSize()
```

Возвращает результат Handle.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1429

```
1429 Возвращает Handle.Size()
```

<a id="sym-943197"></a>

## UE::DerivedData::FPakReaderArchive::Tell

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1430 · function

```
int64 UE::DerivedData::FPakReaderArchive::Tell()
```

AST · строки 1430–1430

```
1430 Вызывает unimplemented()
1430 Возвращает 0
```

<a id="sym-943198"></a>

## UE::DerivedData::FPakReaderArchive::Seek

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1431 · function

```
void UE::DerivedData::FPakReaderArchive::Seek(int64 InPos)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1431–1431

```
1431 Вызывает unimplemented()
```

<a id="sym-943199"></a>

## UE::DerivedData::FPakReaderArchive::Flush

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1432 · function

```
void UE::DerivedData::FPakReaderArchive::Flush()
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1432–1432

```
1432 Вызывает unimplemented()
```

<a id="sym-943200"></a>

## UE::DerivedData::FPakReaderArchive::Close

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1433 · function

```
bool UE::DerivedData::FPakReaderArchive::Close()
```

AST · строки 1433–1433

```
1433 Вызывает unimplemented()
1433 Возвращает false
```

<a id="sym-943201"></a>

## UE::DerivedData::FPakReaderArchive::Serialize

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1435 · function

```
void UE::DerivedData::FPakReaderArchive::Serialize(void * V,int64 Length)
```

AST · строки 1435–1441

```
1437 Если (!Handle.Read(static_cast<uint8*>(V), Length))
1439   Вызывает SetError()
```

<a id="sym-943202"></a>

## UE::DerivedData::FPakFileCacheStore::SaveFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1448 · function

```
bool UE::DerivedData::FPakFileCacheStore::SaveFile(const FStringView Path,const FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> WriteFunction)
```

AST с фрагментами · строки 1448–1472

```
1454 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
1455 Вызывает check(FileHandle)
1456 Если (const int64 Offset = FileHandle->Tell(); Offset >= 0)
1458   Объявляет — FPakWriterArchive Ar(*FileHandle, CachePath);
1459   Объявляет — THashingArchiveProxy<FCrcBuilder> HashAr(Ar);
1460   Вызывает WriteFunction(HashAr)
1461   Если (const int64 EndOffset = FileHandle->Tell(); EndOffset >= Offset && !Ar.IsError())
1463     Объявляет — FCacheValue& Item = CacheItems.Emplace(Path, FCacheValue(Offset, EndOffset - Offset, HashAr.GetHash()));
1464     Вызывает UE_LOG(LogDerivedDataCache, VeryVerbose, TEXT("%s: File %.*s from '%.*s' written with offset %" INT64_FMT ", size %" INT64_FMT", CRC 0x%08x."), *CachePath, Path.Len(), Path.GetData(), DebugName.Len(), DebugName.GetData(), Item.Offset, Item.Size, Item.Crc)
1467     Обновляет Stats.PhysicalWriteSize операцией += с uint64(Item.Size)
1468     Возвращает true
1471 Возвращает false
```

<a id="sym-943203"></a>

## UE::DerivedData::FPakFileCacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1474 · function

```
FSharedBuffer UE::DerivedData::FPakFileCacheStore::LoadFile(const FStringView Path,const FStringView DebugName,FRequestStats & Stats)
```

AST с фрагментами · строки 1474–1514

```
1476 Объявляет — FWriteScopeLock ScopeLock(SynchronizationObject);
1477 Если (const FCacheValue* Item = CacheItems.FindByHash(GetTypeHash(Path), Path))
1479   Вызывает check(FileHandle)
1480   Операция — ON_SCOPE_EXIT { if (bWriting) { FileHandle->SeekFromEnd(); } }
1487   Вызывает check(Item->Size)
1488   Если (FileHandle->Seek(Item->Offset))
1490     Объявляет — FPakReaderArchive Ar(*FileHandle, CachePath);
1491     Объявляет — THashingArchiveProxy<FCrcBuilder> HashAr(Ar);
1492     Объявляет — FUniqueBuffer MutableBuffer = FUniqueBuffer::Alloc(uint64(Item->Size));
1493     Вызывает HashAr.Serialize(MutableBuffer.GetData(), Item->Size)
1494     Если (Ar.IsError())
1496       Вызывает UE_LOG(LogDerivedDataCache, Display, TEXT("%s: File %.*s from '%.*s' failed to read %" INT64_FMT " bytes."), *CachePath, Path.Len(), Path.GetData(), DebugName.Len(), DebugName.GetData(), Item->Size)
1500     Иначе
1500       Если (const uint32 TestCrc = HashAr.GetHash(); TestCrc != Item->Crc)
1502         Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: File %.*ls from '%.*ls' is corrupted and has CRC 0x%08x when 0x%08x is expected.", *CachePath, Path.Len(), Path.GetData(), DebugName.Len(), DebugName.GetData(), TestCrc, Item->Crc)
1506       Иначе
1508         Обновляет Stats.PhysicalReadSize операцией += с uint64(Item->Size)
1509         Возвращает MutableBuffer.MoveToShared()
1513 Возвращает FSharedBuffer()
```

<a id="sym-943204"></a>

## UE::DerivedData::FPakFileCacheStore::OpenFile

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1516 · function

```
TUniquePtr<FArchive> UE::DerivedData::FPakFileCacheStore::OpenFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats)
```

AST с фрагментами · строки 1516–1533

```
1518 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
1519 Операция — ON_SCOPE_EXIT { Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime); }
1521 Объявляет — FReadScopeLock ScopeLock(SynchronizationObject);
1522 Объявляет — const FStringView PathView(Path);
1523 Если (const FCacheValue* Item = CacheItems.FindByHash(GetTypeHash(PathView), PathView))
1525   Вызывает check(Item->Size)
1526   Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileReader(*CachePath, FILEREAD_Silent | FILEREAD_AllowWrite)})
1528     Вызывает Ar->Seek(Item->Offset)
1529     Возвращает Ar
1532 Возвращает nullptr
```

<a id="sym-943205"></a>

## UE::DerivedData::FPakFileCacheStore::FileExists

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1535 · function

```
bool UE::DerivedData::FPakFileCacheStore::FileExists(const FStringView Path,FRequestStats & Stats)
```

AST · строки 1535–1540

```
1537 Объявляет — FReadScopeLock ScopeLock(SynchronizationObject);
1538 Объявляет — const uint32 PathHash = GetTypeHash(Path);
1539 Возвращает CacheItems.ContainsByHash(PathHash, Path)
```

<a id="sym-943206"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Put

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1547 · prototype

```
void UE::DerivedData::FCompressedPakFileCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943209)

<a id="sym-943207"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1552 · prototype

```
void UE::DerivedData::FCompressedPakFileCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943212)

<a id="sym-943208"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Compress

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1561 · prototype

```
FValue UE::DerivedData::FCompressedPakFileCacheStore::Compress(const FValue & Value)
```

[Разбор связанной реализации](symbols-0944.md#sym-943215)

<a id="sym-943209"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Put

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1564 · function

```
void UE::DerivedData::FCompressedPakFileCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 1564–1588

```
1569 Вызывает Owner.LaunchTask(TEXT("PakFileDDC_Put"), [this, &Owner, Requests = TArray<FCachePutRequest, TInlineAllocator<1>>(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { for (FCachePutRequest& Request : Requests) { FCacheRecordBuilder Builder(Request.Record.GetKey()); Builder.SetMeta(CopyTemp(Request.Record.GetMeta())); for (const FValueWithId& Value : Request.Record.GetValues()) { Builder.AddValue(Value.GetId(), Compress(Value)); } Request.Record = Builder.Build(); } Private::LaunchTaskInCacheThreadPool(Owner, [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { FPakFileCacheStore::Put(Requests, Owner, MoveTemp(OnComplete)); }); })
```

<a id="sym-943210"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Put::__anonc9c607720602

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1571 · function

```
UE::DerivedData::FCompressedPakFileCacheStore::Put::__anonc9c607720602()
```

Лямбда AST · строки 1571–1587

```
1570 Захват лямбды — [this, &Owner, Requests = TArray<FCachePutRequest, TInlineAllocator<1>>(Requests), OnComplete = MoveTemp(OnComplete)]
1572 Перебор — for (FCachePutRequest& Request : Requests)
1574   Объявляет — FCacheRecordBuilder Builder(Request.Record.GetKey());
1575   Вызывает Builder.SetMeta(CopyTemp(Request.Record.GetMeta()))
1576   Перебор — for (const FValueWithId& Value : Request.Record.GetValues())
1578     Вызывает Builder.AddValue(Value.GetId(), Compress(Value))
1580   Записывает в Request.Record значение Builder.Build()
1582 Вызывает Private::LaunchTaskInCacheThreadPool(Owner, [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { FPakFileCacheStore::Put(Requests, Owner, MoveTemp(OnComplete)); })
```

<a id="sym-943211"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Put::__anonc9c607720602::__anonc9c607720702

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1584 · function

```
UE::DerivedData::FCompressedPakFileCacheStore::Put::__anonc9c607720602::__anonc9c607720702()
```

Лямбда AST · строки 1584–1586

```
1583 Захват лямбды — [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]
1585 Вызывает FPakFileCacheStore::Put(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-943212"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1590 · function

```
void UE::DerivedData::FCompressedPakFileCacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 1590–1608

```
1595 Вызывает Owner.LaunchTask(TEXT("PakFileDDC_PutValue"), [this, &Owner, Requests = TArray<FCachePutValueRequest, TInlineAllocator<1>>(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { for (FCachePutValueRequest& Request : Requests) { Request.Value = Compress(Request.Value); } Private::LaunchTaskInCacheThreadPool(Owner, [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { FPakFileCacheStore::PutValue(Requests, Owner, MoveTemp(OnComplete)); }); })
```

<a id="sym-943213"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::PutValue::__anonc9c607720802

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1597 · function

```
UE::DerivedData::FCompressedPakFileCacheStore::PutValue::__anonc9c607720802()
```

Лямбда AST · строки 1597–1607

```
1596 Захват лямбды — [this, &Owner, Requests = TArray<FCachePutValueRequest, TInlineAllocator<1>>(Requests), OnComplete = MoveTemp(OnComplete)]
1598 Перебор — for (FCachePutValueRequest& Request : Requests)
1600   Записывает в Request.Value значение Compress(Request.Value)
1602 Вызывает Private::LaunchTaskInCacheThreadPool(Owner, [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]() mutable { FPakFileCacheStore::PutValue(Requests, Owner, MoveTemp(OnComplete)); })
```

<a id="sym-943214"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::PutValue::__anonc9c607720802::__anonc9c607720902

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1604 · function

```
UE::DerivedData::FCompressedPakFileCacheStore::PutValue::__anonc9c607720802::__anonc9c607720902()
```

Лямбда AST · строки 1604–1606

```
1603 Захват лямбды — [this, &Owner, Requests = MoveTemp(Requests), OnComplete = MoveTemp(OnComplete)]
1605 Вызывает FPakFileCacheStore::PutValue(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-943215"></a>

## UE::DerivedData::FCompressedPakFileCacheStore::Compress

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1610 · function

```
FValue UE::DerivedData::FCompressedPakFileCacheStore::Compress(const FValue & Value)
```

AST · строки 1610–1625

```
1612 Объявляет — uint64 BlockSize = 0;
1613 Объявляет — ECompressedBufferCompressor Compressor;
1614 Объявляет — ECompressedBufferCompressionLevel CompressionLevel;
1615 Если (!Value.HasData() || (Value.GetData().TryGetCompressParameters(Compressor, CompressionLevel, BlockSize) && Compressor == RequiredCompressor && CompressionLevel >= MinRequiredCompressionLevel))
1620   Возвращает Value
1622 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PakFileDDC_Compress)
1623 Объявляет — const FCompositeBuffer Data = Value.GetData().DecompressToComposite();
1624 Возвращает FValue(FCompressedBuffer::Compress(Data, RequiredCompressor, MinRequiredCompressionLevel, BlockSize))
```

<a id="sym-943216"></a>

## UE::DerivedData::CreatePakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1627 · function

```
IPakFileCacheStore * UE::DerivedData::CreatePakFileCacheStore(const TCHAR * Name,const TCHAR * CachePath,bool bWriting,bool bCompressed,ICacheStoreOwner & Owner)
```

AST · строки 1627–1630

```
1629 Возвращает bCompressed ? new FCompressedPakFileCacheStore(Name, CachePath, bWriting, &Owner) : new FPakFileCacheStore(Name, CachePath, bWriting, &Owner)
```

<a id="sym-943217"></a>

## UE::DerivedData::CreatePakFileCacheStore

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.cpp, строка 1632 · function

```
ILegacyCacheStore * UE::DerivedData::CreatePakFileCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 1632–1663

```
1634 Объявляет — FString NodeType;
1635 Вызывает FParse::Value(Config, TEXT("Type="), NodeType)
1636 Объявляет — const bool bWriting = (NodeType == TEXT("WritePak"));
1638 Объявляет — FString Filename;
1639 Если (!FParse::Value(Config, TEXT("Filename="), Filename))
1641   Вызывает UE_LOG(LogDerivedDataCache, Log, TEXT("%s: Pak cache Filename not found, will not use a pak cache."), Name)
1642   Возвращает nullptr
1645 Объявляет — bool bCompressed = false;
1646 Вызывает FParse::Bool(Config, TEXT("Compressed="), bCompressed)
1648 Если (bWriting)
1650   Объявляет — FGuid TempGuid = FGuid::NewGuid();
1651   Объявляет — FString WriteFilename = Filename + TEXT(".") + TempGuid.ToString();
1652   Возвращает CreatePakFileCacheStore(Name, *WriteFilename, /*bWriting*/ true, bCompressed, Owner)
1654 Иначе
1656   Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*Filename))
1658     Вызывает UE_LOG(LogDerivedDataCache, Log, TEXT("%s: Pak cache file %s not found, will not use a pak cache."), Name, *Filename)
1659     Возвращает nullptr
1661   Возвращает CreatePakFileCacheStore(Name, *Filename, /*bWriting*/ false, bCompressed, Owner)
```

<a id="sym-943218"></a>

## UE::DerivedData::IPakFileCacheStore::Close

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 14 · prototype

```
void UE::DerivedData::IPakFileCacheStore::Close()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943219"></a>

## UE::DerivedData::IPakFileCacheStore::IsWritable

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 15 · prototype

```
bool UE::DerivedData::IPakFileCacheStore::IsWritable() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943220"></a>

## UE::DerivedData::IPakFileCacheStore::SaveCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 16 · prototype

```
bool UE::DerivedData::IPakFileCacheStore::SaveCache()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943221"></a>

## UE::DerivedData::IPakFileCacheStore::LoadCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 17 · prototype

```
bool UE::DerivedData::IPakFileCacheStore::LoadCache(const TCHAR * InFilename)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943222"></a>

## UE::DerivedData::IPakFileCacheStore::MergeCache

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 18 · prototype

```
void UE::DerivedData::IPakFileCacheStore::MergeCache(IPakFileCacheStore * OtherPak)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943223"></a>

## UE::DerivedData::IPakFileCacheStore::GetFilename

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 19 · prototype

```
const FString & UE::DerivedData::IPakFileCacheStore::GetFilename() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943224"></a>

## UE::DerivedData::IPakFileCacheStore::SortAndCopy

Source/Developer/DerivedDataCache/Private/PakFileCacheStore.h, строка 21 · prototype

```
bool UE::DerivedData::IPakFileCacheStore::SortAndCopy(const FString & InputFilename,const FString & OutputFilename)
```

[Разбор связанной реализации](symbols-0944.md#sym-943161)

<a id="sym-943225"></a>

## UE::DerivedData::BuildPathForCachePackage

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 71 · prototype

```
void UE::DerivedData::BuildPathForCachePackage(const FCacheKey & CacheKey,FStringBuilderBase & Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942696)

<a id="sym-943226"></a>

## UE::DerivedData::BuildPathForCacheContent

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 72 · prototype

```
void UE::DerivedData::BuildPathForCacheContent(const FIoHash & RawHash,FStringBuilderBase & Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942697)

<a id="sym-943227"></a>

## UE::DerivedData::FStringAnsi::FStringAnsi

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 77 · function

```
UE::DerivedData::FStringAnsi::FStringAnsi()
```

Передаёт управление Inner.Add с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Inner.Add(0)
```

<a id="sym-943228"></a>

## UE::DerivedData::FStringAnsi::FStringAnsi

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 82 · function

```
UE::DerivedData::FStringAnsi::FStringAnsi(const ANSICHAR * Text)
```

AST · строки 82–85

```
84 Вызывает Inner.Append(Text, FCStringAnsi::Strlen(Text) + 1)
```

<a id="sym-943229"></a>

## UE::DerivedData::FStringAnsi::Append

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 87 · function

```
void UE::DerivedData::FStringAnsi::Append(ANSICHAR Character)
```

AST · строки 87–91

```
89 Записывает в Inner[Inner.Num() - 1] значение Character
90 Вызывает Inner.Add(0)
```

<a id="sym-943230"></a>

## UE::DerivedData::FStringAnsi::Append

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 93 · function

```
void UE::DerivedData::FStringAnsi::Append(const FStringAnsi & Other)
```

AST · строки 93–97

```
95 Вызывает Inner.RemoveAt(Inner.Num() - 1)
96 Вызывает Inner.Append(Other.Inner)
```

<a id="sym-943231"></a>

## UE::DerivedData::FStringAnsi::Append

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 99 · function

```
void UE::DerivedData::FStringAnsi::Append(const ANSICHAR * Text)
```

AST · строки 99–103

```
101 Вызывает Inner.RemoveAt(Inner.Num() - 1)
102 Вызывает Inner.Append(Text, FCStringAnsi::Strlen(Text) + 1)
```

<a id="sym-943232"></a>

## UE::DerivedData::FStringAnsi::Append

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 105 · function

```
void UE::DerivedData::FStringAnsi::Append(const ANSICHAR * Start,const ANSICHAR * End)
```

AST · строки 105–110

```
107 Вызывает Inner.RemoveAt(Inner.Num() - 1)
108 Вызывает Inner.Append(Start, UE_PTRDIFF_TO_INT32(End - Start))
109 Вызывает Inner.Add(0)
```

<a id="sym-943233"></a>

## UE::DerivedData::FStringAnsi::Printf

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 112 · function

```
FStringAnsi UE::DerivedData::FStringAnsi::Printf(const ANSICHAR * Format,...)
```

AST · строки 112–117

```
114 Объявляет — ANSICHAR Buffer[1024];
115 Вызывает GET_TYPED_VARARGS(ANSICHAR, Buffer, UE_ARRAY_COUNT(Buffer), UE_ARRAY_COUNT(Buffer) - 1, Format, Format)
116 Возвращает Buffer
```

<a id="sym-943234"></a>

## UE::DerivedData::FStringAnsi::ToWideString

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 119 · function

```
FString UE::DerivedData::FStringAnsi::ToWideString() const
```

AST · строки 119–122

```
121 Возвращает ANSI_TO_TCHAR(Inner.GetData())
```

<a id="sym-943235"></a>

## UE::DerivedData::FStringAnsi::operator *

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 124 · function

```
const ANSICHAR * UE::DerivedData::FStringAnsi::operator *() const
```

Возвращает результат Inner.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Inner.GetData()
```

<a id="sym-943236"></a>

## UE::DerivedData::FStringAnsi::Len

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 129 · function

```
int32 UE::DerivedData::FStringAnsi::Len() const
```

AST · строки 129–132

```
131 Возвращает Inner.Num() - 1
```

<a id="sym-943237"></a>

## UE::DerivedData::FSHA256::ToString

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 142 · function

```
FStringAnsi UE::DerivedData::FSHA256::ToString() const
```

AST · строки 142–150

```
144 Объявляет — ANSICHAR Buffer[65];
145 Цикл — for (int Idx = 0; Idx < 32; Idx++)
147   Вызывает FCStringAnsi::Sprintf(Buffer + (Idx * 2), "%02x", Digest[Idx])
149 Возвращает Buffer
```

<a id="sym-943238"></a>

## UE::DerivedData::Sha256

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 153 · function

```
FSHA256 UE::DerivedData::Sha256(const uint8 * Input,size_t InputLen)
```

AST · строки 153–158

```
155 Объявляет — FSHA256 Output;
156 Вызывает SHA256(Input, InputLen, Output.Digest)
157 Возвращает Output
```

<a id="sym-943239"></a>

## UE::DerivedData::HmacSha256

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 160 · function

```
FSHA256 UE::DerivedData::HmacSha256(const uint8 * Input,size_t InputLen,const uint8 * Key,size_t KeyLen)
```

AST · строки 160–166

```
162 Объявляет — FSHA256 Output;
163 Объявляет — unsigned int OutputLen = 0;
164 Вызывает HMAC(EVP_sha256(), Key, KeyLen, (const unsigned char*)Input, InputLen, Output.Digest, &OutputLen)
165 Возвращает Output
```

<a id="sym-943240"></a>

## UE::DerivedData::HmacSha256

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 168 · function

```
FSHA256 UE::DerivedData::HmacSha256(const FStringAnsi & Input,const uint8 * Key,size_t KeyLen)
```

AST · строки 168–171

```
170 Возвращает HmacSha256((const uint8*)*Input, (size_t)Input.Len(), Key, KeyLen)
```

<a id="sym-943241"></a>

## UE::DerivedData::HmacSha256

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 173 · function

```
FSHA256 UE::DerivedData::HmacSha256(const char * Input,const uint8 * Key,size_t KeyLen)
```

AST · строки 173–176

```
175 Возвращает HmacSha256((const uint8*)Input, (size_t)FCStringAnsi::Strlen(Input), Key, KeyLen)
```

<a id="sym-943242"></a>

## UE::DerivedData::IsSuccessfulHttpResponse

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 178 · function

```
bool UE::DerivedData::IsSuccessfulHttpResponse(long ResponseCode)
```

AST · строки 178–181

```
180 Возвращает (ResponseCode >= 200 && ResponseCode <= 299)
```

<a id="sym-943243"></a>

## UE::DerivedData::IRequestCallback::~IRequestCallback

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 185 · prototype

```
UE::DerivedData::IRequestCallback::~IRequestCallback()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943244"></a>

## UE::DerivedData::IRequestCallback::Update

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 186 · prototype

```
bool UE::DerivedData::IRequestCallback::Update(int NumBytes,int TotalBytes)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943245"></a>

## UE::DerivedData::FS3CacheStore::FS3CacheStore

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 204 · prototype

```
UE::DerivedData::FS3CacheStore::FS3CacheStore(const TCHAR * InName,const TCHAR * InRootManifestPath,const TCHAR * InBaseUrl,const TCHAR * InRegion,const TCHAR * InCanaryObjectKey,const TCHAR * InCachePath,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943290)

Комментарий исходника

```
Creates the cache store, checks health status and attempts to acquire an access token.

@param  InRootManifestPath   Local path to the JSON manifest in the workspace containing a list of files to download
@param  InBaseUrl            Base URL for the bucket, with trailing slash (eg. https://foo.s3.us-east-1.amazonaws.com/)
@param  InRegion	            Name of the AWS region (eg. us-east-1)
@param  InCanaryObjectKey    Key for a canary object used to test whether this backend is usable
@param  InCachePath          Path to cache the DDC files
```

<a id="sym-943246"></a>

## UE::DerivedData::FS3CacheStore::GetName

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 208 · function

```
const FString & UE::DerivedData::FS3CacheStore::GetName() const
```

Границы Ctags · строки 208–208

```
208 Возвращает BaseUrl
```

<a id="sym-943247"></a>

## UE::DerivedData::FS3CacheStore::IsUsable

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 214 · function

```
bool UE::DerivedData::FS3CacheStore::IsUsable() const
```

AST · строки 214–214

```
214 Возвращает bEnabled
```

<a id="sym-943248"></a>

## UE::DerivedData::FS3CacheStore::Put

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 218 · prototype

```
void UE::DerivedData::FS3CacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943317)

<a id="sym-943249"></a>

## UE::DerivedData::FS3CacheStore::Get

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 222 · prototype

```
void UE::DerivedData::FS3CacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943318)

<a id="sym-943250"></a>

## UE::DerivedData::FS3CacheStore::PutValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 226 · prototype

```
void UE::DerivedData::FS3CacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943319)

<a id="sym-943251"></a>

## UE::DerivedData::FS3CacheStore::GetValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 230 · prototype

```
void UE::DerivedData::FS3CacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943320)

<a id="sym-943252"></a>

## UE::DerivedData::FS3CacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 234 · prototype

```
void UE::DerivedData::FS3CacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943321)

<a id="sym-943253"></a>

## UE::DerivedData::FS3CacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 241 · prototype

```
void UE::DerivedData::FS3CacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0944.md#sym-943294)

<a id="sym-943254"></a>

## UE::DerivedData::FS3CacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 266 · prototype

```
FOptionalCacheRecord UE::DerivedData::FS3CacheStore::GetCacheRecordOnly(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943298)

<a id="sym-943255"></a>

## UE::DerivedData::FS3CacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 271 · prototype

```
FOptionalCacheRecord UE::DerivedData::FS3CacheStore::GetCacheRecord(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943300)

<a id="sym-943256"></a>

## UE::DerivedData::FS3CacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 278 · prototype

```
bool UE::DerivedData::FS3CacheStore::GetCacheValueOnly(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943301)

<a id="sym-943257"></a>

## UE::DerivedData::FS3CacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 279 · prototype

```
bool UE::DerivedData::FS3CacheStore::GetCacheValue(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943303)

<a id="sym-943258"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 281 · prototype

```
bool UE::DerivedData::FS3CacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943304)

<a id="sym-943259"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 282 · prototype

```
bool UE::DerivedData::FS3CacheStore::GetCacheContent(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943305)

<a id="sym-943260"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 290 · prototype

```
void UE::DerivedData::FS3CacheStore::GetCacheContent(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943307)

<a id="sym-943261"></a>

## UE::DerivedData::FS3CacheStore::BuildCachePackagePath

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 300 · prototype

```
void UE::DerivedData::FS3CacheStore::BuildCachePackagePath(const FCacheKey & CacheKey,FStringBuilderBase & Path) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943310)

<a id="sym-943262"></a>

## UE::DerivedData::FS3CacheStore::BuildCacheContentPath

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 301 · prototype

```
void UE::DerivedData::FS3CacheStore::BuildCacheContentPath(const FIoHash & RawHash,FStringBuilderBase & Path) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943311)

<a id="sym-943263"></a>

## UE::DerivedData::FS3CacheStore::LoadFileWithHash

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 303 · prototype

```
bool UE::DerivedData::FS3CacheStore::LoadFileWithHash(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> ReadFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-943264"></a>

## UE::DerivedData::FS3CacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 304 · prototype

```
bool UE::DerivedData::FS3CacheStore::LoadFile(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> ReadFunction) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1550](symbols-0944.md#sym-943312)

<a id="sym-943265"></a>

## UE::DerivedData::FS3CacheStore::OpenFile

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 305 · prototype

```
TUniquePtr<FArchive> UE::DerivedData::FS3CacheStore::OpenFile(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943315)

<a id="sym-943266"></a>

## UE::DerivedData::FS3CacheStore::FileExists

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 307 · prototype

```
bool UE::DerivedData::FS3CacheStore::FileExists(FStringBuilderBase & Path,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943316)

<a id="sym-943267"></a>

## UE::DerivedData::FS3CacheStore::DownloadManifest

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 309 · prototype

```
bool UE::DerivedData::FS3CacheStore::DownloadManifest(const FRootManifest & RootManifest,FFeedbackContext * Context)
```

[Разбор связанной реализации](symbols-0944.md#sym-943295)

<a id="sym-943268"></a>

## UE::DerivedData::FS3CacheStore::RemoveUnusedBundles

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 310 · prototype

```
void UE::DerivedData::FS3CacheStore::RemoveUnusedBundles()
```

[Разбор связанной реализации](symbols-0944.md#sym-943296)

<a id="sym-943269"></a>

## UE::DerivedData::FS3CacheStore::ReadBundle

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 311 · prototype

```
void UE::DerivedData::FS3CacheStore::ReadBundle(FBundle & Bundle)
```

[Разбор связанной реализации](symbols-0944.md#sym-943297)

<a id="sym-943270"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::FHttpRequest

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 325 · function

```
UE::DerivedData::FS3CacheStore::FHttpRequest::FHttpRequest(const ANSICHAR * InRegion,const ANSICHAR * InAccessKey,const ANSICHAR * InSecretKey)
```

AST · строки 325–331

```
326 Инициализирует — : Region(InRegion) , AccessKey(InAccessKey) , SecretKey(InSecretKey)
330 Записывает в Curl значение curl_easy_init()
```

<a id="sym-943271"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::~FHttpRequest

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 333 · function

```
UE::DerivedData::FS3CacheStore::FHttpRequest::~FHttpRequest()
```

Передаёт управление curl_easy_cleanup с аргументами Curl. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает curl_easy_cleanup(Curl)
```

<a id="sym-943272"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::PerformBlocking

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 345 · function

```
long UE::DerivedData::FS3CacheStore::FHttpRequest::PerformBlocking(const ANSICHAR * Url,IRequestCallback * Callback,TArray<uint8> & OutResponseBody,FOutputDevice * Log)
```

AST · строки 345–452

```
347 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(S3DDC_CurlPerform)
350 Объявляет — const ANSICHAR* ProtocolEnd = FCStringAnsi::Strchr(Url, ':');
351 Вызывает check(ProtocolEnd != nullptr && *(ProtocolEnd + 1) == '/' && *(ProtocolEnd + 2) == '/')
353 Объявляет — const ANSICHAR* UrlHost = ProtocolEnd + 3;
354 Объявляет — const ANSICHAR* UrlHostEnd = FCStringAnsi::Strchr(UrlHost, '/');
355 Вызывает check(UrlHostEnd != nullptr)
357 Объявляет — FStringAnsi Host;
358 Вызывает Host.Append(UrlHost, UrlHostEnd)
361 Объявляет — FDateTime Timestamp = FDateTime::UtcNow();
362 Объявляет — FStringAnsi TimeString = FStringAnsi::Printf("%04d%02d%02dT%02d%02d%02dZ", Timestamp.GetYear(), Timestamp.GetMonth(), Timestamp.GetDay(), Timestamp.GetHour(), Timestamp.GetMinute(), Timestamp.GetSecond());
365 Объявляет — FStringAnsi EmptyPayloadSha256 = Sha256(nullptr, 0).ToString();
368 Объявляет — curl_slist* CurlHeaders = nullptr;
369 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *FStringAnsi::Printf("Host: %s", *Host))
370 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *FStringAnsi::Printf("x-amz-content-sha256: %s", *EmptyPayloadSha256))
371 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *FStringAnsi::Printf("x-amz-date: %s", *TimeString))
372 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *GetAuthorizationHeader("GET", UrlHostEnd, "", CurlHeaders, *TimeString, *EmptyPayloadSha256))
375 Объявляет — FStringAnsi Domain;
376 Вызывает Domain.Append(Url, UrlHostEnd)
378 Объявляет — FCallbackData CallbackData(Domain, OutResponseBody);
381 Вызывает curl_easy_reset(Curl)
382 Вызывает curl_easy_setopt(Curl, CURLOPT_FOLLOWLOCATION, 1L)
383 Вызывает curl_easy_setopt(Curl, CURLOPT_NOSIGNAL, 1L)
384 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPGET, 1L)
385 Вызывает curl_easy_setopt(Curl, CURLOPT_URL, Url)
386 Вызывает curl_easy_setopt(Curl, CURLOPT_ACCEPT_ENCODING, "gzip")
387 Ветка препроцессора — #if S3DDC_HTTP_REQUEST_TIMOUT_ENABLED
388   Вызывает curl_easy_setopt(Curl, CURLOPT_CONNECTTIMEOUT, S3DDC_HTTP_REQUEST_TIMEOUT_SECONDS)
392 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPHEADER, CurlHeaders)
393 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, CurlHeaders)
396 Вызывает curl_easy_setopt(Curl, CURLOPT_NOPROGRESS, 0)
397 Вызывает curl_easy_setopt(Curl, CURLOPT_XFERINFODATA, Callback)
398 Вызывает curl_easy_setopt(Curl, CURLOPT_XFERINFOFUNCTION, &FHttpRequest::StaticStatusFn)
401 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, &CallbackData)
402 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERFUNCTION, &FHttpRequest::StaticWriteHeaderFn)
403 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEDATA, &CallbackData)
404 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEFUNCTION, StaticWriteBodyFn)
407 Вызывает curl_easy_setopt(Curl, CURLOPT_USE_SSL, CURLUSESSL_ALL)
408 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_VERIFYPEER, 1)
409 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_VERIFYHOST, 1)
410 Вызывает curl_easy_setopt(Curl, CURLOPT_SSLCERTTYPE, "PEM")
413 Вызывает curl_easy_setopt(Curl, CURLOPT_CAINFO, nullptr)
414 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_FUNCTION, *sslctx_function)
415 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_DATA, &CallbackData)
418 Объявляет — CURLcode CurlResult = curl_easy_perform(Curl);
421 Вызывает curl_slist_free_all(CurlHeaders)
422 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, nullptr)
425 Объявляет — long ResponseCode = 0;
426 Если (CurlResult == CURLE_OK)
428   Записывает в CurlResult значение curl_easy_getinfo(Curl, CURLINFO_RESPONSE_CODE, &ResponseCode)
430 Если (CurlResult != CURLE_OK)
432   Если (CurlResult != CURLE_ABORTED_BY_CALLBACK)
434     Вызывает Log->Logf(ELogVerbosity::Error, TEXT("Error while connecting to %s: %d (%s)"), ANSI_TO_TCHAR(Url), CurlResult, ANSI_TO_TCHAR(curl_easy_strerror(CurlResult)))
436   Возвращает 500
440 Если (!(ResponseCode >= 200 && ResponseCode <= 299))
442   Если (FAnsiStringView(Url).StartsWith("file://"))
444     Записывает в ResponseCode значение 200
446   Иначе
448     Вызывает Log->Logf(ELogVerbosity::Error, TEXT("Download failed for %s (response %d):\n%s\n%s"), ANSI_TO_TCHAR(Url), ResponseCode, *CallbackData.ResponseHeader.ToWideString(), ANSI_TO_TCHAR((const ANSICHAR*)OutResponseBody.GetData()))
451 Возвращает ResponseCode
```

<a id="sym-943273"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::FCallbackData::FCallbackData

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 461 · function

```
UE::DerivedData::FS3CacheStore::FHttpRequest::FCallbackData::FCallbackData(const FStringAnsi & InDomain,TArray<uint8> & InResponseBody)
```

AST · строки 461–465

```
462 Инициализирует — : Domain(InDomain) , ResponseBody(InResponseBody)
464 Пустое тело функции.
```

<a id="sym-943274"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::GetAuthorizationHeader

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 473 · function

```
FStringAnsi UE::DerivedData::FS3CacheStore::FHttpRequest::GetAuthorizationHeader(const ANSICHAR * Verb,const ANSICHAR * RelativeUrl,const ANSICHAR * QueryString,const curl_slist * Headers,const ANSICHAR * Timestamp,const ANSICHAR * Digest)
```

AST · строки 473–556

```
476 Объявляет — FStringAnsi CanonicalHeaders;
477 Цикл — for (const curl_slist* Header = Headers; Header != nullptr; Header = Header->next)
479   Объявляет — const ANSICHAR* Colon = FCStringAnsi::Strchr(Header->data, ':');
480   Если (Colon != nullptr)
482     Цикл — for (const ANSICHAR* Char = Header->data; Char != Colon; Char++)
484       Вызывает CanonicalHeaders.Append(FCharAnsi::ToLower(*Char))
486     Вызывает CanonicalHeaders.Append(':')
488     Объявляет — const ANSICHAR* Value = Colon + 1;
489     Цикл с условием — while (*Value == ' ')
491       Операция — Value++
493     Цикл — for (; *Value != 0; Value++)
495       Вызывает CanonicalHeaders.Append(*Value)
497     Вызывает CanonicalHeaders.Append('\n')
502 Объявляет — FStringAnsi SignedHeaders;
503 Цикл — for (const curl_slist* Header = Headers; Header != nullptr; Header = Header->next)
505   Объявляет — const ANSICHAR* Colon = FCStringAnsi::Strchr(Header->data, ':');
506   Если (Colon != nullptr)
508     Если (SignedHeaders.Len() > 0)
510       Вызывает SignedHeaders.Append(';')
512     Цикл — for (const ANSICHAR* Char = Header->data; Char != Colon; Char++)
514       Вызывает SignedHeaders.Append(FCharAnsi::ToLower(*Char))
520 Объявляет — FStringAnsi CanonicalRequest;
521 Вызывает CanonicalRequest.Append(Verb)
522 Вызывает CanonicalRequest.Append('\n')
523 Вызывает CanonicalRequest.Append(RelativeUrl)
524 Вызывает CanonicalRequest.Append('\n')
525 Вызывает CanonicalRequest.Append(QueryString)
526 Вызывает CanonicalRequest.Append('\n')
527 Вызывает CanonicalRequest.Append(CanonicalHeaders)
528 Вызывает CanonicalRequest.Append('\n')
529 Вызывает CanonicalRequest.Append(SignedHeaders)
530 Вызывает CanonicalRequest.Append('\n')
531 Вызывает CanonicalRequest.Append(Digest)
534 Объявляет — FStringAnsi DateString;
535 Цикл — for (int32 Idx = 0; Timestamp[Idx] != 0 && Timestamp[Idx] != 'T'; Idx++)
537   Вызывает DateString.Append(Timestamp[Idx])
541 Объявляет — FStringAnsi Key = FStringAnsi::Printf("AWS4%s", *SecretKey);
543 Объявляет — FSHA256 DateHash = HmacSha256(DateString, (const uint8*)*Key, Key.Len());
544 Объявляет — FSHA256 RegionHash = HmacSha256(Region, DateHash.Digest, sizeof(DateHash.Digest));
545 Объявляет — FSHA256 ServiceHash = HmacSha256("s3", RegionHash.Digest, sizeof(RegionHash.Digest));
546 Объявляет — FSHA256 SigningKeyHash = HmacSha256("aws4_request", ServiceHash.Digest, sizeof(ServiceHash.Digest));
549 Объявляет — FStringAnsi DateRequest = FStringAnsi::Printf("%s/%s/s3/aws4_request", *DateString, *Region);
550 Объявляет — FStringAnsi CanonicalRequestSha256 = Sha256((const uint8*)*CanonicalRequest, CanonicalRequest.Len()).ToString();
551 Объявляет — FStringAnsi StringToSign = FStringAnsi::Printf("AWS4-HMAC-SHA256\n%s\n%s\n%s", Timestamp, *DateRequest, *CanonicalRequestSha256);
552 Объявляет — FStringAnsi Signature = HmacSha256(*StringToSign, SigningKeyHash.Digest, sizeof(SigningKeyHash.Digest)).ToString();
555 Возвращает FStringAnsi::Printf("Authorization: AWS4-HMAC-SHA256 Credential=%s/%s, SignedHeaders=%s, Signature=%s", *AccessKey, *DateRequest, *SignedHeaders, *Signature)
```

<a id="sym-943275"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::GetResponseAsString

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 562 · function

```
FString UE::DerivedData::FS3CacheStore::FHttpRequest::GetResponseAsString(const TArray<uint8> & Buffer)
```

AST · строки 562–566

```
564 Объявляет — FUTF8ToTCHAR TCHARData(reinterpret_cast<const ANSICHAR*>(Buffer.GetData()), Buffer.Num());
565 Возвращает FString::ConstructFromPtrSize(TCHARData.Get(), TCHARData.Length())
```

<a id="sym-943276"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::StaticStatusFn

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 568 · function

```
int UE::DerivedData::FS3CacheStore::FHttpRequest::StaticStatusFn(void * Ptr,curl_off_t TotalDownloadSize,curl_off_t CurrentDownloadSize,curl_off_t TotalUploadSize,curl_off_t CurrentUploadSize)
```

AST · строки 568–576

```
570 Объявляет — IRequestCallback* Callback = (IRequestCallback*)Ptr;
571 Если (Callback != nullptr)
573   Возвращает Callback->Update(IntCastChecked<int>(CurrentDownloadSize), IntCastChecked<int>(TotalDownloadSize)) ? 0 : 1
575 Возвращает 0
```

<a id="sym-943277"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::StaticWriteHeaderFn

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 578 · function

```
size_t UE::DerivedData::FS3CacheStore::FHttpRequest::StaticWriteHeaderFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

AST · строки 578–588

```
580 Объявляет — const size_t WriteSize = SizeInBlocks * BlockSizeInBytes;
581 Если (WriteSize > 0)
583   Объявляет — FCallbackData* CallbackData = static_cast<FCallbackData*>(UserData);
584   Вызывает CallbackData->ResponseHeader.Append((const ANSICHAR*)Ptr, (const ANSICHAR*)Ptr + WriteSize)
585   Возвращает WriteSize
587 Возвращает 0
```

<a id="sym-943278"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::StaticWriteBodyFn

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 590 · function

```
size_t UE::DerivedData::FS3CacheStore::FHttpRequest::StaticWriteBodyFn(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

AST · строки 590–631

```
592 Объявляет — const size_t WriteSize = SizeInBlocks * BlockSizeInBytes;
593 Если (WriteSize > 0)
595   Объявляет — FCallbackData* CallbackData = static_cast<FCallbackData*>(UserData);
599   Если (CallbackData->ResponseBody.Num() == 0)
601     Объявляет — static const ANSICHAR Prefix[] = "Content-Length: ";
602     Объявляет — static const size_t PrefixLen = UE_ARRAY_COUNT(Prefix) - 1;
604     Цикл — for(const ANSICHAR* Header = *CallbackData->ResponseHeader;;Header++)
607       Если (FCStringAnsi::Strnicmp(Header, Prefix, PrefixLen) == 0)
609         Объявляет — size_t ContentLength = (size_t)atol(Header + PrefixLen);
610         Если (ContentLength > 0u && ContentLength < S3DDC_MAX_BUFFER_RESERVE)
612           Вызывает CallbackData->ResponseBody.Reserve(ContentLength)
614         Выходит из ближайшего цикла или switch — break;
618       Записывает в Header значение FCStringAnsi::Strchr(Header, '\n')
619       Если (Header == nullptr)
621         Выходит из ближайшего цикла или switch — break;
627   Вызывает CallbackData->ResponseBody.Append((const uint8*)Ptr, WriteSize)
628   Возвращает WriteSize
630 Возвращает 0
```

<a id="sym-943279"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::SslCertVerify

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 633 · function

```
int UE::DerivedData::FS3CacheStore::FHttpRequest::SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

AST · строки 633–653

```
635 Если (PreverifyOk == 1)
637   Объявляет — SSL* Handle = static_cast<SSL*>(X509_STORE_CTX_get_ex_data(Context, SSL_get_ex_data_X509_STORE_CTX_idx()));
638   Вызывает check(Handle)
640   Объявляет — SSL_CTX* SslContext = SSL_get_SSL_CTX(Handle);
641   Вызывает check(SslContext)
643   Объявляет — FCallbackData* CallbackData = reinterpret_cast<FCallbackData*>(SSL_CTX_get_app_data(SslContext));
644   Вызывает check(CallbackData)
646   Если (!FSslModule::Get().GetCertificateManager().VerifySslCertificates(Context, *CallbackData->Domain))
648     Записывает в PreverifyOk значение 0
652 Возвращает PreverifyOk
```

<a id="sym-943280"></a>

## UE::DerivedData::FS3CacheStore::FHttpRequest::sslctx_function

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 655 · function

```
CURLcode UE::DerivedData::FS3CacheStore::FHttpRequest::sslctx_function(CURL * curl,void * sslctx,void * parm)
```

AST · строки 655–666

```
657 Объявляет — SSL_CTX* Context = static_cast<SSL_CTX*>(sslctx);
658 Объявляет — const ISslCertificateManager& CertificateManager = FSslModule::Get().GetCertificateManager();
660 Вызывает CertificateManager.AddCertificatesToSslContext(Context)
661 Вызывает SSL_CTX_set_verify(Context, SSL_CTX_get_verify_mode(Context), SslCertVerify)
662 Вызывает SSL_CTX_set_app_data(Context, parm)
665 Возвращает CURLE_OK
```

<a id="sym-943281"></a>

## UE::DerivedData::FS3CacheStore::FRequestPool::FRequestPool

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 676 · function

```
UE::DerivedData::FS3CacheStore::FRequestPool::FRequestPool(const ANSICHAR * Region,const ANSICHAR * AccessKey,const ANSICHAR * SecretKey)
```

AST · строки 676–684

```
678 Вызывает Pool.SetNum(S3DDC_REQUEST_POOL_SIZE)
679 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
681   Записывает в Pool[i].Usage значение 0u
682   Записывает в Pool[i].Request значение new FHttpRequest(Region, AccessKey, SecretKey)
```

<a id="sym-943282"></a>

## UE::DerivedData::FS3CacheStore::FRequestPool::~FRequestPool

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 686 · function

```
UE::DerivedData::FS3CacheStore::FRequestPool::~FRequestPool()
```

AST · строки 686–694

```
688 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
691   Вызывает check(Pool[i].Usage.Load(EMemoryOrder::Relaxed) == 0u)
692   Операция — delete Pool[i].Request
```

<a id="sym-943283"></a>

## UE::DerivedData::FS3CacheStore::FRequestPool::Download

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 696 · function

```
long UE::DerivedData::FS3CacheStore::FRequestPool::Download(const TCHAR * Url,IRequestCallback * Callback,TArray<uint8> & OutData,FOutputDevice * Log)
```

AST · строки 696–702

```
698 Объявляет — FHttpRequest* Request = WaitForFreeRequest();
699 Объявляет — long ResponseCode = Request->PerformBlocking(TCHAR_TO_ANSI(Url), Callback, OutData, Log);
700 Вызывает ReleaseRequestToPool(Request)
701 Возвращает ResponseCode
```

<a id="sym-943284"></a>

## UE::DerivedData::FS3CacheStore::FRequestPool::WaitForFreeRequest

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 713 · function

```
FHttpRequest * UE::DerivedData::FS3CacheStore::FRequestPool::WaitForFreeRequest()
```

AST · строки 713–731

```
715 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(S3DDC_WaitForConnPool)
716 Цикл с условием — while (true)
718   Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
720     Если (!Pool[i].Usage.Load(EMemoryOrder::Relaxed))
722       Объявляет — uint8 Expected = 0u;
723       Если (Pool[i].Usage.CompareExchange(Expected, 1u))
725         Возвращает Pool[i].Request
729   Вызывает FPlatformProcess::Sleep(S3DDC_BACKEND_WAIT_INTERVAL)
```

<a id="sym-943285"></a>

## UE::DerivedData::FS3CacheStore::FRequestPool::ReleaseRequestToPool

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 733 · function

```
void UE::DerivedData::FS3CacheStore::FRequestPool::ReleaseRequestToPool(FHttpRequest * Request)
```

AST · строки 733–745

```
735 Цикл — for (uint8 i = 0; i < Pool.Num(); ++i)
737   Если (Pool[i].Request == Request)
739     Объявляет — uint8 Expected = 1u;
740     Вызывает Pool[i].Usage.CompareExchange(Expected, 0u)
741     Завершает вызов без значения
744 Вызывает check(false)
```

<a id="sym-943286"></a>

## UE::DerivedData::FS3CacheStore::FBundleDownload::FBundleDownload

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 786 · function

```
UE::DerivedData::FS3CacheStore::FBundleDownload::FBundleDownload(FCriticalSection & InCriticalSection,FBundle & InBundle,FString InBundleUrl,FRequestPool & InRequestPool,FFeedbackContext * InContext)
```

AST · строки 786–794

```
787 Инициализирует — : CriticalSection(InCriticalSection) , Bundle(InBundle) , BundleUrl(InBundleUrl) , RequestPool(InRequestPool) , Context(InContext) , DownloadedBytes(0)
793 Пустое тело функции.
```

<a id="sym-943287"></a>

## UE::DerivedData::FS3CacheStore::FBundleDownload::Execute

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 796 · function

```
void UE::DerivedData::FS3CacheStore::FBundleDownload::Execute()
```

AST · строки 796–838

```
798 Если (Context->ReceivedUserCancel())
800   Завершает вызов без значения
803 Вызывает Context->Logf(TEXT("Downloading %s (%d bytes)"), *BundleUrl, Bundle.CompressedLength)
805 Объявляет — TArray<uint8> CompressedData;
806 Вызывает CompressedData.Reserve(Bundle.CompressedLength)
808 Объявляет — long ResponseCode = RequestPool.Download(*BundleUrl, this, CompressedData, Context);
809 Если (!IsSuccessfulHttpResponse(ResponseCode))
811   Если (!Context->ReceivedUserCancel())
813     Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Unable to download bundle %s (%d)"), *BundleUrl, ResponseCode)
815   Завершает вызов без значения
818 Вызывает Context->Logf(TEXT("Decompressing %s (%d bytes)"), *BundleUrl, Bundle.UncompressedLength)
820 Объявляет — TArray<uint8> UncompressedData;
821 Вызывает UncompressedData.SetNum(Bundle.UncompressedLength)
823 Если (!FCompression::UncompressMemory(NAME_Gzip, UncompressedData.GetData(), Bundle.UncompressedLength, CompressedData.GetData(), CompressedData.Num()))
825   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Unable to decompress bundle %s"), *BundleUrl)
826   Завершает вызов без значения
829 Объявляет — FString TempFile = Bundle.LocalFile + TEXT(".incoming");
830 Если (!FFileHelper::SaveArrayToFile(UncompressedData, *TempFile))
832   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Unable to save bundle to %s"), *TempFile)
833   Завершает вызов без значения
836 Вызывает IFileManager::Get().Move(*Bundle.LocalFile, *TempFile)
837 Вызывает Context->Logf(TEXT("Finished downloading %s to %s"), *BundleUrl, *Bundle.LocalFile)
```

<a id="sym-943288"></a>

## UE::DerivedData::FS3CacheStore::FBundleDownload::Update

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 840 · function

```
bool UE::DerivedData::FS3CacheStore::FBundleDownload::Update(int NumBytes,int MaxBytes)
```

AST · строки 840–845

```
842 Объявляет — FScopeLock Lock(&CriticalSection);
843 Записывает в DownloadedBytes значение NumBytes
844 Возвращает !Context->ReceivedUserCancel()
```

<a id="sym-943289"></a>

## UE::DerivedData::FS3CacheStore::FRootManifest::Load

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 858 · function

```
bool UE::DerivedData::FS3CacheStore::FRootManifest::Load(const FString & InRootManifestPath)
```

AST · строки 858–902

```
861 Объявляет — FString RootManifestText;
862 Если (!FFileHelper::LoadFileToString(RootManifestText, *InRootManifestPath))
864   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Unable to read manifest from %ls", *InRootManifestPath)
865   Возвращает false
869 Объявляет — TSharedPtr<FJsonObject> RootManifestObject;
870 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(RootManifestText), RootManifestObject) || !RootManifestObject.IsValid())
872   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Unable to parse manifest from %ls", *InRootManifestPath)
873   Возвращает false
877 Если (!RootManifestObject->TryGetStringField(TEXT("AccessKey"), AccessKey))
879   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Root manifest %ls does not specify AccessKey", *InRootManifestPath)
880   Возвращает false
882 Если (!RootManifestObject->TryGetStringField(TEXT("SecretKey"), SecretKey))
884   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Root manifest %ls does not specify SecretKey", *InRootManifestPath)
885   Возвращает false
889 Объявляет — const TArray<TSharedPtr<FJsonValue>>* RootEntriesArray;
890 Если (!RootManifestObject->TryGetArrayField(TEXT("Entries"), RootEntriesArray))
892   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Root manifest from %ls is missing entries array", *InRootManifestPath)
893   Возвращает false
895 Перебор — for (const TSharedPtr<FJsonValue>& Value : *RootEntriesArray)
897   Объявляет — const TSharedPtr<FJsonObject>& LastRootManifestEntry = (*RootEntriesArray)[RootEntriesArray->Num() - 1]->AsObject();
898   Вызывает Keys.Add(LastRootManifestEntry->GetStringField(TEXT("Key")))
901 Возвращает true
```

<a id="sym-943290"></a>

## UE::DerivedData::FS3CacheStore::FS3CacheStore

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 909 · function

```
UE::DerivedData::FS3CacheStore::FS3CacheStore(const TCHAR * InName,const TCHAR * InRootManifestPath,const TCHAR * InBaseUrl,const TCHAR * InRegion,const TCHAR * InCanaryObjectKey,const TCHAR * InCachePath,ICacheStoreOwner & InOwner)
```

AST · строки 909–1033

```
910 Инициализирует — : RootManifestPath(InRootManifestPath) , BaseUrl(InBaseUrl) , Region(InRegion) , CanaryObjectKey(InCanaryObjectKey) , CacheDir(InCachePath) , StoreOwner(InOwner) , bEnabled(false)
918 Объявляет — FRootManifest RootManifest;
919 Если (RootManifest.Load(InRootManifestPath))
921   Вызывает RequestPool.Reset(new FRequestPool(TCHAR_TO_ANSI(InRegion), TCHAR_TO_ANSI(*RootManifest.AccessKey), TCHAR_TO_ANSI(*RootManifest.SecretKey)))
923   Объявляет — FString LocalManifestPath;
924   Если (RootManifest.Keys.Last().StartsWith(TEXT("file://")))
926     Записывает в LocalManifestPath значение FPaths::GetPath(RootManifest.Keys.Last())
930   Объявляет — bool bCanaryValid = true;
931   Если (LocalManifestPath.IsEmpty())
933     Если (GIsBuildMachine)
935       Вызывает UE_LOGF(LogDerivedDataCache, Log, "S3DerivedDataBackend: Disabling on build machine")
936       Записывает в bCanaryValid значение false
938     Иначе
938       Если (CanaryObjectKey.Len() > 0)
940         Объявляет — TArray<uint8> Data;
942         Объявляет — FStringOutputDevice DummyOutputDevice;
943         Если (!IsSuccessfulHttpResponse(RequestPool->Download(*(BaseUrl / CanaryObjectKey), nullptr, Data, &DummyOutputDevice)))
945           Вызывает UE_LOGF(LogDerivedDataCache, Log, "S3DerivedDataBackend: Unable to download canary file. Disabling.")
946           Записывает в bCanaryValid значение false
952   Объявляет — bool bSetting;
953   Если (GConfig->GetBool(TEXT("/Script/UnrealEd.EditorSettings"), TEXT("bEnableS3DDC"), bSetting, GEditorSettingsIni) && !bSetting)
955     Вызывает UE_LOGF(LogDerivedDataCache, Log, "S3DerivedDataBackend: Disabling due to config setting")
956     Записывает в bCanaryValid значение false
960   Если (bCanaryValid)
962     Вызывает UE_LOGF(LogDerivedDataCache, Log, "Using %ls S3 backend at %ls", *Region, *BaseUrl)
964     Объявляет — FFeedbackContext* Context = FDesktopPlatformModule::Get()->GetNativeFeedbackContext();
965     Вызывает Context->BeginSlowTask(NSLOCTEXT("S3DerivedDataBackend", "DownloadingDDCBundles", "Downloading DDC bundles..."), true, true)
967     Если (DownloadManifest(RootManifest, Context))
970       Перебор — for (FBundle& Bundle : Bundles)
972         Записывает в Bundle.LocalFile значение CacheDir / Bundle.Name
976       Вызывает RemoveUnusedBundles()
979       Объявляет — FCriticalSection CriticalSection;
982       Объявляет — TArray<TSharedPtr<FBundleDownload>> Downloads;
983       Перебор — for (FBundle& Bundle : Bundles)
985         Если (!FPaths::FileExists(Bundle.LocalFile))
987           Объявляет — FString BundleUrl = LocalManifestPath.IsEmpty() ? BaseUrl + Bundle.ObjectKey : LocalManifestPath / Bundle.Name + TEXT(".gz");
988           Объявляет — TSharedPtr<FBundleDownload> Download(new FBundleDownload(CriticalSection, Bundle, BundleUrl, *RequestPool.Get(), Context));
989           Записывает в Download->Event значение FFunctionGraphTask::CreateAndDispatchWhenReady([Download]() { Download->Execute(); }, TStatId())
990           Вызывает Downloads.Add(MoveTemp(Download))
995       Цикл — for (bool bComplete = false; !bComplete; )
997         Вызывает FPlatformProcess::Sleep(0.1f)
999         Объявляет — int64 NumBytes = 0;
1000         Объявляет — int64 MaxBytes = 0;
1001         Записывает в bComplete значение true
1003         Вызывает CriticalSection.Lock()
1004         Перебор — for (TSharedPtr<FBundleDownload>& Download : Downloads)
1006           Обновляет NumBytes операцией += с Download->DownloadedBytes
1007           Обновляет MaxBytes операцией += с Download->Bundle.CompressedLength
1008           Обновляет bComplete операцией &= с Download->Event->IsComplete()
1010         Вызывает CriticalSection.Unlock()
1012         Объявляет — int NumMB = (int)((NumBytes + (1024 * 1024) - 1) / (1024 * 1024));
1013         Объявляет — int MaxMB = (int)((MaxBytes + (1024 * 1024) - 1) / (1024 * 1024));
1014         Если (MaxBytes > 0)
1016           Объявляет — FText StatusText = FText::Format(NSLOCTEXT("S3DerivedDataBackend", "DownloadingDDCBundlesPct", "Downloading DDC bundles... ({0}Mb/{1}Mb)"), NumMB, MaxMB);
1017           Вызывает Context->StatusUpdate((int)((NumBytes * 1000) / MaxBytes), 1000, StatusText)
1022       Вызывает ParallelFor(Bundles.Num(), [this](int32 Index) { ReadBundle(Bundles[Index]); })
1023       Записывает в bEnabled значение true
1025       Объявляет — constexpr ECacheStoreFlags Flags = ECacheStoreFlags::Local | ECacheStoreFlags::Query | ECacheStoreFlags::StopStore;
1026       Вызывает StoreOwner.Add({InName}, this, Flags)
1027       Записывает в StoreStats значение StoreOwner.CreateStats(this, Flags, TEXTVIEW("S3"), InName, BaseUrl)
1030     Вызывает Context->EndSlowTask()
```

<a id="sym-943291"></a>

## UE::DerivedData::FS3CacheStore::FS3CacheStore::__anon9145fa9c0102

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 989 · function

```
UE::DerivedData::FS3CacheStore::FS3CacheStore::__anon9145fa9c0102()
```

Лямбда AST · строки 989–989

```
989 Захват лямбды — [Download]
989 Вызывает Download->Execute()
```

<a id="sym-943292"></a>

## UE::DerivedData::FS3CacheStore::FS3CacheStore::__anon9145fa9c0202

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1022 · function

```
UE::DerivedData::FS3CacheStore::FS3CacheStore::__anon9145fa9c0202(int32 Index)
```

Лямбда AST · строки 1022–1022

```
1022 Захват лямбды — [this]
1022 Вызывает ReadBundle(Bundles[Index])
```

<a id="sym-943293"></a>

## UE::DerivedData::FS3CacheStore::~FS3CacheStore

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1035 · function

```
UE::DerivedData::FS3CacheStore::~FS3CacheStore()
```

AST · строки 1035–1041

```
1037 Если (StoreStats)
1039   Вызывает StoreOwner.DestroyStats(StoreStats)
```

<a id="sym-943294"></a>

## UE::DerivedData::FS3CacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1043 · function

```
void UE::DerivedData::FS3CacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1046

```
1045 Вызывает checkNoEntry()
```

<a id="sym-943295"></a>

## UE::DerivedData::FS3CacheStore::DownloadManifest

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1048 · function

```
bool UE::DerivedData::FS3CacheStore::DownloadManifest(const FRootManifest & RootManifest,FFeedbackContext * Context)
```

AST · строки 1048–1121

```
1051 Если (RootManifest.Keys.Num() == 0)
1053   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Root manifest has empty entries array"))
1054   Возвращает false
1058 Объявляет — FString BundleManifestKey = RootManifest.Keys.Last();
1061 Объявляет — FString BundleManifestUrl = BundleManifestKey.StartsWith(TEXT("file://")) ? BundleManifestKey : BaseUrl + BundleManifestKey;
1062 Объявляет — TArray<uint8> BundleManifestData;
1063 Объявляет — long ResponseCode = RequestPool->Download(*BundleManifestUrl, nullptr, BundleManifestData, Context);
1064 Если (!IsSuccessfulHttpResponse(ResponseCode))
1066   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Unable to download bundle manifest from %s (%d)"), *BundleManifestKey, (int)ResponseCode)
1067   Возвращает false
1071 Вызывает BundleManifestData.Add(0)
1072 Объявляет — FString BundleManifestText = ANSI_TO_TCHAR((const ANSICHAR*)BundleManifestData.GetData());
1075 Объявляет — TSharedPtr<FJsonObject> BundleManifestObject;
1076 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(BundleManifestText), BundleManifestObject) || !BundleManifestObject.IsValid())
1078   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Unable to parse manifest from %s"), *BundleManifestKey)
1079   Возвращает false
1083 Объявляет — const TArray<TSharedPtr<FJsonValue>>* BundlesArray;
1084 Если (!BundleManifestObject->TryGetArrayField(TEXT("Entries"), BundlesArray))
1086   Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Manifest from %s is missing bundles array"), *BundleManifestKey)
1087   Возвращает false
1091 Перебор — for (const TSharedPtr<FJsonValue>& BundleValue : *BundlesArray)
1093   Объявляет — const FJsonObject& BundleObject = *BundleValue->AsObject();
1095   Объявляет — FBundle Bundle;
1096   Если (!BundleObject.TryGetStringField(TEXT("Name"), Bundle.Name))
1098     Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Manifest from %s is missing a bundle name"), *BundleManifestKey)
1099     Возвращает false
1101   Если (!BundleObject.TryGetStringField(TEXT("ObjectKey"), Bundle.ObjectKey))
1103     Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Manifest from %s is missing an bundle object key"), *BundleManifestKey)
1104     Возвращает false
1106   Если (!BundleObject.TryGetNumberField(TEXT("CompressedLength"), Bundle.CompressedLength))
1108     Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Manifest from %s is missing the compressed length"), *BundleManifestKey)
1109     Возвращает false
1111   Если (!BundleObject.TryGetNumberField(TEXT("UncompressedLength"), Bundle.UncompressedLength))
1113     Вызывает Context->Logf(ELogVerbosity::Warning, TEXT("Manifest from %s is missing the uncompressed length"), *BundleManifestKey)
1114     Возвращает false
1117   Вызывает Bundles.Add(MoveTemp(Bundle))
1120 Возвращает true
```

<a id="sym-943296"></a>

## UE::DerivedData::FS3CacheStore::RemoveUnusedBundles

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1123 · function

```
void UE::DerivedData::FS3CacheStore::RemoveUnusedBundles()
```

AST · строки 1123–1146

```
1125 Объявляет — IFileManager& FileManager = IFileManager::Get();
1128 Объявляет — TSet<FString> KeepFiles;
1129 Перебор — for (const FBundle& Bundle : Bundles)
1131   Вызывает KeepFiles.Add(Bundle.Name)
1135 Объявляет — TArray<FString> Files;
1136 Вызывает FileManager.FindFiles(Files, *CacheDir)
1139 Перебор — for (const FString& File : Files)
1141   Если (!KeepFiles.Contains(File))
1143     Вызывает FileManager.Delete(*(CacheDir / File))
```

<a id="sym-943297"></a>

## UE::DerivedData::FS3CacheStore::ReadBundle

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1148 · function

```
void UE::DerivedData::FS3CacheStore::ReadBundle(FBundle & Bundle)
```

AST · строки 1148–1198

```
1150 Объявляет — IFileManager& FileManager = IFileManager::Get();
1153 Объявляет — TUniquePtr<FArchive> Reader(FileManager.CreateFileReader(*Bundle.LocalFile));
1154 Если (!Reader.IsValid() || Reader->IsError())
1156   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Unable to open bundle %ls for reading. Ignoring.", *Bundle.LocalFile)
1157   Завершает вызов без значения
1160 Операция — struct FFileHeader { uint32 Signature; int32 NumRecords; }
1166 Объявляет — FFileHeader Header;
1167 Вызывает Reader->Serialize(&Header, sizeof(Header))
1169 Объявляет — const uint32 BundleSignature = (uint32)'D' | ((uint32)'D' << 8) | ((uint32)'B' << 16);
1170 Объявляет — const uint32 BundleSignatureV1 = BundleSignature | (1U << 24);
1171 Если (Header.Signature != BundleSignatureV1)
1173   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Unable to read bundle with signature %08x", Header.Signature)
1174   Завершает вызов без значения
1177 Операция — struct FFileRecord { FSHAHash Hash; uint32 Length; }
1183 Объявляет — TArray<FFileRecord> Records;
1184 Вызывает Records.SetNum(Header.NumRecords)
1185 Вызывает Reader->Serialize(Records.GetData(), Header.NumRecords * sizeof(FFileRecord))
1187 Вызывает Bundle.Entries.Reserve(Records.Num())
1189 Объявляет — int64 Offset = Reader->Tell();
1190 Перебор — for (const FFileRecord& Record : Records)
1192   Объявляет — FBundleEntry& Entry = Bundle.Entries.Add(Record.Hash);
1193   Записывает в Entry.Offset значение Offset
1194   Записывает в Entry.Length значение Record.Length
1195   Обновляет Offset операцией += с Record.Length
1196   Вызывает check(Offset <= Bundle.UncompressedLength)
```

<a id="sym-943298"></a>

## UE::DerivedData::FS3CacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1200 · function

```
FOptionalCacheRecord UE::DerivedData::FS3CacheStore::GetCacheRecordOnly(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

AST · строки 1200–1252

```
1206 Если (!IsUsable())
1208   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' because this cache store is not available", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1211   Возвращает FOptionalCacheRecord()
1215 Если (!EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::QueryLocal))
1217   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' due to cache policy", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1219   Возвращает FOptionalCacheRecord()
1222 Объявляет — TStringBuilder<256> Path;
1223 Вызывает BuildCachePackagePath(Key, Path)
1225 Объявляет — FOptionalCacheRecord Record;
1227 Объявляет — FCbPackage Package;
1228 Если (!LoadFileWithHash(Path, Name, Stats, [&Package](FArchive& Ar) { Package.TryLoad(Ar); }))
1230   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing package for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1232   Возвращает Record
1235 Если (ValidateCompactBinary(Package, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
1237   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1239   Возвращает Record
1242 Записывает в Record значение FCacheRecord::Load(Package)
1243 Если (Record.IsNull())
1245   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with record load failure for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1247   Возвращает Record
1251 Возвращает Record
```

<a id="sym-943299"></a>

## UE::DerivedData::FS3CacheStore::GetCacheRecordOnly::__anon9145fa9c0302

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1228 · function

```
UE::DerivedData::FS3CacheStore::GetCacheRecordOnly::__anon9145fa9c0302(FArchive& Ar)
```

Лямбда AST · строки 1228–1228

```
1228 Захват лямбды — [&Package]
1228 Вызывает Package.TryLoad(Ar)
```

<a id="sym-943300"></a>

## UE::DerivedData::FS3CacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1254 · function

```
FOptionalCacheRecord UE::DerivedData::FS3CacheStore::GetCacheRecord(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

AST · строки 1254–1300

```
1261 Объявляет — FOptionalCacheRecord Record = GetCacheRecordOnly(Name, Key, Policy, Stats);
1262 Если (Record.IsNull())
1264   Записывает в OutStatus значение EStatus::Error
1265   Возвращает Record
1268 Записывает в OutStatus значение EStatus::Ok
1270 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
1272 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
1273 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta))
1275   Вызывает RecordBuilder.SetMeta(FCbObject(Record.Get().GetMeta()))
1278 Перебор — for (const FValueWithId& Value : Record.Get().GetValues())
1280   Объявляет — const FValueId& Id = Value.GetId();
1281   Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Id);
1282   Объявляет — FValue Content;
1283   Если (GetCacheContent(Name, Key, Id, Value, ValuePolicy, Content, Stats))
1285     Вызывает RecordBuilder.AddValue(Id, MoveTemp(Content))
1287   Иначе
1287     Если (EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
1289       Записывает в OutStatus значение EStatus::Error
1290       Вызывает RecordBuilder.AddValue(Value)
1292     Иначе
1294       Записывает в OutStatus значение EStatus::Error
1295       Возвращает FOptionalCacheRecord()
1299 Возвращает RecordBuilder.Build()
```

<a id="sym-943301"></a>

## UE::DerivedData::FS3CacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1302 · function

```
bool UE::DerivedData::FS3CacheStore::GetCacheValueOnly(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 1302–1371

```
1309 Если (!IsUsable())
1311   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' because this cache store is not available", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1314   Возвращает false
1318 Если (!EnumHasAnyFlags(Policy, ECachePolicy::QueryLocal))
1320   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' due to cache policy", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1322   Возвращает false
1325 Объявляет — TStringBuilder<256> Path;
1326 Вызывает BuildCachePackagePath(Key, Path)
1328 Объявляет — FCbPackage Package;
1329 Если (!LoadFileWithHash(Path, Name, Stats, [&Package](FArchive& Ar) { Package.TryLoad(Ar); }))
1331   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing package for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1333   Возвращает false
1336 Если (ValidateCompactBinary(Package, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
1338   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1340   Возвращает false
1343 Объявляет — const FCbObjectView Object = Package.GetObject();
1344 Объявляет — const FIoHash RawHash = Object["RawHash"].AsHash();
1345 Объявляет — const uint64 RawSize = Object["RawSize"].AsUInt64(MAX_uint64);
1346 Если (RawHash.IsZero() || RawSize == MAX_uint64)
1348   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1350   Возвращает false
1353 Если (const FCbAttachment* const Attachment = Package.FindAttachment(RawHash))
1355   Объявляет — const FCompressedBuffer& Data = Attachment->AsCompressedBinary();
1356   Если (Data.GetRawHash() != RawHash || Data.GetRawSize() != RawSize)
1358     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value attachment for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1361     Возвращает false
1363   Записывает в OutValue значение FValue(Data)
1365 Иначе
1367   Записывает в OutValue значение FValue(RawHash, RawSize)
1370 Возвращает true
```

<a id="sym-943302"></a>

## UE::DerivedData::FS3CacheStore::GetCacheValueOnly::__anon9145fa9c0402

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1329 · function

```
UE::DerivedData::FS3CacheStore::GetCacheValueOnly::__anon9145fa9c0402(FArchive& Ar)
```

Лямбда AST · строки 1329–1329

```
1329 Захват лямбды — [&Package]
1329 Вызывает Package.TryLoad(Ar)
```

<a id="sym-943303"></a>

## UE::DerivedData::FS3CacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1373 · function

```
bool UE::DerivedData::FS3CacheStore::GetCacheValue(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 1373–1381

```
1380 Возвращает GetCacheValueOnly(Name, Key, Policy, OutValue, Stats) && GetCacheContent(Name, Key, {}, OutValue, Policy, OutValue, Stats)
```

<a id="sym-943304"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1383 · function

```
bool UE::DerivedData::FS3CacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats) const
```

AST · строки 1383–1388

```
1385 Объявляет — TStringBuilder<256> Path;
1386 Вызывает BuildCacheContentPath(RawHash, Path)
1387 Возвращает FileExists(Path, Stats)
```

<a id="sym-943305"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1390 · function

```
bool UE::DerivedData::FS3CacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

AST · строки 1390–1446

```
1399 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
1401   Записывает в OutValue значение Value.RemoveData()
1402   Возвращает true
1405 Если (Value.HasData())
1407   Записывает в OutValue значение ApplySkipPolicy(Value, Policy)
1408   Возвращает true
1411 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
1413 Объявляет — TStringBuilder<256> Path;
1414 Вызывает BuildCacheContentPath(RawHash, Path)
1415 Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
1417   Если (FileExists(Path, Stats))
1419     Записывает в OutValue значение Value
1420     Возвращает true
1423 Иначе
1425   Объявляет — FCompressedBuffer CompressedBuffer;
1426   Если (LoadFileWithHash(Path, Name, Stats, [&CompressedBuffer](FArchive& Ar) { CompressedBuffer = FCompressedBuffer::Load(Ar); }))
1428     Если (CompressedBuffer.GetRawHash() == RawHash)
1430       Записывает в OutValue значение FValue(MoveTemp(CompressedBuffer))
1431       Возвращает true
1433     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1437     Возвращает false
1441 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1445 Возвращает false
```

<a id="sym-943306"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent::__anon9145fa9c0502

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1426 · function

```
UE::DerivedData::FS3CacheStore::GetCacheContent::__anon9145fa9c0502(FArchive& Ar)
```

Лямбда AST · строки 1426–1426

```
1426 Захват лямбды — [&CompressedBuffer]
1426 Записывает в CompressedBuffer значение FCompressedBuffer::Load(Ar)
```

<a id="sym-943307"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1448 · function

```
void UE::DerivedData::FS3CacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats) const
```

AST · строки 1448–1532

```
1458 Операция — class FStatsArchive final : TUniquePtr<FArchive>, public FArchiveProxy { public: FStatsArchive(FArchive& InArchive, FRequestStats& InStats) : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats) { } void Serialize(void* V, int64 Length) final { Stats.PhysicalReadSize += uint64(Length); FArchiveProxy::Serialize(V, Length); } private: FRequestStats& Stats; }
1478 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
1480   Завершает вызов без значения
1483 Если (Value.HasData())
1485   Если (!EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
1487     Вызывает Reader.SetSource(Value.GetData())
1489   Вызывает OutArchive.Reset()
1490   Завершает вызов без значения
1493 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
1495 Объявляет — TStringBuilder<256> Path;
1496 Вызывает BuildCacheContentPath(RawHash, Path)
1497 Если (EnumHasAllFlags(Policy, ECachePolicy::SkipData))
1499   Если (FileExists(Path, Stats))
1501     Завершает вызов без значения
1504 Иначе
1506   Записывает в OutArchive значение OpenFile(Path, Name, Stats)
1507   Если (OutArchive)
1509     Вызывает OutArchive.Reset(new FStatsArchive(*OutArchive.Release(), Stats))
1510     Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Opened %ls from '%.*ls'", *GetName(), *Path, Name.Len(), Name.GetData())
1513     Вызывает Reader.SetSource(*OutArchive)
1514     Если (Reader.GetRawHash() == RawHash)
1516       Завершает вызов без значения
1518     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1522     Вызывает Reader.ResetSource()
1523     Вызывает OutArchive.Reset()
1524     Завершает вызов без значения
1528 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
```

<a id="sym-943308"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent::FStatsArchive::FStatsArchive

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1461 · function

```
UE::DerivedData::FS3CacheStore::GetCacheContent::FStatsArchive::FStatsArchive(FArchive & InArchive,FRequestStats & InStats)
```

AST · строки 1461–1466

```
1462 Инициализирует — : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats)
1465 Пустое тело функции.
```

<a id="sym-943309"></a>

## UE::DerivedData::FS3CacheStore::GetCacheContent::FStatsArchive::Serialize

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1468 · function

```
void UE::DerivedData::FS3CacheStore::GetCacheContent::FStatsArchive::Serialize(void * V,int64 Length)
```

AST · строки 1468–1472

```
1470 Обновляет Stats.PhysicalReadSize операцией += с uint64(Length)
1471 Вызывает FArchiveProxy::Serialize(V, Length)
```

<a id="sym-943310"></a>

## UE::DerivedData::FS3CacheStore::BuildCachePackagePath

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1534 · function

```
void UE::DerivedData::FS3CacheStore::BuildCachePackagePath(const FCacheKey & CacheKey,FStringBuilderBase & Path) const
```

Передаёт управление BuildPathForCachePackage с аргументами CacheKey, Path. Сам вызов записан как отдельная инструкция.

AST · строки 1534–1537

```
1536 Вызывает BuildPathForCachePackage(CacheKey, Path)
```

<a id="sym-943311"></a>

## UE::DerivedData::FS3CacheStore::BuildCacheContentPath

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1539 · function

```
void UE::DerivedData::FS3CacheStore::BuildCacheContentPath(const FIoHash & RawHash,FStringBuilderBase & Path) const
```

Передаёт управление BuildPathForCacheContent с аргументами RawHash, Path. Сам вызов записан как отдельная инструкция.

AST · строки 1539–1542

```
1541 Вызывает BuildPathForCacheContent(RawHash, Path)
```

<a id="sym-943312"></a>

## UE::DerivedData::FS3CacheStore::LoadFileWithHash

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1544 · function

```
bool UE::DerivedData::FS3CacheStore::LoadFileWithHash(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive & Ar)> ReadFunction) const
```

AST · строки 1544–1567

```
1550 Возвращает LoadFile(Path, DebugName, Stats, [this, &Path, &DebugName, &ReadFunction](FArchive& Ar) { THashingArchiveProxy<FBlake3> HashAr(Ar); ReadFunction(HashAr); const FBlake3Hash Hash = HashAr.GetHash(); FBlake3Hash SavedHash; Ar << SavedHash; if (Hash != SavedHash && !Ar.IsError()) { Ar.SetError(); UE_LOGF(LogDerivedDataCache, Display, "%ls: File %ls from '%.*ls' is corrupted and has hash %ls when %ls is expected.", *GetName(), *Path, DebugName.Len(), DebugName.GetData(), *WriteToString<80>(Hash), *WriteToString<80>(SavedHash)); } })
```

<a id="sym-943313"></a>

## UE::DerivedData::FS3CacheStore::LoadFileWithHash::__anon9145fa9c0602

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1551 · function

```
UE::DerivedData::FS3CacheStore::LoadFileWithHash::__anon9145fa9c0602(FArchive& Ar)
```

Лямбда AST · строки 1551–1566

```
1550 Захват лямбды — [this, &Path, &DebugName, &ReadFunction]
1552 Объявляет — THashingArchiveProxy<FBlake3> HashAr(Ar);
1553 Вызывает ReadFunction(HashAr)
1554 Объявляет — const FBlake3Hash Hash = HashAr.GetHash();
1555 Объявляет — FBlake3Hash SavedHash;
1556 Операция — Ar << SavedHash
1558 Если (Hash != SavedHash && !Ar.IsError())
1560   Вызывает Ar.SetError()
1561   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: File %ls from '%.*ls' is corrupted and has hash %ls when %ls is expected.", *GetName(), *Path, DebugName.Len(), DebugName.GetData(), *WriteToString<80>(Hash), *WriteToString<80>(SavedHash))
```

<a id="sym-943314"></a>

## UE::DerivedData::FS3CacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1569 · function

```
bool UE::DerivedData::FS3CacheStore::LoadFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive & Ar)> ReadFunction) const
```

AST с фрагментами · строки 1569–1609

```
1575 Вызывает check(IsUsable())
1576 Объявляет — const double StartTime = FPlatformTime::Seconds();
1578 Объявляет — int64 ReadSize = 0;
1579 Объявляет — bool bError = false;
1581 Если (TUniquePtr<FArchive> Ar = OpenFile(Path, DebugName, Stats))
1583   Объявляет — int64 ReadStart = Ar->Tell();
1584   Вызывает ReadFunction(*Ar)
1585   Записывает в ReadSize значение Ar->Tell() - ReadStart
1586   Записывает в bError значение !Ar->Close()
1588   Если (bError)
1590     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Failed to load file %ls from '%.*ls'.", *GetName(), *Path, DebugName.Len(), DebugName.GetData())
1596 Объявляет — const double ReadDuration = FPlatformTime::Seconds() - StartTime;
1597 Объявляет — const double ReadSpeed = ReadDuration > 0.001 ? ((double)ReadSize / ReadDuration) / (1024.0 * 1024.0) : 0.0;
1599 Вызывает UE_LOG(LogDerivedDataCache, VeryVerbose, TEXT("%s: Loaded %s from '%.*s' (%" INT64_FMT " bytes, %.02f secs, %.2f MiB/s)"), *GetName(), *Path, DebugName.Len(), DebugName.GetData(), ReadSize, ReadDuration, ReadSpeed)
1603 Если (ReadSize > 0)
1605   Обновляет Stats.PhysicalReadSize операцией += с uint64(ReadSize)
1608 Возвращает !bError && ReadSize > 0
```

<a id="sym-943315"></a>

## UE::DerivedData::FS3CacheStore::OpenFile

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1611 · function

```
TUniquePtr<FArchive> UE::DerivedData::FS3CacheStore::OpenFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats) const
```

AST с фрагментами · строки 1611–1637

```
1613 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
1614 Операция — ON_SCOPE_EXIT { Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime); }
1616 Объявляет — FSHAHash Hash;
1618 Объявляет — TAnsiStringBuilder<256> AnsiString;
1619 Вызывает Algo::Transform(Path, AnsiString, FChar::ToUpper)
1620 Вызывает FSHA1::HashBuffer(AnsiString.GetData(), AnsiString.Len(), Hash.Hash)
1622 Перебор — for (const FBundle& Bundle : Bundles)
1624   Объявляет — const FBundleEntry* Entry = Bundle.Entries.Find(Hash);
1625   Если (Entry != nullptr)
1627     Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Bundle.LocalFile));
1628     Если (Reader.IsValid() && !Reader->IsError())
1630       Вызывает Reader->Seek(Entry->Offset)
1631       Возвращает Reader
1636 Возвращает nullptr
```

<a id="sym-943316"></a>

## UE::DerivedData::FS3CacheStore::FileExists

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1639 · function

```
bool UE::DerivedData::FS3CacheStore::FileExists(FStringBuilderBase & Path,FRequestStats & Stats) const
```

AST с фрагментами · строки 1639–1660

```
1641 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
1642 Операция — ON_SCOPE_EXIT { Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime); }
1644 Объявляет — FSHAHash Hash;
1646 Объявляет — TAnsiStringBuilder<256> AnsiString;
1647 Вызывает Algo::Transform(Path, AnsiString, FChar::ToUpper)
1648 Вызывает FSHA1::HashBuffer(AnsiString.GetData(), AnsiString.Len(), Hash.Hash)
1650 Перебор — for (const FBundle& Bundle : Bundles)
1652   Объявляет — const FBundleEntry* Entry = Bundle.Entries.Find(Hash);
1653   Если (Entry != nullptr)
1655     Возвращает IFileManager::Get().FileExists(*Bundle.LocalFile)
1659 Возвращает false
```

<a id="sym-943317"></a>

## UE::DerivedData::FS3CacheStore::Put

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1662 · function

```
void UE::DerivedData::FS3CacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

Передаёт управление CompleteWithStatus с аргументами Requests, OnComplete, EStatus::Error. Сам вызов записан как отдельная инструкция.

AST · строки 1662–1668

```
1667 Вызывает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
```

<a id="sym-943318"></a>

## UE::DerivedData::FS3CacheStore::Get

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1670 · function

```
void UE::DerivedData::FS3CacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 1670–1704

```
1675 Перебор — for (const FCacheGetRequest& Request : Requests)
1677   Объявляет — EStatus Status = EStatus::Error;
1678   Объявляет — FOptionalCacheRecord Record;
1679   Объявляет — FRequestStats RequestStats;
1680   Записывает в RequestStats.Name значение Request.Name
1681   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1682   Записывает в RequestStats.Type значение ERequestType::Record
1683   Записывает в RequestStats.Op значение ERequestOp::Get
1685   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(S3DDC_Get)
1686   Вызывает TRACE_COUNTER_INCREMENT(S3DDC_Get)
1687   Объявляет — FRequestTimer RequestTimer(RequestStats);
1688   Если ((Record = GetCacheRecord(Request.Name, Request.Key, Request.Policy, Status, RequestStats)))
1690     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *GetName(), *WriteToString<96>(Request.Key), *Request.Name)
1692     Вызывает TRACE_COUNTER_INCREMENT(S3DDC_GetHit)
1694   Иначе
1696     Записывает в Record значение FCacheRecord(Request.Key)
1699   Вызывает RequestStats.AddLogicalRead(Record.Get())
1700   Записывает в RequestStats.Status значение Status
1701   Вызывает StoreStats->AddRequest(RequestStats)
1702   Вызывает OnComplete({Request.Name, MoveTemp(Record).Get(), Request.UserData, Status})
```

<a id="sym-943319"></a>

## UE::DerivedData::FS3CacheStore::PutValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1706 · function

```
void UE::DerivedData::FS3CacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

Передаёт управление CompleteWithStatus с аргументами Requests, OnComplete, EStatus::Error. Сам вызов записан как отдельная инструкция.

AST · строки 1706–1712

```
1711 Вызывает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
```

<a id="sym-943320"></a>

## UE::DerivedData::FS3CacheStore::GetValue

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1714 · function

```
void UE::DerivedData::FS3CacheStore::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 1714–1745

```
1719 Перебор — for (const FCacheGetValueRequest& Request : Requests)
1721   Объявляет — bool bOk;
1722   Объявляет — FValue Value;
1723   Объявляет — FRequestStats RequestStats;
1724   Записывает в RequestStats.Name значение Request.Name
1725   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1726   Записывает в RequestStats.Type значение ERequestType::Value
1727   Записывает в RequestStats.Op значение ERequestOp::Get
1729   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(S3DDC_GetValue)
1730   Вызывает TRACE_COUNTER_INCREMENT(S3DDC_Get)
1731   Объявляет — FRequestTimer RequestTimer(RequestStats);
1732   Записывает в bOk значение GetCacheValue(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
1733   Если (bOk)
1735     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *GetName(), *WriteToString<96>(Request.Key), *Request.Name)
1737     Вызывает TRACE_COUNTER_INCREMENT(S3DDC_GetHit)
1740   Вызывает RequestStats.AddLogicalRead(Value)
1741   Записывает в RequestStats.Status значение bOk ? EStatus::Ok : EStatus::Error
1742   Вызывает StoreStats->AddRequest(RequestStats)
1743   Вызывает OnComplete({Request.Name, Request.Key, Value, Request.UserData, bOk ? EStatus::Ok : EStatus::Error})
```

<a id="sym-943321"></a>

## UE::DerivedData::FS3CacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1747 · function

```
void UE::DerivedData::FS3CacheStore::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 1747–1840

```
1752 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<16>> SortedRequests(Requests);
1753 Вызывает SortedRequests.StableSort(TChunkLess())
1755 Объявляет — bool bHasValue = false;
1756 Объявляет — FValue Value;
1757 Объявляет — FValueId ValueId;
1758 Объявляет — FCacheKey ValueKey;
1759 Объявляет — TUniquePtr<FArchive> ValueAr;
1760 Объявляет — FCompressedBufferReader ValueReader;
1761 Объявляет — FOptionalCacheRecord Record;
1762 Перебор — for (const FCacheGetChunkRequest& Request : SortedRequests)
1764   Объявляет — EStatus Status = EStatus::Error;
1765   Объявляет — FSharedBuffer Buffer;
1766   Объявляет — uint64 RawSize = 0;
1767   Объявляет — FRequestStats RequestStats;
1768   Записывает в RequestStats.Name значение Request.Name
1769   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1770   Записывает в RequestStats.Type значение Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record
1771   Записывает в RequestStats.Op значение ERequestOp::GetChunk
1773   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(S3DDC_GetChunks)
1774   Вызывает TRACE_COUNTER_INCREMENT(S3DDC_Get)
1775   Объявляет — const bool bExistsOnly = EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
1776   Объявляет — FRequestTimer RequestTimer(RequestStats);
1777   Если (!(bHasValue && ValueKey == Request.Key && ValueId == Request.Id) || ValueReader.HasSource() < !bExistsOnly)
1779     Вызывает ValueReader.ResetSource()
1780     Вызывает ValueAr.Reset()
1781     Записывает в ValueKey значение {}
1782     Вызывает ValueId.Reset()
1783     Вызывает Value.Reset()
1784     Записывает в bHasValue значение false
1785     Если (Request.Id.IsValid())
1787       Если (!(Record && Record.Get().GetKey() == Request.Key))
1789         Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::None);
1790         Вызывает PolicyBuilder.AddValuePolicy(Request.Id, Request.Policy)
1791         Вызывает Record.Reset()
1792         Записывает в Record значение GetCacheRecordOnly(Request.Name, Request.Key, PolicyBuilder.Build(), RequestStats)
1794       Если (Record)
1796         Если (const FValueWithId& ValueWithId = Record.Get().GetValue(Request.Id))
1798           Записывает в bHasValue значение true
1799           Записывает в Value значение ValueWithId
1800           Записывает в ValueId значение Request.Id
1801           Записывает в ValueKey значение Request.Key
1802           Вызывает GetCacheContent(Request.Name, Request.Key, ValueId, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
1806     Иначе
1808       Записывает в ValueKey значение Request.Key
1809       Записывает в bHasValue значение GetCacheValueOnly(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
1810       Если (bHasValue)
1812         Вызывает GetCacheContent(Request.Name, Request.Key, Request.Id, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
1816   Если (bHasValue)
1818     Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
1819     Записывает в RawSize значение FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize)
1820     Вызывает TRACE_COUNTER_INCREMENT(S3DDC_GetHit)
1821     Если (!bExistsOnly)
1823       Записывает в Buffer значение ValueReader.Decompress(RawOffset, RawSize)
1824       Обновляет RequestStats.LogicalReadSize операцией += с Buffer.GetSize()
1826     Объявляет — const bool bRawHashMatches = Request.RawHash.IsZero() || Request.RawHash == Value.GetRawHash();
1827     Записывает в Status значение bRawHashMatches && (bExistsOnly || Buffer.GetSize() == RawSize) ? EStatus::Ok : EStatus::Error
1828     Вызывает UE_CLOGFMT(!bRawHashMatches, LogDerivedDataCache, Verbose, "{Cache}: Cache miss with mismatched value {Id} received hash {ReceivedHash} when expected hash {RawHash} for {Key} from '{Name}'", *GetName(), Request.Id, Value.GetRawHash(), Request.RawHash, Request.Key, Request.Name)
1833   Записывает в RequestStats.Status значение Status
1834   Вызывает StoreStats->AddRequest(RequestStats)
1835   Вызывает UE_CLOGF(Status == EStatus::Ok, LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *GetName(), *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
1837   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, Value.GetRawHash(), MoveTemp(Buffer), Request.UserData, Status})
```

<a id="sym-943322"></a>

## UE::DerivedData::CreateS3CacheStore

Source/Developer/DerivedDataCache/Private/S3CacheStore.cpp, строка 1849 · function

```
ILegacyCacheStore * UE::DerivedData::CreateS3CacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 1849–1910

```
1851 Ветка препроцессора — #if WITH_S3_DDC_BACKEND
1852   Объявляет — FString ManifestPath;
1853   Если (!FParse::Value(Config, TEXT("Manifest="), ManifestPath))
1855     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Missing required parameter 'Manifest'", Name)
1856     Возвращает nullptr
1859   Объявляет — FString BaseUrl;
1860   Если (!FParse::Value(Config, TEXT("BaseUrl="), BaseUrl))
1862     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Missing required parameter 'BaseUrl'", Name)
1863     Возвращает nullptr
1866   Объявляет — FString Region;
1867   Если (!FParse::Value(Config, TEXT("Region="), Region))
1869     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls: Missing required parameter 'Region'", Name)
1870     Возвращает nullptr
1873   Объявляет — FString CanaryObjectKey;
1874   Вызывает FParse::Value(Config, TEXT("Canary="), CanaryObjectKey)
1876   Объявляет — FString CachePath = FPaths::ProjectSavedDir() / TEXT("S3DDC");
1878   Объявляет — FString Key;
1879   Если (FParse::Value(Config, TEXT("EnvPathOverride="), Key))
1881     Если (FString Value = FPlatformMisc::GetEnvironmentVariable(*Key); !Value.IsEmpty())
1883       Записывает в CachePath значение MoveTemp(Value)
1884       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found environment variable %ls=%ls", Name, *Key, *CachePath)
1886     Если (FString Value; FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), *Key, Value) && !Value.IsEmpty())
1888       Записывает в CachePath значение MoveTemp(Value)
1889       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found registry key GlobalDataCachePath %ls=%ls", Name, *Key, *CachePath)
1893   Если (CachePath == TEXTVIEW("None"))
1895     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because the path is configured to 'None'", Name)
1896     Возвращает nullptr
1899   Объявляет — TUniquePtr<FS3CacheStore> Store(new FS3CacheStore(Name, *ManifestPath, *BaseUrl, *Region, *CanaryObjectKey, *CachePath, Owner));
1900   Если (!Store->IsUsable())
1902     Возвращает nullptr
1905   Возвращает Store.Release()
1906   Ветка препроцессора — #else
1907     Вызывает UE_LOGF(LogDerivedDataCache, Log, "S3 backend is not supported on the current platform.")
1908     Возвращает nullptr
```

<a id="sym-943323"></a>

## FCacheStoreTest::RunTest

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 21 · function

```
bool FCacheStoreTest::RunTest(const FString & Parameters)
```

AST · строки 21–408

```
23 Объявляет — using namespace UE;
24 Объявляет — using namespace UE::DerivedData;
25 Объявляет — ICache& Cache = GetCache();
26 Объявляет — FStringView TestVersion = TEXTVIEW("D6B05C93623D46D891D354BB22FCB584");
28 Объявляет — FRequestOwner Owner(EPriority::Blocking);
29 Объявляет — FCacheBucket DDCTestBucket(TEXT("DDCTest"));
30 Объявляет — static bool bExpectWarm = FParse::Param(FCommandLine::Get(), TEXT("CacheStoreTestWarm"));
34 Объявляет — constexpr int32 NumKeys = 256;
35 Объявляет — constexpr int32 NumValues = 4;
36 Объявляет — TArray<FCachePutRequest> PutRequests;
37 Объявляет — TArray<FCachePutValueRequest> PutValueRequests;
38 Объявляет — TArray<FCacheGetRequest> GetRequests;
39 Объявляет — TArray<FCacheGetValueRequest> GetValueRequests;
40 Объявляет — TArray<FCacheGetChunkRequest> ChunkRequests;
41 Объявляет — FValueId ValueIds[NumValues];
42 Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
44   Записывает в ValueIds[ValueIndex] значение FValueId::FromName(*WriteToString<16>(TEXT("ValueId_"), ValueIndex))
47 Операция — struct FKeyData
48 Операция — struct FUserData { FUserData& Set(FKeyData* InKeyData, int32 InValueIndex) { KeyData = InKeyData; ValueIndex = InValueIndex; return *this; } FKeyData* KeyData = nullptr; int32 ValueIndex = 0; }
59 Операция — struct FKeyData { FValue BufferValues[NumValues]; uint64 IntValues[NumValues]; FUserData ValueUserData[NumValues]; bool ReceivedChunk[NumValues]; FCacheKey Key; FUserData KeyUserData; uint32 KeyIndex = 0; bool bGetRequestsData = true; bool bUseValueAPI = false; bool bUseValuePolicy = false; bool bForceMiss = false; bool bUseLocal = true; bool bUseRemote = true; bool bReceivedPut = false; bool bReceivedGet = false; bool bReceivedPutValue = false; bool bReceivedGetValue = false; }
80 Объявляет — FKeyData KeyDatas[NumKeys];
81 Цикл — for (uint32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
83   Объявляет — FBlake3 KeyWriter;
84   Вызывает KeyWriter.Update(*TestName, TestName.Len() * sizeof(TestName[0]))
85   Вызывает KeyWriter.Update(TestVersion.GetData(), TestVersion.Len() * sizeof(TestVersion[0]))
86   Вызывает KeyWriter.Update(&KeyIndex, sizeof(KeyIndex))
87   Объявляет — FIoHash KeyHash = KeyWriter.Finalize();
88   Объявляет — FSharedString Name(WriteToString<16>(TEXT("Key_"), KeyIndex));
89   Объявляет — FKeyData& KeyData = KeyDatas[KeyIndex];
91   Записывает в KeyData.Key значение FCacheKey{ DDCTestBucket, KeyHash }
92   Записывает в KeyData.KeyIndex значение KeyIndex
93   Записывает в KeyData.bGetRequestsData значение (KeyIndex & (1 << 1)) == 0
94   Записывает в KeyData.bUseValueAPI значение (KeyIndex & (1 << 2)) != 0
95   Записывает в KeyData.bUseValuePolicy значение (KeyIndex & (1 << 3)) != 0
96   Записывает в KeyData.bForceMiss значение (KeyIndex & (1 << 4)) == 0
97   Записывает в KeyData.bUseLocal значение (KeyIndex & (1 << 5)) == 0
98   Записывает в KeyData.bUseRemote значение (KeyIndex & (1 << 6)) == 0
99   Объявляет — ECachePolicy SharedPolicy = KeyData.bUseLocal ? ECachePolicy::Local : ECachePolicy::None;
100   Обновляет SharedPolicy операцией |= с KeyData.bUseRemote ? ECachePolicy::Remote : ECachePolicy::None
101   Объявляет — ECachePolicy PutPolicy = SharedPolicy;
102   Объявляет — ECachePolicy GetPolicy = SharedPolicy;
103   Обновляет GetPolicy операцией |= с !KeyData.bGetRequestsData ? ECachePolicy::SkipData : ECachePolicy::None
104   Объявляет — FCacheKey& Key = KeyData.Key;
106   Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
108     Записывает в KeyData.IntValues[ValueIndex] значение static_cast<uint64>(KeyIndex) | (static_cast<uint64>(ValueIndex) << 32)
109     Записывает в KeyData.BufferValues[ValueIndex] значение FValue::Compress(FSharedBuffer::MakeView(&KeyData.IntValues[ValueIndex], sizeof(KeyData.IntValues[ValueIndex])))
110     Записывает в KeyData.ReceivedChunk[ValueIndex] значение false
113   Операция — static_assert(sizeof(uint64) == sizeof(FUserData*), "Storing pointers in the UserData");
114   Объявляет — FUserData& KeyUserData = KeyData.KeyUserData.Set(&KeyData, -1);
115   Цикл — for (uint32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
117     Вызывает KeyData.ValueUserData[ValueIndex].Set(&KeyData, ValueIndex)
119   Если (!KeyData.bUseValueAPI)
121     Объявляет — FCacheRecordBuilder Builder(Key);
122     Цикл — for (uint32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
124       Вызывает Builder.AddValue(ValueIds[ValueIndex], KeyData.BufferValues[ValueIndex])
127     Объявляет — FCacheRecordPolicy PutRecordPolicy;
128     Объявляет — FCacheRecordPolicy GetRecordPolicy;
129     Если (!KeyData.bUseValuePolicy)
131       Записывает в PutRecordPolicy значение FCacheRecordPolicy(PutPolicy)
132       Записывает в GetRecordPolicy значение FCacheRecordPolicy(GetPolicy)
134     Иначе
138       Объявляет — FCacheRecordPolicyBuilder PutBuilder(PutPolicy ^ ECachePolicy::SkipData);
139       Объявляет — FCacheRecordPolicyBuilder GetBuilder(GetPolicy ^ ECachePolicy::SkipData);
140       Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
142         Вызывает PutBuilder.AddValuePolicy(ValueIds[ValueIndex], PutPolicy)
143         Вызывает GetBuilder.AddValuePolicy(ValueIds[ValueIndex], GetPolicy)
145       Записывает в PutRecordPolicy значение PutBuilder.Build()
146       Записывает в GetRecordPolicy значение GetBuilder.Build()
148     Если (!KeyData.bForceMiss)
150       Вызывает PutRequests.Add(FCachePutRequest{ Name, Builder.Build(), PutRecordPolicy, reinterpret_cast<uint64>(&KeyUserData) })
152     Вызывает GetRequests.Add(FCacheGetRequest{ Name, Key, GetRecordPolicy, reinterpret_cast<uint64>(&KeyUserData) })
153     Цикл — for (uint32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
155       Объявляет — FUserData& ValueUserData = KeyData.ValueUserData[ValueIndex];
156       Вызывает ChunkRequests.Add(FCacheGetChunkRequest{ Name, Key, ValueIds[ValueIndex], 0, MAX_uint64, FIoHash(), GetPolicy, reinterpret_cast<uint64>(&ValueUserData) })
160   Иначе
162     Если (!KeyData.bForceMiss)
164       Вызывает PutValueRequests.Add(FCachePutValueRequest{ Name, Key, KeyData.BufferValues[0], PutPolicy, reinterpret_cast<uint64>(&KeyUserData) })
166     Вызывает GetValueRequests.Add(FCacheGetValueRequest{ Name, Key, GetPolicy, reinterpret_cast<uint64>(&KeyUserData) })
167     Вызывает ChunkRequests.Add(FCacheGetChunkRequest{ Name, Key, FValueId(), 0, MAX_uint64, FIoHash(), GetPolicy, reinterpret_cast<uint64>(&KeyUserData) })
172 Объявляет — bool bLocalPutSucceeded = true;
173 Объявляет — bool bRemotePutSucceeded = true;
174 Если (!bExpectWarm)
176   Объявляет — bool bLocalPutSucceededInitialized = false;
177   Объявляет — bool bRemotePutSucceededInitialized = false;
179   Объявляет — FRequestBarrier Barrier(Owner);
180   Вызывает Cache.Put(PutRequests, Owner, [this, &bLocalPutSucceededInitialized, &bLocalPutSucceeded, &bRemotePutSucceededInitialized, &bRemotePutSucceeded] (FCachePutResponse&& Response) { FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData); FKeyData* KeyData = UserData->KeyData; TestTrue(TEXT("Valid UserData in Put Callback"), KeyData != nullptr); if (KeyData) { if (KeyData->bUseLocal && !KeyData->bUseRemote && !bLocalPutSucceededInitialized) { bLocalPutSucceededInitialized = true; bLocalPutSucceeded = Response.Status == UE::DerivedData::EStatus::Ok; } if (!KeyData->bUseLocal && KeyData->bUseRemote && !bRemotePutSucceededInitialized) { bRemotePutSucceededInitialized = true; bRemotePutSucceeded = Response.Status == UE::DerivedData::EStatus::Ok; } KeyData->bReceivedPut = true; } })
203   Вызывает Cache.PutValue(PutValueRequests, Owner, [this](FCachePutValueResponse&& Response) { FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData); FKeyData* KeyData = UserData->KeyData; TestTrue(TEXT("Valid UserData in PutValue Callback"), KeyData != nullptr); if (KeyData) { KeyData->bReceivedPutValue = true; } })
214   Вызывает Owner.Wait()
215   Перебор — for (FKeyData& KeyData : KeyDatas)
217     Объявляет — int32 n = KeyData.KeyIndex;
218     Если (!KeyData.bForceMiss)
220       Если (!KeyData.bUseValueAPI)
222         Вызывает TestTrue(*WriteToString<16>(TEXT("Put "), n, TEXT(" received")), KeyData.bReceivedPut)
224       Иначе
226         Вызывает TestTrue(*WriteToString<16>(TEXT("PutValue "), n, TEXT(" received")), KeyData.bReceivedPutValue)
233 Объявляет — FRequestBarrier Barrier(Owner);
234 Вызывает Cache.Get(GetRequests, Owner, [&ValueIds, this, NumValues, bLocalPutSucceeded, bRemotePutSucceeded](FCacheGetResponse&& Response) { FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData); FKeyData* KeyData = UserData->KeyData; TestTrue(TEXT("Valid UserData in Get Callback"), KeyData != nullptr); if (KeyData) { int32 n = (int32)KeyData->KeyIndex; KeyData->bReceivedGet = true; bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded)); if (bShouldBeHit) { TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" succeeded")), Response.Status, EStatus::Ok); } else if (KeyData->bForceMiss) { TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" failed as expected")), Response.Status, EStatus::Error); } if (!KeyData->bForceMiss && Response.Status == EStatus::Ok) { FCacheRecord& Record = Response.Record; TConstArrayView<FValueWithId> Values = Record.GetValues(); if (TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" ValuesLen")), Values.Num(), NumValues)) { for (int32 ActualValueIndex = 0; ActualValueIndex < NumValues; ++ActualValueIndex) { const FValueWithId& ActualValue = Values[ActualValueIndex]; int32 ExpectedValueIndex = TArrayView<const FValueId>(ValueIds).Find(ActualValue.GetId()); const FValueId& ExpectedValueId = ExpectedValueIndex >= 0 ? ValueIds[ExpectedValueIndex] : FValueId(); TestTrue(*WriteToString<32>(TEXT("Get "), n, TEXT(" ValueId")), ExpectedValueIndex >= 0); if (ExpectedValueIndex >= 0) { FValue& ExpectedValue = KeyData->BufferValues[ExpectedValueIndex]; TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Hash")), ActualValue.GetRawHash(), ExpectedValue.GetRawHash()); TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Size")), ActualValue.GetRawSize(), ExpectedValue.GetRawSize()); if (KeyData->bGetRequestsData) { const FCompressedBuffer& Compressed = ActualValue.GetData(); FSharedBuffer Buffer = Compressed.Decompress(); TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Data Size")), Buffer.GetSize(), ActualValue.GetRawSize()); if (Buffer.GetSize()) { uint64 ActualIntValue = ((const uint64*)Buffer.GetData())[0]; uint64 ExpectedIntValue = KeyData->IntValues[ExpectedValueIndex]; TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Data Equals"), n), ActualIntValue, ExpectedIntValue); } } } } } } } })
296 Вызывает Cache.GetValue(GetValueRequests, Owner, [this, bLocalPutSucceeded, bRemotePutSucceeded](FCacheGetValueResponse&& Response) { FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData); FKeyData* KeyData = UserData->KeyData; TestTrue(TEXT("Valid UserData in GetValue Callback"), KeyData != nullptr); if (KeyData) { int32 n = KeyData->KeyIndex; KeyData->bReceivedGetValue = true; bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded)); if (bShouldBeHit) { TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" succeeded")), Response.Status, EStatus::Ok); } else if (KeyData->bForceMiss) { TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" failed as expected")), Response.Status, EStatus::Error); } if (!KeyData->bForceMiss && Response.Status == EStatus::Ok) { FValue& ActualValue = Response.Value; FValue& ExpectedValue = KeyData->BufferValues[0]; TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Hash")), ActualValue.GetRawHash(), ExpectedValue.GetRawHash()); TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Size")), ActualValue.GetRawSize(), ExpectedValue.GetRawSize()); if (KeyData->bGetRequestsData) { const FCompressedBuffer& Compressed = ActualValue.GetData(); FSharedBuffer Buffer = Compressed.Decompress(); TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Data Size")), Buffer.GetSize(), ActualValue.GetRawSize()); if (Buffer.GetSize()) { uint64 Value = ((const uint64*)Buffer.GetData())[0]; TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Data Equals")), Value, KeyData->IntValues[0]); } } } } })
342 Вызывает Cache.GetChunks(ChunkRequests, Owner, [this, bLocalPutSucceeded, bRemotePutSucceeded](FCacheGetChunkResponse&& Response) { FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData); FKeyData* KeyData = UserData->KeyData; TestTrue(TEXT("Valid UserData in GetChunks Callback"), KeyData != nullptr); if (KeyData != nullptr) { int32 n = KeyData->KeyIndex; int32 ValueIndex = UserData->ValueIndex >= 0 ? UserData->ValueIndex : 0; TStringBuilder<32> Name; Name << TEXT("GetChunks (") << n << TEXT(",") << ValueIndex << TEXT(")"); KeyData->ReceivedChunk[ValueIndex] = true; bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded)); if (bShouldBeHit) { TestEqual(*WriteToString<32>(*Name, TEXT(" succeeded")), Response.Status, EStatus::Ok); } else if (KeyData->bForceMiss) { TestEqual(*WriteToString<32>(*Name, TEXT(" failed as expected")), Response.Status, EStatus::Error); } if (bShouldBeHit && Response.Status == EStatus::Ok) { FValue& ExpectedValue = KeyData->BufferValues[ValueIndex]; TestEqual(*WriteToString<32>(*Name, TEXT(" Hash")), Response.RawHash, ExpectedValue.GetRawHash()); TestEqual(*WriteToString<32>(*Name, TEXT(" Size")), Response.RawSize, ExpectedValue.GetRawSize()); if (KeyData->bGetRequestsData) { FSharedBuffer Buffer = Response.RawData; TestEqual(*WriteToString<32>(*Name, TEXT(" Data Size")), Buffer.GetSize(), Response.RawSize); if (Buffer.GetSize()) { uint64 Value = ((const uint64*)Buffer.GetData())[0]; TestEqual(*WriteToString<32>(*Name, TEXT(" Data Equals")), Value, KeyData->IntValues[ValueIndex]); } } } } })
388 Вызывает Owner.Wait()
389 Перебор — for (FKeyData& KeyData : KeyDatas)
391   Объявляет — int32 n = KeyData.KeyIndex;
392   Если (!KeyData.bUseValueAPI)
394     Вызывает TestTrue(*WriteToString<32>(TEXT("Get "), n, TEXT(" received")), KeyData.bReceivedGet)
395     Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
397       Вызывает TestTrue(*WriteToString<32>(TEXT("GetChunk ("), n, TEXT(","), ValueIndex, TEXT(") received")), KeyData.ReceivedChunk[ValueIndex])
400   Иначе
402     Вызывает TestTrue(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" received")), KeyData.bReceivedGetValue)
403     Вызывает TestTrue(*WriteToString<32>(TEXT("GetChunk ("), n, TEXT(",0) received")), KeyData.ReceivedChunk[0])
407 Возвращает true
```

<a id="sym-943324"></a>

## FCacheStoreTest::RunTest::FUserData::Set

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 50 · function

```
FUserData & FCacheStoreTest::RunTest::FUserData::Set(FKeyData * InKeyData,int32 InValueIndex)
```

Границы Ctags · строки 50–55

```
52 Записывает в KeyData значение InKeyData
53 Записывает в ValueIndex значение InValueIndex
54 Возвращает *this
```

<a id="sym-943325"></a>

## FCacheStoreTest::RunTest::__anon85fe26b80102

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 184 · function

```
FCacheStoreTest::RunTest::__anon85fe26b80102(FCachePutResponse&& Response)
```

Лямбда AST · строки 184–202

```
181 Захват лямбды — [this, &bLocalPutSucceededInitialized, &bLocalPutSucceeded, &bRemotePutSucceededInitialized, &bRemotePutSucceeded]
185 Объявляет — FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData);
186 Объявляет — FKeyData* KeyData = UserData->KeyData;
187 Вызывает TestTrue(TEXT("Valid UserData in Put Callback"), KeyData != nullptr)
188 Если (KeyData)
190   Если (KeyData->bUseLocal && !KeyData->bUseRemote && !bLocalPutSucceededInitialized)
192     Записывает в bLocalPutSucceededInitialized значение true
193     Записывает в bLocalPutSucceeded значение Response.Status == UE::DerivedData::EStatus::Ok
195   Если (!KeyData->bUseLocal && KeyData->bUseRemote && !bRemotePutSucceededInitialized)
197     Записывает в bRemotePutSucceededInitialized значение true
198     Записывает в bRemotePutSucceeded значение Response.Status == UE::DerivedData::EStatus::Ok
200   Записывает в KeyData->bReceivedPut значение true
```

<a id="sym-943326"></a>

## FCacheStoreTest::RunTest::__anon85fe26b80202

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 204 · function

```
FCacheStoreTest::RunTest::__anon85fe26b80202(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 204–212

```
203 Захват лямбды — [this]
205 Объявляет — FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData);
206 Объявляет — FKeyData* KeyData = UserData->KeyData;
207 Вызывает TestTrue(TEXT("Valid UserData in PutValue Callback"), KeyData != nullptr)
208 Если (KeyData)
210   Записывает в KeyData->bReceivedPutValue значение true
```

<a id="sym-943327"></a>

## FCacheStoreTest::RunTest::__anon85fe26b80302

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 235 · function

```
FCacheStoreTest::RunTest::__anon85fe26b80302(FCacheGetResponse&& Response)
```

Лямбда AST · строки 235–294

```
234 Захват лямбды — [&ValueIds, this, NumValues, bLocalPutSucceeded, bRemotePutSucceeded]
236 Объявляет — FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData);
237 Объявляет — FKeyData* KeyData = UserData->KeyData;
238 Вызывает TestTrue(TEXT("Valid UserData in Get Callback"), KeyData != nullptr)
239 Если (KeyData)
241   Объявляет — int32 n = (int32)KeyData->KeyIndex;
242   Записывает в KeyData->bReceivedGet значение true
244   Объявляет — bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded));
246   Если (bShouldBeHit)
248     Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" succeeded")), Response.Status, EStatus::Ok)
250   Иначе
250     Если (KeyData->bForceMiss)
252       Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" failed as expected")), Response.Status, EStatus::Error)
254   Если (!KeyData->bForceMiss && Response.Status == EStatus::Ok)
256     Объявляет — FCacheRecord& Record = Response.Record;
257     Объявляет — TConstArrayView<FValueWithId> Values = Record.GetValues();
258     Если (TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" ValuesLen")), Values.Num(), NumValues))
260       Цикл — for (int32 ActualValueIndex = 0; ActualValueIndex < NumValues; ++ActualValueIndex)
262         Объявляет — const FValueWithId& ActualValue = Values[ActualValueIndex];
263         Объявляет — int32 ExpectedValueIndex = TArrayView<const FValueId>(ValueIds).Find(ActualValue.GetId());
264         Объявляет — const FValueId& ExpectedValueId = ExpectedValueIndex >= 0 ? ValueIds[ExpectedValueIndex] : FValueId();
266         Вызывает TestTrue(*WriteToString<32>(TEXT("Get "), n, TEXT(" ValueId")), ExpectedValueIndex >= 0)
267         Если (ExpectedValueIndex >= 0)
269           Объявляет — FValue& ExpectedValue = KeyData->BufferValues[ExpectedValueIndex];
270           Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Hash")), ActualValue.GetRawHash(), ExpectedValue.GetRawHash())
272           Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Size")), ActualValue.GetRawSize(), ExpectedValue.GetRawSize())
275           Если (KeyData->bGetRequestsData)
277             Объявляет — const FCompressedBuffer& Compressed = ActualValue.GetData();
278             Объявляет — FSharedBuffer Buffer = Compressed.Decompress();
279             Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Data Size")), Buffer.GetSize(), ActualValue.GetRawSize())
281             Если (Buffer.GetSize())
283               Объявляет — uint64 ActualIntValue = ((const uint64*)Buffer.GetData())[0];
284               Объявляет — uint64 ExpectedIntValue = KeyData->IntValues[ExpectedValueIndex];
285               Вызывает TestEqual(*WriteToString<32>(TEXT("Get "), n, TEXT(" Data Equals"), n), ActualIntValue, ExpectedIntValue)
```

<a id="sym-943328"></a>

## FCacheStoreTest::RunTest::__anon85fe26b80402

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 297 · function

```
FCacheStoreTest::RunTest::__anon85fe26b80402(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 297–340

```
296 Захват лямбды — [this, bLocalPutSucceeded, bRemotePutSucceeded]
298 Объявляет — FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData);
299 Объявляет — FKeyData* KeyData = UserData->KeyData;
300 Вызывает TestTrue(TEXT("Valid UserData in GetValue Callback"), KeyData != nullptr)
301 Если (KeyData)
303   Объявляет — int32 n = KeyData->KeyIndex;
304   Записывает в KeyData->bReceivedGetValue значение true
306   Объявляет — bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded));
308   Если (bShouldBeHit)
310     Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" succeeded")), Response.Status, EStatus::Ok)
312   Иначе
312     Если (KeyData->bForceMiss)
314       Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" failed as expected")), Response.Status, EStatus::Error)
316   Если (!KeyData->bForceMiss && Response.Status == EStatus::Ok)
318     Объявляет — FValue& ActualValue = Response.Value;
319     Объявляет — FValue& ExpectedValue = KeyData->BufferValues[0];
320     Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Hash")), ActualValue.GetRawHash(), ExpectedValue.GetRawHash())
322     Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Size")), ActualValue.GetRawSize(), ExpectedValue.GetRawSize())
325     Если (KeyData->bGetRequestsData)
327       Объявляет — const FCompressedBuffer& Compressed = ActualValue.GetData();
328       Объявляет — FSharedBuffer Buffer = Compressed.Decompress();
329       Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Data Size")), Buffer.GetSize(), ActualValue.GetRawSize())
331       Если (Buffer.GetSize())
333         Объявляет — uint64 Value = ((const uint64*)Buffer.GetData())[0];
334         Вызывает TestEqual(*WriteToString<32>(TEXT("GetValue "), n, TEXT(" Data Equals")), Value, KeyData->IntValues[0])
```

<a id="sym-943329"></a>

## FCacheStoreTest::RunTest::__anon85fe26b80502

Source/Developer/DerivedDataCache/Private/Tests/CacheStoreTest.cpp, строка 343 · function

```
FCacheStoreTest::RunTest::__anon85fe26b80502(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 343–386

```
342 Захват лямбды — [this, bLocalPutSucceeded, bRemotePutSucceeded]
344 Объявляет — FUserData* UserData = reinterpret_cast<FUserData*>(Response.UserData);
345 Объявляет — FKeyData* KeyData = UserData->KeyData;
346 Вызывает TestTrue(TEXT("Valid UserData in GetChunks Callback"), KeyData != nullptr)
347 Если (KeyData != nullptr)
349   Объявляет — int32 n = KeyData->KeyIndex;
350   Объявляет — int32 ValueIndex = UserData->ValueIndex >= 0 ? UserData->ValueIndex : 0;
351   Объявляет — TStringBuilder<32> Name;
352   Операция — Name << TEXT("GetChunks (") << n << TEXT(",") << ValueIndex << TEXT(")")
354   Записывает в KeyData->ReceivedChunk[ValueIndex] значение true
355   Объявляет — bool bShouldBeHit = !KeyData->bForceMiss && ((KeyData->bUseLocal && bLocalPutSucceeded) || (KeyData->bUseRemote && bRemotePutSucceeded));
357   Если (bShouldBeHit)
359     Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" succeeded")), Response.Status, EStatus::Ok)
361   Иначе
361     Если (KeyData->bForceMiss)
363       Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" failed as expected")), Response.Status, EStatus::Error)
365   Если (bShouldBeHit && Response.Status == EStatus::Ok)
367     Объявляет — FValue& ExpectedValue = KeyData->BufferValues[ValueIndex];
368     Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" Hash")), Response.RawHash, ExpectedValue.GetRawHash())
370     Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" Size")), Response.RawSize, ExpectedValue.GetRawSize())
372     Если (KeyData->bGetRequestsData)
374       Объявляет — FSharedBuffer Buffer = Response.RawData;
375       Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" Data Size")), Buffer.GetSize(), Response.RawSize)
377       Если (Buffer.GetSize())
379         Объявляет — uint64 Value = ((const uint64*)Buffer.GetData())[0];
380         Вызывает TestEqual(*WriteToString<32>(*Name, TEXT(" Data Equals")), Value, KeyData->IntValues[ValueIndex])
```

<a id="sym-943330"></a>

## UE::DerivedData::ParseConfigParamWithOverrides

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 63 · prototype

```
FString UE::DerivedData::ParseConfigParamWithOverrides(const TCHAR * NodeName,const TCHAR * Config,const TCHAR * ParamName,FStringView ExistingValue,bool bIsSecret)
```

[Разбор связанной реализации](symbols-0944.md#sym-943087)

Комментарий исходника

```
Defined in HttpCacheStore.cpp
```

<a id="sym-943331"></a>

## UE::DerivedData::ForEachBatch

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 66 · function

```
void UE::DerivedData::ForEachBatch(const int32 BatchSize,const int32 TotalCount,T && Fn)
```

AST · строки 66–83

```
68 Вызывает check(BatchSize > 0)
70 Если (TotalCount > 0)
72   Объявляет — const int32 BatchCount = FMath::DivideAndRoundUp(TotalCount, BatchSize);
73   Объявляет — const int32 Last = TotalCount - 1;
75   Цикл — for (int32 BatchIndex = 0; BatchIndex < BatchCount; BatchIndex++)
77     Объявляет — const int32 BatchFirstIndex = BatchIndex * BatchSize;
78     Объявляет — const int32 BatchLastIndex = FMath::Min(BatchFirstIndex + BatchSize - 1, Last);
80     Вызывает Fn(BatchFirstIndex, BatchLastIndex)
```

<a id="sym-943332"></a>

## UE::DerivedData::FZenCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 107 · prototype

```
void UE::DerivedData::FZenCacheStoreParams::Parse(const TCHAR * NodeName,const TCHAR * Config)
```

[Разбор связанной реализации](symbols-0944.md#sym-943482)

<a id="sym-943333"></a>

## UE::DerivedData::FZenPerformanceEvaluationTracker::AddLatency

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 113 · function

```
void UE::DerivedData::FZenPerformanceEvaluationTracker::AddLatency(FMonotonicTimeSpan Latency)
```

AST · строки 113–122

```
115 Если (Latency.IsInfinity() || Latency.IsZero())
117   Завершает вызов без значения
119 Объявляет — TUniqueLock Lock(Mutex);
120 Операция — ++DataPointCount
121 Записывает в MinimumLatency значение FMath::Min(MinimumLatency, Latency)
```

<a id="sym-943334"></a>

## UE::DerivedData::FZenPerformanceEvaluationTracker::MeasureAndReset

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 124 · function

```
void UE::DerivedData::FZenPerformanceEvaluationTracker::MeasureAndReset(uint64 & OutDataPointCount,FMonotonicTimeSpan & OutMinimumLatency)
```

AST · строки 124–131

```
126 Объявляет — TUniqueLock Lock(Mutex);
127 Записывает в OutDataPointCount значение DataPointCount
128 Записывает в OutMinimumLatency значение MinimumLatency
129 Записывает в DataPointCount значение 0
130 Записывает в MinimumLatency значение FMonotonicTimeSpan::Infinity()
```

<a id="sym-943335"></a>

## UE::DerivedData::FZenCacheStore::FZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 151 · prototype

```
UE::DerivedData::FZenCacheStore::FZenCacheStore(const FZenCacheStoreParams & InParams,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943456)

Комментарий исходника

```
Creates the cache store client, checks health status and attempts to acquire an access token.

@param ServiceUrl	Base url to the service including scheme.
@param Namespace		Namespace to use.
```

<a id="sym-943336"></a>

## UE::DerivedData::FZenCacheStore::FZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 155 · prototype

```
UE::DerivedData::FZenCacheStore::FZenCacheStore(UE::Zen::FServiceSettings && Settings,const FZenCacheStoreParams & InParams,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943457)

<a id="sym-943337"></a>

## UE::DerivedData::FZenCacheStore::GetName

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 162 · function

```
const FSharedString & UE::DerivedData::FZenCacheStore::GetName() const
```

Границы Ctags · строки 162–162

```
162 Возвращает NodeName
```

<a id="sym-943338"></a>

## UE::DerivedData::FZenCacheStore::IsUsable

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 168 · function

```
bool UE::DerivedData::FZenCacheStore::IsUsable() const
```

AST · строки 168–168

```
168 Возвращает bIsUsable
```

<a id="sym-943339"></a>

## UE::DerivedData::FZenCacheStore::IsLocalConnection

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 174 · function

```
bool UE::DerivedData::FZenCacheStore::IsLocalConnection() const
```

AST · строки 174–174

```
174 Возвращает bIsLocalConnection
```

<a id="sym-943340"></a>

## UE::DerivedData::FZenCacheStore::Put

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 178 · prototype

```
void UE::DerivedData::FZenCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete=FOnCachePutComplete ())
```

[Разбор связанной реализации](symbols-0944.md#sym-943477)

<a id="sym-943341"></a>

## UE::DerivedData::FZenCacheStore::Get

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 183 · prototype

```
void UE::DerivedData::FZenCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943478)

<a id="sym-943342"></a>

## UE::DerivedData::FZenCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 188 · prototype

```
void UE::DerivedData::FZenCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete=FOnCachePutValueComplete ())
```

[Разбор связанной реализации](symbols-0944.md#sym-943479)

<a id="sym-943343"></a>

## UE::DerivedData::FZenCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 193 · prototype

```
void UE::DerivedData::FZenCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete=FOnCacheGetValueComplete ())
```

[Разбор связанной реализации](symbols-0944.md#sym-943480)

<a id="sym-943344"></a>

## UE::DerivedData::FZenCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 198 · prototype

```
void UE::DerivedData::FZenCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943481)

<a id="sym-943345"></a>

## UE::DerivedData::FZenCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 205 · prototype

```
void UE::DerivedData::FZenCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0944.md#sym-943476)

<a id="sym-943346"></a>

## UE::DerivedData::FZenCacheStore::GetServiceInstance

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 207 · function

```
const Zen::FZenServiceInstance & UE::DerivedData::FZenCacheStore::GetServiceInstance() const
```

Возвращает результат ZenService.GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 207–207

```
207 Возвращает ZenService.GetInstance()
```

<a id="sym-943347"></a>

## UE::DerivedData::FZenCacheStore::MakeAsyncOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 216 · function

```
TRefCountPtr<T> UE::DerivedData::FZenCacheStore::MakeAsyncOp(ArgTypes &&...Args)
```

AST · строки 216–220

```
219 Возвращает TRefCountPtr<T>(new T(Forward<ArgTypes>(Args)...))
```

<a id="sym-943348"></a>

## UE::DerivedData::FZenCacheStore::ReadyWait

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 223 · prototype

```
bool UE::DerivedData::FZenCacheStore::ReadyWait(const FZenCacheStoreParams & Params)
```

[Разбор связанной реализации](symbols-0944.md#sym-943459)

<a id="sym-943349"></a>

## UE::DerivedData::FZenCacheStore::Initialize

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 224 · prototype

```
void UE::DerivedData::FZenCacheStore::Initialize(const FZenCacheStoreParams & Params)
```

[Разбор связанной реализации](symbols-0944.md#sym-943460)

<a id="sym-943350"></a>

## UE::DerivedData::FZenCacheStore::IsServiceReady

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 226 · prototype

```
bool UE::DerivedData::FZenCacheStore::IsServiceReady()
```

[Разбор связанной реализации](symbols-0944.md#sym-943461)

<a id="sym-943351"></a>

## UE::DerivedData::FZenCacheStore::SaveRpcPackage

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 228 · prototype

```
FCompositeBuffer UE::DerivedData::FZenCacheStore::SaveRpcPackage(const FCbPackage & Package)
```

[Разбор связанной реализации](symbols-0944.md#sym-943462)

<a id="sym-943352"></a>

## UE::DerivedData::FZenCacheStore::CreateRpcRequest

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 229 · prototype

```
void UE::DerivedData::FZenCacheStore::CreateRpcRequest(IRequestOwner & Owner,FHttpRequestQueue::FOnRequest && OnRequest)
```

[Разбор связанной реализации](symbols-0944.md#sym-943463)

<a id="sym-943353"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 231 · prototype

```
void UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc(IRequestOwner & Owner,FCbObject RequestObject,FOnRpcComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943465)

<a id="sym-943354"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 232 · prototype

```
void UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc(IRequestOwner & Owner,const FCbPackage & RequestPackage,FOnRpcComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943467)

<a id="sym-943355"></a>

## UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 234 · prototype

```
void UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread()
```

[Разбор связанной реализации](symbols-0944.md#sym-943469)

<a id="sym-943356"></a>

## UE::DerivedData::FZenCacheStore::ConditionalEvaluatePerformance

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 235 · prototype

```
void UE::DerivedData::FZenCacheStore::ConditionalEvaluatePerformance()
```

[Разбор связанной реализации](symbols-0944.md#sym-943474)

<a id="sym-943357"></a>

## UE::DerivedData::FZenCacheStore::ConditionalUpdateStorageSize

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 236 · prototype

```
void UE::DerivedData::FZenCacheStore::ConditionalUpdateStorageSize()
```

[Разбор связанной реализации](symbols-0944.md#sym-943473)

<a id="sym-943358"></a>

## UE::DerivedData::FZenCacheStore::UpdateStatus

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 237 · prototype

```
void UE::DerivedData::FZenCacheStore::UpdateStatus()
```

[Разбор связанной реализации](symbols-0944.md#sym-943475)

<a id="sym-943359"></a>

## UE::DerivedData::FZenCacheStore::StartRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 244 · prototype

```
void UE::DerivedData::FZenCacheStore::StartRequests(OutContainerType & Out,const InContainerType & In,BucketAccessorType BucketAccessor,RequestTypeAccessorType TypeAccessor,const ERequestOp Op)
```

[Разбор связанной реализации](symbols-0944.md#sym-943364)

<a id="sym-943360"></a>

## UE::DerivedData::FZenCacheStore::ValidateAndPrepareReceivedValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 251 · prototype

```
bool UE::DerivedData::FZenCacheStore::ValidateAndPrepareReceivedValue(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943366)

<a id="sym-943361"></a>

## UE::DerivedData::FZenCacheStore::SetRequestUri

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 260 · prototype

```
void UE::DerivedData::FZenCacheStore::SetRequestUri(IHttpRequest & Request,FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-0944.md#sym-943365)

<a id="sym-943362"></a>

## UE::DerivedData::FZenCacheStore::TRequestWithStats::TRequestWithStats

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 306 · function

```
UE::DerivedData::FZenCacheStore::TRequestWithStats::TRequestWithStats(const RequestType & InRequest)
```

AST · строки 306–309

```
307 Инициализирует — : Request(InRequest)
308 Пустое тело функции.
```

<a id="sym-943363"></a>

## UE::DerivedData::FZenCacheStore::TRequestWithStats::EndRequest

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 311 · function

```
void UE::DerivedData::FZenCacheStore::TRequestWithStats::EndRequest(FZenCacheStore & Outer,const EStatus Status) const
```

AST · строки 311–323

```
314 Объявляет — TUniqueLock Lock(Stats.Mutex.Get());
315 Записывает в Stats.EndTime значение FMonotonicTimePoint::Now()
316 Записывает в Stats.Status значение Status
318 Если (Outer.StoreStats)
320   Вызывает Outer.StoreStats->AddRequest(Stats)
322 Вызывает Outer.PerformanceEvaluationTracker.AddLatency(Stats.Latency)
```

<a id="sym-943364"></a>

## UE::DerivedData::FZenCacheStore::StartRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 327 · function

```
void UE::DerivedData::FZenCacheStore::StartRequests(OutContainerType & Out,const InContainerType & In,BucketAccessorType BucketAccessor,RequestTypeAccessorType TypeAccessor,const ERequestOp Op)
```

AST · строки 327–345

```
334 Объявляет — const FMonotonicTimePoint Now = FMonotonicTimePoint::Now();
335 Вызывает Out.Reserve(In.Num())
336 Перебор — for (const auto& Request : In)
338   Объявляет — auto& RequestWithStats = Out[Out.Emplace(Request)];
339   Записывает в RequestWithStats.Stats.Name значение Request.Name
340   Записывает в RequestWithStats.Stats.Bucket значение BucketAccessor(Request)
341   Записывает в RequestWithStats.Stats.Type значение TypeAccessor(Request)
342   Записывает в RequestWithStats.Stats.Op значение Op
343   Записывает в RequestWithStats.Stats.StartTime значение Now
```

<a id="sym-943365"></a>

## UE::DerivedData::FZenCacheStore::SetRequestUri

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 347 · function

```
void UE::DerivedData::FZenCacheStore::SetRequestUri(IHttpRequest & Request,FAnsiStringView Path)
```

AST · строки 347–368

```
349 Объявляет — using namespace Zen;
351 Вызывает check(Path.Len() && Path[0] == '/')
353 Объявляет — const FZenServiceEndpoint& Endpoint = ZenService.GetInstance().GetEndpoint();
355 Объявляет — TAnsiStringBuilder<128> Uri;
356 Операция — Uri << Endpoint.GetURL()
357 Операция — Uri << Path
358 Вызывает Request.SetUri(Uri)
360 Если (Endpoint.GetSocketType() != FZenServiceEndpoint::ESocketType::Unix)
362   Завершает вызов без значения
365 Объявляет — FStringView UnixSocketPath = Endpoint.GetName();
366 Объявляет — const auto& AsAnsi = StringCast<ANSICHAR>(UnixSocketPath.GetData(), UnixSocketPath.Len());
367 Вызывает Request.SetUnixSocketPath(AsAnsi)
```

<a id="sym-943366"></a>

## UE::DerivedData::FZenCacheStore::ValidateAndPrepareReceivedValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 370 · function

```
bool UE::DerivedData::FZenCacheStore::ValidateAndPrepareReceivedValue(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

AST · строки 370–424

```
379 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
382   Записывает в OutValue значение Value.RemoveData()
383   Возвращает true
386 Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
389   Записывает в OutValue значение Value.RemoveData()
390   Возвращает true
393 Если (!Value.HasData())
395   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), Name.Len(), Name.GetData())
399   Возвращает false
402 Если (Value.GetRawHash().IsZero() || Value.GetRawSize() == MAX_uint64)
404   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%.*ls'", *GetName(), *WriteToString<96>(Key), Name.Len(), Name.GetData())
406   Записывает в OutValue значение Value.RemoveData()
407   Возвращает false
410 Если (Value.GetData().GetRawHash() != Value.GetRawHash())
412   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *GetName(), *WriteToString<16>(Id), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), Name.Len(), Name.GetData())
416   Записывает в OutValue значение Value.RemoveData()
417   Возвращает false
420 Записывает в OutValue значение Value
421 Вызывает Stats.AddLogicalRead(Value)
422 Обновляет Stats.PhysicalReadSize операцией += с Value.GetData().GetCompressedSize()
423 Возвращает true
```

<a id="sym-943367"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::FPutOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 429 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::FPutOp(FZenCacheStore & InCacheStore,IRequestOwner & InOwner,const TConstArrayView<FCachePutRequest> InRequests,FOnCachePutComplete && InOnComplete)
```

AST · строки 429–442

```
433 Инициализирует — : CacheStore(InCacheStore) , Owner(InOwner) , OnComplete(MoveTemp(InOnComplete))
437 Вызывает StartRequests(Requests, InRequests, [](const FCachePutRequest& Request) { return Request.Record.GetKey().Bucket; }, [](auto&) { return ERequestType::Record; }, ERequestOp::Put)
439 Записывает в Batches значение TBatchView<const TRequestWithStats<FCachePutRequest>>(Requests, [this](const TRequestWithStats<FCachePutRequest>& NextRequest) { return BatchGroupingFilter(NextRequest.Request); })
441 Вызывает TRACE_COUNTER_ADD(ZenDDC_Put, int64(Requests.Num()))
```

<a id="sym-943368"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30102

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 437 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30102(const FCachePutRequest& Request)
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — []
437 Возвращает Request.Record.GetKey().Bucket
```

<a id="sym-943369"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30202

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 438 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30202(auto&)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — []
438 Возвращает ERequestType::Record
```

<a id="sym-943370"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30302

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 440 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::FPutOp::__anonb592ecc30302(const TRequestWithStats<FCachePutRequest>& NextRequest)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Возвращает BatchGroupingFilter(NextRequest.Request)
```

<a id="sym-943371"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::~FPutOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 444 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::~FPutOp()
```

AST · строки 444–448

```
446 Вызывает CacheStore.ConditionalEvaluatePerformance()
447 Вызывает CacheStore.ConditionalUpdateStorageSize()
```

<a id="sym-943372"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::IssueRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 450 · function

```
void UE::DerivedData::FZenCacheStore::FPutOp::IssueRequests()
```

AST · строки 450–550

```
452 Объявляет — FRequestBarrier Barrier(Owner);
453 Перебор — for (TArrayView<const TRequestWithStats<FCachePutRequest>> Batch : Batches)
455   Объявляет — FCbPackage BatchPackage;
456   Объявляет — FCbWriter BatchWriter;
457   Вызывает BatchWriter.BeginObject()
459   Операция — BatchWriter << ANSITEXTVIEW("Method") << "PutCacheRecords"
460   Вызывает BatchWriter.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic)
462   Вызывает BatchWriter.BeginObject(ANSITEXTVIEW("Params"))
464   Объявляет — ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy.GetRecordPolicy();
465   Операция — BatchWriter << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy)
466   Вызывает BatchWriter.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace)
468   Вызывает BatchWriter.BeginArray(ANSITEXTVIEW("Requests"))
469   Перебор — for (const TRequestWithStats<FCachePutRequest>& RequestWithStats : Batch)
471     Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
472     Объявляет — const FCachePutRequest& Request = RequestWithStats.Request;
473     Объявляет — const FCacheRecord& Record = Request.Record;
475     Вызывает BatchWriter.BeginObject()
477     Вызывает BatchWriter.SetName(ANSITEXTVIEW("Record"))
478     Вызывает Record.Save(BatchPackage, BatchWriter)
479     Если ((!Request.Policy.IsUniform()) || (Request.Policy.GetRecordPolicy() != BatchDefaultPolicy))
481       Операция — BatchWriter << ANSITEXTVIEW("Policy") << Request.Policy
484     Вызывает BatchWriter.EndObject()
486   Вызывает BatchWriter.EndArray()
488   Вызывает BatchWriter.EndObject()
490   Вызывает BatchWriter.EndObject()
491   Вызывает BatchPackage.SetObject(BatchWriter.Save().AsObject())
493   Объявляет — auto OnRpcComplete = [this, OpRef = TRefCountPtr<FPutOp>(this), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); FCbFieldIterator DetailsFieldIt = ResponseObj[ANSITEXTVIEW("Details")].AsArray().CreateIterator(); for (FCbField ResponseField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++DetailsFieldIt; ++RequestIndex; continue; } const TRequestWithStats<FCachePutRequest>& RequestWithStats = Batch[RequestIndex++]; // Latency can't be measured for Put operations because it is intertwined with upload time. RequestWithStats.Stats.Latency = FMonotonicTimeSpan::Infinity(); const FCacheKey& Key = RequestWithStats.Request.Record.GetKey(); const bool bPutSucceeded = ResponseField.AsBool(); bPutSucceeded ? OnHit(RequestWithStats, DetailsFieldIt.AsObject()) : OnMiss(RequestWithStats, DetailsFieldIt.AsObject()); ++DetailsFieldIt; } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from PutCacheRecords RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from PutCacheRecords RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCachePutRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats, FCbObject()); } } };
548   Вызывает CacheStore.EnqueueAsyncRpc(Owner, BatchPackage, MoveTemp(OnRpcComplete))
```

<a id="sym-943373"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::IssueRequests::__anonb592ecc30402

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 494 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::IssueRequests::__anonb592ecc30402(const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText)
```

Лямбда AST · строки 494–547

```
493 Захват лямбды — [this, OpRef = TRefCountPtr<FPutOp>(this), Batch]
495 Объявляет — const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled;
497 Объявляет — int32 RequestIndex = 0;
498 Если (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299)
500   Объявляет — const FCbObject& ResponseObj = Response.GetObject();
501   Объявляет — FCbFieldIterator DetailsFieldIt = ResponseObj[ANSITEXTVIEW("Details")].AsArray().CreateIterator();
502   Перебор — for (FCbField ResponseField : ResponseObj[ANSITEXTVIEW("Result")])
504     Если (RequestIndex >= Batch.Num())
506       Операция — ++DetailsFieldIt
507       Операция — ++RequestIndex
508       Переходит к следующей итерации — continue;
511     Объявляет — const TRequestWithStats<FCachePutRequest>& RequestWithStats = Batch[RequestIndex++];
514     Записывает в RequestWithStats.Stats.Latency значение FMonotonicTimeSpan::Infinity()
516     Объявляет — const FCacheKey& Key = RequestWithStats.Request.Record.GetKey();
517     Объявляет — const bool bPutSucceeded = ResponseField.AsBool();
519     Операция — bPutSucceeded ? OnHit(RequestWithStats, DetailsFieldIt.AsObject()) : OnMiss(RequestWithStats, DetailsFieldIt.AsObject())
520     Операция — ++DetailsFieldIt
522   Если (RequestIndex != Batch.Num())
524     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from PutCacheRecords RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse))
529 Иначе
529   Если (!bCanceled && (HttpResponse->GetStatusCode() != 404))
531     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from PutCacheRecords RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData())
536 Перебор — for (const TRequestWithStats<FCachePutRequest>& RequestWithStats : Batch.RightChop(RequestIndex))
538   Если (bCanceled)
540     Вызывает OnCanceled(RequestWithStats)
542   Иначе
544     Вызывает OnMiss(RequestWithStats, FCbObject())
```

<a id="sym-943374"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::BatchGroupingFilter

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 553 · function

```
EBatchView UE::DerivedData::FZenCacheStore::FPutOp::BatchGroupingFilter(const FCachePutRequest & NextRequest)
```

AST · строки 553–568

```
555 Объявляет — const FCacheRecord& Record = NextRequest.Record;
556 Объявляет — uint64 RecordSize = sizeof(FCacheKey) + Record.GetMeta().GetSize();
557 Перебор — for (const FValueWithId& Value : Record.GetValues())
559   Обновляет RecordSize операцией += с Value.GetData().GetCompressedSize()
561 Обновляет BatchSize операцией += с RecordSize
562 Если (BatchSize > CacheStore.MaxBatchPutKB*1024)
564   Записывает в BatchSize значение RecordSize
565   Возвращает EBatchView::NewBatch
567 Возвращает EBatchView::Continue
```

<a id="sym-943375"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::OnHit

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 570 · function

```
void UE::DerivedData::FZenCacheStore::FPutOp::OnHit(const TRequestWithStats<FCachePutRequest> & RequestWithStats,FCbObject && DetailsObject)
```

AST · строки 570–643

```
572 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
574 Если (const FCbObject& Meta = RequestWithStats.Request.Record.GetMeta())
576   Обновляет RequestWithStats.Stats.PhysicalWriteSize операцией += с Meta.GetSize()
578 Перебор — for (const FValueWithId& Value : RequestWithStats.Request.Record.GetValues())
580   Вызывает RequestWithStats.Stats.AddLogicalWrite(Value)
581   Обновляет RequestWithStats.Stats.PhysicalWriteSize операцией += с Value.GetData().GetCompressedSize()
584 Вызывает TRACE_COUNTER_ADD(ZenDDC_BytesSent, int64(RequestWithStats.Stats.PhysicalWriteSize))
585 Вызывает TRACE_COUNTER_INCREMENT(ZenDDC_PutHit)
587 Объявляет — FCachePutResponse Response = RequestWithStats.Request.MakeResponse(EStatus::Ok);
589 Если (DetailsObject)
591   Если (FCbObject ExistingRecordObject = DetailsObject[ANSITEXTVIEW("Record")].AsObject())
593     Объявляет — FCbPackage ExistingRecordPackage(ExistingRecordObject);
594     Объявляет — FOptionalCacheRecord ExistingRecord = FCacheRecord::Load(ExistingRecordPackage);
597     Объявляет — const auto MakeValueTuple = [&RequestWithStats](const FValueWithId& Value) -> TTuple<FValueId, FIoHash> { return !EnumHasAnyFlags(RequestWithStats.Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? MakeTuple(Value.GetId(), Value.GetRawHash()) : TTuple<FValueId, FIoHash>{}; };
603     Если (ExistingRecord && !Algo::CompareBy(ExistingRecord.Get().GetValues(), RequestWithStats.Request.Record.GetValues(), MakeValueTuple))
605       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic record for %ls from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Record.GetKey()), *RequestWithStats.Request.Name)
610     Если (ExistingRecord && !Algo::Compare(ExistingRecord.Get().GetValues(), RequestWithStats.Request.Record.GetValues()))
612       Записывает в Response.Record значение ExistingRecord.Get()
616     Если (ExistingRecord && !ExistingRecord.Get().GetMeta().Equals(Response.Record.GetMeta()))
618       Записывает в Response.Record значение FCacheRecord::CreateByMove(Response.Record.GetKey(), CopyTemp(ExistingRecord.Get().GetMeta()), TArray<FValueWithId>(Response.Record.GetValues()))
626 Если (!EnumHasAnyFlags(RequestWithStats.Request.Policy.GetRecordPolicy(), ECachePolicy::SkipData) && Algo::AnyOf(Response.Record.GetValues(), [&RequestWithStats](const FValueWithId& Value) { return !Value.HasData() && !EnumHasAnyFlags(RequestWithStats.Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData); }))
632   Вызывает RequestTimer.Stop()
633   Вызывает ForwardAsGet(RequestWithStats)
634   Завершает вызов без значения
637 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Record.GetKey()), *RequestWithStats.Request.Name)
640 Вызывает RequestTimer.Stop()
641 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Ok)
642 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-943376"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::OnHit::__anonb592ecc30502

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 598 · function

```
TTuple<FValueId,FIoHash> UE::DerivedData::FZenCacheStore::FPutOp::OnHit::__anonb592ecc30502(const FValueWithId& Value)
```

Лямбда AST · строки 598–602

```
597 Захват лямбды — [&RequestWithStats]
599 Возвращает !EnumHasAnyFlags(RequestWithStats.Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? MakeTuple(Value.GetId(), Value.GetRawHash()) : TTuple<FValueId, FIoHash>{}
```

<a id="sym-943377"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::OnHit::__anonb592ecc30602

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 628 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::OnHit::__anonb592ecc30602(const FValueWithId& Value)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — [&RequestWithStats]
629 Возвращает !Value.HasData() && !EnumHasAnyFlags(RequestWithStats.Request.Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData)
```

<a id="sym-943378"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::OnMiss

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 645 · function

```
void UE::DerivedData::FZenCacheStore::FPutOp::OnMiss(const TRequestWithStats<FCachePutRequest> & RequestWithStats,FCbObject && DetailsObject)
```

AST · строки 645–663

```
647 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
648 Объявляет — FUtf8StringView DetailsMessage = DetailsObject[ANSITEXTVIEW("Message")].AsString();
649 Если (DetailsObject && !DetailsMessage.IsEmpty())
651   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed with message '%ls' for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<64>(DetailsMessage), *WriteToString<96>(RequestWithStats.Request.Record.GetKey()), *RequestWithStats.Request.Name)
654 Иначе
656   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Record.GetKey()), *RequestWithStats.Request.Name)
660 Вызывает RequestTimer.Stop()
661 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
662 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
```

<a id="sym-943379"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::OnCanceled

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 665 · function

```
void UE::DerivedData::FZenCacheStore::FPutOp::OnCanceled(const TRequestWithStats<FCachePutRequest> & RequestWithStats)
```

AST · строки 665–674

```
667 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
668 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed with canceled request for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Record.GetKey()), *RequestWithStats.Request.Name)
671 Вызывает RequestTimer.Stop()
672 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Canceled)
673 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Canceled))
```

<a id="sym-943380"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 676 · prototype

```
void UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet(const TRequestWithStats<FCachePutRequest> & RequestWithStats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943423)

<a id="sym-943381"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::FGetOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 689 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::FGetOp(FZenCacheStore & InCacheStore,IRequestOwner & InOwner,const TConstArrayView<FCacheGetRequest> InRequests,FOnCacheGetComplete && InOnComplete)
```

AST · строки 689–701

```
693 Инициализирует — : CacheStore(InCacheStore) , Owner(InOwner) , OnComplete(MoveTemp(InOnComplete))
697 Вызывает StartRequests(Requests, InRequests, [](const FCacheGetRequest& Request) { return Request.Key.Bucket; }, [](auto&) { return ERequestType::Record; }, ERequestOp::Get)
699 Вызывает TRACE_COUNTER_ADD(ZenDDC_Get, int64(Requests.Num()))
700 Вызывает TRACE_COUNTER_ADD(ZenDDC_CacheRecordRequestCountInFlight, int64(Requests.Num()))
```

<a id="sym-943382"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::FGetOp::__anonb592ecc30702

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 697 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::FGetOp::__anonb592ecc30702(const FCacheGetRequest& Request)
```

Лямбда AST · строки 697–697

```
697 Захват лямбды — []
697 Возвращает Request.Key.Bucket
```

<a id="sym-943383"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::FGetOp::__anonb592ecc30802

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 698 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::FGetOp::__anonb592ecc30802(auto&)
```

Лямбда AST · строки 698–698

```
698 Захват лямбды — []
698 Возвращает ERequestType::Record
```

<a id="sym-943384"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::~FGetOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 703 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::~FGetOp()
```

AST · строки 703–709

```
705 Вызывает TRACE_COUNTER_SUBTRACT(ZenDDC_CacheRecordRequestCountInFlight, int64(Requests.Num()))
707 Вызывает CacheStore.ConditionalEvaluatePerformance()
708 Вызывает CacheStore.ConditionalUpdateStorageSize()
```

<a id="sym-943385"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 711 · function

```
void UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests()
```

AST · строки 711–819

```
713 Объявляет — FRequestBarrier Barrier(Owner);
714 Вызывает ForEachBatch(CacheStore.CacheRecordBatchSize, Requests.Num(), [this](int32 BatchFirst, int32 BatchLast) { TConstArrayView<TRequestWithStats<FCacheGetRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1); FCbWriter BatchRequest; BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Method") << ANSITEXTVIEW("GetCacheRecords"); BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic); if (CacheStore.bIsLocalConnection) { BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences)); BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId()); } BatchRequest.BeginObject(ANSITEXTVIEW("Params")); { ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy.GetRecordPolicy(); BatchRequest << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy); BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace); BatchRequest.BeginArray(ANSITEXTVIEW("Requests")); for (const TRequestWithStats<FCacheGetRequest>& RequestWithStats : Batch) { FRequestTimer RequestTimer(RequestWithStats.Stats); BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Key") << RequestWithStats.Request.Key; if ((!RequestWithStats.Request.Policy.IsUniform()) || (RequestWithStats.Request.Policy.GetRecordPolicy() != BatchDefaultPolicy)) { BatchRequest << ANSITEXTVIEW("Policy") << RequestWithStats.Request.Policy; } } BatchRequest.EndObject(); } BatchRequest.EndArray(); } BatchRequest.EndObject(); } BatchRequest.EndObject(); FGetOp* OriginalOp = this; auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); FCbFieldViewIterator IncompleteFieldIt = ResponseObj[ANSITEXTVIEW("Incomplete")].AsArrayView().CreateViewIterator(); for (FCbField RecordField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++IncompleteFieldIt; ++RequestIndex; continue; } const TRequestWithStats<FCacheGetRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); const FCacheKey& Key = RequestWithStats.Request.Key; FOptionalCacheRecord Record; if (!RecordField.IsNull()) { Record = FCacheRecord::Load(Response, RecordField.AsObject()); } Record ? OnHit(RequestWithStats, MoveTemp(Record).Get(), IncompleteFieldIt.AsBool()) : OnMiss(RequestWithStats); ++IncompleteFieldIt; } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheRecords RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheRecords RPC: from %ls.\"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } }; CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete)); })
```

<a id="sym-943386"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests::__anonb592ecc30902

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 716 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests::__anonb592ecc30902(int32 BatchFirst, int32 BatchLast)
```

Лямбда AST · строки 716–818

```
715 Захват лямбды — [this]
717 Объявляет — TConstArrayView<TRequestWithStats<FCacheGetRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1);
719 Объявляет — FCbWriter BatchRequest;
720 Вызывает BatchRequest.BeginObject()
722 Операция — BatchRequest << ANSITEXTVIEW("Method") << ANSITEXTVIEW("GetCacheRecords")
723 Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic)
724 Если (CacheStore.bIsLocalConnection)
726   Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences))
727   Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId())
730 Вызывает BatchRequest.BeginObject(ANSITEXTVIEW("Params"))
732 Объявляет — ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy.GetRecordPolicy();
733 Операция — BatchRequest << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy)
734 Вызывает BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace)
736 Вызывает BatchRequest.BeginArray(ANSITEXTVIEW("Requests"))
737 Перебор — for (const TRequestWithStats<FCacheGetRequest>& RequestWithStats : Batch)
739   Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
740   Вызывает BatchRequest.BeginObject()
742   Операция — BatchRequest << ANSITEXTVIEW("Key") << RequestWithStats.Request.Key
744   Если ((!RequestWithStats.Request.Policy.IsUniform()) || (RequestWithStats.Request.Policy.GetRecordPolicy() != BatchDefaultPolicy))
746     Операция — BatchRequest << ANSITEXTVIEW("Policy") << RequestWithStats.Request.Policy
749   Вызывает BatchRequest.EndObject()
751 Вызывает BatchRequest.EndArray()
753 Вызывает BatchRequest.EndObject()
755 Вызывает BatchRequest.EndObject()
757 Объявляет — FGetOp* OriginalOp = this;
758 Объявляет — auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); FCbFieldViewIterator IncompleteFieldIt = ResponseObj[ANSITEXTVIEW("Incomplete")].AsArrayView().CreateViewIterator(); for (FCbField RecordField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++IncompleteFieldIt; ++RequestIndex; continue; } const TRequestWithStats<FCacheGetRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); const FCacheKey& Key = RequestWithStats.Request.Key; FOptionalCacheRecord Record; if (!RecordField.IsNull()) { Record = FCacheRecord::Load(Response, RecordField.AsObject()); } Record ? OnHit(RequestWithStats, MoveTemp(Record).Get(), IncompleteFieldIt.AsBool()) : OnMiss(RequestWithStats); ++IncompleteFieldIt; } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheRecords RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheRecords RPC: from %ls.\"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } };
817 Вызывает CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete))
```

<a id="sym-943387"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests::__anonb592ecc30902::__anonb592ecc30a02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 759 · function

```
UE::DerivedData::FZenCacheStore::FGetOp::IssueRequests::__anonb592ecc30902::__anonb592ecc30a02(const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText)
```

Лямбда AST · строки 759–815

```
758 Захват лямбды — [this, OpRef = TRefCountPtr<FGetOp>(OriginalOp), Batch]
760 Объявляет — const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled;
762 Объявляет — int32 RequestIndex = 0;
763 Если (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299)
765   Объявляет — const FCbObject& ResponseObj = Response.GetObject();
767   Объявляет — FCbFieldViewIterator IncompleteFieldIt = ResponseObj[ANSITEXTVIEW("Incomplete")].AsArrayView().CreateViewIterator();
768   Перебор — for (FCbField RecordField : ResponseObj[ANSITEXTVIEW("Result")])
770     Если (RequestIndex >= Batch.Num())
772       Операция — ++IncompleteFieldIt
773       Операция — ++RequestIndex
774       Переходит к следующей итерации — continue;
777     Объявляет — const TRequestWithStats<FCacheGetRequest>& RequestWithStats = Batch[RequestIndex++];
778     Записывает в RequestWithStats.Stats.Latency значение FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency())
780     Объявляет — const FCacheKey& Key = RequestWithStats.Request.Key;
781     Объявляет — FOptionalCacheRecord Record;
783     Если (!RecordField.IsNull())
785       Записывает в Record значение FCacheRecord::Load(Response, RecordField.AsObject())
787     Операция — Record ? OnHit(RequestWithStats, MoveTemp(Record).Get(), IncompleteFieldIt.AsBool()) : OnMiss(RequestWithStats)
788     Операция — ++IncompleteFieldIt
790   Если (RequestIndex != Batch.Num())
792     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheRecords RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse))
797 Иначе
797   Если (!bCanceled && (HttpResponse->GetStatusCode() != 404))
799     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheRecords RPC: from %ls.\"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData())
804 Перебор — for (const TRequestWithStats<FCacheGetRequest>& RequestWithStats : Batch.RightChop(RequestIndex))
806   Если (bCanceled)
808     Вызывает OnCanceled(RequestWithStats)
810   Иначе
812     Вызывает OnMiss(RequestWithStats)
```

<a id="sym-943388"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::OnHit

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 822 · function

```
void UE::DerivedData::FZenCacheStore::FGetOp::OnHit(const TRequestWithStats<FCacheGetRequest> & RequestWithStats,FCacheRecord && Record,bool bIncomplete)
```

AST · строки 822–888

```
824 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
825 Объявляет — FCacheRecordBuilder RecordBuilder(RequestWithStats.Request.Key);
827 Объявляет — const ECachePolicy RecordPolicy = RequestWithStats.Request.Policy.GetRecordPolicy();
828 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta))
830   Если (FCbObject Meta = Record.GetMeta())
832     Обновляет RequestWithStats.Stats.PhysicalReadSize операцией += с Meta.GetSize()
833     Вызывает RecordBuilder.SetMeta(MoveTemp(Meta))
837 Объявляет — EStatus Status = EStatus::Ok;
838 Объявляет — const bool bPartialRecord = EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord);
839 Если (bPartialRecord && bIncomplete)
844   Записывает в Status значение EStatus::Error
846 Перебор — for (const FValueWithId& Value : Record.GetValues())
848   Объявляет — const FValueId& Id = Value.GetId();
849   Объявляет — const ECachePolicy ValuePolicy = RequestWithStats.Request.Policy.GetValuePolicy(Value.GetId());
850   Объявляет — FValue Content;
851   Если (CacheStore.ValidateAndPrepareReceivedValue(RequestWithStats.Request.Name, RequestWithStats.Request.Key, Id, Value, ValuePolicy, Content, RequestWithStats.Stats))
859     Вызывает RecordBuilder.AddValue(Id, MoveTemp(Content))
861   Иначе
861     Если (bPartialRecord)
863       Записывает в Status значение EStatus::Error
864       Вызывает RecordBuilder.AddValue(Value)
866     Иначе
869       Вызывает RequestTimer.Stop()
870       Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
871       Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
872       Завершает вызов без значения
876 Если (Status == EStatus::Ok)
878   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
882 Вызывает RequestTimer.Stop()
883 Вызывает RequestWithStats.EndRequest(CacheStore, Status)
885 Вызывает TRACE_COUNTER_INCREMENT(ZenDDC_GetHit)
886 Вызывает TRACE_COUNTER_ADD(ZenDDC_BytesReceived, int64(RequestWithStats.Stats.PhysicalReadSize))
887 Вызывает OnComplete({RequestWithStats.Request.Name, RecordBuilder.Build(), RequestWithStats.Request.UserData, Status})
```

<a id="sym-943389"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::OnMiss

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 890 · function

```
void UE::DerivedData::FZenCacheStore::FGetOp::OnMiss(const TRequestWithStats<FCacheGetRequest> & RequestWithStats)
```

AST · строки 890–899

```
892 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
893 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
896 Вызывает RequestTimer.Stop()
897 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
898 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
```

<a id="sym-943390"></a>

## UE::DerivedData::FZenCacheStore::FGetOp::OnCanceled

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 901 · function

```
void UE::DerivedData::FZenCacheStore::FGetOp::OnCanceled(const TRequestWithStats<FCacheGetRequest> & RequestWithStats)
```

AST · строки 901–910

```
903 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
904 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with canceled request for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
907 Вызывает RequestTimer.Stop()
908 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Canceled)
909 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Canceled))
```

<a id="sym-943391"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 921 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp(FZenCacheStore & InCacheStore,IRequestOwner & InOwner,const TConstArrayView<FCachePutValueRequest> InRequests,FOnCachePutValueComplete && InOnComplete)
```

AST · строки 921–934

```
925 Инициализирует — : CacheStore(InCacheStore) , Owner(InOwner) , OnComplete(MoveTemp(InOnComplete))
929 Вызывает StartRequests(Requests, InRequests, [](const FCachePutValueRequest& Request) { return Request.Key.Bucket; }, [](auto&) { return ERequestType::Value; }, ERequestOp::Put)
931 Вызывает TRACE_COUNTER_ADD(ZenDDC_Put, int64(Requests.Num()))
932 Записывает в Batches значение TBatchView<const TRequestWithStats<FCachePutValueRequest>>(Requests, [this](const TRequestWithStats<FCachePutValueRequest>& NextRequest) { return BatchGroupingFilter(NextRequest.Request); })
```

<a id="sym-943392"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30b02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 929 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30b02(const FCachePutValueRequest& Request)
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — []
929 Возвращает Request.Key.Bucket
```

<a id="sym-943393"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30c02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 930 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30c02(auto&)
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — []
930 Возвращает ERequestType::Value
```

<a id="sym-943394"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30d02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 933 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::FPutValueOp::__anonb592ecc30d02(const TRequestWithStats<FCachePutValueRequest>& NextRequest)
```

Лямбда AST · строки 933–933

```
933 Захват лямбды — [this]
933 Возвращает BatchGroupingFilter(NextRequest.Request)
```

<a id="sym-943395"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::~FPutValueOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 936 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::~FPutValueOp()
```

AST · строки 936–940

```
938 Вызывает CacheStore.ConditionalEvaluatePerformance()
939 Вызывает CacheStore.ConditionalUpdateStorageSize()
```

<a id="sym-943396"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::IssueRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 942 · function

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::IssueRequests()
```

AST · строки 942–1043

```
944 Объявляет — FRequestBarrier Barrier(Owner);
945 Перебор — for (TArrayView<const TRequestWithStats<FCachePutValueRequest>> Batch : Batches)
947   Объявляет — FCbPackage BatchPackage;
948   Объявляет — FCbWriter BatchWriter;
949   Вызывает BatchWriter.BeginObject()
951   Операция — BatchWriter << ANSITEXTVIEW("Method") << ANSITEXTVIEW("PutCacheValues")
952   Вызывает BatchWriter.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic)
954   Вызывает BatchWriter.BeginObject(ANSITEXTVIEW("Params"))
956   Объявляет — ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy;
957   Операция — BatchWriter << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy)
958   Вызывает BatchWriter.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace)
960   Вызывает BatchWriter.BeginArray("Requests")
961   Перебор — for (const TRequestWithStats<FCachePutValueRequest>& RequestWithStats : Batch)
963     Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
964     Вызывает BatchWriter.BeginObject()
966     Операция — BatchWriter << ANSITEXTVIEW("Key") << RequestWithStats.Request.Key
967     Объявляет — const FValue& Value = RequestWithStats.Request.Value;
968     Вызывает BatchWriter.AddBinaryAttachment("RawHash", Value.GetRawHash())
969     Если (Value.HasData())
971       Вызывает BatchPackage.AddAttachment(FCbAttachment(Value.GetData()))
973     Если (RequestWithStats.Request.Policy != BatchDefaultPolicy)
975       Операция — BatchWriter << ANSITEXTVIEW("Policy") << WriteToString<128>(RequestWithStats.Request.Policy)
978     Вызывает BatchWriter.EndObject()
980   Вызывает BatchWriter.EndArray()
982   Вызывает BatchWriter.EndObject()
984   Вызывает BatchWriter.EndObject()
985   Вызывает BatchPackage.SetObject(BatchWriter.Save().AsObject())
987   Объявляет — auto OnRpcComplete = [this, OpRef = TRefCountPtr<FPutValueOp>(this), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); FCbFieldViewIterator DetailsFieldIt = ResponseObj[ANSITEXTVIEW("Details")].AsArrayView().CreateViewIterator(); for (FCbField ResponseField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++DetailsFieldIt; ++RequestIndex; continue; } const TRequestWithStats<FCachePutValueRequest>& RequestWithStats = Batch[RequestIndex++]; // Latency can't be measured for Put operations because it is intertwined with upload time. RequestWithStats.Stats.Latency = FMonotonicTimeSpan::Infinity(); const bool bPutSucceeded = ResponseField.AsBool(); bPutSucceeded ? OnHit(RequestWithStats, DetailsFieldIt.AsObjectView()) : OnMiss(RequestWithStats, DetailsFieldIt.AsObjectView()); ++DetailsFieldIt; } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from PutCacheValues RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from PutCacheValues RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCachePutValueRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats, FCbObjectView()); } } };
1041   Вызывает CacheStore.EnqueueAsyncRpc(Owner, BatchPackage, MoveTemp(OnRpcComplete))
```

<a id="sym-943397"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::IssueRequests::__anonb592ecc30e02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 988 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::IssueRequests::__anonb592ecc30e02(const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText)
```

Лямбда AST · строки 988–1039

```
987 Захват лямбды — [this, OpRef = TRefCountPtr<FPutValueOp>(this), Batch]
989 Объявляет — const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled;
991 Объявляет — int32 RequestIndex = 0;
992 Если (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299)
994   Объявляет — const FCbObject& ResponseObj = Response.GetObject();
995   Объявляет — FCbFieldViewIterator DetailsFieldIt = ResponseObj[ANSITEXTVIEW("Details")].AsArrayView().CreateViewIterator();
996   Перебор — for (FCbField ResponseField : ResponseObj[ANSITEXTVIEW("Result")])
998     Если (RequestIndex >= Batch.Num())
1000       Операция — ++DetailsFieldIt
1001       Операция — ++RequestIndex
1002       Переходит к следующей итерации — continue;
1005     Объявляет — const TRequestWithStats<FCachePutValueRequest>& RequestWithStats = Batch[RequestIndex++];
1008     Записывает в RequestWithStats.Stats.Latency значение FMonotonicTimeSpan::Infinity()
1010     Объявляет — const bool bPutSucceeded = ResponseField.AsBool();
1011     Операция — bPutSucceeded ? OnHit(RequestWithStats, DetailsFieldIt.AsObjectView()) : OnMiss(RequestWithStats, DetailsFieldIt.AsObjectView())
1012     Операция — ++DetailsFieldIt
1014   Если (RequestIndex != Batch.Num())
1016     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from PutCacheValues RPC: %d results expected, received %d, from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse))
1021 Иначе
1021   Если (!bCanceled && (HttpResponse->GetStatusCode() != 404))
1023     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from PutCacheValues RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData())
1028 Перебор — for (const TRequestWithStats<FCachePutValueRequest>& RequestWithStats : Batch.RightChop(RequestIndex))
1030   Если (bCanceled)
1032     Вызывает OnCanceled(RequestWithStats)
1034   Иначе
1036     Вызывает OnMiss(RequestWithStats, FCbObjectView())
```

<a id="sym-943398"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::BatchGroupingFilter

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1046 · function

```
EBatchView UE::DerivedData::FZenCacheStore::FPutValueOp::BatchGroupingFilter(const FCachePutValueRequest & NextRequest)
```

AST · строки 1046–1056

```
1048 Объявляет — uint64 ValueSize = sizeof(FCacheKey) + NextRequest.Value.GetData().GetCompressedSize();
1049 Обновляет BatchSize операцией += с ValueSize
1050 Если (BatchSize > CacheStore.MaxBatchPutKB*1024)
1052   Записывает в BatchSize значение ValueSize
1053   Возвращает EBatchView::NewBatch
1055 Возвращает EBatchView::Continue
```

<a id="sym-943399"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::OnHit

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1058 · function

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::OnHit(const TRequestWithStats<FCachePutValueRequest> & RequestWithStats,FCbObjectView DetailsObjectView)
```

AST · строки 1058–1098

```
1060 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1062 Вызывает RequestWithStats.Stats.AddLogicalWrite(RequestWithStats.Request.Value)
1063 Обновляет RequestWithStats.Stats.PhysicalWriteSize операцией += с RequestWithStats.Request.Value.GetData().GetCompressedSize()
1065 Вызывает TRACE_COUNTER_INCREMENT(ZenDDC_PutHit)
1066 Вызывает TRACE_COUNTER_ADD(ZenDDC_BytesSent, RequestWithStats.Stats.PhysicalWriteSize)
1068 Объявляет — FCachePutValueResponse Response = RequestWithStats.Request.MakeResponse(EStatus::Ok);
1070 Если (DetailsObjectView)
1072   Объявляет — const FValue& Value = RequestWithStats.Request.Value;
1073   Объявляет — const FIoHash RawHash = DetailsObjectView["RawHash"].AsHash();
1074   Объявляет — const uint64 RawSize = DetailsObjectView["RawSize"].AsUInt64(MAX_uint64);
1076   Вызывает UE_CLOGF(!EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::NonDeterministic), LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic value " "with new hash %ls and existing hash %ls for %ls from '%ls'", *CacheStore.GetName(), *WriteToString<48>(Value.GetRawHash()), *WriteToString<48>(RawHash), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1082   Записывает в Response.Value значение FValue(RawHash, RawSize)
1085 Если (!EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData) && !Response.Value.HasData())
1087   Вызывает RequestTimer.Stop()
1088   Вызывает ForwardAsGet(RequestWithStats)
1089   Завершает вызов без значения
1092 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1095 Вызывает RequestTimer.Stop()
1096 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Ok)
1097 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-943400"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::OnMiss

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1100 · function

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::OnMiss(const TRequestWithStats<FCachePutValueRequest> & RequestWithStats,FCbObjectView DetailsObjectView)
```

AST · строки 1100–1118

```
1102 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1103 Объявляет — FUtf8StringView DetailsMessage = DetailsObjectView[ANSITEXTVIEW("Message")].AsString();
1104 Если (DetailsObjectView && !DetailsMessage.IsEmpty())
1106   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed for '%ls' from '%ls' with message '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name, *WriteToString<64>(DetailsMessage))
1109 Иначе
1111   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1115 Вызывает RequestTimer.Stop()
1116 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
1117 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
```

<a id="sym-943401"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::OnCanceled

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1120 · function

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::OnCanceled(const TRequestWithStats<FCachePutValueRequest> & RequestWithStats)
```

AST · строки 1120–1129

```
1122 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1123 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed with canceled request for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1126 Вызывает RequestTimer.Stop()
1127 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Canceled)
1128 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Canceled))
```

<a id="sym-943402"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1131 · prototype

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet(const TRequestWithStats<FCachePutValueRequest> & RequestWithStats)
```

[Разбор связанной реализации](symbols-0944.md#sym-943426)

<a id="sym-943403"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1144 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp(FZenCacheStore & InCacheStore,IRequestOwner & InOwner,const TConstArrayView<FCacheGetValueRequest> InRequests,FOnCacheGetValueComplete && InOnComplete)
```

AST · строки 1144–1156

```
1148 Инициализирует — : CacheStore(InCacheStore) , Owner(InOwner) , OnComplete(MoveTemp(InOnComplete))
1152 Вызывает StartRequests(Requests, InRequests, [](const FCacheGetValueRequest& Request) { return Request.Key.Bucket; }, [](auto&) { return ERequestType::Value; }, ERequestOp::Get)
1154 Вызывает TRACE_COUNTER_ADD(ZenDDC_Get, (int64)Requests.Num())
1155 Вызывает TRACE_COUNTER_ADD(ZenDDC_CacheRecordRequestCountInFlight, int64(Requests.Num()))
```

<a id="sym-943404"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp::__anonb592ecc30f02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1152 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp::__anonb592ecc30f02(const FCacheGetValueRequest& Request)
```

Лямбда AST · строки 1152–1152

```
1152 Захват лямбды — []
1152 Возвращает Request.Key.Bucket
```

<a id="sym-943405"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp::__anonb592ecc31002

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1153 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::FGetValueOp::__anonb592ecc31002(auto&)
```

Лямбда AST · строки 1153–1153

```
1153 Захват лямбды — []
1153 Возвращает ERequestType::Value
```

<a id="sym-943406"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::~FGetValueOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1158 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::~FGetValueOp()
```

AST · строки 1158–1164

```
1160 Вызывает TRACE_COUNTER_SUBTRACT(ZenDDC_CacheRecordRequestCountInFlight, int64(Requests.Num()))
1162 Вызывает CacheStore.ConditionalEvaluatePerformance()
1163 Вызывает CacheStore.ConditionalUpdateStorageSize()
```

<a id="sym-943407"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1166 · function

```
void UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests()
```

AST · строки 1166–1286

```
1168 Объявляет — FRequestBarrier Barrier(Owner);
1169 Вызывает ForEachBatch(CacheStore.CacheRecordBatchSize, Requests.Num(), [this](int32 BatchFirst, int32 BatchLast) { TConstArrayView<TRequestWithStats<FCacheGetValueRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1); FCbWriter BatchRequest; BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Method") << ANSITEXTVIEW("GetCacheValues"); BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic); if (CacheStore.bIsLocalConnection) { BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences)); BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId()); } BatchRequest.BeginObject(ANSITEXTVIEW("Params")); { ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy; BatchRequest << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy); BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace); BatchRequest.BeginArray("Requests"); for (const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats : Batch) { FRequestTimer RequestTimer(RequestWithStats.Stats); BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Key") << RequestWithStats.Request.Key; if (RequestWithStats.Request.Policy != BatchDefaultPolicy) { BatchRequest << ANSITEXTVIEW("Policy") << WriteToString<128>(RequestWithStats.Request.Policy); } } BatchRequest.EndObject(); } BatchRequest.EndArray(); } BatchRequest.EndObject(); } BatchRequest.EndObject(); FGetValueOp* OriginalOp = this; auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetValueOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); for (FCbFieldView ResultField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++RequestIndex; continue; } const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); FCbObjectView ResultObj = ResultField.AsObjectView(); TOptional<FValue> Value; if (FIoHash RawHash = ResultObj[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero()) { if (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData)) { if (uint64 RawSize = ResultObj[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); RawSize != MAX_uint64) { Value.Emplace(RawHash, RawSize); } } else { if (const FCbAttachment* Attachment = Response.FindAttachment(RawHash)) { const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary(); if (CompressedData.GetRawHash() == RawHash) { Value.Emplace(CompressedData); } } } } (bool)Value ? OnHit(RequestWithStats, MoveTemp(*Value)) : OnMiss(RequestWithStats); } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheValues RPC: %d results expected, received %d from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheValues RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } }; CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete)); })
```

<a id="sym-943408"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests::__anonb592ecc31102

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1171 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests::__anonb592ecc31102(int32 BatchFirst, int32 BatchLast)
```

Лямбда AST · строки 1171–1285

```
1170 Захват лямбды — [this]
1172 Объявляет — TConstArrayView<TRequestWithStats<FCacheGetValueRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1);
1174 Объявляет — FCbWriter BatchRequest;
1175 Вызывает BatchRequest.BeginObject()
1177 Операция — BatchRequest << ANSITEXTVIEW("Method") << ANSITEXTVIEW("GetCacheValues")
1178 Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic)
1179 Если (CacheStore.bIsLocalConnection)
1181   Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences))
1182   Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId())
1185 Вызывает BatchRequest.BeginObject(ANSITEXTVIEW("Params"))
1187 Объявляет — ECachePolicy BatchDefaultPolicy = Batch[0].Request.Policy;
1188 Операция — BatchRequest << ANSITEXTVIEW("DefaultPolicy") << *WriteToString<128>(BatchDefaultPolicy)
1189 Вызывает BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace)
1191 Вызывает BatchRequest.BeginArray("Requests")
1192 Перебор — for (const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats : Batch)
1194   Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1195   Вызывает BatchRequest.BeginObject()
1197   Операция — BatchRequest << ANSITEXTVIEW("Key") << RequestWithStats.Request.Key
1198   Если (RequestWithStats.Request.Policy != BatchDefaultPolicy)
1200     Операция — BatchRequest << ANSITEXTVIEW("Policy") << WriteToString<128>(RequestWithStats.Request.Policy)
1203   Вызывает BatchRequest.EndObject()
1205 Вызывает BatchRequest.EndArray()
1207 Вызывает BatchRequest.EndObject()
1209 Вызывает BatchRequest.EndObject()
1211 Объявляет — FGetValueOp* OriginalOp = this;
1212 Объявляет — auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetValueOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); for (FCbFieldView ResultField : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++RequestIndex; continue; } const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); FCbObjectView ResultObj = ResultField.AsObjectView(); TOptional<FValue> Value; if (FIoHash RawHash = ResultObj[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero()) { if (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData)) { if (uint64 RawSize = ResultObj[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); RawSize != MAX_uint64) { Value.Emplace(RawHash, RawSize); } } else { if (const FCbAttachment* Attachment = Response.FindAttachment(RawHash)) { const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary(); if (CompressedData.GetRawHash() == RawHash) { Value.Emplace(CompressedData); } } } } (bool)Value ? OnHit(RequestWithStats, MoveTemp(*Value)) : OnMiss(RequestWithStats); } if (RequestIndex != Batch.Num()) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheValues RPC: %d results expected, received %d from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse)); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheValues RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } };
1284 Вызывает CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete))
```

<a id="sym-943409"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests::__anonb592ecc31102::__anonb592ecc31202

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1213 · function

```
UE::DerivedData::FZenCacheStore::FGetValueOp::IssueRequests::__anonb592ecc31102::__anonb592ecc31202(const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText)
```

Лямбда AST · строки 1213–1282

```
1212 Захват лямбды — [this, OpRef = TRefCountPtr<FGetValueOp>(OriginalOp), Batch]
1214 Объявляет — const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled;
1216 Объявляет — int32 RequestIndex = 0;
1217 Если (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299)
1219   Объявляет — const FCbObject& ResponseObj = Response.GetObject();
1221   Перебор — for (FCbFieldView ResultField : ResponseObj[ANSITEXTVIEW("Result")])
1223     Если (RequestIndex >= Batch.Num())
1225       Операция — ++RequestIndex
1226       Переходит к следующей итерации — continue;
1229     Объявляет — const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats = Batch[RequestIndex++];
1230     Записывает в RequestWithStats.Stats.Latency значение FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency())
1232     Объявляет — FCbObjectView ResultObj = ResultField.AsObjectView();
1233     Объявляет — TOptional<FValue> Value;
1234     Если (FIoHash RawHash = ResultObj[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero())
1236       Если (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData))
1238         Если (uint64 RawSize = ResultObj[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); RawSize != MAX_uint64)
1240           Вызывает Value.Emplace(RawHash, RawSize)
1243       Иначе
1245         Если (const FCbAttachment* Attachment = Response.FindAttachment(RawHash))
1247           Объявляет — const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary();
1248           Если (CompressedData.GetRawHash() == RawHash)
1250             Вызывает Value.Emplace(CompressedData)
1255     Операция — (bool)Value ? OnHit(RequestWithStats, MoveTemp(*Value)) : OnMiss(RequestWithStats)
1257   Если (RequestIndex != Batch.Num())
1259     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Invalid response received from GetCacheValues RPC: %d results expected, received %d from %ls", *CacheStore.GetName(), Batch.Num(), RequestIndex, *WriteToString<256>(*HttpResponse))
1264 Иначе
1264   Если (!bCanceled && (HttpResponse->GetStatusCode() != 404))
1266     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetCacheValues RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData())
1271 Перебор — for (const TRequestWithStats<FCacheGetValueRequest>& RequestWithStats : Batch.RightChop(RequestIndex))
1273   Если (bCanceled)
1275     Вызывает OnCanceled(RequestWithStats)
1277   Иначе
1279     Вызывает OnMiss(RequestWithStats)
```

<a id="sym-943410"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::OnHit

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1289 · function

```
void UE::DerivedData::FZenCacheStore::FGetValueOp::OnHit(const TRequestWithStats<FCacheGetValueRequest> & RequestWithStats,FValue && Value)
```

AST · строки 1289–1316

```
1291 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1292 Если (!CacheStore.ValidateAndPrepareReceivedValue(RequestWithStats.Request.Name, RequestWithStats.Request.Key, {}, Value, RequestWithStats.Request.Policy, Value, RequestWithStats.Stats))
1301   Вызывает RequestTimer.Stop()
1302   Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
1303   Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
1304   Завершает вызов без значения
1307 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1310 Вызывает RequestTimer.Stop()
1311 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Ok)
1313 Вызывает TRACE_COUNTER_INCREMENT(ZenDDC_GetHit)
1314 Вызывает TRACE_COUNTER_ADD(ZenDDC_BytesReceived, int64(RequestWithStats.Stats.PhysicalReadSize))
1315 Вызывает OnComplete({RequestWithStats.Request.Name, RequestWithStats.Request.Key, MoveTemp(Value), RequestWithStats.Request.UserData, EStatus::Ok})
```

<a id="sym-943411"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::OnMiss

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1318 · function

```
void UE::DerivedData::FZenCacheStore::FGetValueOp::OnMiss(const TRequestWithStats<FCacheGetValueRequest> & RequestWithStats)
```

AST · строки 1318–1327

```
1320 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1321 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1324 Вызывает RequestTimer.Stop()
1325 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
1326 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Error))
```

<a id="sym-943412"></a>

## UE::DerivedData::FZenCacheStore::FGetValueOp::OnCanceled

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1329 · function

```
void UE::DerivedData::FZenCacheStore::FGetValueOp::OnCanceled(const TRequestWithStats<FCacheGetValueRequest> & RequestWithStats)
```

AST · строки 1329–1338

```
1331 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1332 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with canceled request for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(RequestWithStats.Request.Key), *RequestWithStats.Request.Name)
1335 Вызывает RequestTimer.Stop()
1336 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Canceled)
1337 Вызывает OnComplete(RequestWithStats.Request.MakeResponse(EStatus::Canceled))
```

<a id="sym-943413"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1349 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp(FZenCacheStore & InCacheStore,IRequestOwner & InOwner,const TConstArrayView<FCacheGetChunkRequest> InRequests,FOnCacheGetChunkComplete && InOnComplete)
```

AST · строки 1349–1363

```
1353 Инициализирует — : CacheStore(InCacheStore) , Owner(InOwner) , OnComplete(MoveTemp(InOnComplete))
1357 Вызывает StartRequests(Requests, InRequests, [](const FCacheGetChunkRequest& Request) { return Request.Key.Bucket; }, [](const FCacheGetChunkRequest& Request) { return Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record; }, ERequestOp::GetChunk)
1360 Вызывает Algo::StableSortBy(Requests, &TRequestWithStats<FCacheGetChunkRequest>::Request, TChunkLess())
1361 Вызывает TRACE_COUNTER_ADD(ZenDDC_Get, int64(Requests.Num()))
1362 Вызывает TRACE_COUNTER_ADD(ZenDDC_ChunkRequestCountInFlight, int64(Requests.Num()))
```

<a id="sym-943414"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp::__anonb592ecc31302

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1357 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp::__anonb592ecc31302(const FCacheGetChunkRequest& Request)
```

Лямбда AST · строки 1357–1357

```
1357 Захват лямбды — []
1357 Возвращает Request.Key.Bucket
```

<a id="sym-943415"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp::__anonb592ecc31402

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1358 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::FGetChunksOp::__anonb592ecc31402(const FCacheGetChunkRequest& Request)
```

Лямбда AST · строки 1358–1358

```
1358 Захват лямбды — []
1358 Возвращает Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record
```

<a id="sym-943416"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::~FGetChunksOp

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1365 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::~FGetChunksOp()
```

AST · строки 1365–1371

```
1367 Вызывает TRACE_COUNTER_SUBTRACT(ZenDDC_ChunkRequestCountInFlight, int64(Requests.Num()))
1369 Вызывает CacheStore.ConditionalEvaluatePerformance()
1370 Вызывает CacheStore.ConditionalUpdateStorageSize()
```

<a id="sym-943417"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1373 · function

```
void UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests()
```

AST · строки 1373–1521

```
1375 Объявляет — FRequestBarrier Barrier(Owner);
1376 Вызывает ForEachBatch(CacheStore.CacheChunksBatchSize, Requests.Num(), [this](int32 BatchFirst, int32 BatchLast) { TConstArrayView<TRequestWithStats<FCacheGetChunkRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1); FCbWriter BatchRequest; BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Method") << "GetCacheChunks"; BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic); uint32_t AcceptFlags = static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowPartialCacheChunks); if (CacheStore.bIsLocalConnection) { AcceptFlags |= static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences); BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId()); } BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), AcceptFlags); BatchRequest.BeginObject(ANSITEXTVIEW("Params")); { ECachePolicy DefaultPolicy = Batch[0].Request.Policy; BatchRequest << ANSITEXTVIEW("DefaultPolicy") << WriteToString<128>(DefaultPolicy); BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace); BatchRequest.BeginArray(ANSITEXTVIEW("ChunkRequests")); for (const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats : Batch) { FRequestTimer RequestTimer(RequestWithStats.Stats); const FCacheGetChunkRequest& Request = RequestWithStats.Request; BatchRequest.BeginObject(); { BatchRequest << ANSITEXTVIEW("Key") << Request.Key; if (Request.Id.IsValid()) { BatchRequest.AddObjectId(ANSITEXTVIEW("ValueId"), Request.Id); } if (Request.RawOffset != 0) { BatchRequest << ANSITEXTVIEW("RawOffset") << Request.RawOffset; } if (Request.RawSize != MAX_uint64) { BatchRequest << ANSITEXTVIEW("RawSize") << Request.RawSize; } if (!Request.RawHash.IsZero()) { BatchRequest << ANSITEXTVIEW("ChunkId") << Request.RawHash; } if (Request.Policy != DefaultPolicy) { BatchRequest << ANSITEXTVIEW("Policy") << WriteToString<128>(Request.Policy); } } BatchRequest.EndObject(); } BatchRequest.EndArray(); } BatchRequest.EndObject(); } BatchRequest.EndObject(); FGetChunksOp* OriginalOp = this; auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetChunksOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); for (FCbFieldView ResultView : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++RequestIndex; continue; } const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); bool bSucceeded = false; FIoHash RawHash; uint64 RawSize = 0; FSharedBuffer RequestedBytes; const FCacheGetChunkRequest& Request = RequestWithStats.Request; if (RawHash = ResultView[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero()) { if (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData)) { if (uint64 TotalSize = ResultView[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); TotalSize != MAX_uint64) { RawSize = FMath::Min(Request.RawSize, TotalSize - FMath::Min(Request.RawOffset, TotalSize)); bSucceeded = true; } } else { const FIoHash FragmentHash = ResultView[ANSITEXTVIEW("FragmentHash")].AsHash(); const uint64 FragmentOffset = ResultView[ANSITEXTVIEW("FragmentOffset")].AsUInt64(0); const bool bFragment = !FragmentHash.IsZero(); if (const FCbAttachment* Attachment = Response.FindAttachment(bFragment ? FragmentHash : RawHash)) { const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary(); if (CompressedData && (bFragment || CompressedData.GetRawHash() == RawHash)) { const uint64 OffsetInFragment = Request.RawOffset - FragmentOffset; RawSize = FMath::Min(CompressedData.GetRawSize() - OffsetInFragment, Request.RawSize); RequestedBytes = FCompressedBufferReader(CompressedData).Decompress(OffsetInFragment, RawSize); bSucceeded = RequestedBytes.GetSize() == RawSize; } } else if (!bFragment) { // An out-of-bounds access will respond with no buffer. RequestedBytes = FUniqueBuffer::Alloc(0).MoveToShared(); bSucceeded = true; } } } bSucceeded ? OnHit(RequestWithStats, MoveTemp(RawHash), RawSize, MoveTemp(RequestedBytes)) : OnMiss(RequestWithStats); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetChunks RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } }; CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete)); })
```

<a id="sym-943418"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests::__anonb592ecc31502

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1378 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests::__anonb592ecc31502(int32 BatchFirst, int32 BatchLast)
```

Лямбда AST · строки 1378–1520

```
1377 Захват лямбды — [this]
1379 Объявляет — TConstArrayView<TRequestWithStats<FCacheGetChunkRequest>> Batch(Requests.GetData() + BatchFirst, BatchLast - BatchFirst + 1);
1381 Объявляет — FCbWriter BatchRequest;
1382 Вызывает BatchRequest.BeginObject()
1384 Операция — BatchRequest << ANSITEXTVIEW("Method") << "GetCacheChunks"
1385 Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Accept"), Zen::Http::kCbPkgMagic)
1386 Объявляет — uint32_t AcceptFlags = static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowPartialCacheChunks);
1387 Если (CacheStore.bIsLocalConnection)
1389   Обновляет AcceptFlags операцией |= с static_cast<uint32_t>(Zen::Http::RpcAcceptOptions::kAllowLocalReferences)
1390   Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("Pid"), FPlatformProcess::GetCurrentProcessId())
1392 Вызывает BatchRequest.AddInteger(ANSITEXTVIEW("AcceptFlags"), AcceptFlags)
1394 Вызывает BatchRequest.BeginObject(ANSITEXTVIEW("Params"))
1396 Объявляет — ECachePolicy DefaultPolicy = Batch[0].Request.Policy;
1397 Операция — BatchRequest << ANSITEXTVIEW("DefaultPolicy") << WriteToString<128>(DefaultPolicy)
1398 Вызывает BatchRequest.AddString(ANSITEXTVIEW("Namespace"), CacheStore.Namespace)
1400 Вызывает BatchRequest.BeginArray(ANSITEXTVIEW("ChunkRequests"))
1401 Перебор — for (const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats : Batch)
1403   Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1404   Объявляет — const FCacheGetChunkRequest& Request = RequestWithStats.Request;
1405   Вызывает BatchRequest.BeginObject()
1407   Операция — BatchRequest << ANSITEXTVIEW("Key") << Request.Key
1409   Если (Request.Id.IsValid())
1411     Вызывает BatchRequest.AddObjectId(ANSITEXTVIEW("ValueId"), Request.Id)
1413   Если (Request.RawOffset != 0)
1415     Операция — BatchRequest << ANSITEXTVIEW("RawOffset") << Request.RawOffset
1417   Если (Request.RawSize != MAX_uint64)
1419     Операция — BatchRequest << ANSITEXTVIEW("RawSize") << Request.RawSize
1421   Если (!Request.RawHash.IsZero())
1423     Операция — BatchRequest << ANSITEXTVIEW("ChunkId") << Request.RawHash
1425   Если (Request.Policy != DefaultPolicy)
1427     Операция — BatchRequest << ANSITEXTVIEW("Policy") << WriteToString<128>(Request.Policy)
1430   Вызывает BatchRequest.EndObject()
1432 Вызывает BatchRequest.EndArray()
1434 Вызывает BatchRequest.EndObject()
1436 Вызывает BatchRequest.EndObject()
1438 Объявляет — FGetChunksOp* OriginalOp = this;
1439 Объявляет — auto OnRpcComplete = [this, OpRef = TRefCountPtr<FGetChunksOp>(OriginalOp), Batch](const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText) { const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled; int32 RequestIndex = 0; if (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299) { const FCbObject& ResponseObj = Response.GetObject(); for (FCbFieldView ResultView : ResponseObj[ANSITEXTVIEW("Result")]) { if (RequestIndex >= Batch.Num()) { ++RequestIndex; continue; } const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats = Batch[RequestIndex++]; RequestWithStats.Stats.Latency = FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency()); bool bSucceeded = false; FIoHash RawHash; uint64 RawSize = 0; FSharedBuffer RequestedBytes; const FCacheGetChunkRequest& Request = RequestWithStats.Request; if (RawHash = ResultView[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero()) { if (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData)) { if (uint64 TotalSize = ResultView[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); TotalSize != MAX_uint64) { RawSize = FMath::Min(Request.RawSize, TotalSize - FMath::Min(Request.RawOffset, TotalSize)); bSucceeded = true; } } else { const FIoHash FragmentHash = ResultView[ANSITEXTVIEW("FragmentHash")].AsHash(); const uint64 FragmentOffset = ResultView[ANSITEXTVIEW("FragmentOffset")].AsUInt64(0); const bool bFragment = !FragmentHash.IsZero(); if (const FCbAttachment* Attachment = Response.FindAttachment(bFragment ? FragmentHash : RawHash)) { const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary(); if (CompressedData && (bFragment || CompressedData.GetRawHash() == RawHash)) { const uint64 OffsetInFragment = Request.RawOffset - FragmentOffset; RawSize = FMath::Min(CompressedData.GetRawSize() - OffsetInFragment, Request.RawSize); RequestedBytes = FCompressedBufferReader(CompressedData).Decompress(OffsetInFragment, RawSize); bSucceeded = RequestedBytes.GetSize() == RawSize; } } else if (!bFragment) { // An out-of-bounds access will respond with no buffer. RequestedBytes = FUniqueBuffer::Alloc(0).MoveToShared(); bSucceeded = true; } } } bSucceeded ? OnHit(RequestWithStats, MoveTemp(RawHash), RawSize, MoveTemp(RequestedBytes)) : OnMiss(RequestWithStats); } } else if (!bCanceled && (HttpResponse->GetStatusCode() != 404)) { UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetChunks RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData()); } for (const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats : Batch.RightChop(RequestIndex)) { if (bCanceled) { OnCanceled(RequestWithStats); } else { OnMiss(RequestWithStats); } } };
1519 Вызывает CacheStore.EnqueueAsyncRpc(Owner, BatchRequest.Save().AsObject(), MoveTemp(OnRpcComplete))
```

<a id="sym-943419"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests::__anonb592ecc31502::__anonb592ecc31602

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1440 · function

```
UE::DerivedData::FZenCacheStore::FGetChunksOp::IssueRequests::__anonb592ecc31502::__anonb592ecc31602(const THttpUniquePtr<IHttpResponse>& HttpResponse, const FCbPackage& Response, FStringView ResponseText)
```

Лямбда AST · строки 1440–1518

```
1439 Захват лямбды — [this, OpRef = TRefCountPtr<FGetChunksOp>(OriginalOp), Batch]
1441 Объявляет — const bool bCanceled = !HttpResponse || HttpResponse->GetErrorCode() == EHttpErrorCode::Canceled;
1443 Объявляет — int32 RequestIndex = 0;
1444 Если (!bCanceled && HttpResponse->GetErrorCode() == EHttpErrorCode::None && HttpResponse->GetStatusCode() >= 200 && HttpResponse->GetStatusCode() <= 299)
1446   Объявляет — const FCbObject& ResponseObj = Response.GetObject();
1448   Перебор — for (FCbFieldView ResultView : ResponseObj[ANSITEXTVIEW("Result")])
1450     Если (RequestIndex >= Batch.Num())
1452       Операция — ++RequestIndex
1453       Переходит к следующей итерации — continue;
1455     Объявляет — const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats = Batch[RequestIndex++];
1456     Записывает в RequestWithStats.Stats.Latency значение FMonotonicTimeSpan::FromSeconds(HttpResponse->GetStats().GetLatency())
1458     Объявляет — bool bSucceeded = false;
1459     Объявляет — FIoHash RawHash;
1460     Объявляет — uint64 RawSize = 0;
1461     Объявляет — FSharedBuffer RequestedBytes;
1462     Объявляет — const FCacheGetChunkRequest& Request = RequestWithStats.Request;
1463     Если (RawHash = ResultView[ANSITEXTVIEW("RawHash")].AsHash(); !RawHash.IsZero())
1465       Если (EnumHasAnyFlags(RequestWithStats.Request.Policy, ECachePolicy::SkipData))
1467         Если (uint64 TotalSize = ResultView[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64); TotalSize != MAX_uint64)
1469           Записывает в RawSize значение FMath::Min(Request.RawSize, TotalSize - FMath::Min(Request.RawOffset, TotalSize))
1470           Записывает в bSucceeded значение true
1473       Иначе
1475         Объявляет — const FIoHash FragmentHash = ResultView[ANSITEXTVIEW("FragmentHash")].AsHash();
1476         Объявляет — const uint64 FragmentOffset = ResultView[ANSITEXTVIEW("FragmentOffset")].AsUInt64(0);
1477         Объявляет — const bool bFragment = !FragmentHash.IsZero();
1478         Если (const FCbAttachment* Attachment = Response.FindAttachment(bFragment ? FragmentHash : RawHash))
1480           Объявляет — const FCompressedBuffer& CompressedData = Attachment->AsCompressedBinary();
1481           Если (CompressedData && (bFragment || CompressedData.GetRawHash() == RawHash))
1483             Объявляет — const uint64 OffsetInFragment = Request.RawOffset - FragmentOffset;
1484             Записывает в RawSize значение FMath::Min(CompressedData.GetRawSize() - OffsetInFragment, Request.RawSize)
1485             Записывает в RequestedBytes значение FCompressedBufferReader(CompressedData).Decompress(OffsetInFragment, RawSize)
1486             Записывает в bSucceeded значение RequestedBytes.GetSize() == RawSize
1489         Иначе
1489           Если (!bFragment)
1492             Записывает в RequestedBytes значение FUniqueBuffer::Alloc(0).MoveToShared()
1493             Записывает в bSucceeded значение true
1497     Операция — bSucceeded ? OnHit(RequestWithStats, MoveTemp(RawHash), RawSize, MoveTemp(RequestedBytes)) : OnMiss(RequestWithStats)
1500 Иначе
1500   Если (!bCanceled && (HttpResponse->GetStatusCode() != 404))
1502     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Error response received from GetChunks RPC: from %ls. \"%.*ls\"", *CacheStore.GetName(), *WriteToString<256>(*HttpResponse), ResponseText.Len(), ResponseText.GetData())
1507 Перебор — for (const TRequestWithStats<FCacheGetChunkRequest>& RequestWithStats : Batch.RightChop(RequestIndex))
1509   Если (bCanceled)
1511     Вызывает OnCanceled(RequestWithStats)
1513   Иначе
1515     Вызывает OnMiss(RequestWithStats)
```

<a id="sym-943420"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::OnHit

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1524 · function

```
void UE::DerivedData::FZenCacheStore::FGetChunksOp::OnHit(const TRequestWithStats<FCacheGetChunkRequest> & RequestWithStats,FIoHash && RawHash,uint64 RawSize,FSharedBuffer && RequestedBytes)
```

AST · строки 1524–1542

```
1526 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1527 Объявляет — const FCacheGetChunkRequest& Request = RequestWithStats.Request;
1528 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
1532 Обновляет RequestWithStats.Stats.LogicalReadSize операцией += с RawSize
1533 Обновляет RequestWithStats.Stats.PhysicalReadSize операцией += с RequestedBytes.GetSize()
1535 Вызывает RequestTimer.Stop()
1536 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Ok)
1538 Вызывает TRACE_COUNTER_INCREMENT(ZenDDC_GetHit)
1539 Вызывает TRACE_COUNTER_ADD(ZenDDC_BytesReceived, int64(RequestWithStats.Stats.PhysicalReadSize))
1540 Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, MoveTemp(RawHash), MoveTemp(RequestedBytes), Request.UserData, EStatus::Ok})
```

<a id="sym-943421"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::OnMiss

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1544 · function

```
void UE::DerivedData::FZenCacheStore::FGetChunksOp::OnMiss(const TRequestWithStats<FCacheGetChunkRequest> & RequestWithStats)
```

AST · строки 1544–1554

```
1546 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1547 Объявляет — const FCacheGetChunkRequest& Request = RequestWithStats.Request;
1548 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value '%ls' for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<16>(Request.Id), *WriteToString<96>(Request.Key), *Request.Name)
1551 Вызывает RequestTimer.Stop()
1552 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Error)
1553 Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
```

<a id="sym-943422"></a>

## UE::DerivedData::FZenCacheStore::FGetChunksOp::OnCanceled

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1556 · function

```
void UE::DerivedData::FZenCacheStore::FGetChunksOp::OnCanceled(const TRequestWithStats<FCacheGetChunkRequest> & RequestWithStats)
```

AST · строки 1556–1566

```
1558 Объявляет — FRequestTimer RequestTimer(RequestWithStats.Stats);
1559 Объявляет — const FCacheGetChunkRequest& Request = RequestWithStats.Request;
1560 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with canceled request for '%ls' from '%ls'", *CacheStore.GetName(), *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
1563 Вызывает RequestTimer.Stop()
1564 Вызывает RequestWithStats.EndRequest(CacheStore, EStatus::Canceled)
1565 Вызывает OnComplete(Request.MakeResponse(EStatus::Canceled))
```

<a id="sym-943423"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1574 · function

```
void UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet(const TRequestWithStats<FCachePutRequest> & RequestWithStats)
```

Границы Ctags · строки 1574–1599

```
1576 Объявляет — const FCacheRecordPolicy Policy = RequestWithStats.Request.Policy.Transform([](ECachePolicy P) { return P | ECachePolicy::Query; });
1577 Объявляет — const FCacheGetRequest Request[]{{RequestWithStats.Request.Name, RequestWithStats.Request.Record.GetKey(), Policy, RequestWithStats.Request.UserData}};
1578 Объявляет — TRefCountPtr<FGetOp> GetOp = CacheStore.MakeAsyncOp<FGetOp>(CacheStore, Owner, MakeArrayView(Request), [this, OpRef = TRefCountPtr<FPutOp>(this), &RequestWithStats](FCacheGetResponse&& Response) { // A put of a partial record will lead to Error if the returned record is partial. // Convert Error to Ok if this was a put of a partial record. if (Response.Status == EStatus::Error && EnumHasAnyFlags(RequestWithStats.Request.Policy.GetRecordPolicy(), ECachePolicy::PartialRecord)) { Response.Status = EStatus::Ok; } UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put %ls for %ls from '%ls'", *CacheStore.GetName(), Response.Status == EStatus::Ok ? TEXT("complete") : Response.Status == EStatus::Canceled ? TEXT("failed with canceled request") : TEXT("failed"), *WriteToString<96>(Response.Record.GetKey()), *Response.Name); RequestWithStats.EndRequest(CacheStore, Response.Status); PRAGMA_DISABLE_DEPRECATION_WARNINGS; OnComplete({Response.Name, Response.Record.GetKey(), Response.Record, Response.UserData, Response.Status}); PRAGMA_ENABLE_DEPRECATION_WARNINGS; });
1598 Вызывает GetOp->IssueRequests()
```

<a id="sym-943424"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet::__anonb592ecc31702

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1576 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet::__anonb592ecc31702(ECachePolicy P)
```

Лямбда AST · строки 1576–1576

```
1576 Захват лямбды — []
1576 Возвращает P | ECachePolicy::Query
```

<a id="sym-943425"></a>

## UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet::__anonb592ecc31802

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1580 · function

```
UE::DerivedData::FZenCacheStore::FPutOp::ForwardAsGet::__anonb592ecc31802(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1580–1597

```
1579 Захват лямбды — [this, OpRef = TRefCountPtr<FPutOp>(this), &RequestWithStats]
1583 Если (Response.Status == EStatus::Error && EnumHasAnyFlags(RequestWithStats.Request.Policy.GetRecordPolicy(), ECachePolicy::PartialRecord))
1585   Записывает в Response.Status значение EStatus::Ok
1588 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put %ls for %ls from '%ls'", *CacheStore.GetName(), Response.Status == EStatus::Ok ? TEXT("complete") : Response.Status == EStatus::Canceled ? TEXT("failed with canceled request") : TEXT("failed"), *WriteToString<96>(Response.Record.GetKey()), *Response.Name)
1593 Вызывает RequestWithStats.EndRequest(CacheStore, Response.Status)
1594 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1595 Вызывает OnComplete({Response.Name, Response.Record.GetKey(), Response.Record, Response.UserData, Response.Status})
1596 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-943426"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1601 · function

```
void UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet(const TRequestWithStats<FCachePutValueRequest> & RequestWithStats)
```

Границы Ctags · строки 1601–1616

```
1603 Объявляет — const FCacheGetValueRequest Request[]{{RequestWithStats.Request.Name, RequestWithStats.Request.Key, RequestWithStats.Request.Policy | ECachePolicy::Query, RequestWithStats.Request.UserData}};
1604 Объявляет — TRefCountPtr<FGetValueOp> GetValueOp = CacheStore.MakeAsyncOp<FGetValueOp>(CacheStore, Owner, MakeArrayView(Request), [this, OpRef = TRefCountPtr<FPutValueOp>(this), &RequestWithStats](FCacheGetValueResponse&& Response) { UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put %ls for %ls from '%ls'", *CacheStore.GetName(), Response.Status == EStatus::Ok ? TEXT("complete") : Response.Status == EStatus::Canceled ? TEXT("failed with canceled request") : TEXT("failed"), *WriteToString<96>(Response.Key), *Response.Name); RequestWithStats.EndRequest(CacheStore, Response.Status); OnComplete({Response.Name, Response.Key, Response.Value, Response.UserData, Response.Status}); });
1615 Вызывает GetValueOp->IssueRequests()
```

<a id="sym-943427"></a>

## UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet::__anonb592ecc31902

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1606 · function

```
UE::DerivedData::FZenCacheStore::FPutValueOp::ForwardAsGet::__anonb592ecc31902(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 1606–1614

```
1605 Захват лямбды — [this, OpRef = TRefCountPtr<FPutValueOp>(this), &RequestWithStats]
1607 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put %ls for %ls from '%ls'", *CacheStore.GetName(), Response.Status == EStatus::Ok ? TEXT("complete") : Response.Status == EStatus::Canceled ? TEXT("failed with canceled request") : TEXT("failed"), *WriteToString<96>(Response.Key), *Response.Name)
1612 Вызывает RequestWithStats.EndRequest(CacheStore, Response.Status)
1613 Вызывает OnComplete({Response.Name, Response.Key, Response.Value, Response.UserData, Response.Status})
```

<a id="sym-943428"></a>

## UE::DerivedData::FZenCacheStore::FHealthReceiver::FHealthReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1621 · prototype

```
UE::DerivedData::FZenCacheStore::FHealthReceiver::FHealthReceiver(const FHealthReceiver &)
```

Явное объявление · строки 1621–1621

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-943429"></a>

## UE::DerivedData::FZenCacheStore::FHealthReceiver::operator =

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1622 · prototype

```
FHealthReceiver & UE::DerivedData::FZenCacheStore::FHealthReceiver::operator =(const FHealthReceiver &)
```

Явное объявление · строки 1622–1622

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-943430"></a>

## UE::DerivedData::FZenCacheStore::FHealthReceiver::FHealthReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1624 · function

```
UE::DerivedData::FZenCacheStore::FHealthReceiver::FHealthReceiver(EHealth & OutHealth,FString * OutResponseBody=nullptr,IHttpReceiver * InNext=nullptr)
```

AST · строки 1624–1630

```
1625 Инициализирует — : Health(OutHealth) , ResponseBody(OutResponseBody) , Next(InNext)
1629 Записывает в Health значение EHealth::Unknown
```

<a id="sym-943431"></a>

## UE::DerivedData::FZenCacheStore::FHealthReceiver::OnCreate

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1633 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FHealthReceiver::OnCreate(IHttpResponse & Response)
```

Применяет унарный оператор & к BodyReceiver и возвращает результат.

AST · строки 1633–1636

```
1635 Возвращает &BodyReceiver
```

<a id="sym-943432"></a>

## UE::DerivedData::FZenCacheStore::FHealthReceiver::OnComplete

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1638 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FHealthReceiver::OnComplete(IHttpResponse & Response)
```

AST · строки 1638–1655

```
1640 Объявляет — FUtf8StringView ResponseStringView(reinterpret_cast<const UTF8CHAR*>(BodyArray.GetData()), IntCastChecked<int32>(BodyArray.Num()));
1641 Если (ResponseStringView == UTF8TEXTVIEW("OK!"))
1643   Записывает в Health значение EHealth::Ok
1645 Иначе
1647   Записывает в Health значение EHealth::Error
1650 Если (ResponseBody)
1652   Записывает в *ResponseBody значение *WriteToString<64>(ResponseStringView)
1654 Возвращает Next
```

<a id="sym-943433"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::FAsyncHealthReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1668 · prototype

```
UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::FAsyncHealthReceiver(const FAsyncHealthReceiver &)
```

Явное объявление · строки 1668–1668

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-943434"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::operator =

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1669 · prototype

```
FAsyncHealthReceiver & UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::operator =(const FAsyncHealthReceiver &)
```

Явное объявление · строки 1669–1669

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-943435"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::FAsyncHealthReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1671 · function

```
UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::FAsyncHealthReceiver(THttpUniquePtr<IHttpRequest> && InRequest,IRequestOwner * InOwner,Zen::FZenServiceInstance & InZenServiceInstance,FOnHealthComplete && InOnHealthComplete)
```

AST · строки 1671–1683

```
1676 Инициализирует — : Request(MoveTemp(InRequest)) , Owner(InOwner) , ZenServiceInstance(InZenServiceInstance) , BaseReceiver(Health, nullptr, this) , OnHealthComplete(MoveTemp(InOnHealthComplete))
1682 Вызывает Request->SendAsync(this, Response)
```

<a id="sym-943436"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::SetPriority

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1688 · function

```
void UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::SetPriority(EPriority Priority)
```

AST · строки 1688–1688

```
1688 Пустое тело функции.
```

<a id="sym-943437"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::Cancel

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1689 · function

```
void UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::Cancel()
```

Передаёт управление Monitor->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1689–1689

```
1689 Вызывает Monitor->Cancel()
```

<a id="sym-943438"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::Wait

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1690 · function

```
void UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::Wait()
```

Передаёт управление Monitor->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1690–1690

```
1690 Вызывает Monitor->Wait()
```

<a id="sym-943439"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnCreate

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1694 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnCreate(IHttpResponse & LocalResponse)
```

AST · строки 1694–1699

```
1696 Записывает в Monitor значение LocalResponse.GetMonitor()
1697 Вызывает Owner->Begin(this)
1698 Возвращает &BaseReceiver
```

<a id="sym-943440"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::ShouldRetry

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1701 · function

```
bool UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::ShouldRetry(IHttpResponse & LocalResponse)
```

AST · строки 1701–1715

```
1703 Если ((LocalResponse.GetErrorCode() == EHttpErrorCode::Connect) || (LocalResponse.GetErrorCode() == EHttpErrorCode::TlsConnect) || (LocalResponse.GetErrorCode() == EHttpErrorCode::TimedOut))
1707   Если (ZenServiceInstance.IsServiceRunningLocally())
1709     Возвращает ZenServiceInstance.TryRecovery(Zen::FZenServiceInstance::ERecoveryMode::Soft)
1711   Возвращает true
1714 Возвращает false
```

<a id="sym-943441"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1717 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete(IHttpResponse & LocalResponse)
```

AST · строки 1717–1740

```
1719 Вызывает Owner->End(this, [Self = this, &LocalResponse] { if (Self->ShouldRetry(LocalResponse)) { new FAsyncHealthReceiver(MoveTemp(Self->Request), Self->Owner, Self->ZenServiceInstance, MoveTemp(Self->OnHealthComplete)); return; } Self->Request.Reset(); if (Self->OnHealthComplete) { // Launch a task for the completion function since it can execute arbitrary code. Self->Owner->LaunchTask(TEXT("ZenHealthComplete"), [Self = TRefCountPtr(Self)] { // Ensuring that the OnRpcComplete method is destroyed by the time we exit this method by moving it to a local scope variable FOnHealthComplete LocalOnComplete = MoveTemp(Self->OnHealthComplete); LocalOnComplete(Self->Response, Self->Health); }); } })
1739 Возвращает nullptr
```

<a id="sym-943442"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete::__anonb592ecc31a02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1720 · function

```
UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete::__anonb592ecc31a02
```

Лямбда AST · строки 1720–1738

```
1719 Захват лямбды — [Self = this, &LocalResponse]
1721 Если (Self->ShouldRetry(LocalResponse))
1723   Операция — new FAsyncHealthReceiver(MoveTemp(Self->Request), Self->Owner, Self->ZenServiceInstance, MoveTemp(Self->OnHealthComplete))
1724   Завершает вызов без значения
1727 Вызывает Self->Request.Reset()
1728 Если (Self->OnHealthComplete)
1731   Вызывает Self->Owner->LaunchTask(TEXT("ZenHealthComplete"), [Self = TRefCountPtr(Self)] { // Ensuring that the OnRpcComplete method is destroyed by the time we exit this method by moving it to a local scope variable FOnHealthComplete LocalOnComplete = MoveTemp(Self->OnHealthComplete); LocalOnComplete(Self->Response, Self->Health); })
```

<a id="sym-943443"></a>

## UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete::__anonb592ecc31a02::__anonb592ecc31b02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1732 · function

```
UE::DerivedData::FZenCacheStore::FAsyncHealthReceiver::OnComplete::__anonb592ecc31a02::__anonb592ecc31b02
```

Лямбда AST · строки 1732–1736

```
1731 Захват лямбды — [Self = TRefCountPtr(Self)]
1734 Объявляет — FOnHealthComplete LocalOnComplete = MoveTemp(Self->OnHealthComplete);
1735 Вызывает LocalOnComplete(Self->Response, Self->Health)
```

<a id="sym-943444"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::FRequestAsyncCbPackageReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1758 · prototype

```
UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::FRequestAsyncCbPackageReceiver(const FAsyncCbPackageReceiver &)
```

Явное объявление · строки 1758–1758

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-943445"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::operator =

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1759 · prototype

```
FRequestAsyncCbPackageReceiver & UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::operator =(const FAsyncCbPackageReceiver &)
```

Явное объявление · строки 1759–1759

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-943446"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::__anonb592ecc31c02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1769 · function

```
UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::__anonb592ecc31c02(FAsyncCbPackageReceiver* Receiver)
```

Лямбда AST · строки 1769–1774

```
1767 Захват лямбды — [Self = this, LocalOnComplete = MoveTemp(InOnComplete)]
1770 Вызывает Self->Owner->LaunchTask(TEXT("FRequestAsyncCbPackageReceiver::OnComplete"), [Self = TRefCountPtr(Self), InnerOnComplete = MoveTemp(LocalOnComplete)] { InnerOnComplete(Self->Response, Self->Package, Self->GetPayloadAsString()); })
```

<a id="sym-943447"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::__anonb592ecc31c02::__anonb592ecc31d02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1771 · function

```
UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::__anonb592ecc31c02::__anonb592ecc31d02
```

Лямбда AST · строки 1771–1773

```
1770 Захват лямбды — [Self = TRefCountPtr(Self), InnerOnComplete = MoveTemp(LocalOnComplete)]
1772 Вызывает InnerOnComplete(Self->Response, Self->Package, Self->GetPayloadAsString())
```

<a id="sym-943448"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::FRequestAsyncCbPackageReceiver

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1761 · function

```
UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::FRequestAsyncCbPackageReceiver(THttpUniquePtr<IHttpRequest> && InRequest,IRequestOwner * InOwner,Zen::FZenServiceInstance & InZenServiceInstance,FOnComplete && InOnComplete)
```

AST · строки 1761–1779

```
1766 Инициализирует — : FAsyncCbPackageReceiver(MoveTemp(InRequest), InZenServiceInstance, [Self = this, LocalOnComplete = MoveTemp(InOnComplete)] (FAsyncCbPackageReceiver* Receiver) mutable { Self->Owner->LaunchTask(TEXT("FRequestAsyncCbPackageReceiver::OnComplete"), [Self = TRefCountPtr(Self), InnerOnComplete = MoveTemp(LocalOnComplete)] { InnerOnComplete(Self->Response, Self->Package, Self->GetPayloadAsString()); }); }, /*MaxAttempts*/ 3, /*UseSoftRecovery*/ true) , Owner(InOwner)
1778 Пустое тело функции.
```

<a id="sym-943449"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::SetPriority

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1784 · function

```
void UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::SetPriority(EPriority Priority)
```

AST · строки 1784–1784

```
1784 Пустое тело функции.
```

<a id="sym-943450"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::Cancel

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1785 · function

```
void UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::Cancel()
```

AST · строки 1785–1785

```
1785 Вызывает CopyMonitorRef()->Cancel()
```

<a id="sym-943451"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::Wait

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1786 · function

```
void UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::Wait()
```

AST · строки 1786–1786

```
1786 Вызывает CopyMonitorRef()->Wait()
```

<a id="sym-943452"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnCreate

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1790 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnCreate(IHttpResponse & LocalResponse)
```

AST · строки 1790–1798

```
1793 Объявляет — TUniqueLock Lock(MonitorMutex);
1794 Записывает в Monitor значение LocalResponse.GetMonitor()
1796 Вызывает Owner->Begin(this)
1797 Возвращает FAsyncCbPackageReceiver::OnCreate(LocalResponse)
```

<a id="sym-943453"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnComplete

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1800 · function

```
IHttpReceiver * UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnComplete(IHttpResponse & LocalResponse)
```

AST · строки 1800–1807

```
1802 Вызывает Owner->End(this, [Self = this, &LocalResponse] { Self->FAsyncCbPackageReceiver::OnComplete(LocalResponse); })
1806 Возвращает nullptr
```

<a id="sym-943454"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnComplete::__anonb592ecc31e02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1803 · function

```
UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::OnComplete::__anonb592ecc31e02
```

Лямбда AST · строки 1803–1805

```
1802 Захват лямбды — [Self = this, &LocalResponse]
1804 Вызывает Self->FAsyncCbPackageReceiver::OnComplete(LocalResponse)
```

<a id="sym-943455"></a>

## UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::CopyMonitorRef

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1810 · function

```
TRefCountPtr<IHttpResponseMonitor> UE::DerivedData::FZenCacheStore::FRequestAsyncCbPackageReceiver::CopyMonitorRef()
```

AST · строки 1810–1814

```
1812 Объявляет — TUniqueLock Lock(MonitorMutex);
1813 Возвращает Monitor
```

<a id="sym-943456"></a>

## UE::DerivedData::FZenCacheStore::FZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1821 · function

```
UE::DerivedData::FZenCacheStore::FZenCacheStore(const FZenCacheStoreParams & InParams,ICacheStoreOwner & InStoreOwner)
```

AST · строки 1821–1829

```
1824 Инициализирует — : ZenService(*InParams.Host) , StoreOwner(InStoreOwner) , PerformanceEvaluationRequestOwner(EPriority::Low)
1828 Вызывает Initialize(InParams)
```

<a id="sym-943457"></a>

## UE::DerivedData::FZenCacheStore::FZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1831 · function

```
UE::DerivedData::FZenCacheStore::FZenCacheStore(UE::Zen::FServiceSettings && InSettings,const FZenCacheStoreParams & InParams,ICacheStoreOwner & InStoreOwner)
```

AST · строки 1831–1840

```
1835 Инициализирует — : ZenService(MoveTemp(InSettings)) , StoreOwner(InStoreOwner) , PerformanceEvaluationRequestOwner(EPriority::Low)
1839 Вызывает Initialize(InParams)
```

<a id="sym-943458"></a>

## UE::DerivedData::FZenCacheStore::~FZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1842 · function

```
UE::DerivedData::FZenCacheStore::~FZenCacheStore()
```

AST · строки 1842–1857

```
1844 Вызывает PerformanceEvaluationRequestOwner.Cancel()
1845 Если (PerformanceEvaluationThread.IsSet())
1847   Вызывает PerformanceEvaluationThreadShutdownEvent.Notify()
1848   Вызывает PerformanceEvaluationThread->Join()
1849   Вызывает PerformanceEvaluationThread.Reset()
1850   Вызывает PerformanceEvaluationThreadShutdownEvent.Reset()
1853 Если (StoreStats)
1855   Вызывает StoreOwner.DestroyStats(StoreStats)
```

<a id="sym-943459"></a>

## UE::DerivedData::FZenCacheStore::ReadyWait

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1859 · function

```
bool UE::DerivedData::FZenCacheStore::ReadyWait(const FZenCacheStoreParams & Params)
```

AST · строки 1859–1950

```
1861 Объявляет — const float ReadyWaitMs = GIsBuildMachine ? Params.ReadyWaitBuildMachineMs : Params.ReadyWaitMs;
1862 Объявляет — const bool bReadyWaitRetry = GIsBuildMachine ? Params.bReadyWaitRetryBuildMachine : Params.bReadyWaitRetry;
1864 Объявляет — const Zen::FZenServiceEndpoint& ZenServiceEndpoint = ZenService.GetInstance().GetEndpoint();
1866 Объявляет — bool bReady = false;
1867 Объявляет — uint64 ReadyWaitStartTime = FPlatformTime::Cycles64();
1868 Объявляет — TStringBuilder<64> ResultContext;
1870 Цикл с условием — while (true)
1872   Объявляет — uint64 LoopStartTime = FPlatformTime::Cycles64();
1873   Объявляет — uint32 ReadyWaitMsRemaining = static_cast<uint32>(FMath::Max<double>(0.0, ReadyWaitMs - FPlatformTime::ToMilliseconds64(LoopStartTime - ReadyWaitStartTime)));
1874   Если (ReadyWaitMsRemaining < 1)
1876     Выходит из ближайшего цикла или switch — break;
1880   Объявляет — FHttpClientParams ReadinessClientParams;
1881   Записывает в ReadinessClientParams.Version значение EHttpVersion::V2
1882   Записывает в ReadinessClientParams.MaxRequests значение 1
1883   Записывает в ReadinessClientParams.MinRequests значение 1
1885   Записывает в ReadinessClientParams.TotalTimeoutMs значение ReadyWaitMsRemaining
1886   Записывает в ReadinessClientParams.bBypassProxy значение Params.bBypassProxy
1887   Объявляет — THttpUniquePtr<IHttpClient> ReadinessClient = ConnectionPool->CreateClient(ReadinessClientParams);
1888   Объявляет — THttpUniquePtr<IHttpRequest> ReadinessRequest = ReadinessClient->TryCreateRequest({});
1889   Вызывает SetRequestUri(*ReadinessRequest, ANSITEXTVIEW("/health/ready"))
1890   Вызывает ReadinessRequest->SetMethod(EHttpMethod::Get)
1891   Вызывает ReadinessRequest->AddAcceptType(EHttpMediaType::Text)
1892   Объявляет — EHealth Health = EHealth::Unknown;
1893   Объявляет — FString ResponseString;
1894   Объявляет — FHealthReceiver HealthReceiver(Health, &ResponseString);
1895   Объявляет — THttpUniquePtr<IHttpResponse> ReadinessResponse;
1896   Вызывает ReadinessRequest->Send(&HealthReceiver, ReadinessResponse)
1898   Если (ReadinessResponse->GetErrorCode() == EHttpErrorCode::None && (ReadinessResponse->GetStatusCode() >= 200 && ReadinessResponse->GetStatusCode() <= 299))
1901     Записывает в bReady значение Health == EHealth::Ok
1902     Вызывает ResultContext.Reset()
1903     Вызывает ResultContext.Appendf(TEXT("Status: %s."), *ResponseString)
1905   Иначе
1907     Вызывает ResultContext.Reset()
1908     Вызывает ResultContext.Appendf(TEXT("ErrorCode: %s, Error: %s, Status: %d, Response: %s."), *WriteToString<16>(LexToString(ReadinessResponse->GetErrorCode())), ReadinessResponse->GetStatusCode() == 0 ? TEXT("") : *WriteToString<64>(ReadinessResponse->GetError()), ReadinessResponse->GetStatusCode(), *ResponseString)
1915   Если (bReady || !bReadyWaitRetry)
1917     Выходит из ближайшего цикла или switch — break;
1921   Объявляет — const double DesiredLoopDuration = FMath::Min<double>(100.0, (double)ReadyWaitMsRemaining);
1922   Вызывает FPlatformProcess::Sleep(static_cast<float>(FMath::Max<double>(0.0, DesiredLoopDuration - FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - LoopStartTime))/1000.0))
1925 Если (bReady)
1927   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Using ZenServer HTTP service at %ls with namespace %ls. %ls", *GetName(), ZenServiceEndpoint.GetName().GetData(), *Namespace, *ResultContext)
1931 Иначе
1933   Если (ZenService.GetInstance().IsServiceRunningLocally())
1935     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Unable to reach ZenServer HTTP service at %ls with namespace %ls. %ls", *GetName(), ZenServiceEndpoint.GetName().GetData(), *Namespace, *ResultContext)
1940   Иначе
1942     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Unable to reach ZenServer HTTP service at %ls with namespace %ls. %ls", *GetName(), ZenServiceEndpoint.GetName().GetData(), *Namespace, *ResultContext)
1949 Возвращает bReady
```

<a id="sym-943460"></a>

## UE::DerivedData::FZenCacheStore::Initialize

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 1952 · function

```
void UE::DerivedData::FZenCacheStore::Initialize(const FZenCacheStoreParams & Params)
```

AST · строки 1952–2052

```
1954 Записывает в NodeName значение Params.Name
1955 Вызывает LastPerformanceEvaluationTicks.store(FDateTime::UtcNow().GetTicks(), std::memory_order_relaxed)
1956 Вызывает LastStorageSizeUpdateTicks.store(FDateTime::UtcNow().GetTicks(), std::memory_order_relaxed)
1957 Записывает в Namespace значение Params.Namespace.ToLower()
1958 Если (Params.bNamespacedRpcEndpoint)
1960   Записывает в RpcUri значение WriteToAnsiString<64>(ANSITEXTVIEW("/z$/"), Namespace, ANSITEXTVIEW("/$rpc"))
1962 Иначе
1964   Записывает в RpcUri значение ANSITEXTVIEW("/z$/$rpc")
1967 Объявляет — const uint32 MaxConnections = uint32(FMath::Clamp(FPlatformMisc::NumberOfCoresIncludingHyperthreads(), 8, 64));
1968 Объявляет — constexpr uint32 RequestPoolSize = 128;
1969 Объявляет — constexpr uint32 RequestPoolOverflowSize = 128;
1971 Объявляет — FHttpConnectionPoolParams ConnectionPoolParams;
1972 Записывает в ConnectionPoolParams.MaxConnections значение MaxConnections
1973 Записывает в ConnectionPoolParams.MinConnections значение MaxConnections
1974 Записывает в ConnectionPool значение IHttpManager::Get().CreateConnectionPool(ConnectionPoolParams)
1976 Объявляет — bool bReady = ReadyWait(Params);
1978 Объявляет — FHttpClientParams ClientParams;
1979 Записывает в ClientParams.MaxRequests значение RequestPoolSize + RequestPoolOverflowSize
1980 Записывает в ClientParams.MinRequests значение RequestPoolSize
1981 Записывает в ClientParams.LowSpeedLimit значение 1
1982 Записывает в ClientParams.LowSpeedTime значение 25
1983 Записывает в ClientParams.bBypassProxy значение Params.bBypassProxy
1984 Вызывает RequestQueue.Initialize(*ConnectionPool, ClientParams)
1986 Записывает в bIsLocalConnection значение ZenService.GetInstance().IsServiceRunningLocally() || ZenService.GetInstance().GetServiceSettings().IsAutoLaunch()
1987 Записывает в bIsUsable значение true
1991 Объявляет — bool bLocal = Params.bLocal.Get(bIsLocalConnection);
1995 Объявляет — bool bRemote = Params.bRemote.Get(!bIsLocalConnection);
1997 Записывает в DeactivateAtMs значение Params.DeactivateAtMs
1999 Объявляет — ECacheStoreFlags Flags = ECacheStoreFlags::None;
2000 Обновляет Flags операцией |= с Params.bWriteOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Query
2001 Обновляет Flags операцией |= с Params.bReadOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Store
2002 Обновляет Flags операцией |= с bLocal ? ECacheStoreFlags::Local : ECacheStoreFlags::None
2003 Обновляет Flags операцией |= с bRemote ? ECacheStoreFlags::Remote : ECacheStoreFlags::None
2005 Записывает в OperationalFlags значение Flags
2007 Если (!bReady)
2009   Записывает в Flags значение OperationalFlags & ~(ECacheStoreFlags::Store | ECacheStoreFlags::Query)
2010   Если (bIsLocalConnection)
2012     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Readiness check failed. " "It will be deactivated until responsiveness improves. " "If this is consistent, consider disabling this cache store through " "the use of the '-ddc=NoZenLocalFallback' or '-ddc=InstalledNoZenLocalFallback' " "commandline arguments.", *GetName())
2020   Иначе
2022     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Readiness check failed. " "It will be deactivated until responsiveness improves. " "If this is consistent, consider disabling this cache store through " "environment variables or other configuration.", *GetName())
2029   Вызывает bDeactivatedForPerformance.store(true, std::memory_order_relaxed)
2032 Вызывает StoreOwner.Add(NodeName, this, Flags)
2033 Объявляет — TStringBuilder<256> Path(InPlace, ZenService.GetInstance().GetPath(), TEXTVIEW(" ("), Namespace, TEXTVIEW(")"));
2034 Записывает в StoreStats значение StoreOwner.CreateStats(this, Flags, TEXT("Zen"), *Params.Name, Path)
2035 Записывает в bTryEvaluatePerformance значение !GIsBuildMachine && (StoreStats != nullptr) && (DeactivateAtMs > 0.0f)
2037 Вызывает StoreStats->SetAttribute(TEXTVIEW("Namespace"), Namespace)
2039 Если (!bReady)
2041   Вызывает UpdateStatus()
2042   Вызывает ActivatePerformanceEvaluationThread()
2046 Объявляет — Zen::FZenCacheStats ZenStats;
2047 Вызывает ZenService.GetInstance().GetCacheStats(ZenStats)
2049 Записывает в MaxBatchPutKB значение Params.MaxBatchPutKB
2050 Записывает в CacheRecordBatchSize значение Params.RecordBatchSize
2051 Записывает в CacheChunksBatchSize значение Params.ChunksBatchSize
```

<a id="sym-943461"></a>

## UE::DerivedData::FZenCacheStore::IsServiceReady

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2054 · function

```
bool UE::DerivedData::FZenCacheStore::IsServiceReady()
```

AST · строки 2054–2057

```
2056 Возвращает ZenService.GetInstance().IsServiceReady()
```

<a id="sym-943462"></a>

## UE::DerivedData::FZenCacheStore::SaveRpcPackage

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2059 · function

```
FCompositeBuffer UE::DerivedData::FZenCacheStore::SaveRpcPackage(const FCbPackage & Package)
```

AST · строки 2059–2065

```
2061 Объявляет — FLargeMemoryWriter Memory;
2062 Вызывает Zen::Http::SaveCbPackage(Package, Memory)
2063 Объявляет — uint64 PackageMemorySize = Memory.TotalSize();
2064 Возвращает FCompositeBuffer(FSharedBuffer::TakeOwnership(Memory.ReleaseOwnership(), PackageMemorySize, FMemory::Free))
```

<a id="sym-943463"></a>

## UE::DerivedData::FZenCacheStore::CreateRpcRequest

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2067 · function

```
void UE::DerivedData::FZenCacheStore::CreateRpcRequest(IRequestOwner & Owner,FHttpRequestQueue::FOnRequest && OnRequest)
```

AST · строки 2067–2079

```
2069 Вызывает RequestQueue.CreateRequestAsync(Owner, {}, [this, OnRequest = MoveTemp(OnRequest)](THttpUniquePtr<IHttpRequest>&& Request) { if (Request) { SetRequestUri(*Request, RpcUri); Request->SetMethod(EHttpMethod::Post); Request->AddAcceptType(EHttpMediaType::CbPackage); } OnRequest(MoveTemp(Request)); })
```

<a id="sym-943464"></a>

## UE::DerivedData::FZenCacheStore::CreateRpcRequest::__anonb592ecc31f02

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2070 · function

```
UE::DerivedData::FZenCacheStore::CreateRpcRequest::__anonb592ecc31f02(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 2070–2078

```
2069 Захват лямбды — [this, OnRequest = MoveTemp(OnRequest)]
2071 Если (Request)
2073   Вызывает SetRequestUri(*Request, RpcUri)
2074   Вызывает Request->SetMethod(EHttpMethod::Post)
2075   Вызывает Request->AddAcceptType(EHttpMediaType::CbPackage)
2077 Вызывает OnRequest(MoveTemp(Request))
```

<a id="sym-943465"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2081 · function

```
void UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc(IRequestOwner & Owner,FCbObject RequestObject,FOnRpcComplete && OnComplete)
```

AST · строки 2081–2100

```
2083 Вызывает CreateRpcRequest(Owner, [this, &Owner, RequestObject, OnComplete = MoveTemp(OnComplete)](THttpUniquePtr<IHttpRequest>&& Request) mutable { if (UNLIKELY(!Request)) { OnComplete({}, {}, {}); return; } Request->SetContentType(EHttpMediaType::CbObject); Request->SetBody(RequestObject.GetBuffer().MakeOwned()); // Receiver will self-delete FRequestAsyncCbPackageReceiver* Receiver = new FRequestAsyncCbPackageReceiver( MoveTemp(Request), &Owner, ZenService.GetInstance(), MoveTemp(OnComplete)); Receiver->SendAsync(); })
```

<a id="sym-943466"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc::__anonb592ecc32002

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2084 · function

```
UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc::__anonb592ecc32002(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 2084–2099

```
2083 Захват лямбды — [this, &Owner, RequestObject, OnComplete = MoveTemp(OnComplete)]
2085 Если (UNLIKELY(!Request))
2087   Вызывает OnComplete({}, {}, {})
2088   Завершает вызов без значения
2090 Вызывает Request->SetContentType(EHttpMediaType::CbObject)
2091 Вызывает Request->SetBody(RequestObject.GetBuffer().MakeOwned())
2093 Объявляет — FRequestAsyncCbPackageReceiver* Receiver = new FRequestAsyncCbPackageReceiver( MoveTemp(Request), &Owner, ZenService.GetInstance(), MoveTemp(OnComplete));
2098 Вызывает Receiver->SendAsync()
```

<a id="sym-943467"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2102 · function

```
void UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc(IRequestOwner & Owner,const FCbPackage & RequestPackage,FOnRpcComplete && OnComplete)
```

AST · строки 2102–2121

```
2104 Вызывает CreateRpcRequest(Owner, [this, &Owner, RequestPackage, OnComplete = MoveTemp(OnComplete)](THttpUniquePtr<IHttpRequest>&& Request) mutable { if (UNLIKELY(!Request)) { OnComplete({}, {}, {}); return; } Request->SetContentType(EHttpMediaType::CbPackage); Request->SetBody(SaveRpcPackage(RequestPackage)); // Receiver will self-delete FRequestAsyncCbPackageReceiver* Receiver = new FRequestAsyncCbPackageReceiver( MoveTemp(Request), &Owner, ZenService.GetInstance(), MoveTemp(OnComplete)); Receiver->SendAsync(); })
```

<a id="sym-943468"></a>

## UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc::__anonb592ecc32102

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2105 · function

```
UE::DerivedData::FZenCacheStore::EnqueueAsyncRpc::__anonb592ecc32102(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 2105–2120

```
2104 Захват лямбды — [this, &Owner, RequestPackage, OnComplete = MoveTemp(OnComplete)]
2106 Если (UNLIKELY(!Request))
2108   Вызывает OnComplete({}, {}, {})
2109   Завершает вызов без значения
2111 Вызывает Request->SetContentType(EHttpMediaType::CbPackage)
2112 Вызывает Request->SetBody(SaveRpcPackage(RequestPackage))
2114 Объявляет — FRequestAsyncCbPackageReceiver* Receiver = new FRequestAsyncCbPackageReceiver( MoveTemp(Request), &Owner, ZenService.GetInstance(), MoveTemp(OnComplete));
2119 Вызывает Receiver->SendAsync()
```

<a id="sym-943469"></a>

## UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2123 · function

```
void UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread()
```

AST · строки 2123–2179

```
2125 Если (!PerformanceEvaluationThread.IsSet())
2127   Вызывает PerformanceEvaluationThread.Emplace(TEXT("ZenCacheStore Performance Evaluation"), [this] { while (!PerformanceEvaluationThreadShutdownEvent.WaitFor(FMonotonicTimeSpan::FromSeconds(30.0))) { IRequestOwner& Owner(PerformanceEvaluationRequestOwner); FRequestBarrier Barrier(Owner); RequestQueue.CreateRequestAsync(Owner, {}, [this, &Owner](THttpUniquePtr<IHttpRequest>&& Request) { if (UNLIKELY(!Request)) { return; } SetRequestUri(*Request, ANSITEXTVIEW("/health/ready")); Request->SetMethod(EHttpMethod::Get); Request->AddAcceptType(EHttpMediaType::Text); new FAsyncHealthReceiver(MoveTemp(Request), &Owner, ZenService.GetInstance(), [this, StartTime = FMonotonicTimePoint::Now()](const THttpUniquePtr<IHttpResponse>& HttpResponse, EHealth Health) { if (Health != EHealth::Ok) { // Any non-ok health means we hold off any possibility of reactivating and we don't add the lagency to the stats // as the failure may be client-side and instantaneous which will create an artificially low latency measurement. return; } const double LatencySec = HttpResponse->GetStats().GetLatency(); if (StoreStats) { StoreStats->AddLatency(StartTime, FMonotonicTimePoint::Now(), FMonotonicTimeSpan::FromSeconds(LatencySec)); } if (!bTryEvaluatePerformance || (LatencySec * 1000 <= DeactivateAtMs)) { if (PerformanceEvaluationThread.IsSet()) { PerformanceEvaluationThreadShutdownEvent.Notify(); } if (bDeactivatedForPerformance.load(std::memory_order_relaxed)) { StoreOwner.SetFlags(this, OperationalFlags); UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance has improved and meets minimum performance criteria. " "It will be reactivated now.", *GetName()); bDeactivatedForPerformance.store(false, std::memory_order_relaxed); UpdateStatus(); } } }); }); } })
```

<a id="sym-943470"></a>

## UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2128 · function

```
UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202
```

Лямбда AST · строки 2128–2177

```
2127 Захват лямбды — [this]
2129 Цикл с условием — while (!PerformanceEvaluationThreadShutdownEvent.WaitFor(FMonotonicTimeSpan::FromSeconds(30.0)))
2131   Объявляет — IRequestOwner& Owner(PerformanceEvaluationRequestOwner);
2132   Объявляет — FRequestBarrier Barrier(Owner);
2133   Вызывает RequestQueue.CreateRequestAsync(Owner, {}, [this, &Owner](THttpUniquePtr<IHttpRequest>&& Request) { if (UNLIKELY(!Request)) { return; } SetRequestUri(*Request, ANSITEXTVIEW("/health/ready")); Request->SetMethod(EHttpMethod::Get); Request->AddAcceptType(EHttpMediaType::Text); new FAsyncHealthReceiver(MoveTemp(Request), &Owner, ZenService.GetInstance(), [this, StartTime = FMonotonicTimePoint::Now()](const THttpUniquePtr<IHttpResponse>& HttpResponse, EHealth Health) { if (Health != EHealth::Ok) { // Any non-ok health means we hold off any possibility of reactivating and we don't add the lagency to the stats // as the failure may be client-side and instantaneous which will create an artificially low latency measurement. return; } const double LatencySec = HttpResponse->GetStats().GetLatency(); if (StoreStats) { StoreStats->AddLatency(StartTime, FMonotonicTimePoint::Now(), FMonotonicTimeSpan::FromSeconds(LatencySec)); } if (!bTryEvaluatePerformance || (LatencySec * 1000 <= DeactivateAtMs)) { if (PerformanceEvaluationThread.IsSet()) { PerformanceEvaluationThreadShutdownEvent.Notify(); } if (bDeactivatedForPerformance.load(std::memory_order_relaxed)) { StoreOwner.SetFlags(this, OperationalFlags); UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance has improved and meets minimum performance criteria. " "It will be reactivated now.", *GetName()); bDeactivatedForPerformance.store(false, std::memory_order_relaxed); UpdateStatus(); } } }); })
```

<a id="sym-943471"></a>

## UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202::__anonb592ecc32302

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2134 · function

```
UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202::__anonb592ecc32302(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 2134–2175

```
2133 Захват лямбды — [this, &Owner]
2135 Если (UNLIKELY(!Request))
2137   Завершает вызов без значения
2139 Вызывает SetRequestUri(*Request, ANSITEXTVIEW("/health/ready"))
2140 Вызывает Request->SetMethod(EHttpMethod::Get)
2141 Вызывает Request->AddAcceptType(EHttpMediaType::Text)
2142 Операция — new FAsyncHealthReceiver(MoveTemp(Request), &Owner, ZenService.GetInstance(), [this, StartTime = FMonotonicTimePoint::Now()](const THttpUniquePtr<IHttpResponse>& HttpResponse, EHealth Health) { if (Health != EHealth::Ok) { // Any non-ok health means we hold off any possibility of reactivating and we don't add the lagency to the stats // as the failure may be client-side and instantaneous which will create an artificially low latency measurement. return; } const double LatencySec = HttpResponse->GetStats().GetLatency(); if (StoreStats) { StoreStats->AddLatency(StartTime, FMonotonicTimePoint::Now(), FMonotonicTimeSpan::FromSeconds(LatencySec)); } if (!bTryEvaluatePerformance || (LatencySec * 1000 <= DeactivateAtMs)) { if (PerformanceEvaluationThread.IsSet()) { PerformanceEvaluationThreadShutdownEvent.Notify(); } if (bDeactivatedForPerformance.load(std::memory_order_relaxed)) { StoreOwner.SetFlags(this, OperationalFlags); UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance has improved and meets minimum performance criteria. " "It will be reactivated now.", *GetName()); bDeactivatedForPerformance.store(false, std::memory_order_relaxed); UpdateStatus(); } } })
```

<a id="sym-943472"></a>

## UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202::__anonb592ecc32302::__anonb592ecc32402

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2143 · function

```
UE::DerivedData::FZenCacheStore::ActivatePerformanceEvaluationThread::__anonb592ecc32202::__anonb592ecc32302::__anonb592ecc32402(const THttpUniquePtr<IHttpResponse>& HttpResponse, EHealth Health)
```

Лямбда AST · строки 2143–2174

```
2142 Захват лямбды — [this, StartTime = FMonotonicTimePoint::Now()]
2144 Если (Health != EHealth::Ok)
2148   Завершает вызов без значения
2151 Объявляет — const double LatencySec = HttpResponse->GetStats().GetLatency();
2152 Если (StoreStats)
2154   Вызывает StoreStats->AddLatency(StartTime, FMonotonicTimePoint::Now(), FMonotonicTimeSpan::FromSeconds(LatencySec))
2156 Если (!bTryEvaluatePerformance || (LatencySec * 1000 <= DeactivateAtMs))
2158   Если (PerformanceEvaluationThread.IsSet())
2160     Вызывает PerformanceEvaluationThreadShutdownEvent.Notify()
2163   Если (bDeactivatedForPerformance.load(std::memory_order_relaxed))
2165     Вызывает StoreOwner.SetFlags(this, OperationalFlags)
2166     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance has improved and meets minimum performance criteria. " "It will be reactivated now.", *GetName())
2170     Вызывает bDeactivatedForPerformance.store(false, std::memory_order_relaxed)
2171     Вызывает UpdateStatus()
```

<a id="sym-943473"></a>

## UE::DerivedData::FZenCacheStore::ConditionalUpdateStorageSize

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2181 · function

```
void UE::DerivedData::FZenCacheStore::ConditionalUpdateStorageSize()
```

AST · строки 2181–2220

```
2183 Если (!StoreStats)
2185   Завершает вызов без значения
2189 Объявляет — int64 LocalStorageSizeUpdateTicks = LastStorageSizeUpdateTicks.load(std::memory_order_relaxed);
2190 Объявляет — FTimespan TimespanSinceLastStorageSizeUpdate = FDateTime::UtcNow() - FDateTime(LocalStorageSizeUpdateTicks);
2192 Если (TimespanSinceLastStorageSizeUpdate < FTimespan::FromSeconds(30))
2194   Завершает вызов без значения
2197 Если (!LastStorageSizeUpdateTicks.compare_exchange_strong(LocalStorageSizeUpdateTicks, FDateTime::UtcNow().GetTicks()))
2199   Завершает вызов без значения
2202 Объявляет — bool PhysicalSizeIsValid = false;
2203 Объявляет — double PhysicalSize = 0.0;
2204 Объявляет — Zen::FZenCacheStats ZenCacheStats;
2205 Если (ZenService.GetInstance().GetCacheStats(ZenCacheStats))
2207   Обновляет PhysicalSize операцией += с ZenCacheStats.General.Size.Disk + static_cast<double>(ZenCacheStats.CID.Size.Total)
2208   Записывает в PhysicalSizeIsValid значение true
2210 Объявляет — Zen::FZenProjectStats ZenProjectStats;
2211 Если (ZenService.GetInstance().GetProjectStats(ZenProjectStats))
2213   Обновляет PhysicalSize операцией += с ZenProjectStats.General.Size.Disk
2214   Записывает в PhysicalSizeIsValid значение true
2216 Если (PhysicalSizeIsValid)
2218   Вызывает StoreStats->SetTotalPhysicalSize(static_cast<uint64>(PhysicalSize))
```

<a id="sym-943474"></a>

## UE::DerivedData::FZenCacheStore::ConditionalEvaluatePerformance

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2222 · function

```
void UE::DerivedData::FZenCacheStore::ConditionalEvaluatePerformance()
```

AST · строки 2222–2273

```
2224 Если (!bTryEvaluatePerformance)
2226   Завершает вызов без значения
2230 Объявляет — int64 LocalLastPerfEvaluationTicks = LastPerformanceEvaluationTicks.load(std::memory_order_relaxed);
2231 Объявляет — FTimespan TimespanSinceLastPerfEval = FDateTime::UtcNow() - FDateTime(LocalLastPerfEvaluationTicks);
2233 Если (TimespanSinceLastPerfEval < FTimespan::FromSeconds(30))
2235   Завершает вызов без значения
2238 Если (!LastPerformanceEvaluationTicks.compare_exchange_strong(LocalLastPerfEvaluationTicks, FDateTime::UtcNow().GetTicks()))
2240   Завершает вызов без значения
2245 Если (PerformanceEvaluationThread.IsSet() && PerformanceEvaluationThreadShutdownEvent.IsNotified())
2248   Вызывает PerformanceEvaluationThread->Join()
2249   Вызывает PerformanceEvaluationThread.Reset()
2250   Вызывает PerformanceEvaluationThreadShutdownEvent.Reset()
2253 Объявляет — uint64 DataPointCount = 0;
2254 Объявляет — FMonotonicTimeSpan MinimumLatency;
2255 Вызывает PerformanceEvaluationTracker.MeasureAndReset(DataPointCount, MinimumLatency)
2256 Если (DataPointCount > 20 && MinimumLatency.ToMilliseconds() > DeactivateAtMs)
2258   Если (!bDeactivatedForPerformance.load(std::memory_order_relaxed))
2260     Вызывает StoreOwner.SetFlags(this, OperationalFlags & ~(ECacheStoreFlags::Store | ECacheStoreFlags::Query))
2261     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance does not meet minimum criteria. " "It will be deactivated until performance measurements improve. " "If this is consistent, consider disabling this cache store through " "environment variables or other configuration.", *GetName())
2267     Вызывает bDeactivatedForPerformance.store(true, std::memory_order_relaxed)
2268     Вызывает UpdateStatus()
2271   Вызывает ActivatePerformanceEvaluationThread()
```

<a id="sym-943475"></a>

## UE::DerivedData::FZenCacheStore::UpdateStatus

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2275 · function

```
void UE::DerivedData::FZenCacheStore::UpdateStatus()
```

AST · строки 2275–2288

```
2277 Если (StoreStats)
2279   Если (bDeactivatedForPerformance.load(std::memory_order_relaxed))
2281     Вызывает StoreStats->SetStatus(ECacheStoreStatusCode::Warning, NSLOCTEXT("DerivedDataCache", "DeactivatedForPerformanceOrReadiness", "Deactivated for performance or readiness"))
2283   Иначе
2285     Вызывает StoreStats->SetStatus(ECacheStoreStatusCode::None, {})
```

<a id="sym-943476"></a>

## UE::DerivedData::FZenCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2290 · function

```
void UE::DerivedData::FZenCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2290–2293

```
2292 Вызывает checkNoEntry()
```

<a id="sym-943477"></a>

## UE::DerivedData::FZenCacheStore::Put

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2295 · function

```
void UE::DerivedData::FZenCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 2295–2303

```
2300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenDDC::PutCachedRecord)
2301 Объявляет — TRefCountPtr<FPutOp> PutOp = MakeAsyncOp<FPutOp>(*this, Owner, Requests, MoveTemp(OnComplete));
2302 Вызывает PutOp->IssueRequests()
```

<a id="sym-943478"></a>

## UE::DerivedData::FZenCacheStore::Get

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2305 · function

```
void UE::DerivedData::FZenCacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 2305–2313

```
2310 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenDDC::GetCacheRecord)
2311 Объявляет — TRefCountPtr<FGetOp> GetOp = MakeAsyncOp<FGetOp>(*this, Owner, Requests, MoveTemp(OnComplete));
2312 Вызывает GetOp->IssueRequests()
```

<a id="sym-943479"></a>

## UE::DerivedData::FZenCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2315 · function

```
void UE::DerivedData::FZenCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 2315–2323

```
2320 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenDDC::PutValue)
2321 Объявляет — TRefCountPtr<FPutValueOp> PutValueOp = MakeAsyncOp<FPutValueOp>(*this, Owner, Requests, MoveTemp(OnComplete));
2322 Вызывает PutValueOp->IssueRequests()
```

<a id="sym-943480"></a>

## UE::DerivedData::FZenCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2325 · function

```
void UE::DerivedData::FZenCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 2325–2333

```
2330 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenDDC::GetValue)
2331 Объявляет — TRefCountPtr<FGetValueOp> GetValueOp = MakeAsyncOp<FGetValueOp>(*this, Owner, Requests, MoveTemp(OnComplete));
2332 Вызывает GetValueOp->IssueRequests()
```

<a id="sym-943481"></a>

## UE::DerivedData::FZenCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2335 · function

```
void UE::DerivedData::FZenCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 2335–2343

```
2340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenDDC::GetChunks)
2341 Объявляет — TRefCountPtr<FGetChunksOp> GetChunksOp = MakeAsyncOp<FGetChunksOp>(*this, Owner, Requests, MoveTemp(OnComplete));
2342 Вызывает GetChunksOp->IssueRequests()
```

<a id="sym-943482"></a>

## UE::DerivedData::FZenCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2345 · function

```
void UE::DerivedData::FZenCacheStoreParams::Parse(const TCHAR * NodeName,const TCHAR * Config)
```

AST · строки 2345–2406

```
2347 Записывает в Name значение NodeName
2349 Если (FString ServerId; FParse::Value(Config, TEXT("ServerID="), ServerId))
2351   Объявляет — FString ServerEntry;
2352   Объявляет — const TCHAR* ServerSection = TEXT("StorageServers");
2353   Если (GConfig->GetString(ServerSection, *ServerId, ServerEntry, GEngineIni))
2355     Вызывает Parse(NodeName, *ServerEntry)
2357   Иначе
2359     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Using ServerID=%ls which was not found in [%ls]", NodeName, *ServerId, ServerSection)
2363 Записывает в Host значение ParseConfigParamWithOverrides(NodeName, Config, TEXT("Host"), Host, /*bIsSecret*/false)
2365 Вызывает FParse::Value(Config, TEXT("Namespace="), Namespace)
2366 Вызывает FParse::Value(Config, TEXT("StructuredNamespace="), Namespace)
2368 Вызывает LexFromString(bReadOnly, ParseConfigParamWithOverrides(NodeName, Config, TEXT("ReadOnly"), ::LexToString(bReadOnly), /*bIsSecret*/false))
2369 Вызывает LexFromString(bWriteOnly, ParseConfigParamWithOverrides(NodeName, Config, TEXT("WriteOnly"), ::LexToString(bWriteOnly), /*bIsSecret*/false))
2371 Если (bReadOnly && bWriteOnly)
2373   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Both ReadOnly and WriteOnly specified.  This cache store will be inactive.", NodeName)
2377 Вызывает FParse::Value(Config, TEXT("Sandbox="), Sandbox)
2378 Вызывает FParse::Bool(Config, TEXT("Flush="), bFlush)
2379 Вызывает FParse::Bool(Config, TEXT("BypassProxy="), bBypassProxy)
2380 Вызывает FParse::Bool(Config, TEXT("NamespacedRpcEndpoint="), bNamespacedRpcEndpoint)
2383 Вызывает FParse::Value(Config, TEXT("ReadyWait="), ReadyWaitMs)
2384 Вызывает FParse::Value(Config, TEXT("ReadyWaitBuildMachineMs="), ReadyWaitBuildMachineMs)
2385 Вызывает FParse::Bool(Config, TEXT("ReadyWaitRetry="), bReadyWaitRetry)
2386 Вызывает FParse::Bool(Config, TEXT("ReadyWaitRetryBuildMachine="), bReadyWaitRetryBuildMachine)
2389 Вызывает FParse::Value(Config, TEXT("DeactivateAt="), DeactivateAtMs)
2392 Если (bool bExplicitLocal = false; FParse::Bool(Config, TEXT("Local="), bExplicitLocal))
2394   Записывает в bLocal значение bExplicitLocal
2397 Если (bool bExplicitRemote = false; FParse::Bool(Config, TEXT("Remote="), bExplicitRemote))
2399   Записывает в bRemote значение bExplicitRemote
2403 Вызывает FParse::Value(Config, TEXT("MaxBatchPutKB="), MaxBatchPutKB)
2404 Вызывает FParse::Value(Config, TEXT("RecordBatchSize="), RecordBatchSize)
2405 Вызывает FParse::Value(Config, TEXT("ChunksBatchSize="), ChunksBatchSize)
```

<a id="sym-943483"></a>

## UE::DerivedData::CreateZenCacheStore

Source/Developer/DerivedDataCache/Private/ZenCacheStore.cpp, строка 2408 · function

```
ILegacyCacheStore * UE::DerivedData::CreateZenCacheStore(const TCHAR * NodeName,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 2408–2534

```
2410 Объявляет — FZenCacheStoreParams Params;
2411 Вызывает Params.Parse(NodeName, Config)
2413 Если (Params.Host == TEXTVIEW("None"))
2415   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because Host is set to 'None'", NodeName)
2416   Возвращает nullptr
2419 Если (Params.Namespace.IsEmpty())
2421   Записывает в Params.Namespace значение FApp::GetProjectName()
2422   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Missing required parameter 'Namespace', falling back to '%ls'", NodeName, *Params.Namespace)
2425 Если (!Params.Host.IsEmpty())
2430   Объявляет — TAnsiStringBuilder<256> ResolvedHost;
2431   Объявляет — double ResolvedLatency;
2432   Объявляет — FHttpHostBuilder HostBuilder;
2433   Вызывает HostBuilder.AddFromString(Params.Host)
2435   Если (HostBuilder.ResolveHost(/* Warning timeout */ 1.0, 4.0 /* Max duration timeout*/, ResolvedHost, ResolvedLatency))
2437     Записывает в Params.Host значение FString(ResolvedHost)
2439   Иначе
2442     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Disabled due to inability to resolve best host candidate to use, most likely none of the suggested hosts was reachable." " Attempted hosts were: '%ls'.", NodeName, *HostBuilder.GetHostCandidatesString())
2444     Возвращает nullptr
2448 Объявляет — bool bHasSandbox = !Params.Sandbox.IsEmpty();
2449 Объявляет — bool bUseLocalDataCachePathOverrides = !bHasSandbox;
2451 Объявляет — FString CachePathOverride;
2452 Если (bUseLocalDataCachePathOverrides && UE::Zen::Private::IsLocalAutoLaunched(Params.Host) && UE::Zen::Private::GetLocalDataCachePathOverride(CachePathOverride))
2454   Если (CachePathOverride == TEXT("None"))
2456     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because path is set to 'None'", NodeName)
2457     Возвращает nullptr
2461 Объявляет — TUniquePtr<FZenCacheStore> Backend;
2463 Если (bHasSandbox)
2465   Объявляет — Zen::FServiceSettings DefaultServiceSettings;
2466   Вызывает DefaultServiceSettings.ReadFromConfig()
2468   Если (!DefaultServiceSettings.IsAutoLaunch())
2470     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Attempting to use a sandbox when there is no default autolaunch configured to inherit settings from.  Cache will be disabled.", NodeName)
2471     Возвращает nullptr
2475   Объявляет — Zen::FServiceSettings ServiceSettings;
2476   Вызывает ServiceSettings.SettingsVariant.Emplace<Zen::FServiceAutoLaunchSettings>()
2477   Объявляет — Zen::FServiceAutoLaunchSettings& AutoLaunchSettings = ServiceSettings.SettingsVariant.Get<Zen::FServiceAutoLaunchSettings>();
2479   Объявляет — const Zen::FServiceAutoLaunchSettings& DefaultAutoLaunchSettings = DefaultServiceSettings.SettingsVariant.Get<Zen::FServiceAutoLaunchSettings>();
2480   Записывает в AutoLaunchSettings значение DefaultAutoLaunchSettings
2482   Операция — AutoLaunchSettings.DesiredPort++
2484   Вызывает FPaths::NormalizeDirectoryName(AutoLaunchSettings.DataPath)
2485   Обновляет AutoLaunchSettings.DataPath операцией += с TEXT("_")
2486   Обновляет AutoLaunchSettings.DataPath операцией += с Params.Sandbox
2487   Записывает в AutoLaunchSettings.bIsDefaultSharedRunContext значение false
2490   Записывает в AutoLaunchSettings.bLimitProcessLifetime значение CVarZenCacheLimitSandboxProcessLifetime.GetValueOnAnyThread()
2493   Объявляет — uint32 MultiprocessId = UE::GetMultiprocessId();
2494   Если (Params.bFlush && (MultiprocessId == 0))
2496     Объявляет — bool bStopped = true;
2497     Если (UE::Zen::IsLocalServiceRunning(*AutoLaunchSettings.DataPath))
2499       Записывает в bStopped значение UE::Zen::StopLocalService(*AutoLaunchSettings.DataPath)
2502     Если (bStopped)
2504       Вызывает IFileManager::Get().DeleteDirectory(*(AutoLaunchSettings.DataPath / TEXT("")), /*bRequireExists*/ false, /*bTree*/ true)
2506     Иначе
2508       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Zen DDC could not be flushed due to an existing instance not shutting down when requested.", NodeName)
2512   Записывает в Backend значение MakeUnique<FZenCacheStore>(MoveTemp(ServiceSettings), Params, Owner)
2514 Иначе
2516   Записывает в Backend значение MakeUnique<FZenCacheStore>(Params, Owner)
2519 Если (!Backend->IsUsable())
2521   Если (Backend->IsLocalConnection())
2523     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to contact the service (%ls), will not use it.", NodeName, *Backend->GetName())
2525   Иначе
2527     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Failed to contact the service (%ls), will not use it.", NodeName, *Backend->GetName())
2529   Вызывает Backend.Reset()
2530   Возвращает nullptr
2533 Возвращает Backend.Release()
```

<a id="sym-943484"></a>

## IDDCCleanup::~IDDCCleanup

Source/Developer/DerivedDataCache/Public/DDCCleanup.h, строка 8 · prototype

```
IDDCCleanup::~IDDCCleanup()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943485"></a>

## IDDCCleanup::IsFinished

Source/Developer/DerivedDataCache/Public/DDCCleanup.h, строка 9 · prototype

```
bool IDDCCleanup::IsFinished() const
```

Явное объявление · строки 9–9

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943486"></a>

## IDDCCleanup::WaitBetweenDeletes

Source/Developer/DerivedDataCache/Public/DDCCleanup.h, строка 10 · prototype

```
void IDDCCleanup::WaitBetweenDeletes(bool bWait)
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943487"></a>

## UE::DerivedData::IBuild::~IBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 47 · prototype

```
UE::DerivedData::IBuild::~IBuild()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943488"></a>

## UE::DerivedData::IBuild::CreateDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 55 · prototype

```
FBuildDefinitionBuilder UE::DerivedData::IBuild::CreateDefinition(const FSharedString & Name,const FUtf8SharedString & Function)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943489"></a>

## UE::DerivedData::IBuild::CreateAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 63 · prototype

```
FBuildActionBuilder UE::DerivedData::IBuild::CreateAction(const FSharedString & Name,const FUtf8SharedString & Function)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943490"></a>

## UE::DerivedData::IBuild::CreateInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 70 · prototype

```
FBuildInputsBuilder UE::DerivedData::IBuild::CreateInputs(const FSharedString & Name)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943491"></a>

## UE::DerivedData::IBuild::CreateOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 78 · prototype

```
FBuildOutputBuilder UE::DerivedData::IBuild::CreateOutput(const FSharedString & Name,const FUtf8SharedString & Function)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943492"></a>

## UE::DerivedData::IBuild::CreateSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 92 · prototype

```
FBuildSession UE::DerivedData::IBuild::CreateSession(const FSharedString & Name,IBuildInputResolver * InputResolver=nullptr,IBuildScheduler * Scheduler=nullptr)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943493"></a>

## UE::DerivedData::IBuild::GetVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 104 · prototype

```
const FGuid & UE::DerivedData::IBuild::GetVersion() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943494"></a>

## UE::DerivedData::IBuild::GetFunctionRegistry

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 109 · prototype

```
IBuildFunctionRegistry & UE::DerivedData::IBuild::GetFunctionRegistry() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943495"></a>

## UE::DerivedData::IBuild::GetWorkerRegistry

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 114 · prototype

```
IBuildWorkerRegistry & UE::DerivedData::IBuild::GetWorkerRegistry() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943496"></a>

## UE::DerivedData::GetBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuild.h, строка 118 · prototype

```
UE_API IBuild & UE::DerivedData::GetBuild()
```

[Разбор связанной реализации](symbols-0942.md#sym-941887)

Комментарий исходника

```
Returns a reference to the build system. Asserts if not available.
```

<a id="sym-943497"></a>

## UE::DerivedData::Private::IBuildActionInternal::~IBuildActionInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 32 · prototype

```
UE::DerivedData::Private::IBuildActionInternal::~IBuildActionInternal()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943498"></a>

## UE::DerivedData::Private::IBuildActionInternal::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 33 · prototype

```
const FBuildActionKey & UE::DerivedData::Private::IBuildActionInternal::GetKey() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943499"></a>

## UE::DerivedData::Private::IBuildActionInternal::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 34 · prototype

```
const FSharedString & UE::DerivedData::Private::IBuildActionInternal::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943500"></a>

## UE::DerivedData::Private::IBuildActionInternal::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 35 · prototype

```
const FUtf8SharedString & UE::DerivedData::Private::IBuildActionInternal::GetFunction() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943501"></a>

## UE::DerivedData::Private::IBuildActionInternal::GetFunctionVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 36 · prototype

```
const FGuid & UE::DerivedData::Private::IBuildActionInternal::GetFunctionVersion() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943502"></a>

## UE::DerivedData::Private::IBuildActionInternal::GetBuildSystemVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 37 · prototype

```
const FGuid & UE::DerivedData::Private::IBuildActionInternal::GetBuildSystemVersion() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943503"></a>

## UE::DerivedData::Private::IBuildActionInternal::HasConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 38 · prototype

```
bool UE::DerivedData::Private::IBuildActionInternal::HasConstants() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943504"></a>

## UE::DerivedData::Private::IBuildActionInternal::HasInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 39 · prototype

```
bool UE::DerivedData::Private::IBuildActionInternal::HasInputs() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943505"></a>

## UE::DerivedData::Private::IBuildActionInternal::IterateConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 40 · prototype

```
void UE::DerivedData::Private::IBuildActionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943506"></a>

## UE::DerivedData::Private::IBuildActionInternal::IterateInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 41 · prototype

```
void UE::DerivedData::Private::IBuildActionInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943507"></a>

## UE::DerivedData::Private::IBuildActionInternal::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 42 · prototype

```
void UE::DerivedData::Private::IBuildActionInternal::Save(FCbWriter & Writer) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943508"></a>

## UE::DerivedData::Private::IBuildActionInternal::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 43 · prototype

```
void UE::DerivedData::Private::IBuildActionInternal::AddRef() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943509"></a>

## UE::DerivedData::Private::IBuildActionInternal::Release

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 44 · prototype

```
void UE::DerivedData::Private::IBuildActionInternal::Release() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943510"></a>

## UE::DerivedData::Private::CreateBuildAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 47 · prototype

```
FBuildAction UE::DerivedData::Private::CreateBuildAction(IBuildActionInternal * Action)
```

[Разбор связанной реализации](symbols-0942.md#sym-941254)

<a id="sym-943511"></a>

## UE::DerivedData::Private::IBuildActionBuilderInternal::~IBuildActionBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 52 · prototype

```
UE::DerivedData::Private::IBuildActionBuilderInternal::~IBuildActionBuilderInternal()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943512"></a>

## UE::DerivedData::Private::IBuildActionBuilderInternal::AddConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 53 · prototype

```
void UE::DerivedData::Private::IBuildActionBuilderInternal::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943513"></a>

## UE::DerivedData::Private::IBuildActionBuilderInternal::AddInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 54 · prototype

```
void UE::DerivedData::Private::IBuildActionBuilderInternal::AddInput(FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943514"></a>

## UE::DerivedData::Private::IBuildActionBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 55 · prototype

```
FBuildAction UE::DerivedData::Private::IBuildActionBuilderInternal::Build()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943515"></a>

## UE::DerivedData::Private::CreateBuildActionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 58 · prototype

```
FBuildActionBuilder UE::DerivedData::Private::CreateBuildActionBuilder(IBuildActionBuilderInternal * ActionBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941255)

<a id="sym-943516"></a>

## UE::DerivedData::FBuildAction::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 83 · function

```
const FBuildActionKey & UE::DerivedData::FBuildAction::GetKey() const
```

Возвращает результат Action->GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает Action->GetKey()
```

<a id="sym-943517"></a>

## UE::DerivedData::FBuildAction::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 86 · function

```
const FSharedString & UE::DerivedData::FBuildAction::GetName() const
```

Возвращает результат Action->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает Action->GetName()
```

<a id="sym-943518"></a>

## UE::DerivedData::FBuildAction::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 89 · function

```
const FUtf8SharedString & UE::DerivedData::FBuildAction::GetFunction() const
```

Возвращает результат Action->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–89

```
89 Возвращает Action->GetFunction()
```

<a id="sym-943519"></a>

## UE::DerivedData::FBuildAction::HasConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 92 · function

```
bool UE::DerivedData::FBuildAction::HasConstants() const
```

Возвращает результат Action->HasConstants без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает Action->HasConstants()
```

<a id="sym-943520"></a>

## UE::DerivedData::FBuildAction::HasInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 95 · function

```
bool UE::DerivedData::FBuildAction::HasInputs() const
```

Возвращает результат Action->HasInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Action->HasInputs()
```

<a id="sym-943521"></a>

## UE::DerivedData::FBuildAction::GetFunctionVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 98 · function

```
const FGuid & UE::DerivedData::FBuildAction::GetFunctionVersion() const
```

Возвращает результат Action->GetFunctionVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает Action->GetFunctionVersion()
```

<a id="sym-943522"></a>

## UE::DerivedData::FBuildAction::GetBuildSystemVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 101 · function

```
const FGuid & UE::DerivedData::FBuildAction::GetBuildSystemVersion() const
```

Возвращает результат Action->GetBuildSystemVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает Action->GetBuildSystemVersion()
```

<a id="sym-943523"></a>

## UE::DerivedData::FBuildAction::IterateConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 104 · function

```
void UE::DerivedData::FBuildAction::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

AST · строки 104–107

```
106 Вызывает Action->IterateConstants(MoveTemp(Visitor))
```

<a id="sym-943524"></a>

## UE::DerivedData::FBuildAction::IterateInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 110 · function

```
void UE::DerivedData::FBuildAction::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

AST · строки 110–113

```
112 Вызывает Action->IterateInputs(MoveTemp(Visitor))
```

<a id="sym-943525"></a>

## UE::DerivedData::FBuildAction::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 116 · function

```
void UE::DerivedData::FBuildAction::Save(FCbWriter & Writer) const
```

Возвращает результат Action->Save с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Action->Save(Writer)
```

<a id="sym-943526"></a>

## UE::DerivedData::FBuildAction::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 128 · prototype

```
UE_API FOptionalBuildAction UE::DerivedData::FBuildAction::Load(const FSharedString & Name,FCbObject && Action)
```

[Разбор связанной реализации](symbols-0942.md#sym-941257)

Комментарий исходника

```
Load a build action from compact binary.

@param Name     The name by which to identify this action for logging and profiling.
@param Action   The saved action to load.
@return A valid build action, or null on error.
```

<a id="sym-943527"></a>

## UE::DerivedData::FBuildAction::FBuildAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 135 · function

```
UE::DerivedData::FBuildAction::FBuildAction(Private::IBuildActionInternal * InAction)
```

AST · строки 135–138

```
136 Инициализирует — : Action(InAction)
137 Пустое тело функции.
```

<a id="sym-943528"></a>

## UE::DerivedData::FBuildActionBuilder::AddConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 154 · function

```
void UE::DerivedData::FBuildActionBuilder::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

Передаёт управление ActionBuilder->AddConstant с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ActionBuilder->AddConstant(Key, Value)
```

<a id="sym-943529"></a>

## UE::DerivedData::FBuildActionBuilder::AddInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 160 · function

```
void UE::DerivedData::FBuildActionBuilder::AddInput(FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)
```

Передаёт управление ActionBuilder->AddInput с аргументами Key, RawHash, RawSize. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает ActionBuilder->AddInput(Key, RawHash, RawSize)
```

<a id="sym-943530"></a>

## UE::DerivedData::FBuildActionBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 166 · function

```
FBuildAction UE::DerivedData::FBuildActionBuilder::Build()
```

AST с фрагментами · строки 166–170

```
168 Операция — ON_SCOPE_EXIT { ActionBuilder = nullptr; }
169 Возвращает ActionBuilder->Build()
```

<a id="sym-943531"></a>

## UE::DerivedData::FBuildActionBuilder::FBuildActionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 176 · function

```
UE::DerivedData::FBuildActionBuilder::FBuildActionBuilder(Private::IBuildActionBuilderInternal * InActionBuilder)
```

AST · строки 176–179

```
177 Инициализирует — : ActionBuilder(InActionBuilder)
178 Пустое тело функции.
```

<a id="sym-943532"></a>

## UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 192 · function

```
UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction()
```

AST · строки 192–192

```
192 Инициализирует — : FBuildAction(nullptr)
192 Пустое тело функции.
```

<a id="sym-943533"></a>

## UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 194 · function

```
UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction(FBuildAction && InAction)
```

AST · строки 194–194

```
194 Инициализирует — : FBuildAction(MoveTemp(InAction))
194 Пустое тело функции.
```

<a id="sym-943534"></a>

## UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 195 · function

```
UE::DerivedData::FOptionalBuildAction::FOptionalBuildAction(const FBuildAction & InAction)
```

AST · строки 195–195

```
195 Инициализирует — : FBuildAction(InAction)
195 Пустое тело функции.
```

<a id="sym-943535"></a>

## UE::DerivedData::FOptionalBuildAction::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 196 · function

```
FOptionalBuildAction & UE::DerivedData::FOptionalBuildAction::operator =(FBuildAction && InAction)
```

Границы Ctags · строки 196–196

```
196 Вызывает FBuildAction::operator=(MoveTemp(InAction))
196 Возвращает *this
```

<a id="sym-943536"></a>

## UE::DerivedData::FOptionalBuildAction::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 197 · function

```
FOptionalBuildAction & UE::DerivedData::FOptionalBuildAction::operator =(const FBuildAction & InAction)
```

Границы Ctags · строки 197–197

```
197 Вызывает FBuildAction::operator=(InAction)
197 Возвращает *this
```

<a id="sym-943537"></a>

## UE::DerivedData::FOptionalBuildAction::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 200 · function

```
const FBuildAction & UE::DerivedData::FOptionalBuildAction::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 200–200

```
200 Возвращает *this
```

<a id="sym-943538"></a>

## UE::DerivedData::FOptionalBuildAction::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 201 · function

```
FBuildAction UE::DerivedData::FOptionalBuildAction::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает MoveTemp(*this)
```

<a id="sym-943539"></a>

## UE::DerivedData::FOptionalBuildAction::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 203 · function

```
bool UE::DerivedData::FOptionalBuildAction::IsNull() const
```

AST · строки 203–203

```
203 Возвращает !IsValid()
```

<a id="sym-943540"></a>

## UE::DerivedData::FOptionalBuildAction::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 204 · function

```
bool UE::DerivedData::FOptionalBuildAction::IsValid() const
```

Возвращает результат Action.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает Action.IsValid()
```

<a id="sym-943541"></a>

## UE::DerivedData::FOptionalBuildAction::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 205 · function

```
UE::DerivedData::FOptionalBuildAction::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–205

```
205 Возвращает IsValid()
```

<a id="sym-943542"></a>

## UE::DerivedData::FOptionalBuildAction::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataBuildAction.h, строка 207 · function

```
void UE::DerivedData::FOptionalBuildAction::Reset()
```

AST · строки 207–207

```
207 Записывает в *this значение FOptionalBuildAction()
```

<a id="sym-943543"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::~IBuildDefinitionInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 33 · prototype

```
UE::DerivedData::Private::IBuildDefinitionInternal::~IBuildDefinitionInternal()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943544"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 34 · prototype

```
const FBuildKey & UE::DerivedData::Private::IBuildDefinitionInternal::GetKey() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943545"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 35 · prototype

```
const FSharedString & UE::DerivedData::Private::IBuildDefinitionInternal::GetName() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943546"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 36 · prototype

```
const FUtf8SharedString & UE::DerivedData::Private::IBuildDefinitionInternal::GetFunction() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943547"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::HasConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 37 · prototype

```
bool UE::DerivedData::Private::IBuildDefinitionInternal::HasConstants() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943548"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::HasInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 38 · prototype

```
bool UE::DerivedData::Private::IBuildDefinitionInternal::HasInputs() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943549"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::IterateConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 39 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943550"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputBuilds

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 40 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputBuilds(TFunctionRef<void (FUtf8StringView Key,const FBuildValueKey & ValueKey)> Visitor) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943551"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputBulkData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 41 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputBulkData(TFunctionRef<void (FUtf8StringView Key,const FGuid & BulkDataId)> Visitor) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943552"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputFiles

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 42 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputFiles(TFunctionRef<void (FUtf8StringView Key,FUtf8StringView Path)> Visitor) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943553"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputHashes

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 43 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::IterateInputHashes(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash)> Visitor) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943554"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 44 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::Save(FCbWriter & Writer) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943555"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 45 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::AddRef() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943556"></a>

## UE::DerivedData::Private::IBuildDefinitionInternal::Release

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 46 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionInternal::Release() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943557"></a>

## UE::DerivedData::Private::CreateBuildDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 49 · prototype

```
FBuildDefinition UE::DerivedData::Private::CreateBuildDefinition(IBuildDefinitionInternal * Definition)
```

[Разбор связанной реализации](symbols-0942.md#sym-941299)

<a id="sym-943558"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::~IBuildDefinitionBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 54 · prototype

```
UE::DerivedData::Private::IBuildDefinitionBuilderInternal::~IBuildDefinitionBuilderInternal()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943559"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 55 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943560"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 56 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputBuild(FUtf8StringView Key,const FBuildValueKey & ValueKey)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943561"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputBulkData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 57 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputBulkData(FUtf8StringView Key,const FGuid & BulkDataId)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943562"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputFile

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 58 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputFile(FUtf8StringView Key,FUtf8StringView Path)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943563"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 59 · prototype

```
void UE::DerivedData::Private::IBuildDefinitionBuilderInternal::AddInputHash(FUtf8StringView Key,const FIoHash & RawHash)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943564"></a>

## UE::DerivedData::Private::IBuildDefinitionBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 60 · prototype

```
FBuildDefinition UE::DerivedData::Private::IBuildDefinitionBuilderInternal::Build()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943565"></a>

## UE::DerivedData::Private::CreateBuildDefinitionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 63 · prototype

```
FBuildDefinitionBuilder UE::DerivedData::Private::CreateBuildDefinitionBuilder(IBuildDefinitionBuilderInternal * DefinitionBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941300)

<a id="sym-943566"></a>

## UE::DerivedData::FBuildDefinition::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 93 · function

```
const FBuildKey & UE::DerivedData::FBuildDefinition::GetKey() const
```

Возвращает результат Definition->GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает Definition->GetKey()
```

<a id="sym-943567"></a>

## UE::DerivedData::FBuildDefinition::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 96 · function

```
const FSharedString & UE::DerivedData::FBuildDefinition::GetName() const
```

Возвращает результат Definition->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–96

```
96 Возвращает Definition->GetName()
```

<a id="sym-943568"></a>

## UE::DerivedData::FBuildDefinition::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 99 · function

```
const FUtf8SharedString & UE::DerivedData::FBuildDefinition::GetFunction() const
```

Возвращает результат Definition->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает Definition->GetFunction()
```

<a id="sym-943569"></a>

## UE::DerivedData::FBuildDefinition::HasConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 102 · function

```
bool UE::DerivedData::FBuildDefinition::HasConstants() const
```

Возвращает результат Definition->HasConstants без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Definition->HasConstants()
```

<a id="sym-943570"></a>

## UE::DerivedData::FBuildDefinition::HasInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 105 · function

```
bool UE::DerivedData::FBuildDefinition::HasInputs() const
```

Возвращает результат Definition->HasInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает Definition->HasInputs()
```

<a id="sym-943571"></a>

## UE::DerivedData::FBuildDefinition::IterateConstants

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 108 · function

```
void UE::DerivedData::FBuildDefinition::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

Возвращает результат Definition->IterateConstants с аргументами Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Definition->IterateConstants(Visitor)
```

<a id="sym-943572"></a>

## UE::DerivedData::FBuildDefinition::IterateInputBuilds

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 114 · function

```
void UE::DerivedData::FBuildDefinition::IterateInputBuilds(TFunctionRef<void (FUtf8StringView Key,const FBuildValueKey & ValueKey)> Visitor) const
```

Возвращает результат Definition->IterateInputBuilds с аргументами Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Definition->IterateInputBuilds(Visitor)
```

<a id="sym-943573"></a>

## UE::DerivedData::FBuildDefinition::IterateInputBulkData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 120 · function

```
void UE::DerivedData::FBuildDefinition::IterateInputBulkData(TFunctionRef<void (FUtf8StringView Key,const FGuid & BulkDataId)> Visitor) const
```

Возвращает результат Definition->IterateInputBulkData с аргументами Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Definition->IterateInputBulkData(Visitor)
```

<a id="sym-943574"></a>

## UE::DerivedData::FBuildDefinition::IterateInputFiles

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 126 · function

```
void UE::DerivedData::FBuildDefinition::IterateInputFiles(TFunctionRef<void (FUtf8StringView Key,FUtf8StringView Path)> Visitor) const
```

Возвращает результат Definition->IterateInputFiles с аргументами Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Definition->IterateInputFiles(Visitor)
```

<a id="sym-943575"></a>

## UE::DerivedData::FBuildDefinition::IterateInputHashes

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 132 · function

```
void UE::DerivedData::FBuildDefinition::IterateInputHashes(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash)> Visitor) const
```

Возвращает результат Definition->IterateInputHashes с аргументами Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Definition->IterateInputHashes(Visitor)
```

<a id="sym-943576"></a>

## UE::DerivedData::FBuildDefinition::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 138 · function

```
void UE::DerivedData::FBuildDefinition::Save(FCbWriter & Writer) const
```

Возвращает результат Definition->Save с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Definition->Save(Writer)
```

<a id="sym-943577"></a>

## UE::DerivedData::FBuildDefinition::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 150 · prototype

```
UE_API FOptionalBuildDefinition UE::DerivedData::FBuildDefinition::Load(const FSharedString & Name,FCbObject && Definition)
```

[Разбор связанной реализации](symbols-0942.md#sym-941302)

Комментарий исходника

```
Load a build definition from compact binary.

@param Name         The name by which to identify this definition for logging and profiling.
@param Definition   An object saved from a build definition. Holds a reference and is cloned if not owned.
@return A valid build definition, or null on error.
```

<a id="sym-943578"></a>

## UE::DerivedData::FBuildDefinition::FBuildDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 157 · function

```
UE::DerivedData::FBuildDefinition::FBuildDefinition(Private::IBuildDefinitionInternal * InDefinition)
```

AST · строки 157–160

```
158 Инициализирует — : Definition(InDefinition)
159 Пустое тело функции.
```

<a id="sym-943579"></a>

## UE::DerivedData::FBuildDefinitionBuilder::AddConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 176 · function

```
void UE::DerivedData::FBuildDefinitionBuilder::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

Передаёт управление DefinitionBuilder->AddConstant с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает DefinitionBuilder->AddConstant(Key, Value)
```

<a id="sym-943580"></a>

## UE::DerivedData::FBuildDefinitionBuilder::AddInputBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 182 · function

```
void UE::DerivedData::FBuildDefinitionBuilder::AddInputBuild(FUtf8StringView Key,const FBuildValueKey & ValueKey)
```

Передаёт управление DefinitionBuilder->AddInputBuild с аргументами Key, ValueKey. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает DefinitionBuilder->AddInputBuild(Key, ValueKey)
```

<a id="sym-943581"></a>

## UE::DerivedData::FBuildDefinitionBuilder::AddInputBulkData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 192 · function

```
void UE::DerivedData::FBuildDefinitionBuilder::AddInputBulkData(FUtf8StringView Key,const FGuid & BulkDataId)
```

Передаёт управление DefinitionBuilder->AddInputBulkData с аргументами Key, BulkDataId. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает DefinitionBuilder->AddInputBulkData(Key, BulkDataId)
```

<a id="sym-943582"></a>

## UE::DerivedData::FBuildDefinitionBuilder::AddInputFile

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 202 · function

```
void UE::DerivedData::FBuildDefinitionBuilder::AddInputFile(FUtf8StringView Key,FUtf8StringView Path)
```

Передаёт управление DefinitionBuilder->AddInputFile с аргументами Key, Path. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает DefinitionBuilder->AddInputFile(Key, Path)
```

<a id="sym-943583"></a>

## UE::DerivedData::FBuildDefinitionBuilder::AddInputHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 212 · function

```
void UE::DerivedData::FBuildDefinitionBuilder::AddInputHash(FUtf8StringView Key,const FIoHash & RawHash)
```

Передаёт управление DefinitionBuilder->AddInputHash с аргументами Key, RawHash. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает DefinitionBuilder->AddInputHash(Key, RawHash)
```

<a id="sym-943584"></a>

## UE::DerivedData::FBuildDefinitionBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 220 · function

```
FBuildDefinition UE::DerivedData::FBuildDefinitionBuilder::Build()
```

AST с фрагментами · строки 220–224

```
222 Операция — ON_SCOPE_EXIT { DefinitionBuilder = nullptr; }
223 Возвращает DefinitionBuilder->Build()
```

<a id="sym-943585"></a>

## UE::DerivedData::FBuildDefinitionBuilder::FBuildDefinitionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 230 · function

```
UE::DerivedData::FBuildDefinitionBuilder::FBuildDefinitionBuilder(Private::IBuildDefinitionBuilderInternal * InDefinitionBuilder)
```

AST · строки 230–233

```
231 Инициализирует — : DefinitionBuilder(InDefinitionBuilder)
232 Пустое тело функции.
```

<a id="sym-943586"></a>

## UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 246 · function

```
UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition()
```

AST · строки 246–246

```
246 Инициализирует — : FBuildDefinition(nullptr)
246 Пустое тело функции.
```

<a id="sym-943587"></a>

## UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 248 · function

```
UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition(FBuildDefinition && InDefinition)
```

AST · строки 248–248

```
248 Инициализирует — : FBuildDefinition(MoveTemp(InDefinition))
248 Пустое тело функции.
```

<a id="sym-943588"></a>

## UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 249 · function

```
UE::DerivedData::FOptionalBuildDefinition::FOptionalBuildDefinition(const FBuildDefinition & InDefinition)
```

AST · строки 249–249

```
249 Инициализирует — : FBuildDefinition(InDefinition)
249 Пустое тело функции.
```

<a id="sym-943589"></a>

## UE::DerivedData::FOptionalBuildDefinition::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 250 · function

```
FOptionalBuildDefinition & UE::DerivedData::FOptionalBuildDefinition::operator =(FBuildDefinition && InDefinition)
```

Границы Ctags · строки 250–250

```
250 Вызывает FBuildDefinition::operator=(MoveTemp(InDefinition))
250 Возвращает *this
```

<a id="sym-943590"></a>

## UE::DerivedData::FOptionalBuildDefinition::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 251 · function

```
FOptionalBuildDefinition & UE::DerivedData::FOptionalBuildDefinition::operator =(const FBuildDefinition & InDefinition)
```

Границы Ctags · строки 251–251

```
251 Вызывает FBuildDefinition::operator=(InDefinition)
251 Возвращает *this
```

<a id="sym-943591"></a>

## UE::DerivedData::FOptionalBuildDefinition::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 254 · function

```
const FBuildDefinition & UE::DerivedData::FOptionalBuildDefinition::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 254–254

```
254 Возвращает *this
```

<a id="sym-943592"></a>

## UE::DerivedData::FOptionalBuildDefinition::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 255 · function

```
FBuildDefinition UE::DerivedData::FOptionalBuildDefinition::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает MoveTemp(*this)
```

<a id="sym-943593"></a>

## UE::DerivedData::FOptionalBuildDefinition::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 257 · function

```
bool UE::DerivedData::FOptionalBuildDefinition::IsNull() const
```

AST · строки 257–257

```
257 Возвращает !IsValid()
```

<a id="sym-943594"></a>

## UE::DerivedData::FOptionalBuildDefinition::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 258 · function

```
bool UE::DerivedData::FOptionalBuildDefinition::IsValid() const
```

Возвращает результат Definition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает Definition.IsValid()
```

<a id="sym-943595"></a>

## UE::DerivedData::FOptionalBuildDefinition::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 259 · function

```
UE::DerivedData::FOptionalBuildDefinition::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–259

```
259 Возвращает IsValid()
```

<a id="sym-943596"></a>

## UE::DerivedData::FOptionalBuildDefinition::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataBuildDefinition.h, строка 261 · function

```
void UE::DerivedData::FOptionalBuildDefinition::Reset()
```

AST · строки 261–261

```
261 Записывает в *this значение FOptionalBuildDefinition()
```

<a id="sym-943597"></a>

## UE::DerivedData::IBuildFunction::~IBuildFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 43 · prototype

```
UE::DerivedData::IBuildFunction::~IBuildFunction()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943598"></a>

## UE::DerivedData::IBuildFunction::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 46 · prototype

```
const FUtf8SharedString & UE::DerivedData::IBuildFunction::GetName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943599"></a>

## UE::DerivedData::IBuildFunction::GetVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 49 · prototype

```
FGuid UE::DerivedData::IBuildFunction::GetVersion() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943600"></a>

## UE::DerivedData::IBuildFunction::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 59 · prototype

```
void UE::DerivedData::IBuildFunction::Build(FBuildContext & Context) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943601"></a>

## UE::DerivedData::IBuildFunction::Configure

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 67 · function

```
void UE::DerivedData::IBuildFunction::Configure(FBuildConfigContext & Context) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-943602"></a>

## UE::DerivedData::IBuildFunction::CancelAsyncBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 77 · function

```
void UE::DerivedData::IBuildFunction::CancelAsyncBuild(FBuildContext & Context) const
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-943603"></a>

## UE::DerivedData::FBuildContext::~FBuildContext

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 84 · prototype

```
UE::DerivedData::FBuildContext::~FBuildContext()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943604"></a>

## UE::DerivedData::FBuildContext::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 87 · prototype

```
const FSharedString & UE::DerivedData::FBuildContext::GetName() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943605"></a>

## UE::DerivedData::FBuildContext::FindConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 90 · prototype

```
FCbObject UE::DerivedData::FBuildContext::FindConstant(FUtf8StringView Key) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943606"></a>

## UE::DerivedData::FBuildContext::FindInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 93 · prototype

```
FSharedBuffer UE::DerivedData::FBuildContext::FindInput(FUtf8StringView Key) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943607"></a>

## UE::DerivedData::FBuildContext::AddMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 100 · prototype

```
void UE::DerivedData::FBuildContext::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943608"></a>

## UE::DerivedData::FBuildContext::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 103 · prototype

```
void UE::DerivedData::FBuildContext::AddValue(const FValueId & Id,const FValue & Value)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943609"></a>

## UE::DerivedData::FBuildContext::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 104 · prototype

```
void UE::DerivedData::FBuildContext::AddValue(const FValueId & Id,const FCompressedBuffer & Buffer)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943610"></a>

## UE::DerivedData::FBuildContext::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 105 · prototype

```
void UE::DerivedData::FBuildContext::AddValue(const FValueId & Id,const FCompositeBuffer & Buffer,uint64 BlockSize=0)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943611"></a>

## UE::DerivedData::FBuildContext::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 106 · prototype

```
void UE::DerivedData::FBuildContext::AddValue(const FValueId & Id,const FSharedBuffer & Buffer,uint64 BlockSize=0)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943612"></a>

## UE::DerivedData::FBuildContext::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 107 · prototype

```
void UE::DerivedData::FBuildContext::AddValue(const FValueId & Id,const FCbObject & Object)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943613"></a>

## UE::DerivedData::FBuildContext::AddError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 110 · prototype

```
void UE::DerivedData::FBuildContext::AddError(FStringView Message)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943614"></a>

## UE::DerivedData::FBuildContext::AddWarning

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 113 · prototype

```
void UE::DerivedData::FBuildContext::AddWarning(FStringView Message)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943615"></a>

## UE::DerivedData::FBuildContext::AddMessage

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 116 · prototype

```
void UE::DerivedData::FBuildContext::AddMessage(FStringView Message)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943616"></a>

## UE::DerivedData::FBuildContext::SetCachePolicyMask

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 119 · prototype

```
void UE::DerivedData::FBuildContext::SetCachePolicyMask(ECachePolicy Policy)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943617"></a>

## UE::DerivedData::FBuildContext::GetRequiredMemory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 122 · prototype

```
uint64 UE::DerivedData::FBuildContext::GetRequiredMemory() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943618"></a>

## UE::DerivedData::FBuildContext::BeginAsyncBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 136 · prototype

```
void UE::DerivedData::FBuildContext::BeginAsyncBuild()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943619"></a>

## UE::DerivedData::FBuildContext::EndAsyncBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 143 · prototype

```
void UE::DerivedData::FBuildContext::EndAsyncBuild()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943620"></a>

## UE::DerivedData::FBuildConfigContext::~FBuildConfigContext

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 150 · prototype

```
UE::DerivedData::FBuildConfigContext::~FBuildConfigContext()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943621"></a>

## UE::DerivedData::FBuildConfigContext::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 153 · prototype

```
const FSharedString & UE::DerivedData::FBuildConfigContext::GetName() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943622"></a>

## UE::DerivedData::FBuildConfigContext::FindConstant

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 156 · prototype

```
FCbObject UE::DerivedData::FBuildConfigContext::FindConstant(FUtf8StringView Key) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943623"></a>

## UE::DerivedData::FBuildConfigContext::AddError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 159 · prototype

```
void UE::DerivedData::FBuildConfigContext::AddError(FStringView Message)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943624"></a>

## UE::DerivedData::FBuildConfigContext::AddWarning

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 162 · prototype

```
void UE::DerivedData::FBuildConfigContext::AddWarning(FStringView Message)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943625"></a>

## UE::DerivedData::FBuildConfigContext::AddMessage

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 165 · prototype

```
void UE::DerivedData::FBuildConfigContext::AddMessage(FStringView Message)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943626"></a>

## UE::DerivedData::FBuildConfigContext::SetTypeName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 168 · prototype

```
void UE::DerivedData::FBuildConfigContext::SetTypeName(const FUtf8SharedString & TypeName)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943627"></a>

## UE::DerivedData::FBuildConfigContext::SetCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 171 · prototype

```
void UE::DerivedData::FBuildConfigContext::SetCacheBucket(FCacheBucket Bucket)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943628"></a>

## UE::DerivedData::FBuildConfigContext::GetCachePolicyMask

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 174 · prototype

```
ECachePolicy UE::DerivedData::FBuildConfigContext::GetCachePolicyMask() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943629"></a>

## UE::DerivedData::FBuildConfigContext::SetCachePolicyMask

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 183 · prototype

```
void UE::DerivedData::FBuildConfigContext::SetCachePolicyMask(ECachePolicy Policy)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943630"></a>

## UE::DerivedData::FBuildConfigContext::GetBuildPolicyMask

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 186 · prototype

```
EBuildPolicy UE::DerivedData::FBuildConfigContext::GetBuildPolicyMask() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943631"></a>

## UE::DerivedData::FBuildConfigContext::SetBuildPolicyMask

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 195 · prototype

```
void UE::DerivedData::FBuildConfigContext::SetBuildPolicyMask(EBuildPolicy Policy)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943632"></a>

## UE::DerivedData::FBuildConfigContext::SetRequiredMemory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 198 · prototype

```
void UE::DerivedData::FBuildConfigContext::SetRequiredMemory(uint64 RequiredMemory)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943633"></a>

## UE::DerivedData::FBuildConfigContext::SkipDeterministicOutputCheck

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunction.h, строка 201 · prototype

```
void UE::DerivedData::FBuildConfigContext::SkipDeterministicOutputCheck()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943634"></a>

## UE::DerivedData::IBuildFunctionFactory::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionFactory.h, строка 19 · prototype

```
const IBuildFunction & UE::DerivedData::IBuildFunctionFactory::GetFunction() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943635"></a>

## UE::DerivedData::TBuildFunctionFactory::TBuildFunctionFactory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionFactory.h, строка 39 · function

```
UE::DerivedData::TBuildFunctionFactory::TBuildFunctionFactory(ArgTypes &&...Args)
```

AST · строки 39–43

```
40 Инициализирует — : Function(Forward<ArgTypes>(Args)...)
42 Вызывает IModularFeatures::Get().RegisterModularFeature(FeatureName, this)
```

<a id="sym-943636"></a>

## UE::DerivedData::TBuildFunctionFactory::~TBuildFunctionFactory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionFactory.h, строка 45 · function

```
UE::DerivedData::TBuildFunctionFactory::~TBuildFunctionFactory()
```

AST · строки 45–48

```
47 Вызывает IModularFeatures::Get().UnregisterModularFeature(FeatureName, this)
```

<a id="sym-943637"></a>

## UE::DerivedData::TBuildFunctionFactory::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionFactory.h, строка 50 · function

```
const IBuildFunction & UE::DerivedData::TBuildFunctionFactory::GetFunction() const
```

Границы Ctags · строки 50–53

```
52 Возвращает Function
```

<a id="sym-943638"></a>

## UE::DerivedData::IBuildFunctionRegistry::~IBuildFunctionRegistry

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionRegistry.h, строка 21 · prototype

```
UE::DerivedData::IBuildFunctionRegistry::~IBuildFunctionRegistry()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943639"></a>

## UE::DerivedData::IBuildFunctionRegistry::FindFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionRegistry.h, строка 24 · prototype

```
const IBuildFunction * UE::DerivedData::IBuildFunctionRegistry::FindFunction(FUtf8StringView Function) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943640"></a>

## UE::DerivedData::IBuildFunctionRegistry::FindFunctionVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionRegistry.h, строка 26 · prototype

```
FGuid UE::DerivedData::IBuildFunctionRegistry::FindFunctionVersion(FUtf8StringView Function) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943641"></a>

## UE::DerivedData::IBuildFunctionRegistry::IterateFunctionVersions

Source/Developer/DerivedDataCache/Public/DerivedDataBuildFunctionRegistry.h, строка 28 · prototype

```
void UE::DerivedData::IBuildFunctionRegistry::IterateFunctionVersions(TFunctionRef<void (FUtf8StringView Name,const FGuid & Version)> Visitor) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943642"></a>

## UE::DerivedData::IBuildInputResolver::~IBuildInputResolver

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputResolver.h, строка 87 · prototype

```
UE::DerivedData::IBuildInputResolver::~IBuildInputResolver()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943643"></a>

## UE::DerivedData::IBuildInputResolver::ResolveKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputResolver.h, строка 96 · function

```
void UE::DerivedData::IBuildInputResolver::ResolveKey(const FBuildKey & Key,IRequestOwner & Owner,FOnBuildKeyResolved && OnResolved)
```

Передаёт управление OnResolved с аргументами {Key, {}, EStatus::Error}. Сам вызов записан как отдельная инструкция.

AST · строки 96–102

```
101 Вызывает OnResolved({Key, {}, EStatus::Error})
```

<a id="sym-943644"></a>

## UE::DerivedData::IBuildInputResolver::ResolveInputMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputResolver.h, строка 111 · function

```
void UE::DerivedData::IBuildInputResolver::ResolveInputMeta(const FBuildDefinition & Definition,IRequestOwner & Owner,FOnBuildInputMetaResolved && OnResolved)
```

Передаёт управление OnResolved с аргументами {{}, EStatus::Error}. Сам вызов записан как отдельная инструкция.

AST · строки 111–117

```
116 Вызывает OnResolved({{}, EStatus::Error})
```

<a id="sym-943645"></a>

## UE::DerivedData::IBuildInputResolver::ResolveInputData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputResolver.h, строка 127 · function

```
void UE::DerivedData::IBuildInputResolver::ResolveInputData(const FBuildDefinition & Definition,IRequestOwner & Owner,FOnBuildInputDataResolved && OnResolved,FBuildInputFilter && Filter=FBuildInputFilter ())
```

Передаёт управление OnResolved с аргументами {{}, EStatus::Error}. Сам вызов записан как отдельная инструкция.

AST · строки 127–134

```
133 Вызывает OnResolved({{}, EStatus::Error})
```

<a id="sym-943646"></a>

## UE::DerivedData::IBuildInputResolver::ResolveInputData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputResolver.h, строка 144 · function

```
void UE::DerivedData::IBuildInputResolver::ResolveInputData(const FBuildAction & Action,IRequestOwner & Owner,FOnBuildInputDataResolved && OnResolved,FBuildInputFilter && Filter=FBuildInputFilter ())
```

Передаёт управление OnResolved с аргументами {{}, EStatus::Error}. Сам вызов записан как отдельная инструкция.

AST · строки 144–151

```
150 Вызывает OnResolved({{}, EStatus::Error})
```

<a id="sym-943647"></a>

## UE::DerivedData::Private::IBuildInputsInternal::~IBuildInputsInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 25 · prototype

```
UE::DerivedData::Private::IBuildInputsInternal::~IBuildInputsInternal()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943648"></a>

## UE::DerivedData::Private::IBuildInputsInternal::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 26 · prototype

```
const FSharedString & UE::DerivedData::Private::IBuildInputsInternal::GetName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943649"></a>

## UE::DerivedData::Private::IBuildInputsInternal::FindInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 27 · prototype

```
const FCompressedBuffer & UE::DerivedData::Private::IBuildInputsInternal::FindInput(FUtf8StringView Key) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943650"></a>

## UE::DerivedData::Private::IBuildInputsInternal::IterateInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 28 · prototype

```
void UE::DerivedData::Private::IBuildInputsInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FCompressedBuffer & Buffer)> Visitor) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943651"></a>

## UE::DerivedData::Private::IBuildInputsInternal::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 29 · prototype

```
void UE::DerivedData::Private::IBuildInputsInternal::AddRef() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943652"></a>

## UE::DerivedData::Private::IBuildInputsInternal::Release

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 30 · prototype

```
void UE::DerivedData::Private::IBuildInputsInternal::Release() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943653"></a>

## UE::DerivedData::Private::CreateBuildInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 33 · prototype

```
FBuildInputs UE::DerivedData::Private::CreateBuildInputs(IBuildInputsInternal * Input)
```

[Разбор связанной реализации](symbols-0942.md#sym-941339)

<a id="sym-943654"></a>

## UE::DerivedData::Private::IBuildInputsBuilderInternal::~IBuildInputsBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 38 · prototype

```
UE::DerivedData::Private::IBuildInputsBuilderInternal::~IBuildInputsBuilderInternal()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943655"></a>

## UE::DerivedData::Private::IBuildInputsBuilderInternal::AddInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 39 · prototype

```
void UE::DerivedData::Private::IBuildInputsBuilderInternal::AddInput(FUtf8StringView Key,const FCompressedBuffer & Buffer)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943656"></a>

## UE::DerivedData::Private::IBuildInputsBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 40 · prototype

```
FBuildInputs UE::DerivedData::Private::IBuildInputsBuilderInternal::Build()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943657"></a>

## UE::DerivedData::Private::CreateBuildInputsBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 43 · prototype

```
FBuildInputsBuilder UE::DerivedData::Private::CreateBuildInputsBuilder(IBuildInputsBuilderInternal * InputsBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941340)

<a id="sym-943658"></a>

## UE::DerivedData::FBuildInputs::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 61 · function

```
const FSharedString & UE::DerivedData::FBuildInputs::GetName() const
```

Возвращает результат Inputs->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает Inputs->GetName()
```

<a id="sym-943659"></a>

## UE::DerivedData::FBuildInputs::FindInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 64 · function

```
const FCompressedBuffer & UE::DerivedData::FBuildInputs::FindInput(FUtf8StringView Key) const
```

Возвращает результат Inputs->FindInput с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает Inputs->FindInput(Key)
```

<a id="sym-943660"></a>

## UE::DerivedData::FBuildInputs::IterateInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 67 · function

```
void UE::DerivedData::FBuildInputs::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FCompressedBuffer & Buffer)> Visitor) const
```

Передаёт управление Inputs->IterateInputs с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Inputs->IterateInputs(Visitor)
```

<a id="sym-943661"></a>

## UE::DerivedData::FBuildInputs::FBuildInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 77 · function

```
UE::DerivedData::FBuildInputs::FBuildInputs(Private::IBuildInputsInternal * InInputs)
```

AST · строки 77–80

```
78 Инициализирует — : Inputs(InInputs)
79 Пустое тело функции.
```

<a id="sym-943662"></a>

## UE::DerivedData::FBuildInputsBuilder::AddInput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 96 · function

```
void UE::DerivedData::FBuildInputsBuilder::AddInput(FUtf8StringView Key,const FCompressedBuffer & Buffer)
```

Передаёт управление InputsBuilder->AddInput с аргументами Key, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает InputsBuilder->AddInput(Key, Buffer)
```

<a id="sym-943663"></a>

## UE::DerivedData::FBuildInputsBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 102 · function

```
FBuildInputs UE::DerivedData::FBuildInputsBuilder::Build()
```

AST с фрагментами · строки 102–106

```
104 Операция — ON_SCOPE_EXIT { InputsBuilder = nullptr; }
105 Возвращает InputsBuilder->Build()
```

<a id="sym-943664"></a>

## UE::DerivedData::FBuildInputsBuilder::FBuildInputsBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 112 · function

```
UE::DerivedData::FBuildInputsBuilder::FBuildInputsBuilder(Private::IBuildInputsBuilderInternal * InInputsBuilder)
```

AST · строки 112–115

```
113 Инициализирует — : InputsBuilder(InInputsBuilder)
114 Пустое тело функции.
```

<a id="sym-943665"></a>

## UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 128 · function

```
UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs()
```

AST · строки 128–128

```
128 Инициализирует — : FBuildInputs(nullptr)
128 Пустое тело функции.
```

<a id="sym-943666"></a>

## UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 130 · function

```
UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs(FBuildInputs && InInputs)
```

AST · строки 130–130

```
130 Инициализирует — : FBuildInputs(MoveTemp(InInputs))
130 Пустое тело функции.
```

<a id="sym-943667"></a>

## UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 131 · function

```
UE::DerivedData::FOptionalBuildInputs::FOptionalBuildInputs(const FBuildInputs & InInputs)
```

AST · строки 131–131

```
131 Инициализирует — : FBuildInputs(InInputs)
131 Пустое тело функции.
```

<a id="sym-943668"></a>

## UE::DerivedData::FOptionalBuildInputs::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 132 · function

```
FOptionalBuildInputs & UE::DerivedData::FOptionalBuildInputs::operator =(FBuildInputs && InInputs)
```

Границы Ctags · строки 132–132

```
132 Вызывает FBuildInputs::operator=(MoveTemp(InInputs))
132 Возвращает *this
```

<a id="sym-943669"></a>

## UE::DerivedData::FOptionalBuildInputs::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 133 · function

```
FOptionalBuildInputs & UE::DerivedData::FOptionalBuildInputs::operator =(const FBuildInputs & InInputs)
```

Границы Ctags · строки 133–133

```
133 Вызывает FBuildInputs::operator=(InInputs)
133 Возвращает *this
```

<a id="sym-943670"></a>

## UE::DerivedData::FOptionalBuildInputs::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 136 · function

```
const FBuildInputs & UE::DerivedData::FOptionalBuildInputs::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 136–136

```
136 Возвращает *this
```

<a id="sym-943671"></a>

## UE::DerivedData::FOptionalBuildInputs::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 137 · function

```
FBuildInputs UE::DerivedData::FOptionalBuildInputs::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает MoveTemp(*this)
```

<a id="sym-943672"></a>

## UE::DerivedData::FOptionalBuildInputs::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 139 · function

```
bool UE::DerivedData::FOptionalBuildInputs::IsNull() const
```

AST · строки 139–139

```
139 Возвращает !IsValid()
```

<a id="sym-943673"></a>

## UE::DerivedData::FOptionalBuildInputs::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 140 · function

```
bool UE::DerivedData::FOptionalBuildInputs::IsValid() const
```

Возвращает результат Inputs.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает Inputs.IsValid()
```

<a id="sym-943674"></a>

## UE::DerivedData::FOptionalBuildInputs::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 141 · function

```
UE::DerivedData::FOptionalBuildInputs::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–141

```
141 Возвращает IsValid()
```

<a id="sym-943675"></a>

## UE::DerivedData::FOptionalBuildInputs::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataBuildInputs.h, строка 143 · function

```
void UE::DerivedData::FOptionalBuildInputs::Reset()
```

AST · строки 143–143

```
143 Записывает в *this значение FOptionalBuildInputs()
```

<a id="sym-943676"></a>

## UE::DerivedData::IBuildJob::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 37 · prototype

```
const FSharedString & UE::DerivedData::IBuildJob::GetName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943677"></a>

## UE::DerivedData::IBuildJob::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 39 · prototype

```
const FUtf8SharedString & UE::DerivedData::IBuildJob::GetFunction() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943678"></a>

## UE::DerivedData::IBuildJob::GetCache

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 42 · prototype

```
ICache * UE::DerivedData::IBuildJob::GetCache() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943679"></a>

## UE::DerivedData::IBuildJob::GetBuild

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 44 · prototype

```
IBuild & UE::DerivedData::IBuildJob::GetBuild() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943680"></a>

## UE::DerivedData::IBuildJob::StepExecution

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 47 · prototype

```
void UE::DerivedData::IBuildJob::StepExecution()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943681"></a>

## UE::DerivedData::IBuildJob::SkipExecuteRemote

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 50 · prototype

```
void UE::DerivedData::IBuildJob::SkipExecuteRemote()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943682"></a>

## UE::DerivedData::IBuildJob::SetOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildJob.h, строка 53 · prototype

```
void UE::DerivedData::IBuildJob::SetOutput(const FBuildOutput & Output)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943683"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 50 · function

```
bool UE::DerivedData::operator ==(const FBuildKey & A,const FBuildKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 50–53

```
52 Возвращает A.Hash == B.Hash
```

<a id="sym-943684"></a>

## UE::DerivedData::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 55 · function

```
bool UE::DerivedData::operator !=(const FBuildKey & A,const FBuildKey & B)
```

Результат определяет оператор != для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 55–58

```
57 Возвращает A.Hash != B.Hash
```

<a id="sym-943685"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 60 · function

```
bool UE::DerivedData::operator <(const FBuildKey & A,const FBuildKey & B)
```

Результат определяет оператор < для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 60–63

```
62 Возвращает A.Hash < B.Hash
```

<a id="sym-943686"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 65 · function

```
uint32 UE::DerivedData::GetTypeHash(const FBuildKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает GetTypeHash(Key.Hash)
```

<a id="sym-943687"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 71 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FBuildKey & Key)
```

Границы Ctags · строки 71–74

```
73 Возвращает Builder << ANSITEXTVIEW("Build/") << Key.Hash
```

<a id="sym-943688"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 78 · function

```
bool UE::DerivedData::operator ==(const FBuildActionKey & A,const FBuildActionKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 78–81

```
80 Возвращает A.Hash == B.Hash
```

<a id="sym-943689"></a>

## UE::DerivedData::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 83 · function

```
bool UE::DerivedData::operator !=(const FBuildActionKey & A,const FBuildActionKey & B)
```

Результат определяет оператор != для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 83–86

```
85 Возвращает A.Hash != B.Hash
```

<a id="sym-943690"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 88 · function

```
bool UE::DerivedData::operator <(const FBuildActionKey & A,const FBuildActionKey & B)
```

Результат определяет оператор < для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 88–91

```
90 Возвращает A.Hash < B.Hash
```

<a id="sym-943691"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 93 · function

```
uint32 UE::DerivedData::GetTypeHash(const FBuildActionKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает GetTypeHash(Key.Hash)
```

<a id="sym-943692"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 99 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FBuildActionKey & Key)
```

Границы Ctags · строки 99–102

```
101 Возвращает Builder << ANSITEXTVIEW("BuildAction/") << Key.Hash
```

<a id="sym-943693"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 106 · function

```
bool UE::DerivedData::operator ==(const FBuildValueKey & A,const FBuildValueKey & B)
```

AST · строки 106–109

```
108 Возвращает A.BuildKey == B.BuildKey && A.Id == B.Id
```

<a id="sym-943694"></a>

## UE::DerivedData::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 111 · function

```
bool UE::DerivedData::operator !=(const FBuildValueKey & A,const FBuildValueKey & B)
```

AST · строки 111–114

```
113 Возвращает A.BuildKey != B.BuildKey || A.Id != B.Id
```

<a id="sym-943695"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 116 · function

```
bool UE::DerivedData::operator <(const FBuildValueKey & A,const FBuildValueKey & B)
```

AST · строки 116–121

```
118 Объявляет — const FBuildKey& KeyA = A.BuildKey;
119 Объявляет — const FBuildKey& KeyB = B.BuildKey;
120 Возвращает KeyA == KeyB ? A.Id < B.Id : KeyA < KeyB
```

<a id="sym-943696"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 123 · function

```
uint32 UE::DerivedData::GetTypeHash(const FBuildValueKey & Key)
```

AST · строки 123–126

```
125 Возвращает HashCombine(GetTypeHash(Key.BuildKey), GetTypeHash(Key.Id))
```

<a id="sym-943697"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildKey.h, строка 129 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FBuildValueKey & Key)
```

Границы Ctags · строки 129–132

```
131 Возвращает Builder << Key.BuildKey << CharType('/') << Key.Id
```

<a id="sym-943698"></a>

## UE::DerivedData::Private::IBuildOutputInternal::~IBuildOutputInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 38 · prototype

```
UE::DerivedData::Private::IBuildOutputInternal::~IBuildOutputInternal()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943699"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 39 · prototype

```
const FSharedString & UE::DerivedData::Private::IBuildOutputInternal::GetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943700"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 40 · prototype

```
const FUtf8SharedString & UE::DerivedData::Private::IBuildOutputInternal::GetFunction() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943701"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 41 · prototype

```
const FCbObject & UE::DerivedData::Private::IBuildOutputInternal::GetMeta() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943702"></a>

## UE::DerivedData::Private::IBuildOutputInternal::FindMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 42 · prototype

```
bool UE::DerivedData::Private::IBuildOutputInternal::FindMeta(FUtf8StringView Key,FCbField & OutMeta) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943703"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 43 · prototype

```
const FValueWithId & UE::DerivedData::Private::IBuildOutputInternal::GetValue(const FValueId & Id) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943704"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetValues

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 44 · prototype

```
TConstArrayView<FValueWithId> UE::DerivedData::Private::IBuildOutputInternal::GetValues() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943705"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetMessages

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 45 · prototype

```
TConstArrayView<FBuildOutputMessage> UE::DerivedData::Private::IBuildOutputInternal::GetMessages() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943706"></a>

## UE::DerivedData::Private::IBuildOutputInternal::GetLogs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 46 · prototype

```
TConstArrayView<FBuildOutputLog> UE::DerivedData::Private::IBuildOutputInternal::GetLogs() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943707"></a>

## UE::DerivedData::Private::IBuildOutputInternal::HasLogs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 47 · prototype

```
bool UE::DerivedData::Private::IBuildOutputInternal::HasLogs() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943708"></a>

## UE::DerivedData::Private::IBuildOutputInternal::HasError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 48 · prototype

```
bool UE::DerivedData::Private::IBuildOutputInternal::HasError() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943709"></a>

## UE::DerivedData::Private::IBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 49 · prototype

```
void UE::DerivedData::Private::IBuildOutputInternal::Save(FCbWriter & Writer) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943710"></a>

## UE::DerivedData::Private::IBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 50 · prototype

```
void UE::DerivedData::Private::IBuildOutputInternal::Save(FCacheRecordBuilder & RecordBuilder) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943711"></a>

## UE::DerivedData::Private::IBuildOutputInternal::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 51 · prototype

```
void UE::DerivedData::Private::IBuildOutputInternal::AddRef() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943712"></a>

## UE::DerivedData::Private::IBuildOutputInternal::Release

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 52 · prototype

```
void UE::DerivedData::Private::IBuildOutputInternal::Release() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943713"></a>

## UE::DerivedData::Private::CreateBuildOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 55 · prototype

```
FBuildOutput UE::DerivedData::Private::CreateBuildOutput(IBuildOutputInternal * Output)
```

[Разбор связанной реализации](symbols-0942.md#sym-941576)

<a id="sym-943714"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::~IBuildOutputBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 60 · prototype

```
UE::DerivedData::Private::IBuildOutputBuilderInternal::~IBuildOutputBuilderInternal()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943715"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::AddMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 61 · prototype

```
void UE::DerivedData::Private::IBuildOutputBuilderInternal::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943716"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 62 · prototype

```
void UE::DerivedData::Private::IBuildOutputBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943717"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::AddMessage

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 63 · prototype

```
void UE::DerivedData::Private::IBuildOutputBuilderInternal::AddMessage(const FBuildOutputMessage & Message)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943718"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::AddLog

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 64 · prototype

```
void UE::DerivedData::Private::IBuildOutputBuilderInternal::AddLog(const FBuildOutputLog & Log)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943719"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::HasError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 65 · prototype

```
bool UE::DerivedData::Private::IBuildOutputBuilderInternal::HasError() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943720"></a>

## UE::DerivedData::Private::IBuildOutputBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 66 · prototype

```
FBuildOutput UE::DerivedData::Private::IBuildOutputBuilderInternal::Build()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943721"></a>

## UE::DerivedData::Private::CreateBuildOutputBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 69 · prototype

```
FBuildOutputBuilder UE::DerivedData::Private::CreateBuildOutputBuilder(IBuildOutputBuilderInternal * OutputBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941577)

<a id="sym-943722"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 83 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EBuildOutputMessageLevel Level)
```

[Разбор связанной реализации](symbols-0942.md#sym-941579)

<a id="sym-943723"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 98 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EBuildOutputLogLevel Level)
```

[Разбор связанной реализации](symbols-0942.md#sym-941580)

<a id="sym-943724"></a>

## UE::DerivedData::FBuildOutput::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 126 · function

```
const FSharedString & UE::DerivedData::FBuildOutput::GetName() const
```

Возвращает результат Output->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–126

```
126 Возвращает Output->GetName()
```

<a id="sym-943725"></a>

## UE::DerivedData::FBuildOutput::GetFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 129 · function

```
const FUtf8SharedString & UE::DerivedData::FBuildOutput::GetFunction() const
```

Возвращает результат Output->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–129

```
129 Возвращает Output->GetFunction()
```

<a id="sym-943726"></a>

## UE::DerivedData::FBuildOutput::GetMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 132 · function

```
const FCbObject & UE::DerivedData::FBuildOutput::GetMeta() const
```

Возвращает результат Output->GetMeta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–132

```
132 Возвращает Output->GetMeta()
```

<a id="sym-943727"></a>

## UE::DerivedData::FBuildOutput::FindMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 135 · function

```
bool UE::DerivedData::FBuildOutput::FindMeta(FUtf8StringView Key,FCbField & OutMeta) const
```

Возвращает результат Output->FindMeta с аргументами Key, OutMeta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Output->FindMeta(Key, OutMeta)
```

<a id="sym-943728"></a>

## UE::DerivedData::FBuildOutput::GetValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 138 · function

```
const FValueWithId & UE::DerivedData::FBuildOutput::GetValue(const FValueId & Id) const
```

Возвращает результат Output->GetValue с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает Output->GetValue(Id)
```

<a id="sym-943729"></a>

## UE::DerivedData::FBuildOutput::GetValues

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 141 · function

```
TConstArrayView<FValueWithId> UE::DerivedData::FBuildOutput::GetValues() const
```

Возвращает результат Output->GetValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает Output->GetValues()
```

<a id="sym-943730"></a>

## UE::DerivedData::FBuildOutput::GetMessages

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 144 · function

```
TConstArrayView<FBuildOutputMessage> UE::DerivedData::FBuildOutput::GetMessages() const
```

Возвращает результат Output->GetMessages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает Output->GetMessages()
```

<a id="sym-943731"></a>

## UE::DerivedData::FBuildOutput::GetLogs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 147 · function

```
TConstArrayView<FBuildOutputLog> UE::DerivedData::FBuildOutput::GetLogs() const
```

Возвращает результат Output->GetLogs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает Output->GetLogs()
```

<a id="sym-943732"></a>

## UE::DerivedData::FBuildOutput::HasLogs

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 150 · function

```
bool UE::DerivedData::FBuildOutput::HasLogs() const
```

Возвращает результат Output->HasLogs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает Output->HasLogs()
```

<a id="sym-943733"></a>

## UE::DerivedData::FBuildOutput::HasError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 153 · function

```
bool UE::DerivedData::FBuildOutput::HasError() const
```

Возвращает результат Output->HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Output->HasError()
```

<a id="sym-943734"></a>

## UE::DerivedData::FBuildOutput::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 156 · function

```
void UE::DerivedData::FBuildOutput::Save(FCbWriter & Writer) const
```

Передаёт управление Output->Save с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Output->Save(Writer)
```

<a id="sym-943735"></a>

## UE::DerivedData::FBuildOutput::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 162 · function

```
void UE::DerivedData::FBuildOutput::Save(FCacheRecordBuilder & RecordBuilder) const
```

Передаёт управление Output->Save с аргументами RecordBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Output->Save(RecordBuilder)
```

<a id="sym-943736"></a>

## UE::DerivedData::FBuildOutput::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 175 · prototype

```
UE_API FOptionalBuildOutput UE::DerivedData::FBuildOutput::Load(const FSharedString & Name,const FUtf8SharedString & Function,const FCbObject & Output)
```

[Разбор связанной реализации](symbols-0942.md#sym-941581)

Комментарий исходника

```
Load a build output.

@param Name       The name by which to identify this output for logging and profiling.
@param Function   The name of the build function that produced this output.
@param Output     The saved output to load.
@return A valid build output, or null on error.
```

<a id="sym-943737"></a>

## UE::DerivedData::FBuildOutput::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 176 · prototype

```
UE_API FOptionalBuildOutput UE::DerivedData::FBuildOutput::Load(const FSharedString & Name,const FUtf8SharedString & Function,const FCacheRecord & Output)
```

[Разбор связанной реализации](symbols-0942.md#sym-941582)

<a id="sym-943738"></a>

## UE::DerivedData::FBuildOutput::FBuildOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 182 · function

```
UE::DerivedData::FBuildOutput::FBuildOutput(Private::IBuildOutputInternal * InOutput)
```

AST · строки 182–185

```
183 Инициализирует — : Output(InOutput)
184 Пустое тело функции.
```

<a id="sym-943739"></a>

## UE::DerivedData::FBuildOutputBuilder::AddMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 201 · function

```
void UE::DerivedData::FBuildOutputBuilder::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

Возвращает результат OutputBuilder->AddMeta с аргументами Key, Meta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает OutputBuilder->AddMeta(Key, Meta)
```

<a id="sym-943740"></a>

## UE::DerivedData::FBuildOutputBuilder::AddValue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 207 · function

```
void UE::DerivedData::FBuildOutputBuilder::AddValue(const FValueId & Id,const FValue & Value)
```

Передаёт управление OutputBuilder->AddValue с аргументами Id, Value. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает OutputBuilder->AddValue(Id, Value)
```

<a id="sym-943741"></a>

## UE::DerivedData::FBuildOutputBuilder::AddMessage

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 213 · function

```
void UE::DerivedData::FBuildOutputBuilder::AddMessage(const FBuildOutputMessage & Message)
```

Передаёт управление OutputBuilder->AddMessage с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает OutputBuilder->AddMessage(Message)
```

<a id="sym-943742"></a>

## UE::DerivedData::FBuildOutputBuilder::AddLog

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 219 · function

```
void UE::DerivedData::FBuildOutputBuilder::AddLog(const FBuildOutputLog & Log)
```

Передаёт управление OutputBuilder->AddLog с аргументами Log. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает OutputBuilder->AddLog(Log)
```

<a id="sym-943743"></a>

## UE::DerivedData::FBuildOutputBuilder::HasError

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 225 · function

```
bool UE::DerivedData::FBuildOutputBuilder::HasError() const
```

Возвращает результат OutputBuilder->HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает OutputBuilder->HasError()
```

<a id="sym-943744"></a>

## UE::DerivedData::FBuildOutputBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 231 · function

```
FBuildOutput UE::DerivedData::FBuildOutputBuilder::Build()
```

AST с фрагментами · строки 231–235

```
233 Операция — ON_SCOPE_EXIT { OutputBuilder = nullptr; }
234 Возвращает OutputBuilder->Build()
```

<a id="sym-943745"></a>

## UE::DerivedData::FBuildOutputBuilder::FBuildOutputBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 241 · function

```
UE::DerivedData::FBuildOutputBuilder::FBuildOutputBuilder(Private::IBuildOutputBuilderInternal * InOutputBuilder)
```

AST · строки 241–244

```
242 Инициализирует — : OutputBuilder(InOutputBuilder)
243 Пустое тело функции.
```

<a id="sym-943746"></a>

## UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 257 · function

```
UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput()
```

AST · строки 257–257

```
257 Инициализирует — : FBuildOutput(nullptr)
257 Пустое тело функции.
```

<a id="sym-943747"></a>

## UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 259 · function

```
UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput(FBuildOutput && InOutput)
```

AST · строки 259–259

```
259 Инициализирует — : FBuildOutput(MoveTemp(InOutput))
259 Пустое тело функции.
```

<a id="sym-943748"></a>

## UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 260 · function

```
UE::DerivedData::FOptionalBuildOutput::FOptionalBuildOutput(const FBuildOutput & InOutput)
```

AST · строки 260–260

```
260 Инициализирует — : FBuildOutput(InOutput)
260 Пустое тело функции.
```

<a id="sym-943749"></a>

## UE::DerivedData::FOptionalBuildOutput::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 261 · function

```
FOptionalBuildOutput & UE::DerivedData::FOptionalBuildOutput::operator =(FBuildOutput && InOutput)
```

Границы Ctags · строки 261–261

```
261 Вызывает FBuildOutput::operator=(MoveTemp(InOutput))
261 Возвращает *this
```

<a id="sym-943750"></a>

## UE::DerivedData::FOptionalBuildOutput::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 262 · function

```
FOptionalBuildOutput & UE::DerivedData::FOptionalBuildOutput::operator =(const FBuildOutput & InOutput)
```

Границы Ctags · строки 262–262

```
262 Вызывает FBuildOutput::operator=(InOutput)
262 Возвращает *this
```

<a id="sym-943751"></a>

## UE::DerivedData::FOptionalBuildOutput::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 265 · function

```
const FBuildOutput & UE::DerivedData::FOptionalBuildOutput::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 265–265

```
265 Возвращает *this
```

<a id="sym-943752"></a>

## UE::DerivedData::FOptionalBuildOutput::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 266 · function

```
FBuildOutput UE::DerivedData::FOptionalBuildOutput::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает MoveTemp(*this)
```

<a id="sym-943753"></a>

## UE::DerivedData::FOptionalBuildOutput::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 268 · function

```
bool UE::DerivedData::FOptionalBuildOutput::IsNull() const
```

AST · строки 268–268

```
268 Возвращает !IsValid()
```

<a id="sym-943754"></a>

## UE::DerivedData::FOptionalBuildOutput::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 269 · function

```
bool UE::DerivedData::FOptionalBuildOutput::IsValid() const
```

Возвращает результат Output.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает Output.IsValid()
```

<a id="sym-943755"></a>

## UE::DerivedData::FOptionalBuildOutput::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 270 · function

```
UE::DerivedData::FOptionalBuildOutput::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 270–270

```
270 Возвращает IsValid()
```

<a id="sym-943756"></a>

## UE::DerivedData::FOptionalBuildOutput::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataBuildOutput.h, строка 272 · function

```
void UE::DerivedData::FOptionalBuildOutput::Reset()
```

AST · строки 272–272

```
272 Записывает в *this значение FOptionalBuildOutput()
```

<a id="sym-943757"></a>

## UE::DerivedData::IBuildScheduler::~IBuildScheduler

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 31 · prototype

```
UE::DerivedData::IBuildScheduler::~IBuildScheduler()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943758"></a>

## UE::DerivedData::IBuildScheduler::BeginJob

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 34 · prototype

```
TUniquePtr<IBuildJobSchedule> UE::DerivedData::IBuildScheduler::BeginJob(IBuildJob & Job,IRequestOwner & Owner)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943759"></a>

## UE::DerivedData::IBuildJobSchedule::~IBuildJobSchedule

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 64 · prototype

```
UE::DerivedData::IBuildJobSchedule::~IBuildJobSchedule()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943760"></a>

## UE::DerivedData::IBuildJobSchedule::EditParameters

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 66 · prototype

```
FBuildSchedulerParams & UE::DerivedData::IBuildJobSchedule::EditParameters()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943761"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleCacheQuery

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 69 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleCacheQuery()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943762"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleCacheStore

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 71 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleCacheStore()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943763"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleResolveKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 73 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleResolveKey()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943764"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleResolveInputMeta

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 75 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleResolveInputMeta()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943765"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleResolveInputData

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 81 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleResolveInputData()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943766"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleExecuteRemote

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 83 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleExecuteRemote()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943767"></a>

## UE::DerivedData::IBuildJobSchedule::ScheduleExecuteLocal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 85 · prototype

```
void UE::DerivedData::IBuildJobSchedule::ScheduleExecuteLocal()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943768"></a>

## UE::DerivedData::IBuildJobSchedule::EndJob

Source/Developer/DerivedDataCache/Public/DerivedDataBuildScheduler.h, строка 88 · prototype

```
void UE::DerivedData::IBuildJobSchedule::EndJob()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943769"></a>

## UE::DerivedData::IBuildSchedulerTypeQueue::~IBuildSchedulerTypeQueue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSchedulerQueue.h, строка 28 · prototype

```
UE::DerivedData::IBuildSchedulerTypeQueue::~IBuildSchedulerTypeQueue()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943770"></a>

## UE::DerivedData::IBuildSchedulerTypeQueue::GetTypeName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSchedulerQueue.h, строка 31 · prototype

```
const FUtf8SharedString & UE::DerivedData::IBuildSchedulerTypeQueue::GetTypeName() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943771"></a>

## UE::DerivedData::IBuildSchedulerTypeQueue::Queue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSchedulerQueue.h, строка 33 · prototype

```
void UE::DerivedData::IBuildSchedulerTypeQueue::Queue(IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943772"></a>

## UE::DerivedData::IBuildSchedulerMemoryQueue::~IBuildSchedulerMemoryQueue

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSchedulerQueue.h, строка 48 · prototype

```
UE::DerivedData::IBuildSchedulerMemoryQueue::~IBuildSchedulerMemoryQueue()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943773"></a>

## UE::DerivedData::IBuildSchedulerMemoryQueue::Reserve

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSchedulerQueue.h, строка 50 · prototype

```
void UE::DerivedData::IBuildSchedulerMemoryQueue::Reserve(uint64 Memory,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943774"></a>

## UE::DerivedData::Private::IBuildSessionInternal::~IBuildSessionInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 25 · prototype

```
UE::DerivedData::Private::IBuildSessionInternal::~IBuildSessionInternal()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943775"></a>

## UE::DerivedData::Private::IBuildSessionInternal::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 26 · prototype

```
const FSharedString & UE::DerivedData::Private::IBuildSessionInternal::GetName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943776"></a>

## UE::DerivedData::Private::IBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 27 · prototype

```
void UE::DerivedData::Private::IBuildSessionInternal::Build(const FBuildKey & Key,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943777"></a>

## UE::DerivedData::Private::IBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 32 · prototype

```
void UE::DerivedData::Private::IBuildSessionInternal::Build(const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943778"></a>

## UE::DerivedData::Private::IBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 38 · prototype

```
void UE::DerivedData::Private::IBuildSessionInternal::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943779"></a>

## UE::DerivedData::Private::CreateBuildSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 46 · prototype

```
FBuildSession UE::DerivedData::Private::CreateBuildSession(IBuildSessionInternal * Session)
```

[Разбор связанной реализации](symbols-0942.md#sym-941664)

<a id="sym-943780"></a>

## UE::DerivedData::FBuildSession::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 64 · function

```
const FSharedString & UE::DerivedData::FBuildSession::GetName() const
```

Возвращает результат Session->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает Session->GetName()
```

<a id="sym-943781"></a>

## UE::DerivedData::FBuildSession::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 79 · function

```
void UE::DerivedData::FBuildSession::Build(const FBuildKey & Key,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 79–86

```
85 Вызывает Session->Build(Key, Policy, Owner, MoveTemp(OnComplete))
```

<a id="sym-943782"></a>

## UE::DerivedData::FBuildSession::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 99 · function

```
void UE::DerivedData::FBuildSession::Build(const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 99–107

```
106 Вызывает Session->Build(Definition, Inputs, Policy, Owner, MoveTemp(OnComplete))
```

<a id="sym-943783"></a>

## UE::DerivedData::FBuildSession::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 120 · function

```
void UE::DerivedData::FBuildSession::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 120–128

```
127 Вызывает Session->Build(Action, Inputs, Policy, Owner, MoveTemp(OnComplete))
```

<a id="sym-943784"></a>

## UE::DerivedData::FBuildSession::FBuildSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 135 · function

```
UE::DerivedData::FBuildSession::FBuildSession(Private::IBuildSessionInternal * InSession)
```

AST · строки 135–138

```
136 Инициализирует — : Session(InSession)
137 Пустое тело функции.
```

<a id="sym-943785"></a>

## UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 151 · function

```
UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession()
```

AST · строки 151–151

```
151 Инициализирует — : FBuildSession(nullptr)
151 Пустое тело функции.
```

<a id="sym-943786"></a>

## UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 153 · function

```
UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession(FBuildSession && InSession)
```

AST · строки 153–153

```
153 Инициализирует — : FBuildSession(MoveTemp(InSession))
153 Пустое тело функции.
```

<a id="sym-943787"></a>

## UE::DerivedData::FOptionalBuildSession::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 154 · function

```
FOptionalBuildSession & UE::DerivedData::FOptionalBuildSession::operator =(FBuildSession && InSession)
```

Границы Ctags · строки 154–154

```
154 Вызывает FBuildSession::operator=(MoveTemp(InSession))
154 Возвращает *this
```

<a id="sym-943788"></a>

## UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 156 · prototype

```
UE::DerivedData::FOptionalBuildSession::FOptionalBuildSession(const FBuildSession & InSession)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-943789"></a>

## UE::DerivedData::FOptionalBuildSession::operator =

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 157 · prototype

```
FOptionalBuildSession & UE::DerivedData::FOptionalBuildSession::operator =(const FBuildSession & InSession)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-943790"></a>

## UE::DerivedData::FOptionalBuildSession::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 160 · function

```
FBuildSession & UE::DerivedData::FOptionalBuildSession::Get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 160–160

```
160 Возвращает *this
```

<a id="sym-943791"></a>

## UE::DerivedData::FOptionalBuildSession::Get

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 161 · function

```
FBuildSession UE::DerivedData::FOptionalBuildSession::Get()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает MoveTemp(*this)
```

<a id="sym-943792"></a>

## UE::DerivedData::FOptionalBuildSession::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 163 · function

```
bool UE::DerivedData::FOptionalBuildSession::IsNull() const
```

AST · строки 163–163

```
163 Возвращает !IsValid()
```

<a id="sym-943793"></a>

## UE::DerivedData::FOptionalBuildSession::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 164 · function

```
bool UE::DerivedData::FOptionalBuildSession::IsValid() const
```

Возвращает результат Session.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Session.IsValid()
```

<a id="sym-943794"></a>

## UE::DerivedData::FOptionalBuildSession::operator bool

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 165 · function

```
UE::DerivedData::FOptionalBuildSession::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает IsValid()
```

<a id="sym-943795"></a>

## UE::DerivedData::FOptionalBuildSession::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataBuildSession.h, строка 167 · function

```
void UE::DerivedData::FOptionalBuildSession::Reset()
```

AST · строки 167–167

```
167 Записывает в *this значение FOptionalBuildSession()
```

<a id="sym-943796"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 72 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(EBuildPolicy)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-943797"></a>

## UE::DerivedData::Private::IBuildPolicyShared::~IBuildPolicyShared

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 85 · prototype

```
UE::DerivedData::Private::IBuildPolicyShared::~IBuildPolicyShared()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943798"></a>

## UE::DerivedData::Private::IBuildPolicyShared::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 86 · prototype

```
void UE::DerivedData::Private::IBuildPolicyShared::AddRef() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943799"></a>

## UE::DerivedData::Private::IBuildPolicyShared::Release

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 87 · prototype

```
void UE::DerivedData::Private::IBuildPolicyShared::Release() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943800"></a>

## UE::DerivedData::Private::IBuildPolicyShared::GetValuePolicies

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 88 · prototype

```
TConstArrayView<FBuildValuePolicy> UE::DerivedData::Private::IBuildPolicyShared::GetValuePolicies() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943801"></a>

## UE::DerivedData::Private::IBuildPolicyShared::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 89 · prototype

```
void UE::DerivedData::Private::IBuildPolicyShared::AddValuePolicy(const FBuildValuePolicy & Policy)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943802"></a>

## UE::DerivedData::FBuildPolicy::FBuildPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 97 · prototype

```
UE::DerivedData::FBuildPolicy::FBuildPolicy()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943803"></a>

## UE::DerivedData::FBuildPolicy::FBuildPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 100 · function

```
UE::DerivedData::FBuildPolicy::FBuildPolicy(EBuildPolicy Policy)
```

AST · строки 100–104

```
101 Инициализирует — : CombinedPolicy(Policy) , DefaultPolicy(Policy)
103 Пустое тело функции.
```

<a id="sym-943804"></a>

## UE::DerivedData::FBuildPolicy::IsUniform

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 107 · function

```
bool UE::DerivedData::FBuildPolicy::IsUniform() const
```

Возвращает результат применения оператора ! к Shared.

AST · строки 107–107

```
107 Возвращает !Shared
```

<a id="sym-943805"></a>

## UE::DerivedData::FBuildPolicy::GetCombinedPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 110 · function

```
EBuildPolicy UE::DerivedData::FBuildPolicy::GetCombinedPolicy() const
```

AST · строки 110–110

```
110 Возвращает CombinedPolicy
```

<a id="sym-943806"></a>

## UE::DerivedData::FBuildPolicy::GetDefaultPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 113 · function

```
EBuildPolicy UE::DerivedData::FBuildPolicy::GetDefaultPolicy() const
```

AST · строки 113–113

```
113 Возвращает DefaultPolicy
```

<a id="sym-943807"></a>

## UE::DerivedData::FBuildPolicy::GetValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 116 · prototype

```
UE_API EBuildPolicy UE::DerivedData::FBuildPolicy::GetValuePolicy(const FValueId & Id) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941218)

Комментарий исходника

```
Returns the build policy to use for the value.
```

<a id="sym-943808"></a>

## UE::DerivedData::FBuildPolicy::GetValuePolicies

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 119 · function

```
TConstArrayView<FBuildValuePolicy> UE::DerivedData::FBuildPolicy::GetValuePolicies() const
```

AST · строки 119–122

```
121 Возвращает Shared ? Shared->GetValuePolicies() : TConstArrayView<FBuildValuePolicy>()
```

<a id="sym-943809"></a>

## UE::DerivedData::FBuildPolicy::Transform

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 125 · prototype

```
UE_API FBuildPolicy UE::DerivedData::FBuildPolicy::Transform(TFunctionRef<EBuildPolicy (EBuildPolicy)> Op) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941219)

Комментарий исходника

```
Returns a copy of this policy transformed by an operation.
```

<a id="sym-943810"></a>

## UE::DerivedData::FBuildPolicyBuilder::FBuildPolicyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 140 · prototype

```
UE::DerivedData::FBuildPolicyBuilder::FBuildPolicyBuilder()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943811"></a>

## UE::DerivedData::FBuildPolicyBuilder::FBuildPolicyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 143 · function

```
UE::DerivedData::FBuildPolicyBuilder::FBuildPolicyBuilder(EBuildPolicy Policy)
```

AST · строки 143–146

```
144 Инициализирует — : BasePolicy(Policy)
145 Пустое тело функции.
```

<a id="sym-943812"></a>

## UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 149 · prototype

```
UE_API void UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy(const FBuildValuePolicy & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941220)

Комментарий исходника

```
Adds a build policy override for a value.
```

<a id="sym-943813"></a>

## UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 150 · function

```
void UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy(const FValueId & Id,EBuildPolicy Policy)
```

Передаёт управление AddValuePolicy с аргументами {Id, Policy}. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает AddValuePolicy({Id, Policy})
```

<a id="sym-943814"></a>

## UE::DerivedData::FBuildPolicyBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 153 · prototype

```
UE_API FBuildPolicy UE::DerivedData::FBuildPolicyBuilder::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941221)

Комментарий исходника

```
Build a build policy, which makes this builder subsequently unusable.
```

<a id="sym-943815"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Public/DerivedDataBuildTypes.h, строка 192 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(EBuildStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-943816"></a>

## UE::DerivedData::FBuildVersionBuilder::FBuildVersionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 29 · prototype

```
UE::DerivedData::FBuildVersionBuilder::FBuildVersionBuilder()
```

[Разбор связанной реализации](symbols-0944.md#sym-943822)

<a id="sym-943817"></a>

## UE::DerivedData::FBuildVersionBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 31 · prototype

```
FGuid UE::DerivedData::FBuildVersionBuilder::Build() const
```

[Разбор связанной реализации](symbols-0944.md#sym-943823)

<a id="sym-943818"></a>

## UE::DerivedData::FBuildVersionBuilder::GetArchiveName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 33 · function

```
FString UE::DerivedData::FBuildVersionBuilder::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FBuildVersionBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("FBuildVersionBuilder")
```

<a id="sym-943819"></a>

## UE::DerivedData::FBuildVersionBuilder::Serialize

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 35 · prototype

```
void UE::DerivedData::FBuildVersionBuilder::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-0944.md#sym-943824)

<a id="sym-943820"></a>

## UE::DerivedData::FBuildVersionBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 38 · prototype

```
FArchive & UE::DerivedData::FBuildVersionBuilder::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0944.md#sym-943825)

<a id="sym-943821"></a>

## UE::DerivedData::FBuildVersionBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 41 · function

```
FBuildVersionBuilder & UE::DerivedData::FBuildVersionBuilder::operator <<(ArgType && Arg)
```

Границы Ctags · строки 41–46

```
43 Объявляет — FArchive& Ar = *this;
44 Операция — Ar << const_cast<std::decay_t<ArgType>&>(Arg)
45 Возвращает *this
```

<a id="sym-943822"></a>

## UE::DerivedData::FBuildVersionBuilder::FBuildVersionBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 52 · function

```
UE::DerivedData::FBuildVersionBuilder::FBuildVersionBuilder()
```

AST · строки 52–60

```
54 Вызывает SetIsSaving(true)
55 Вызывает SetIsPersistent(false)
58 Объявляет — static FGuid BaseVersion(TEXT("b9080e6a-9eb2-4c25-8810-e957009fa0a1"));
59 Вызывает HashBuilder.Update(&BaseVersion, sizeof(FGuid))
```

<a id="sym-943823"></a>

## UE::DerivedData::FBuildVersionBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 62 · function

```
FGuid UE::DerivedData::FBuildVersionBuilder::Build() const
```

AST · строки 62–74

```
64 Объявляет — FXxHash128 Hash = HashBuilder.Finalize();
65 Объявляет — uint32 A = uint32(Hash.HashHigh >> 32);
66 Объявляет — uint32 B = uint32(Hash.HashHigh);
67 Объявляет — uint32 C = uint32(Hash.HashLow >> 32);
68 Объявляет — uint32 D = uint32(Hash.HashLow);
71 Записывает в B значение (B & ~0x0000f000) | 0x00003000
72 Записывает в C значение (C & ~0xc0000000) | 0x80000000
73 Возвращает FGuid(A, B, C, D)
```

<a id="sym-943824"></a>

## UE::DerivedData::FBuildVersionBuilder::Serialize

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 76 · function

```
void UE::DerivedData::FBuildVersionBuilder::Serialize(void * Data,int64 Num)
```

AST · строки 76–79

```
78 Вызывает HashBuilder.Update(Data, uint64(Num))
```

<a id="sym-943825"></a>

## UE::DerivedData::FBuildVersionBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildVersion.h, строка 81 · function

```
FArchive & UE::DerivedData::FBuildVersionBuilder::operator <<(FName & Name)
```

Границы Ctags · строки 81–85

```
83 Объявляет — FString NameString = Name.ToString();
84 Возвращает *this << NameString
```

<a id="sym-943826"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::~IBuildWorkerBuilderInternal

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 45 · prototype

```
UE::DerivedData::Private::IBuildWorkerBuilderInternal::~IBuildWorkerBuilderInternal()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943827"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 46 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetName(FUtf8StringView Name)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943828"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetPath

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 47 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetPath(FUtf8StringView Path)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943829"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetHostPlatform

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 48 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetHostPlatform(FUtf8StringView Name)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943830"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetBuildSystemVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 49 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetBuildSystemVersion(const FGuid & Version)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943831"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 50 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddFunction(FUtf8StringView Name,const FGuid & Version)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943832"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddDirectory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 51 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddDirectory(FUtf8StringView Path)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943833"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddFile

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 52 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddFile(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943834"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddExecutable

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 53 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::AddExecutable(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943835"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetEnvironment

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 54 · prototype

```
void UE::DerivedData::Private::IBuildWorkerBuilderInternal::SetEnvironment(FUtf8StringView Name,FUtf8StringView Value)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943836"></a>

## UE::DerivedData::Private::IBuildWorkerBuilderInternal::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 55 · prototype

```
FBuildWorker UE::DerivedData::Private::IBuildWorkerBuilderInternal::Build(FStringView PackagePath)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943837"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 71 · function

```
bool UE::DerivedData::operator ==(const FBuildWorkerKey & A,const FBuildWorkerKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 71–74

```
73 Возвращает A.Hash == B.Hash
```

<a id="sym-943838"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 76 · function

```
bool UE::DerivedData::operator <(const FBuildWorkerKey & A,const FBuildWorkerKey & B)
```

Результат определяет оператор < для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 76–79

```
78 Возвращает A.Hash < B.Hash
```

<a id="sym-943839"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 81 · function

```
uint32 UE::DerivedData::GetTypeHash(const FBuildWorkerKey & Key)
```

Возвращает результат GetTypeHashHelper с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetTypeHashHelper(Key.Hash)
```

<a id="sym-943840"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 87 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FBuildWorkerKey & Key)
```

Границы Ctags · строки 87–90

```
89 Возвращает Builder << ANSITEXTVIEW("BuildWorker/") << Key.Hash
```

<a id="sym-943841"></a>

## UE::DerivedData::FBuildWorker::GetKey

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 107 · function

```
FBuildWorkerKey UE::DerivedData::FBuildWorker::GetKey() const
```

AST · строки 107–110

```
109 Возвращает Key
```

<a id="sym-943842"></a>

## UE::DerivedData::FBuildWorker::GetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 112 · prototype

```
UE_API FUtf8StringView UE::DerivedData::FBuildWorker::GetName() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941680)

<a id="sym-943843"></a>

## UE::DerivedData::FBuildWorker::GetPath

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 113 · prototype

```
UE_API FUtf8StringView UE::DerivedData::FBuildWorker::GetPath() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941681)

<a id="sym-943844"></a>

## UE::DerivedData::FBuildWorker::GetHostPlatform

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 114 · prototype

```
UE_API FUtf8StringView UE::DerivedData::FBuildWorker::GetHostPlatform() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941682)

<a id="sym-943845"></a>

## UE::DerivedData::FBuildWorker::GetBuildSystemVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 115 · prototype

```
UE_API FGuid UE::DerivedData::FBuildWorker::GetBuildSystemVersion() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941683)

<a id="sym-943846"></a>

## UE::DerivedData::FBuildWorker::IterateFunctions

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 117 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::IterateFunctions(TFunctionRef<void (FUtf8StringView Name,const FGuid & Version)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941684)

<a id="sym-943847"></a>

## UE::DerivedData::FBuildWorker::IterateDirectories

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 118 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::IterateDirectories(TFunctionRef<void (FUtf8StringView Path)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941685)

<a id="sym-943848"></a>

## UE::DerivedData::FBuildWorker::IterateFiles

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 119 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::IterateFiles(TFunctionRef<void (FUtf8StringView Path,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941686)

<a id="sym-943849"></a>

## UE::DerivedData::FBuildWorker::IterateExecutables

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 120 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::IterateExecutables(TFunctionRef<void (FUtf8StringView Path,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941687)

<a id="sym-943850"></a>

## UE::DerivedData::FBuildWorker::IterateEnvironment

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 121 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::IterateEnvironment(TFunctionRef<void (FUtf8StringView Name,FUtf8StringView Value)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941688)

<a id="sym-943851"></a>

## UE::DerivedData::FBuildWorker::Resolve

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 124 · prototype

```
UE_API void UE::DerivedData::FBuildWorker::Resolve(TConstArrayView<FIoHash> RawHashes,IRequestOwner & Owner,FOnBuildWorkerResolved && OnResolved) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941689)

Комментарий исходника

```
Resolves files and executables referenced by this build worker, by raw hash.
```

<a id="sym-943852"></a>

## UE::DerivedData::FBuildWorker::Extract

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 127 · prototype

```
UE_API bool UE::DerivedData::FBuildWorker::Extract(FStringView OutputPath) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941690)

Комментарий исходника

```
Extracts the build worker into a directory, which must be empty.
```

<a id="sym-943853"></a>

## UE::DerivedData::FBuildWorker::Save

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 130 · function

```
const FCbObject & UE::DerivedData::FBuildWorker::Save() const
```

Границы Ctags · строки 130–133

```
132 Возвращает Object
```

<a id="sym-943854"></a>

## UE::DerivedData::FBuildWorker::GetPackagePath

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 136 · prototype

```
UE_API FStringView UE::DerivedData::FBuildWorker::GetPackagePath() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941695)

Комментарий исходника

```
Path to the package that this worker was loaded from. Empty when not loaded from a package.
```

<a id="sym-943855"></a>

## UE::DerivedData::FBuildWorker::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 139 · prototype

```
UE_API TOptional<FBuildWorker> UE::DerivedData::FBuildWorker::Load(FStringView PackagePath)
```

[Разбор связанной реализации](symbols-0942.md#sym-941696)

Комментарий исходника

```
Loads a build worker from a package created by FBuildWorkerBuilder::Build.
```

<a id="sym-943856"></a>

## UE::DerivedData::FBuildWorker::Load

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 147 · prototype

```
UE_API FBuildWorker UE::DerivedData::FBuildWorker::Load(FCbObject Object,TNotNull<TUniquePtr<IBuildWorkerResolver>> Resolver)
```

[Разбор связанной реализации](symbols-0942.md#sym-941698)

Комментарий исходника

```
Loads a build worker from a compact binary object.

@param Object     An object saved from a build worker. Holds a reference and is cloned if not owned.
@param Resolver   A resolver used to find file data referenced by the build worker.
```

<a id="sym-943857"></a>

## UE::DerivedData::FBuildWorker::FBuildWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 151 · function

```
UE::DerivedData::FBuildWorker::FBuildWorker(FIntrusiveUnsetOptionalState)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-943858"></a>

## UE::DerivedData::FBuildWorker::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 152 · function

```
bool UE::DerivedData::FBuildWorker::operator ==(FIntrusiveUnsetOptionalState) const
```

Возвращает результат применения оператора ! к Resolver.

AST · строки 152–152

```
152 Возвращает !Resolver
```

<a id="sym-943859"></a>

## UE::DerivedData::FBuildWorker::FBuildWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 155 · prototype

```
UE::DerivedData::FBuildWorker::FBuildWorker()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943860"></a>

## UE::DerivedData::FBuildWorkerBuilder::FBuildWorkerBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 166 · prototype

```
UE_API UE::DerivedData::FBuildWorkerBuilder::FBuildWorkerBuilder()
```

[Разбор связанной реализации](symbols-0942.md#sym-941711)

<a id="sym-943861"></a>

## UE::DerivedData::FBuildWorkerBuilder::SetName

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 168 · function

```
void UE::DerivedData::FBuildWorkerBuilder::SetName(FUtf8StringView Name)
```

Передаёт управление Builder->SetName с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Builder->SetName(Name)
```

<a id="sym-943862"></a>

## UE::DerivedData::FBuildWorkerBuilder::SetPath

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 173 · function

```
void UE::DerivedData::FBuildWorkerBuilder::SetPath(FUtf8StringView Path)
```

Передаёт управление Builder->SetPath с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает Builder->SetPath(Path)
```

<a id="sym-943863"></a>

## UE::DerivedData::FBuildWorkerBuilder::SetHostPlatform

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 178 · function

```
void UE::DerivedData::FBuildWorkerBuilder::SetHostPlatform(FUtf8StringView Name)
```

Передаёт управление Builder->SetHostPlatform с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает Builder->SetHostPlatform(Name)
```

<a id="sym-943864"></a>

## UE::DerivedData::FBuildWorkerBuilder::SetBuildSystemVersion

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 183 · function

```
void UE::DerivedData::FBuildWorkerBuilder::SetBuildSystemVersion(const FGuid & Version)
```

Передаёт управление Builder->SetBuildSystemVersion с аргументами Version. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Builder->SetBuildSystemVersion(Version)
```

<a id="sym-943865"></a>

## UE::DerivedData::FBuildWorkerBuilder::AddFunction

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 188 · function

```
void UE::DerivedData::FBuildWorkerBuilder::AddFunction(FUtf8StringView Name,const FGuid & Version)
```

Передаёт управление Builder->AddFunction с аргументами Name, Version. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает Builder->AddFunction(Name, Version)
```

<a id="sym-943866"></a>

## UE::DerivedData::FBuildWorkerBuilder::AddDirectory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 193 · function

```
void UE::DerivedData::FBuildWorkerBuilder::AddDirectory(FUtf8StringView Path)
```

Передаёт управление Builder->AddDirectory с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает Builder->AddDirectory(Path)
```

<a id="sym-943867"></a>

## UE::DerivedData::FBuildWorkerBuilder::AddFile

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 198 · function

```
void UE::DerivedData::FBuildWorkerBuilder::AddFile(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Передаёт управление Builder->AddFile с аргументами Path, Data. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Builder->AddFile(Path, Data)
```

<a id="sym-943868"></a>

## UE::DerivedData::FBuildWorkerBuilder::AddExecutable

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 203 · function

```
void UE::DerivedData::FBuildWorkerBuilder::AddExecutable(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Передаёт управление Builder->AddExecutable с аргументами Path, Data. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Builder->AddExecutable(Path, Data)
```

<a id="sym-943869"></a>

## UE::DerivedData::FBuildWorkerBuilder::SetEnvironment

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 208 · function

```
void UE::DerivedData::FBuildWorkerBuilder::SetEnvironment(FUtf8StringView Name,FUtf8StringView Value)
```

Передаёт управление Builder->SetEnvironment с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Builder->SetEnvironment(Name, Value)
```

<a id="sym-943870"></a>

## UE::DerivedData::FBuildWorkerBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 213 · function

```
FBuildWorker UE::DerivedData::FBuildWorkerBuilder::Build(FStringView PackagePath)
```

Возвращает результат Builder->Build с аргументами PackagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает Builder->Build(PackagePath)
```

<a id="sym-943871"></a>

## UE::DerivedData::IBuildWorkerResolver::~IBuildWorkerResolver

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 226 · prototype

```
UE::DerivedData::IBuildWorkerResolver::~IBuildWorkerResolver()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943872"></a>

## UE::DerivedData::IBuildWorkerResolver::Resolve

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 235 · prototype

```
void UE::DerivedData::IBuildWorkerResolver::Resolve(TConstArrayView<FIoHash> RawHashes,IRequestOwner & Owner,FOnBuildWorkerResolved && OnResolved)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943873"></a>

## UE::DerivedData::IBuildWorkerResolver::GetPackagePath

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 238 · prototype

```
FStringView UE::DerivedData::IBuildWorkerResolver::GetPackagePath() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943874"></a>

## UE::DerivedData::IBuildWorkerFactory::~IBuildWorkerFactory

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 247 · prototype

```
UE::DerivedData::IBuildWorkerFactory::~IBuildWorkerFactory()
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943875"></a>

## UE::DerivedData::IBuildWorkerFactory::CreateWorkers

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 254 · prototype

```
void UE::DerivedData::IBuildWorkerFactory::CreateWorkers(IBuildWorkerRegistry & WorkerRegistry)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943876"></a>

## UE::DerivedData::IBuildWorkerFactory::AbortCreateWorkers

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 261 · prototype

```
void UE::DerivedData::IBuildWorkerFactory::AbortCreateWorkers()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943877"></a>

## UE::DerivedData::IBuildWorkerExecutor::~IBuildWorkerExecutor

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 270 · prototype

```
UE::DerivedData::IBuildWorkerExecutor::~IBuildWorkerExecutor()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943878"></a>

## UE::DerivedData::IBuildWorkerExecutor::Build

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 272 · prototype

```
void UE::DerivedData::IBuildWorkerExecutor::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,const FBuildWorker & Worker,IBuild & BuildSystem,IRequestOwner & Owner,FOnBuildWorkerActionComplete && OnComplete)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943879"></a>

## UE::DerivedData::IBuildWorkerExecutor::GetHostPlatforms

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorker.h, строка 281 · prototype

```
TConstArrayView<FUtf8StringView> UE::DerivedData::IBuildWorkerExecutor::GetHostPlatforms() const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943880"></a>

## UE::DerivedData::IBuildWorkerRegistry::~IBuildWorkerRegistry

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorkerRegistry.h, строка 27 · prototype

```
UE::DerivedData::IBuildWorkerRegistry::~IBuildWorkerRegistry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943881"></a>

## UE::DerivedData::IBuildWorkerRegistry::RegisterWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorkerRegistry.h, строка 30 · prototype

```
void UE::DerivedData::IBuildWorkerRegistry::RegisterWorker(FBuildWorker && Worker,TNotNull<IBuildWorkerFactory * > Factory)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943882"></a>

## UE::DerivedData::IBuildWorkerRegistry::FindWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorkerRegistry.h, строка 41 · prototype

```
FBuildWorker * UE::DerivedData::IBuildWorkerRegistry::FindWorker(const FUtf8SharedString & Function,const FGuid & FunctionVersion,const FGuid & BuildSystemVersion,IBuildWorkerExecutor * & OutWorkerExecutor) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943883"></a>

## UE::DerivedData::IBuildWorkerRegistry::CreateWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorkerRegistry.h, строка 48 · prototype

```
FBuildWorkerBuilder UE::DerivedData::IBuildWorkerRegistry::CreateWorker() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943884"></a>

## UE::DerivedData::IBuildWorkerRegistry::LoadWorker

Source/Developer/DerivedDataCache/Public/DerivedDataBuildWorkerRegistry.h, строка 51 · prototype

```
TOptional<FBuildWorker> UE::DerivedData::IBuildWorkerRegistry::LoadWorker(FStringView PackagePath) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943885"></a>

## UE::DerivedData::ICache::~ICache

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 59 · prototype

```
UE::DerivedData::ICache::~ICache()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943886"></a>

## UE::DerivedData::ICache::Put

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 70 · prototype

```
void UE::DerivedData::ICache::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete={})
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943887"></a>

## UE::DerivedData::ICache::Get

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 84 · prototype

```
void UE::DerivedData::ICache::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943888"></a>

## UE::DerivedData::ICache::PutValue

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 98 · prototype

```
void UE::DerivedData::ICache::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete={})
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943889"></a>

## UE::DerivedData::ICache::GetValue

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 112 · prototype

```
void UE::DerivedData::ICache::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943890"></a>

## UE::DerivedData::ICache::GetChunks

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 126 · prototype

```
void UE::DerivedData::ICache::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943891"></a>

## UE::DerivedData::ICache::GetMaintainer

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 132 · prototype

```
ICacheStoreMaintainer & UE::DerivedData::ICache::GetMaintainer()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943892"></a>

## UE::DerivedData::FCachePutRequest::MakeResponse

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 153 · prototype

```
UE_API FCachePutResponse UE::DerivedData::FCachePutRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941752)

Комментарий исходника

```
Make a default response for this request, with the provided status.
```

<a id="sym-943893"></a>

## UE::DerivedData::FCacheGetRequest::MakeResponse

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 199 · prototype

```
UE_API FCacheGetResponse UE::DerivedData::FCacheGetRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941753)

Комментарий исходника

```
Make a default response for this request, with the provided status.
```

<a id="sym-943894"></a>

## UE::DerivedData::FCachePutValueRequest::MakeResponse

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 244 · prototype

```
UE_API FCachePutValueResponse UE::DerivedData::FCachePutValueRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941754)

Комментарий исходника

```
Make a default response for this request, with the provided status.
```

<a id="sym-943895"></a>

## UE::DerivedData::FCacheGetValueRequest::MakeResponse

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 287 · prototype

```
UE_API FCacheGetValueResponse UE::DerivedData::FCacheGetValueRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941755)

Комментарий исходника

```
Make a default response for this request, with the provided status.
```

<a id="sym-943896"></a>

## UE::DerivedData::FCacheGetChunkRequest::MakeResponse

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 342 · prototype

```
UE_API FCacheGetChunkResponse UE::DerivedData::FCacheGetChunkRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941756)

Комментарий исходника

```
Make a default response for this request, with the provided status.
```

<a id="sym-943897"></a>

## UE::DerivedData::GetCache

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 379 · prototype

```
UE_API ICache & UE::DerivedData::GetCache()
```

[Разбор связанной реализации](symbols-0942.md#sym-941884)

Комментарий исходника

```
Returns a reference to the cache. Asserts if not available.
```

<a id="sym-943898"></a>

## UE::DerivedData::TryGetCache

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 382 · prototype

```
UE_API ICache * UE::DerivedData::TryGetCache()
```

[Разбор связанной реализации](symbols-0942.md#sym-941885)

Комментарий исходника

```
Returns a pointer to the cache. Null if not available or not created.
```

<a id="sym-943899"></a>

## UE::DerivedData::CreateCache

Source/Developer/DerivedDataCache/Public/DerivedDataCache.h, строка 393 · prototype

```
UE_INTERNAL UE_API ICache * UE::DerivedData::CreateCache(FStringView GraphNameOrConfig)
```

Комментарий исходника

```
Creates a cache from a graph name or graph config.

Must be called from the main thread.
Destroy the cache with operator delete. Consider using TUniquePtr.

@param GraphNameOrConfig   Name of the graph in [DerivedDataCacheGraphs] or a graph config.
@return A pointer to the new cache, or null if it failed to create.
```

<a id="sym-943900"></a>

## FDerivedDataCacheInterface::~FDerivedDataCacheInterface

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 27 · prototype

```
FDerivedDataCacheInterface::~FDerivedDataCacheInterface()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943901"></a>

## FDerivedDataCacheInterface::GetSynchronous

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 39 · prototype

```
bool FDerivedDataCacheInterface::GetSynchronous(class FDerivedDataPluginInterface * DataDeriver,TArray<uint8> & OutData,bool * bDataWasBuilt=nullptr)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943902"></a>

## FDerivedDataCacheInterface::GetAsynchronous

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 47 · prototype

```
uint32 FDerivedDataCacheInterface::GetAsynchronous(class FDerivedDataPluginInterface * DataDeriver)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943903"></a>

## FDerivedDataCacheInterface::PollAsynchronousCompletion

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 53 · prototype

```
bool FDerivedDataCacheInterface::PollAsynchronousCompletion(uint32 Handle)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943904"></a>

## FDerivedDataCacheInterface::WaitAsynchronousCompletion

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 58 · prototype

```
void FDerivedDataCacheInterface::WaitAsynchronousCompletion(uint32 Handle)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943905"></a>

## FDerivedDataCacheInterface::GetAsynchronousResults

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 66 · prototype

```
bool FDerivedDataCacheInterface::GetAsynchronousResults(uint32 Handle,TArray<uint8> & OutData,bool * bDataWasBuilt=nullptr)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943906"></a>

## FDerivedDataCacheInterface::GetAsynchronousResults

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 67 · prototype

```
bool FDerivedDataCacheInterface::GetAsynchronousResults(uint32 Handle,TArray64<uint8> & OutData,bool * bDataWasBuilt=nullptr)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943907"></a>

## FDerivedDataCacheInterface::AppendSanitized

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 76 · function

```
void FDerivedDataCacheInterface::AppendSanitized(FString & Out,FStringView In)
```

AST · строки 76–92

```
78 Цикл с условием — while (true)
80   Объявляет — FStringView SanePrefix = FAsciiSet::FindPrefixWith(In, ValidCacheKeyChars);
81   Вызывает Out.Append(SanePrefix)
82   Вызывает In.RemovePrefix(SanePrefix.Len())
84   Если (In.IsEmpty())
86     Выходит из ближайшего цикла или switch — break;
89   Вызывает Out.Appendf(TEXT("$%x"), uint32(In[0]))
90   Вызывает In.RemovePrefix(1)
```

<a id="sym-943908"></a>

## FDerivedDataCacheInterface::IsValidCacheChar

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 98 · function

```
bool FDerivedDataCacheInterface::IsValidCacheChar(const TCHAR C)
```

Возвращает результат ValidCacheKeyChars.Contains с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ValidCacheKeyChars.Contains(C)
```

<a id="sym-943909"></a>

## FDerivedDataCacheInterface::SanitizeCacheKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 108 · function

```
FString FDerivedDataCacheInterface::SanitizeCacheKey(const TCHAR * CacheKey)
```

AST · строки 108–113

```
110 Объявляет — FString Out;
111 Вызывает AppendSanitized(Out, FStringView(CacheKey))
112 Возвращает Out
```

<a id="sym-943910"></a>

## FDerivedDataCacheInterface::BuildCacheKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 122 · function

```
FString FDerivedDataCacheInterface::BuildCacheKey(const TCHAR * PluginName,const TCHAR * VersionString,const TCHAR * PluginSpecificCacheKeySuffix)
```

AST · строки 122–125

```
124 Возвращает BuildCacheKey(FStringView(PluginName), FStringView(VersionString), FStringView(PluginSpecificCacheKeySuffix))
```

<a id="sym-943911"></a>

## FDerivedDataCacheInterface::BuildCacheKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 127 · function

```
FString FDerivedDataCacheInterface::BuildCacheKey(FStringView PluginName,FStringView VersionString,FStringView PluginSpecificCacheKeySuffix)
```

AST · строки 127–137

```
129 Объявляет — FString Out;
130 Вызывает Out.Reserve(PluginName.Len() + 1 + VersionString.Len() + 1 + PluginSpecificCacheKeySuffix.Len())
131 Вызывает AppendSanitized(Out, PluginName)
132 Вызывает Out.AppendChar(TEXT('_'))
133 Вызывает AppendSanitized(Out, VersionString)
134 Вызывает Out.AppendChar(TEXT('_'))
135 Вызывает AppendSanitized(Out, PluginSpecificCacheKeySuffix)
136 Возвращает Out
```

<a id="sym-943912"></a>

## FDerivedDataCacheInterface::GetSynchronous

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 152 · prototype

```
bool FDerivedDataCacheInterface::GetSynchronous(const TCHAR * CacheKey,TArray<uint8> & OutData,FStringView DebugContext)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943913"></a>

## FDerivedDataCacheInterface::GetSynchronous

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 153 · prototype

```
bool FDerivedDataCacheInterface::GetSynchronous(const TCHAR * CacheKey,TArray64<uint8> & OutData,FStringView DebugContext)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943914"></a>

## FDerivedDataCacheInterface::GetAsynchronous

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 164 · prototype

```
uint32 FDerivedDataCacheInterface::GetAsynchronous(const TCHAR * CacheKey,FStringView DebugContext)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943915"></a>

## FDerivedDataCacheInterface::Put

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 175 · prototype

```
void FDerivedDataCacheInterface::Put(const TCHAR * CacheKey,TArrayView64<const uint8> Data,FStringView DataContext,bool bPutEvenIfExists=false)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943916"></a>

## FDerivedDataCacheInterface::MarkTransient

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 181 · prototype

```
void FDerivedDataCacheInterface::MarkTransient(const TCHAR * CacheKey)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943917"></a>

## FDerivedDataCacheInterface::CachedDataProbablyExists

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 188 · prototype

```
bool FDerivedDataCacheInterface::CachedDataProbablyExists(const TCHAR * CacheKey)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943918"></a>

## FDerivedDataCacheInterface::CachedDataProbablyExistsBatch

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 196 · prototype

```
TBitArray<> FDerivedDataCacheInterface::CachedDataProbablyExistsBatch(TConstArrayView<FString> CacheKeys)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943919"></a>

## FDerivedDataCacheInterface::AllCachedDataProbablyExists

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 203 · prototype

```
bool FDerivedDataCacheInterface::AllCachedDataProbablyExists(TConstArrayView<FString> CacheKeys)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943920"></a>

## FDerivedDataCacheInterface::TryToPrefetch

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 212 · prototype

```
bool FDerivedDataCacheInterface::TryToPrefetch(TConstArrayView<FString> CacheKeys,FStringView DebugContext)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943921"></a>

## FDerivedDataCacheInterface::NotifyBootComplete

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 219 · function

```
void FDerivedDataCacheInterface::NotifyBootComplete()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-943922"></a>

## FDerivedDataCacheInterface::AddToAsyncCompletionCounter

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 222 · prototype

```
void FDerivedDataCacheInterface::AddToAsyncCompletionCounter(int32 Addend)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943923"></a>

## FDerivedDataCacheInterface::AnyAsyncRequestsRemaining

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 227 · prototype

```
bool FDerivedDataCacheInterface::AnyAsyncRequestsRemaining() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943924"></a>

## FDerivedDataCacheInterface::WaitForQuiescence

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 232 · prototype

```
void FDerivedDataCacheInterface::WaitForQuiescence(bool bShutdown=false)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943925"></a>

## FDerivedDataCacheInterface::GetDirectories

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 235 · function

```
void FDerivedDataCacheInterface::GetDirectories(TArray<FString> & OutResults)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-943926"></a>

## FDerivedDataCacheInterface::GetUsingSharedDDC

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 238 · prototype

```
bool FDerivedDataCacheInterface::GetUsingSharedDDC() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943927"></a>

## FDerivedDataCacheInterface::GetGraphName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 243 · prototype

```
const TCHAR * FDerivedDataCacheInterface::GetGraphName() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943928"></a>

## FDerivedDataCacheInterface::GetDefaultGraphName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 248 · prototype

```
const TCHAR * FDerivedDataCacheInterface::GetDefaultGraphName() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943929"></a>

## FDerivedDataCacheInterface::IsDefaultGraph

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 253 · function

```
bool FDerivedDataCacheInterface::IsDefaultGraph() const
```

AST · строки 253–253

```
253 Возвращает TStringView<TCHAR>(GetGraphName()).Equals(GetDefaultGraphName())
```

<a id="sym-943930"></a>

## FDerivedDataCacheInterface::GatherUsageStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 262 · prototype

```
void FDerivedDataCacheInterface::GatherUsageStats(TMap<FString,FDerivedDataCacheUsageStats> & UsageStats)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943931"></a>

## FDerivedDataCacheInterface::GatherUsageStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 268 · prototype

```
TSharedRef<FDerivedDataCacheStatsNode> FDerivedDataCacheInterface::GatherUsageStats() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943932"></a>

## FDerivedDataCacheInterface::GatherResourceStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 270 · prototype

```
void FDerivedDataCacheInterface::GatherResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats) const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943933"></a>

## FDerivedDataCacheInterface::GatherSummaryStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 272 · prototype

```
void FDerivedDataCacheInterface::GatherSummaryStats(FDerivedDataCacheSummaryStats & DDCSummaryStats) const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943934"></a>

## FDerivedDataCacheInterface::GatherVerificationStats

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 277 · prototype

```
UE_INTERNAL void FDerivedDataCacheInterface::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943935"></a>

## FDerivedDataCacheInterface::GetDDCNotificationEvent

Source/Developer/DerivedDataCache/Public/DerivedDataCacheInterface.h, строка 294 · prototype

```
FOnDDCNotification & FDerivedDataCacheInterface::GetDDCNotificationEvent()
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943936"></a>

## UE::DerivedData::FCacheBucket::IsValidName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 35 · function

```
bool UE::DerivedData::FCacheBucket::IsValidName(TStringView<CharType> Name)
```

AST · строки 35–39

```
37 Объявляет — constexpr FAsciiSet Valid("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789");
38 Возвращает !Name.IsEmpty() && Name.Len() <= MaxNameLen && FAsciiSet::HasOnly(Name, Valid)
```

<a id="sym-943937"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 42 · prototype

```
UE::DerivedData::FCacheBucket::FCacheBucket()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943938"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 45 · prototype

```
UE_API UE::DerivedData::FCacheBucket::FCacheBucket(FUtf8StringView Name)
```

[Разбор связанной реализации](symbols-0942.md#sym-941837)

Комментарий исходника

```
Create a cache bucket from a name.
```

<a id="sym-943939"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 46 · prototype

```
UE_API UE::DerivedData::FCacheBucket::FCacheBucket(FWideStringView Name)
```

[Разбор связанной реализации](symbols-0942.md#sym-941838)

<a id="sym-943940"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 49 · prototype

```
UE_API UE::DerivedData::FCacheBucket::FCacheBucket(FUtf8StringView Name,FStringView DisplayName)
```

[Разбор связанной реализации](symbols-0942.md#sym-941839)

Комментарий исходника

```
Create a cache bucket from a name and a display name.
```

<a id="sym-943941"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 50 · prototype

```
UE_API UE::DerivedData::FCacheBucket::FCacheBucket(FWideStringView Name,FStringView DisplayName)
```

[Разбор связанной реализации](symbols-0942.md#sym-941840)

<a id="sym-943942"></a>

## UE::DerivedData::FCacheBucket::ToDisplayName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 53 · prototype

```
UE_API void UE::DerivedData::FCacheBucket::ToDisplayName(FStringBuilderBase & OutDisplayName) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941841)

Комментарий исходника

```
Append the display name if available or the bucket name if not.
```

<a id="sym-943943"></a>

## UE::DerivedData::FCacheBucket::IsNull

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 56 · function

```
bool UE::DerivedData::FCacheBucket::IsNull() const
```

Возвращает результат применения оператора ! к Name.

AST · строки 56–56

```
56 Возвращает !Name
```

<a id="sym-943944"></a>

## UE::DerivedData::FCacheBucket::IsValid

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 58 · function

```
bool UE::DerivedData::FCacheBucket::IsValid() const
```

AST · строки 58–58

```
58 Возвращает !IsNull()
```

<a id="sym-943945"></a>

## UE::DerivedData::FCacheBucket::Reset

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 61 · function

```
void UE::DerivedData::FCacheBucket::Reset()
```

AST · строки 61–61

```
61 Записывает в *this значение FCacheBucket()
```

<a id="sym-943946"></a>

## UE::DerivedData::FCacheBucket::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 63 · function

```
bool UE::DerivedData::FCacheBucket::operator ==(FCacheBucket Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 63–63

```
63 Возвращает Name == Other.Name
```

<a id="sym-943947"></a>

## UE::DerivedData::FCacheBucket::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 64 · function

```
bool UE::DerivedData::FCacheBucket::operator !=(FCacheBucket Other) const
```

Результат определяет оператор != для левого операнда Name и правого операнда Other.Name.

AST · строки 64–64

```
64 Возвращает Name != Other.Name
```

<a id="sym-943948"></a>

## UE::DerivedData::FCacheBucket::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 66 · function

```
bool UE::DerivedData::FCacheBucket::operator <(FCacheBucket Other) const
```

AST · строки 66–69

```
68 Возвращает Name != Other.Name && ToString().Compare(Other.ToString(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-943949"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 71 · function

```
uint32 UE::DerivedData::GetTypeHash(FCacheBucket Bucket)
```

AST · строки 71–74

```
73 Возвращает ::GetTypeHash(reinterpret_cast<UPTRINT>(Bucket.Name))
```

<a id="sym-943950"></a>

## UE::DerivedData::FCacheBucket::ToString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 77 · prototype

```
FAnsiStringView UE::DerivedData::FCacheBucket::ToString() const
```

[Разбор связанной реализации](symbols-0944.md#sym-943956)

Комментарий исходника

```
Get the name of the cache bucket as a string.
```

<a id="sym-943951"></a>

## UE::DerivedData::FCacheBucket::ToCString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 80 · function

```
const ANSICHAR * UE::DerivedData::FCacheBucket::ToCString() const
```

AST · строки 80–80

```
80 Возвращает Name
```

<a id="sym-943952"></a>

## UE::DerivedData::operator ==

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 100 · function

```
bool UE::DerivedData::operator ==(const FCacheKey & A,const FCacheKey & B)
```

AST · строки 100–103

```
102 Возвращает A.Bucket == B.Bucket && A.Hash == B.Hash
```

<a id="sym-943953"></a>

## UE::DerivedData::operator !=

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 105 · function

```
bool UE::DerivedData::operator !=(const FCacheKey & A,const FCacheKey & B)
```

AST · строки 105–108

```
107 Возвращает A.Bucket != B.Bucket || A.Hash != B.Hash
```

<a id="sym-943954"></a>

## UE::DerivedData::operator <

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 110 · function

```
bool UE::DerivedData::operator <(const FCacheKey & A,const FCacheKey & B)
```

AST · строки 110–115

```
112 Объявляет — const FCacheBucket& BucketA = A.Bucket;
113 Объявляет — const FCacheBucket& BucketB = B.Bucket;
114 Возвращает BucketA == BucketB ? A.Hash < B.Hash : BucketA < BucketB
```

<a id="sym-943955"></a>

## UE::DerivedData::GetTypeHash

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 117 · function

```
uint32 UE::DerivedData::GetTypeHash(const FCacheKey & Key)
```

AST · строки 117–120

```
119 Возвращает HashCombine(GetTypeHash(Key.Bucket), GetTypeHash(Key.Hash))
```

<a id="sym-943956"></a>

## UE::DerivedData::FCacheBucket::ToString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 127 · function

```
FAnsiStringView UE::DerivedData::FCacheBucket::ToString() const
```

AST · строки 127–130

```
129 Возвращает Name ? FAnsiStringView(Name, reinterpret_cast<const uint8*>(Name)[LengthOffset]) : FAnsiStringView()
```

<a id="sym-943957"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 133 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FCacheBucket & Bucket)
```

Границы Ctags · строки 133–136

```
135 Возвращает Builder << Bucket.ToString()
```

<a id="sym-943958"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 139 · function

```
bool UE::DerivedData::TryLexFromString(FCacheBucket & OutBucket,TStringView<CharType> String)
```

AST · строки 139–147

```
141 Если (FCacheBucket::IsValidName(String))
143   Записывает в OutBucket значение FCacheBucket(String)
144   Возвращает true
146 Возвращает false
```

<a id="sym-943959"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 152 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::operator <<(TStringBuilderBase<CharType> & Builder,const FCacheKey & Key)
```

Границы Ctags · строки 152–155

```
154 Возвращает Builder << Key.Bucket << CharType('/') << Key.Hash
```

<a id="sym-943960"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 157 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(FCacheKey & OutKey,FAnsiStringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941843)

<a id="sym-943961"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 158 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(FCacheKey & OutKey,FWideStringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941844)

<a id="sym-943962"></a>

## UE::DerivedData::SerializeForLog

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 160 · prototype

```
UE_API void UE::DerivedData::SerializeForLog(FCbWriter & Writer,const FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0942.md#sym-941845)

<a id="sym-943963"></a>

## UE::DerivedData::ConvertLegacyCacheKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 171 · prototype

```
UE_API FCacheKey UE::DerivedData::ConvertLegacyCacheKey(FStringView Key)
```

[Разбор связанной реализации](symbols-0942.md#sym-941846)

Комментарий исходника

```
Constructs a cache key from a legacy cache key.

Keys converted with this function are the same keys used internally by the legacy cache API.

Legacy keys are typically of the form DATATYPENAME_VersionGuid_TypeSpecificSuffix.
```

<a id="sym-943964"></a>

## UE::DerivedData::BuildLegacyCacheKey

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKey.h, строка 178 · prototype

```
UE_API FCacheKey UE::DerivedData::BuildLegacyCacheKey(FStringView PluginName,FStringView VersionString,FStringView PluginSpecificCacheKeySuffix)
```

[Разбор связанной реализации](symbols-0942.md#sym-941847)

Комментарий исходника

```
Builds a cache key from the same components as the legacy BuildCacheKey API.

Equivalent to ConvertLegacyCacheKey(FDerivedDataCacheInterface::BuildCacheKey(PluginName, VersionString, PluginSpecificCacheKeySuffix)).
```

<a id="sym-943965"></a>

## UE::DerivedData::FCacheKeyBuilder::FCacheKeyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 30 · prototype

```
UE::DerivedData::FCacheKeyBuilder::FCacheKeyBuilder()
```

[Разбор связанной реализации](symbols-0944.md#sym-943971)

<a id="sym-943966"></a>

## UE::DerivedData::FCacheKeyBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 32 · prototype

```
FCacheKey UE::DerivedData::FCacheKeyBuilder::Build(FCacheBucket Bucket) const
```

[Разбор связанной реализации](symbols-0944.md#sym-943972)

<a id="sym-943967"></a>

## UE::DerivedData::FCacheKeyBuilder::GetArchiveName

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 34 · function

```
FString UE::DerivedData::FCacheKeyBuilder::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FCacheKeyBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("FCacheKeyBuilder")
```

<a id="sym-943968"></a>

## UE::DerivedData::FCacheKeyBuilder::Serialize

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 36 · prototype

```
void UE::DerivedData::FCacheKeyBuilder::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-0944.md#sym-943973)

<a id="sym-943969"></a>

## UE::DerivedData::FCacheKeyBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 39 · prototype

```
FArchive & UE::DerivedData::FCacheKeyBuilder::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-0944.md#sym-943974)

<a id="sym-943970"></a>

## UE::DerivedData::FCacheKeyBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 42 · function

```
FCacheKeyBuilder & UE::DerivedData::FCacheKeyBuilder::operator <<(ArgType && Arg)
```

Границы Ctags · строки 42–47

```
44 Объявляет — FArchive& Ar = *this;
45 Операция — Ar << const_cast<std::decay_t<ArgType>&>(Arg)
46 Возвращает *this
```

<a id="sym-943971"></a>

## UE::DerivedData::FCacheKeyBuilder::FCacheKeyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 53 · function

```
UE::DerivedData::FCacheKeyBuilder::FCacheKeyBuilder()
```

AST · строки 53–61

```
55 Вызывает SetIsSaving(true)
56 Вызывает SetIsPersistent(false)
59 Объявляет — static FGuid BaseVersion(TEXT("7ad57ac2-c657-4c11-890c-6d9a2d88dd33"));
60 Вызывает HashBuilder.Update(&BaseVersion, sizeof(FGuid))
```

<a id="sym-943972"></a>

## UE::DerivedData::FCacheKeyBuilder::Build

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 63 · function

```
FCacheKey UE::DerivedData::FCacheKeyBuilder::Build(FCacheBucket Bucket) const
```

AST · строки 63–66

```
65 Возвращает {Bucket, HashBuilder.Finalize()}
```

<a id="sym-943973"></a>

## UE::DerivedData::FCacheKeyBuilder::Serialize

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 68 · function

```
void UE::DerivedData::FCacheKeyBuilder::Serialize(void * Data,int64 Num)
```

AST · строки 68–71

```
70 Вызывает HashBuilder.Update(Data, uint64(Num))
```

<a id="sym-943974"></a>

## UE::DerivedData::FCacheKeyBuilder::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCacheKeyBuilder.h, строка 73 · function

```
FArchive & UE::DerivedData::FCacheKeyBuilder::operator <<(FName & Name)
```

Границы Ctags · строки 73–77

```
75 Объявляет — FString NameString = Name.ToString();
76 Возвращает *this << NameString
```

<a id="sym-943975"></a>

## UE::DerivedData::ICacheStoreMaintainer::IsIdle

Source/Developer/DerivedDataCache/Public/DerivedDataCacheMaintainer.h, строка 27 · prototype

```
bool UE::DerivedData::ICacheStoreMaintainer::IsIdle() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943976"></a>

## UE::DerivedData::ICacheStoreMaintainer::BoostPriority

Source/Developer/DerivedDataCache/Public/DerivedDataCacheMaintainer.h, строка 35 · function

```
void UE::DerivedData::ICacheStoreMaintainer::BoostPriority()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-943977"></a>

## IDerivedDataCacheModule::CreateOrGetCache

Source/Developer/DerivedDataCache/Public/DerivedDataCacheModule.h, строка 23 · prototype

```
FDerivedDataCacheInterface * const * IDerivedDataCacheModule::CreateOrGetCache()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943978"></a>

## IDerivedDataCacheModule::GetCache

Source/Developer/DerivedDataCache/Public/DerivedDataCacheModule.h, строка 32 · prototype

```
FDerivedDataCacheInterface * const * IDerivedDataCacheModule::GetCache()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943979"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 116 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(ECachePolicy)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-943980"></a>

## UE::DerivedData::CombineCachePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 126 · prototype

```
UE_API ECachePolicy UE::DerivedData::CombineCachePolicy(ECachePolicy A,ECachePolicy B)
```

[Разбор связанной реализации](symbols-0942.md#sym-941893)

Комментарий исходника

```
Returns a cache policy that encompasses the operations requested by the both arguments.

Examples:
- (Local, Remote | SkipData) -> Default
- (Default, Local | SkipMeta) -> Default
- (Query, StoreRemote) -> Query | StoreRemote
```

<a id="sym-943981"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 129 · prototype

```
UE_API FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941894)

Комментарий исходника

```
Append a non-empty text version of the policy to the builder.
```

<a id="sym-943982"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 130 · prototype

```
UE_API FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941895)

<a id="sym-943983"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 131 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941896)

<a id="sym-943984"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 134 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(ECachePolicy & OutPolicy,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941897)

Комментарий исходника

```
Try to parse a policy from text written by operator<<.
```

<a id="sym-943985"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 135 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(ECachePolicy & OutPolicy,FWideStringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941898)

<a id="sym-943986"></a>

## UE::DerivedData::Private::ICacheRecordPolicyShared::~ICacheRecordPolicyShared

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 151 · prototype

```
UE::DerivedData::Private::ICacheRecordPolicyShared::~ICacheRecordPolicyShared()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943987"></a>

## UE::DerivedData::Private::ICacheRecordPolicyShared::AddRef

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 152 · prototype

```
void UE::DerivedData::Private::ICacheRecordPolicyShared::AddRef() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943988"></a>

## UE::DerivedData::Private::ICacheRecordPolicyShared::Release

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 153 · prototype

```
void UE::DerivedData::Private::ICacheRecordPolicyShared::Release() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943989"></a>

## UE::DerivedData::Private::ICacheRecordPolicyShared::AddValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 154 · prototype

```
void UE::DerivedData::Private::ICacheRecordPolicyShared::AddValuePolicy(const FCacheValuePolicy & Policy)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943990"></a>

## UE::DerivedData::Private::ICacheRecordPolicyShared::GetValuePolicies

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 155 · prototype

```
TConstArrayView<FCacheValuePolicy> UE::DerivedData::Private::ICacheRecordPolicyShared::GetValuePolicies() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-943991"></a>

## UE::DerivedData::FCacheRecordPolicy::FCacheRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 171 · prototype

```
UE::DerivedData::FCacheRecordPolicy::FCacheRecordPolicy()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-943992"></a>

## UE::DerivedData::FCacheRecordPolicy::FCacheRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 174 · function

```
UE::DerivedData::FCacheRecordPolicy::FCacheRecordPolicy(ECachePolicy BasePolicy)
```

AST · строки 174–178

```
175 Инициализирует — : RecordPolicy(BasePolicy) , DefaultValuePolicy(BasePolicy & FCacheValuePolicy::PolicyMask)
177 Пустое тело функции.
```

<a id="sym-943993"></a>

## UE::DerivedData::FCacheRecordPolicy::IsDefault

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 181 · function

```
bool UE::DerivedData::FCacheRecordPolicy::IsDefault() const
```

AST · строки 181–181

```
181 Возвращает !Shared && RecordPolicy == ECachePolicy::Default
```

<a id="sym-943994"></a>

## UE::DerivedData::FCacheRecordPolicy::IsUniform

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 184 · function

```
bool UE::DerivedData::FCacheRecordPolicy::IsUniform() const
```

Возвращает результат применения оператора ! к Shared.

AST · строки 184–184

```
184 Возвращает !Shared
```

<a id="sym-943995"></a>

## UE::DerivedData::FCacheRecordPolicy::GetRecordPolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 187 · function

```
ECachePolicy UE::DerivedData::FCacheRecordPolicy::GetRecordPolicy() const
```

AST · строки 187–187

```
187 Возвращает RecordPolicy
```

<a id="sym-943996"></a>

## UE::DerivedData::FCacheRecordPolicy::GetBasePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 190 · function

```
ECachePolicy UE::DerivedData::FCacheRecordPolicy::GetBasePolicy() const
```

AST · строки 190–193

```
192 Возвращает DefaultValuePolicy | (RecordPolicy & ~FCacheValuePolicy::PolicyMask)
```

<a id="sym-943997"></a>

## UE::DerivedData::FCacheRecordPolicy::GetValuePolicy

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 196 · prototype

```
UE_API ECachePolicy UE::DerivedData::FCacheRecordPolicy::GetValuePolicy(const FValueId & Id) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941906)

Комментарий исходника

```
Returns the cache policy to use for the value.
```

<a id="sym-943998"></a>

## UE::DerivedData::FCacheRecordPolicy::GetValuePolicies

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 199 · function

```
TConstArrayView<FCacheValuePolicy> UE::DerivedData::FCacheRecordPolicy::GetValuePolicies() const
```

AST · строки 199–202

```
201 Возвращает Shared ? Shared->GetValuePolicies() : TConstArrayView<FCacheValuePolicy>()
```

<a id="sym-943999"></a>

## UE::DerivedData::FCacheRecordPolicy::Transform

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 205 · prototype

```
UE_API FCacheRecordPolicy UE::DerivedData::FCacheRecordPolicy::Transform(TFunctionRef<ECachePolicy (ECachePolicy)> Op) const
```

Комментарий исходника

```
Returns a copy of this policy transformed by an operation.
```

<a id="sym-944000"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::FCacheRecordPolicyBuilder

Source/Developer/DerivedDataCache/Public/DerivedDataCachePolicy.h, строка 221 · prototype

```
UE::DerivedData::FCacheRecordPolicyBuilder::FCacheRecordPolicyBuilder()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

