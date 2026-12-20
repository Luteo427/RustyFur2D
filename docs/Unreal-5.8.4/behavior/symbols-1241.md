# Записи 1240001–1241000

[По модулям](README.md) · [Предыдущий том](symbols-1240.md) · [Следующий том](symbols-1242.md)

<a id="sym-1240001"></a>

## FLockedPackageRef::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1895 · function

```
FLockedPackageRef & FLockedPackageRef::operator =(FLockedPackageRef && Other)
```

Границы Ctags · строки 1895–1905

```
1897 Если (this != &Other)
1899   Вызывает Reset()
1900   Записывает в PackageRef значение Other.PackageRef
1901   Записывает в Other.PackageRef значение nullptr
1904 Возвращает *this
```

<a id="sym-1240002"></a>

## FLockedPackageRef::Get

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1907 · function

```
FLoadedPackageRef * FLockedPackageRef::Get() const
```

Возвращает результат PackageRef.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1907–1907

```
1907 Возвращает PackageRef.GetReference()
```

<a id="sym-1240003"></a>

## FLockedPackageRef::FLockedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1909 · prototype

```
FLockedPackageRef::FLockedPackageRef()
```

Явное объявление · строки 1909–1909

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240004"></a>

## FLockedPackageRef::operator *

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1911 · function

```
FLoadedPackageRef & FLockedPackageRef::operator *()
```

Границы Ctags · строки 1911–1911

```
1911 Возвращает *PackageRef
```

<a id="sym-1240005"></a>

## FLockedPackageRef::operator ->

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1912 · function

```
FLoadedPackageRef * FLockedPackageRef::operator ->()
```

Возвращает результат PackageRef.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1912–1915

```
1914 Возвращает PackageRef.GetReference()
```

<a id="sym-1240006"></a>

## FLockedPackageRef::operator bool

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1917 · function

```
FLockedPackageRef::operator bool() const
```

Результат определяет оператор != для левого операнда PackageRef и правого операнда nullptr.

Границы Ctags · строки 1917–1920

```
1919 Возвращает PackageRef != nullptr
```

<a id="sym-1240007"></a>

## FLockedPackageRef::Reset

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1922 · function

```
void FLockedPackageRef::Reset()
```

AST · строки 1922–1938

```
1924 Если (PackageRef)
1926   Операция — static_assert(Type >= 0 && Type <= 1);
1927   Если (Type == 0)
1929     Вызывает PackageRef->Mutex.UnlockShared()
1931   Иначе
1933     Вызывает PackageRef->Mutex.Unlock()
1936   Записывает в PackageRef значение nullptr
```

<a id="sym-1240008"></a>

## FLockedPackageRef::FLockedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1940 · function

```
FLockedPackageRef::FLockedPackageRef(TRefCountPtr<FLoadedPackageRef> InPackageRef)
```

AST · строки 1940–1955

```
1941 Инициализирует — : PackageRef(InPackageRef)
1943 Если (PackageRef)
1945   Операция — static_assert(Type >= 0 && Type <= 1);
1946   Если (Type == 0)
1948     Вызывает PackageRef->Mutex.LockShared()
1950   Иначе
1952     Вызывает PackageRef->Mutex.Lock()
```

<a id="sym-1240009"></a>

## FLockedPackageRef::~FLockedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1957 · function

```
FLockedPackageRef::~FLockedPackageRef()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1957–1960

```
1959 Вызывает Reset()
```

<a id="sym-1240010"></a>

## FGlobalImportStore::FlushDeferredCleanupPackagesQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1992 · prototype

```
void FGlobalImportStore::FlushDeferredCleanupPackagesQueue()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240570)

Комментарий исходника

```
Process all the deferred cleanups for packages that are finished loading
```

<a id="sym-1240011"></a>

## FGlobalImportStore::FGlobalImportStore

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1994 · function

```
FGlobalImportStore::FGlobalImportStore(FAsyncLoadingThread2 & InAsyncLoadingThread)
```

AST · строки 1994–2001

```
1995 Инициализирует — : AsyncLoadingThread(InAsyncLoadingThread)
1997 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
1998 Вызывает Packages.Reserve(32768)
1999 Вызывает ScriptObjects.Reserve(32768)
2000 Вызывает ObjectIndexToPublicExport.Reserve(32768)
```

<a id="sym-1240012"></a>

## FGlobalImportStore::GetStoredPackagesCount

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2003 · function

```
int32 FGlobalImportStore::GetStoredPackagesCount() const
```

Возвращает результат Packages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2003–2006

```
2005 Возвращает Packages.Num()
```

<a id="sym-1240013"></a>

## FGlobalImportStore::GetStoredScriptObjectsCount

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2008 · function

```
int32 FGlobalImportStore::GetStoredScriptObjectsCount() const
```

Возвращает результат ScriptObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2011

```
2010 Возвращает ScriptObjects.Num()
```

<a id="sym-1240014"></a>

## FGlobalImportStore::GetStoredScriptObjectsAllocatedSize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2013 · function

```
SIZE_T FGlobalImportStore::GetStoredScriptObjectsAllocatedSize() const
```

Возвращает результат ScriptObjects.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2013–2016

```
2015 Возвращает ScriptObjects.GetAllocatedSize()
```

<a id="sym-1240015"></a>

## FGlobalImportStore::GetStoredPublicExportsCount

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2018 · function

```
int32 FGlobalImportStore::GetStoredPublicExportsCount() const
```

Возвращает результат ObjectIndexToPublicExport.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2018–2021

```
2020 Возвращает ObjectIndexToPublicExport.Num()
```

<a id="sym-1240016"></a>

## FGlobalImportStore::FindPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2023 · function

```
FReadLockedPackageRef FGlobalImportStore::FindPackageRef(FPackageId PackageId) const
```

AST · строки 2023–2034

```
2025 Объявляет — FReadLockedPackageRef PackageRef;
2026 Вызывает Packages.FindAndApply(PackageId, [&PackageRef](const TRefCountPtr<FLoadedPackageRef>& Value) { // Take the package lock while inside the stripe lock to avoid races with package removal. PackageRef = Value; } )
2033 Возвращает PackageRef
```

<a id="sym-1240017"></a>

## FGlobalImportStore::FindPackageRef::__anonf11948720502

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2028 · function

```
FGlobalImportStore::FindPackageRef::__anonf11948720502(const TRefCountPtr<FLoadedPackageRef>& Value)
```

Лямбда AST · строки 2028–2031

```
2027 Захват лямбды — [&PackageRef]
2030 Записывает в PackageRef значение Value
```

<a id="sym-1240018"></a>

## FGlobalImportStore::FindPackageRefForWrite

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2036 · function

```
FWriteLockedPackageRef FGlobalImportStore::FindPackageRefForWrite(FPackageId PackageId)
```

AST · строки 2036–2047

```
2038 Объявляет — FWriteLockedPackageRef PackageRef;
2039 Вызывает Packages.FindAndApply(PackageId, [&PackageRef](const TRefCountPtr<FLoadedPackageRef>& Value) { // Take the package lock while inside the stripe lock to avoid races with package removal. PackageRef = Value; } )
2046 Возвращает PackageRef
```

<a id="sym-1240019"></a>

## FGlobalImportStore::FindPackageRefForWrite::__anonf11948720602

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2041 · function

```
FGlobalImportStore::FindPackageRefForWrite::__anonf11948720602(const TRefCountPtr<FLoadedPackageRef>& Value)
```

Лямбда AST · строки 2041–2044

```
2040 Захват лямбды — [&PackageRef]
2043 Записывает в PackageRef значение Value
```

<a id="sym-1240020"></a>

## FGlobalImportStore::FindPackageRefChecked

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2049 · function

```
FReadLockedPackageRef FGlobalImportStore::FindPackageRefChecked(FPackageId PackageId,FName Name=FName ()) const
```

AST · строки 2049–2057

```
2051 Объявляет — FReadLockedPackageRef PackageRef = FindPackageRef(PackageId);
2052 Если (!PackageRef)
2054   Вызывает UE_LOGF(LogStreaming, Fatal, "FindPackageRefChecked: Package %ls (0x%ls) has been deleted", *Name.ToString(), *LexToString(PackageId))
2056 Возвращает PackageRef
```

<a id="sym-1240021"></a>

## FGlobalImportStore::FindPackageRefCheckedForWrite

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2059 · function

```
FWriteLockedPackageRef FGlobalImportStore::FindPackageRefCheckedForWrite(FPackageId PackageId,FName Name=FName ())
```

AST · строки 2059–2067

```
2061 Объявляет — FWriteLockedPackageRef PackageRef = FindPackageRefForWrite(PackageId);
2062 Если (!PackageRef)
2064   Вызывает UE_LOGF(LogStreaming, Fatal, "FindPackageRefChecked: Package %ls (0x%ls) has been deleted", *Name.ToString(), *LexToString(PackageId))
2066 Возвращает PackageRef
```

<a id="sym-1240022"></a>

## FGlobalImportStore::FindOrAddPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2069 · function

```
FWriteLockedPackageRef FGlobalImportStore::FindOrAddPackageRef(FPackageId PackageId)
```

AST · строки 2069–2081

```
2071 Объявляет — FWriteLockedPackageRef PackageRef;
2072 Вызывает Packages.FindOrProduceAndApply(PackageId, []() { return TRefCountPtr<FLoadedPackageRef>(new FLoadedPackageRef(), false); }, [&PackageRef](const TRefCountPtr<FLoadedPackageRef>& Value) { // Take the package lock while inside the stripe lock to avoid races with package removal. PackageRef = Value; } )
2080 Возвращает PackageRef
```

<a id="sym-1240023"></a>

## FGlobalImportStore::FindOrAddPackageRef::__anonf11948720702

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2073 · function

```
FGlobalImportStore::FindOrAddPackageRef::__anonf11948720702()
```

Лямбда AST · строки 2073–2073

```
2073 Захват лямбды — []
2073 Возвращает TRefCountPtr<FLoadedPackageRef>(new FLoadedPackageRef(), false)
```

<a id="sym-1240024"></a>

## FGlobalImportStore::FindOrAddPackageRef::__anonf11948720802

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2075 · function

```
FGlobalImportStore::FindOrAddPackageRef::__anonf11948720802(const TRefCountPtr<FLoadedPackageRef>& Value)
```

Лямбда AST · строки 2075–2078

```
2074 Захват лямбды — [&PackageRef]
2077 Записывает в PackageRef значение Value
```

<a id="sym-1240025"></a>

## FGlobalImportStore::TryRemovePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2083 · function

```
FWriteLockedPackageRef FGlobalImportStore::TryRemovePackage(FPackageId PackageId)
```

AST · строки 2083–2101

```
2085 Объявляет — FWriteLockedPackageRef RemovedPackageRef;
2086 Если (Packages.RemoveIf(PackageId, [&RemovedPackageRef](TRefCountPtr<FLoadedPackageRef>& Value) { // Take the lock on the package while we're in the stripe lock to make sure no other thread is using that package during its removal. RemovedPackageRef = Value; return true; }))
2094   Вызывает check(RemovedPackageRef->GetPackageRefCount() == 0)
2097   Вызывает check(RemovedPackageRef->GetRefCount() == 1)
2100 Возвращает RemovedPackageRef
```

<a id="sym-1240026"></a>

## FGlobalImportStore::TryRemovePackage::__anonf11948720902

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2088 · function

```
FGlobalImportStore::TryRemovePackage::__anonf11948720902(TRefCountPtr<FLoadedPackageRef>& Value)
```

Лямбда AST · строки 2088–2092

```
2087 Захват лямбды — [&RemovedPackageRef]
2090 Записывает в RemovedPackageRef значение Value
2091 Возвращает true
```

<a id="sym-1240027"></a>

## FGlobalImportStore::AddPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2103 · function

```
FWriteLockedPackageRef FGlobalImportStore::AddPackageRef(FPackageId PackageId,FName PackageNameIfKnown,EPackageLoader PackageLoaderIfKnown,EPackageExtension PackageHeaderExtensionIfKnown)
```

AST · строки 2103–2267

```
2105 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2111 Вызывает FlushDeferredCleanupPackagesQueue()
2113 Объявляет — FWriteLockedPackageRef PackageRef = FindOrAddPackageRef(PackageId);
2117 Если (PackageRef->GetPackageRefCount() > 0)
2119   Если (UPackage* Package = PackageRef->GetPackage())
2121     Если (PackageRef->GetOriginalPackageName() != Package->GetFName())
2125       Если (PackageRef->GetPackageRefCount() > 0)
2127         Вызывает UE_LOGF(LogStreaming, Warning, "Package %ls was renamed to %ls but is unexpectedly still being referenced by other packages being loaded", *PackageRef->GetOriginalPackageName().ToString(), *Package->GetFName().ToString())
2134 Если (PackageRef->GetPackageRefCount() == 0)
2138   Если (UPackage* Package = PackageRef->GetPackage())
2140     Если (Package->IsUnreachable() || PackageRef->GetOriginalPackageName() != Package->GetFName())
2142       Вызывает RemoveUnreferencedObsoletePackage(PackageRef)
2145   Ветка препроцессора — #if WITH_EDITOR
2146     Если (!PackageRef->HasPackage() && !PackageNameIfKnown.IsNone())
2148       Объявляет — UPackage* FoundPackage = FindObjectFast<UPackage>(nullptr, PackageNameIfKnown);
2149       Если (FoundPackage)
2158         Объявляет — FPackageId OldPackageId = FoundPackage->GetPackageId();
2159         Если (OldPackageId.IsValid() && OldPackageId != PackageId)
2162           Если (FWriteLockedPackageRef RemovedPackageRef = TryRemovePackage(OldPackageId))
2164             Вызывает UE_LOGF(LogStreaming, Log, "FGlobalImportStore:AddPackageRef: Dropping stale reference to package %ls (0x%ls) that has been renamed to %ls (0x%ls)", *RemovedPackageRef->GetOriginalPackageName().ToString(), *LexToString(OldPackageId), *FoundPackage->GetName(), *LexToString(PackageId) )
2172             Вызывает PackageCells.Remove(OldPackageId)
2173             Вызывает RemoveUnreferencedObsoletePackage(RemovedPackageRef)
2177         Если (PackageRef->bIsMissing)
2179           Вызывает check(!PackageRef->bIsNotInstalled)
2180           Записывает в PackageRef->bIsMissing значение false
2181           Вызывает UE_LOGF(LogStreaming, Warning, "FGlobalImportStore:AddPackageRef: Found reference to previously missing package %ls (0x%ls)", *FoundPackage->GetName(), *LexToString(PackageId) )
2187         Иначе
2187           Если (PackageRef->bIsNotInstalled)
2189             Вызывает check(!PackageRef->bIsMissing)
2190             Записывает в PackageRef->bIsNotInstalled значение false
2193             Вызывает UE_LOGF(LogStreaming, Log, "FGlobalImportStore:AddPackageRef: Found reference to previously not installed package %ls (0x%ls)", *FoundPackage->GetName(), *LexToString(PackageId) )
2200         Вызывает PackageRef->SetPackage(FoundPackage)
2201         Вызывает FoundPackage->SetCanBeImportedFlag(true)
2202         Вызывает FoundPackage->SetPackageId(PackageId)
2205     Если (PackageRef->HasPackage())
2207       Если (PackageRef->GetPackage()->bHasBeenFullyLoaded && !PackageRef->IsFailed())
2209         Объявляет — const bool bSnapshotExportCount = false;
2210         Вызывает PackageRef->SetAllPublicExportsLoaded(bSnapshotExportCount)
2214   Если (UPackage* Package = PackageRef->GetPackage())
2216     Если (Package->IsUnreachable() || PackageRef->GetOriginalPackageName() != Package->GetFName())
2218       Вызывает UE_CLOGF(!Package->IsUnreachable(), LogStreaming, Log, "FGlobalImportStore:AddPackageRef: Dropping renamed package %ls before reloading %ls (0x%ls)", *Package->GetName(), *PackageRef->GetOriginalPackageName().ToString(), *LexToString(Package->GetPackageId()))
2224       Вызывает RemoveUnreferencedObsoletePackage(PackageRef)
2226     Иначе
2228       Объявляет — TArray<int32> UnreachableObjectIndices;
2229       Вызывает PackageRef->PinPublicExportsForGC(UnreachableObjectIndices)
2231       Перебор — for (int32 ObjectIndex : UnreachableObjectIndices)
2233         Вызывает ObjectIndexToPublicExport.Remove(ObjectIndex)
2236       Вызывает PackageCells.FindAndApply(PackageId, [](FLoadedPackageCellsRef& PackageCellsRef) { PackageCellsRef.PinPublicCellExportsForGC(); } )
2246   Записывает в PackageRef->PackageHeaderExtension значение PackageHeaderExtensionIfKnown
2247   Записывает в PackageRef->PackageLoader значение PackageLoaderIfKnown
2249 Иначе
2256   Если (PackageRef->PackageHeaderExtension == EPackageExtension::Unspecified)
2258     Записывает в PackageRef->PackageHeaderExtension значение PackageHeaderExtensionIfKnown
2260   Если (PackageRef->PackageLoader == EPackageLoader::Unknown)
2262     Записывает в PackageRef->PackageLoader значение PackageLoaderIfKnown
2265 Вызывает PackageRef->AddPackageRef()
2266 Возвращает PackageRef
```

<a id="sym-1240028"></a>

## FGlobalImportStore::AddPackageRef::__anonf11948720a02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2238 · function

```
FGlobalImportStore::AddPackageRef::__anonf11948720a02(FLoadedPackageCellsRef& PackageCellsRef)
```

Лямбда AST · строки 2238–2240

```
2237 Захват лямбды — []
2239 Вызывает PackageCellsRef.PinPublicCellExportsForGC()
```

<a id="sym-1240029"></a>

## FGlobalImportStore::ReleasePackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2269 · function

```
void FGlobalImportStore::ReleasePackageRef(FPackageId PackageId,FPackageId FromPackageId=FPackageId ())
```

AST с фрагментами · строки 2269–2310

```
2271 Объявляет — FWriteLockedPackageRef PackageRef = FindPackageRefCheckedForWrite(PackageId);
2273 Вызывает PackageRef->ReleasePackageRef()
2275 Ветка препроцессора — #if DO_CHECK
2276   Вызывает ensureMsgf(!PackageRef->bHasBeenLoadedDebug || PackageRef->bWasFullyLoaded || PackageRef->bIsMissing || PackageRef->bIsNotInstalled || PackageRef->bHasFailed, TEXT("LoadedPackageRef from None (0x%s) to %s (0x%s) should not have been released when the package is not complete.") TEXT("RefCount=%d, AreAllExportsLoaded=%d, IsMissing=%d, IsNotInstalled=%d, HasFailed=%d, HasBeenLoaded=%d"), *LexToString(FromPackageId), *PackageRef->GetOriginalPackageName().ToString(), *LexToString(PackageId), PackageRef->GetPackageRefCount(), PackageRef->bAreAllPublicExportsLoaded, PackageRef->bIsMissing, PackageRef->bIsNotInstalled, PackageRef->bHasFailed, PackageRef->bHasBeenLoadedDebug)
2289   Если (PackageRef->bWasFullyLoaded)
2291     Вызывает check(!PackageRef->bIsMissing && !PackageRef->bIsNotInstalled)
2293   Если (PackageRef->bIsMissing || PackageRef->bIsNotInstalled)
2295     Вызывает check(!PackageRef->bWasFullyLoaded)
2299 Если (PackageRef->GetPackageRefCount() == 0 && PackageRef->HasPackage())
2301   Вызывает PackageRef->UnpinPublicExportsForGC()
2303   Вызывает PackageCells.FindAndApply(PackageId, [](FLoadedPackageCellsRef& PackageCellsRef) { PackageCellsRef.UnpinPublicCellExportsForGC(); } )
```

<a id="sym-1240030"></a>

## FGlobalImportStore::ReleasePackageRef::__anonf11948720b02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2305 · function

```
FGlobalImportStore::ReleasePackageRef::__anonf11948720b02(FLoadedPackageCellsRef& PackageCellsRef)
```

Лямбда AST · строки 2305–2307

```
2304 Захват лямбды — []
2306 Вызывает PackageCellsRef.UnpinPublicCellExportsForGC()
```

<a id="sym-1240031"></a>

## FGlobalImportStore::VerifyLoadedPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2312 · function

```
void FGlobalImportStore::VerifyLoadedPackages() const
```

AST с фрагментами · строки 2312–2327

```
2314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyLoadedPackages)
2315 Вызывает Packages.ParallelForEach( [](const TPair<FPackageId, TRefCountPtr<FLoadedPackageRef>>& Pair) { const FPackageId& PackageId = Pair.Key; FReadLockedPackageRef PackageRef = Pair.Value; ensureMsgf(PackageRef->GetPackageRefCount() == 0, TEXT("PackageId '%s' with ref count %d should not have a ref count now") TEXT(", or this check is incorrectly reached during active loading."), *FormatPackageId(PackageId), PackageRef->GetPackageRefCount()); } )
```

<a id="sym-1240032"></a>

## FGlobalImportStore::VerifyLoadedPackages::__anonf11948720c02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2317 · function

```
FGlobalImportStore::VerifyLoadedPackages::__anonf11948720c02(const TPair<FPackageId, TRefCountPtr<FLoadedPackageRef>>& Pair)
```

Лямбда AST с фрагментами · строки 2317–2325

```
2316 Захват лямбды — []
2318 Объявляет — const FPackageId& PackageId = Pair.Key;
2319 Объявляет — FReadLockedPackageRef PackageRef = Pair.Value;
2320 Вызывает ensureMsgf(PackageRef->GetPackageRefCount() == 0, TEXT("PackageId '%s' with ref count %d should not have a ref count now") TEXT(", or this check is incorrectly reached during active loading."), *FormatPackageId(PackageId), PackageRef->GetPackageRefCount())
```

<a id="sym-1240033"></a>

## FGlobalImportStore::RemoveDeferredPublicExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2329 · function

```
bool FGlobalImportStore::RemoveDeferredPublicExport(int32 ObjectIndex,UObject * Object)
```

AST · строки 2329–2365

```
2331 Вызывает check(ObjectIndex >= 0)
2333 Объявляет — FPublicExportKey PublicExportKey;
2334 Если (ObjectIndexToPublicExport.FindAndApply(ObjectIndex, [&PublicExportKey](const FPublicExportKey& InPublicExportKey) { PublicExportKey = InPublicExportKey; } ))
2344   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
2345   Если (!ObjectItem->IsUnreachable())
2347     Объявляет — UObject* FoundObject = static_cast<UObject*>(ObjectItem->GetObject());
2348     Если (FoundObject == Object)
2350       Объявляет — FPackageId PackageId = PublicExportKey.GetPackageId();
2351       Вызывает UE_ASYNC_PACKAGEID_DEBUG(PackageId)
2352       Объявляет — FWriteLockedPackageRef PackageRef = FindPackageRefForWrite(PackageId);
2353       Вызывает PackageRef->RemovePublicExport(PublicExportKey.GetExportHash(), Object->GetFName())
2356       Вызывает ObjectIndexToPublicExport.Remove(ObjectIndex)
2357       Вызывает checkf(Object, TEXT("We expect renamed loaded objects to remain alive until we remove the LoaderImport flag."))
2358       Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags::LoaderImport)
2361     Возвращает true
2364 Возвращает false
```

<a id="sym-1240034"></a>

## FGlobalImportStore::RemoveDeferredPublicExport::__anonf11948720d02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2336 · function

```
FGlobalImportStore::RemoveDeferredPublicExport::__anonf11948720d02(const FPublicExportKey& InPublicExportKey)
```

Лямбда AST · строки 2336–2338

```
2335 Захват лямбды — [&PublicExportKey]
2337 Записывает в PublicExportKey значение InPublicExportKey
```

<a id="sym-1240035"></a>

## FGlobalImportStore::CleanupPublicExportMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2367 · function

```
void FGlobalImportStore::CleanupPublicExportMap(FWriteLockedPackageRef & PackageRef)
```

AST · строки 2367–2374

```
2369 Цикл — for (auto It = PackageRef->PublicExportMap.CreateValueIterator(); It; ++It)
2371   Объявляет — const int32 ObjectIndex = *It;
2372   Вызывает ObjectIndexToPublicExport.Remove(ObjectIndex)
```

<a id="sym-1240036"></a>

## FGlobalImportStore::RemoveUnreferencedObsoletePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2376 · function

```
void FGlobalImportStore::RemoveUnreferencedObsoletePackage(FWriteLockedPackageRef & PackageRef)
```

AST · строки 2376–2398

```
2378 Объявляет — UPackage* OldPackage = PackageRef->GetPackage();
2379 Вызывает UE_ASYNC_UPACKAGE_DEBUG(OldPackage)
2381 Если (GVerifyUnreachableObjects)
2383   Вызывает VerifyPackageForRemoval(*PackageRef)
2386 Вызывает CleanupPublicExportMap(PackageRef)
2388 Вызывает PackageCells.FindAndApply(OldPackage->GetPackageId(), [](FLoadedPackageCellsRef& PackageCellsRef) { PackageCellsRef.RemoveUnreferencedObsoletePackage(); } )
2395 Вызывает PackageRef->RemoveUnreferencedObsoletePackage()
2397 Вызывает OldPackage->SetPackageId(FPackageId())
```

<a id="sym-1240037"></a>

## FGlobalImportStore::RemoveUnreferencedObsoletePackage::__anonf11948720e02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2390 · function

```
FGlobalImportStore::RemoveUnreferencedObsoletePackage::__anonf11948720e02(FLoadedPackageCellsRef& PackageCellsRef)
```

Лямбда AST · строки 2390–2392

```
2389 Захват лямбды — []
2391 Вызывает PackageCellsRef.RemoveUnreferencedObsoletePackage()
```

<a id="sym-1240038"></a>

## FGlobalImportStore::ReplaceReferencedRenamedPackageNoLock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2400 · function

```
void FGlobalImportStore::ReplaceReferencedRenamedPackageNoLock(FLoadedPackageRef & PackageRef,UPackage * NewPackage)
```

AST · строки 2400–2410

```
2402 Объявляет — UPackage* OldPackage = PackageRef.GetPackage();
2403 Вызывает UE_ASYNC_UPACKAGE_DEBUG(OldPackage)
2405 Вызывает PackageRef.ReplaceReferencedRenamedPackage(NewPackage)
2407 Вызывает OldPackage->AtomicallyClearInternalFlags(EInternalObjectFlags::LoaderImport)
2409 Вызывает OldPackage->SetPackageId(FPackageId::FromName(OldPackage->GetFName()))
```

<a id="sym-1240039"></a>

## FGlobalImportStore::RemovePackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2412 · function

```
void FGlobalImportStore::RemovePackages(const FUnreachableObjects & ObjectsToRemove)
```

AST · строки 2412–2423

```
2414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemovePackages)
2415 Перебор — for (const FUnreachableObject& Item : ObjectsToRemove)
2417   Объявляет — const FPackageId& PackageId = Item.PackageId;
2418   Если (PackageId.IsValid())
2420     Вызывает RemovePackage(PackageId)
```

<a id="sym-1240040"></a>

## FGlobalImportStore::RemovePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2425 · function

```
void FGlobalImportStore::RemovePackage(FPackageId PackageId)
```

AST · строки 2425–2442

```
2427 Вызывает UE_ASYNC_PACKAGEID_DEBUG(PackageId)
2429 Объявляет — bool bRemoved = false;
2430 Если (FWriteLockedPackageRef RemovedPackageRef = TryRemovePackage(PackageId))
2432   Записывает в bRemoved значение true
2433   Вызывает CleanupPublicExportMap(RemovedPackageRef)
2437 Объявляет — bool bRemovedCells = PackageCells.Remove(PackageId) > 0;
2438 Ветка препроцессора — #if DO_CHECK
2439   Вызывает ensureMsgf(!bRemovedCells || bRemoved, TEXT("Removed %s from cell package map when there should have been nothing to remove"), *LexToString(PackageId))
```

<a id="sym-1240041"></a>

## FGlobalImportStore::RemovePublicExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2444 · function

```
void FGlobalImportStore::RemovePublicExports(const FUnreachableObjects & ObjectsToRemove)
```

AST · строки 2444–2478

```
2446 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemovePublicExports)
2448 Объявляет — FPackageId LastPackageId;
2449 Объявляет — FWriteLockedPackageRef PackageRef;
2450 Перебор — for (const FUnreachableObject& Item : ObjectsToRemove)
2452   Объявляет — int32 ObjectIndex = Item.ObjectIndex;
2453   Вызывает check(ObjectIndex >= 0)
2455   Объявляет — FPublicExportKey PublicExportKey;
2456   Если (ObjectIndexToPublicExport.RemoveAndCopyValue(ObjectIndex, PublicExportKey))
2458     Объявляет — FPackageId PackageId = PublicExportKey.GetPackageId();
2459     Если (PackageId != LastPackageId)
2467       Вызывает PackageRef.Reset()
2468       Вызывает UE_ASYNC_PACKAGEID_DEBUG(PackageId)
2469       Записывает в LastPackageId значение PackageId
2470       Записывает в PackageRef значение FindPackageRefForWrite(PackageId)
2472     Если (PackageRef)
2474       Вызывает PackageRef->RemovePublicExport(PublicExportKey.GetExportHash(), Item.ObjectName)
```

<a id="sym-1240042"></a>

## FGlobalImportStore::VerifyObjectForRemoval

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2480 · function

```
void FGlobalImportStore::VerifyObjectForRemoval(UObject * GCObject,FPackageId * InPackageId=nullptr,FLoadedPackageRef * InPackageRef=nullptr) const
```

AST · строки 2480–2539

```
2482 Объявляет — int32 ObjectIndex = GUObjectArray.ObjectToIndex(GCObject);
2484 Объявляет — FPublicExportKey PublicExportKey;
2485 Если (ObjectIndexToPublicExport.FindAndApply(ObjectIndex, [&PublicExportKey](const FPublicExportKey& InPublicExportKey) { PublicExportKey = InPublicExportKey; } ))
2495   Объявляет — FPackageId PackageId = PublicExportKey.GetPackageId();
2496   Объявляет — FReadLockedPackageRef ReadLockedPackageRef;
2497   Объявляет — FLoadedPackageRef* PackageRef = nullptr;
2498   Если (InPackageId && InPackageRef && PackageId == *InPackageId)
2500     Записывает в PackageRef значение InPackageRef
2502   Иначе
2504     Записывает в ReadLockedPackageRef значение FindPackageRef(PackageId)
2505     Записывает в PackageRef значение ReadLockedPackageRef.Get()
2508   Если (PackageRef)
2510     Объявляет — UObject* ExistingObject = PackageRef->GetPublicExport(PublicExportKey.GetExportHash());
2511     Вызывает UE_CLOGF(!ExistingObject, LogStreaming, Fatal, "FGlobalImportStore::VerifyObjectForRemoval: The loaded public export object '%ls' with flags (ObjectFlags=%x, InternalObjectFlags=%x) and id %ls:0x%llX is missing in GlobalImportStore. " "Reason unknown. Double delete? Bug or hash collision?", *GCObject->GetFullName(), GCObject->GetFlags(), int(GCObject->GetInternalFlags()), *FormatPackageId(PackageId), PublicExportKey.GetExportHash())
2519     Вызывает UE_CLOGF(ExistingObject != GCObject, LogStreaming, Fatal, "FGlobalImportStore::VerifyObjectForRemoval: The loaded public export object '%ls' with flags (ObjectFlags=%x, InternalObjectFlags=%x) and id %ls:0x%llX is not matching the object '%ls' in GlobalImportStore. " "Reason unknown. Overwritten after it was added? Bug or hash collision?", *GCObject->GetFullName(), GCObject->GetFlags(), int(GCObject->GetInternalFlags()), *FormatPackageId(PackageId), PublicExportKey.GetExportHash(), *ExistingObject->GetFullName())
2528   Иначе
2530     Вызывает UE_LOGF(LogStreaming, Warning, "FGlobalImportStore::VerifyObjectForRemoval: The package for the serialized GC object '%ls' with flags (ObjectFlags=%x, InternalObjectFlags=%x) and id %ls:0x%llX is missing in GlobalImportStore. " "Most likely this object has been moved into this package after it was loaded, while the original package is still around.", *GCObject->GetFullName(), GCObject->GetFlags(), int(GCObject->GetInternalFlags()), *FormatPackageId(PackageId), PublicExportKey.GetExportHash())
```

<a id="sym-1240043"></a>

## FGlobalImportStore::VerifyObjectForRemoval::__anonf11948720f02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2487 · function

```
FGlobalImportStore::VerifyObjectForRemoval::__anonf11948720f02(const FPublicExportKey& InPublicExportKey)
```

Лямбда AST · строки 2487–2489

```
2486 Захват лямбды — [&PublicExportKey]
2488 Записывает в PublicExportKey значение InPublicExportKey
```

<a id="sym-1240044"></a>

## FGlobalImportStore::VerifyPackageForRemoval

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2541 · function

```
void FGlobalImportStore::VerifyPackageForRemoval(FLoadedPackageRef & PackageRef) const
```

AST · строки 2541–2585

```
2543 Объявляет — UPackage* Package = PackageRef.GetPackage();
2544 Объявляет — FPackageId PackageId = Package->GetPackageId();
2546 Вызывает UE_CLOGF(PackageRef.GetPackageRefCount() > 0, LogStreaming, Fatal, "FGlobalImportStore::VerifyPackageForRemoval: %ls (0x%ls) - " "Package removed while still being referenced, RefCount %d > 0.", *Package->GetName(), *LexToString(PackageId), PackageRef.GetPackageRefCount())
2552 Цикл — for (auto It = PackageRef.GetPublicExportObjectIndices(); It; ++It)
2554   Объявляет — const int32 ObjectIndex = *It;
2555   Объявляет — UObject* Object = static_cast<UObject*>(GUObjectArray.IndexToObject(ObjectIndex)->GetObject());
2556   Вызывает ensureMsgf(!Object->HasAnyInternalFlags(EInternalObjectFlags::LoaderImport) || GUObjectArray.IsDisregardForGC(Object), TEXT("FGlobalImportStore::VerifyPackageForRemoval: The loaded public export object '%s' with flags (ObjectFlags=%x, InternalObjectFlags=%x) and id %s is probably still referenced by the loader."), *Object->GetFullName(), uint32{EnumToUnderlyingType(Object->GetFlags())}, uint32{EnumToUnderlyingType(Object->GetInternalFlags())}, *FormatPackageId(PackageId))
2563   Объявляет — bool bExists = ObjectIndexToPublicExport.FindAndApply(ObjectIndex, [Object, Package, PackageId](const FPublicExportKey& PublicExportKey) { FPackageId ObjectPackageId = PublicExportKey.GetPackageId(); UE_CLOGF(ObjectPackageId != PackageId, LogStreaming, Fatal, "FGlobalImportStore::VerifyPackageForRemoval: %ls (%ls) - " "The loaded public export object '%ls' has a mismatching package id %ls in GlobalImportStore.", *Package->GetName(), *FormatPackageId(PackageId), *Object->GetFullName(), *FormatPackageId(ObjectPackageId)); } );
2577   Вызывает UE_CLOGF(!bExists, LogStreaming, Fatal, "FGlobalImportStore::VerifyPackageForRemoval: %ls (%ls) - " "The loaded public export object '%ls' is missing in GlobalImportStore.", *Package->GetName(), *FormatPackageId(PackageId), *Object->GetFullName())
2583   Вызывает VerifyObjectForRemoval(Object, &PackageId, &PackageRef)
```

<a id="sym-1240045"></a>

## FGlobalImportStore::VerifyPackageForRemoval::__anonf11948721002

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2566 · function

```
FGlobalImportStore::VerifyPackageForRemoval::__anonf11948721002(const FPublicExportKey& PublicExportKey)
```

Лямбда AST · строки 2566–2574

```
2565 Захват лямбды — [Object, Package, PackageId]
2567 Объявляет — FPackageId ObjectPackageId = PublicExportKey.GetPackageId();
2568 Вызывает UE_CLOGF(ObjectPackageId != PackageId, LogStreaming, Fatal, "FGlobalImportStore::VerifyPackageForRemoval: %ls (%ls) - " "The loaded public export object '%ls' has a mismatching package id %ls in GlobalImportStore.", *Package->GetName(), *FormatPackageId(PackageId), *Object->GetFullName(), *FormatPackageId(ObjectPackageId))
```

<a id="sym-1240046"></a>

## FGlobalImportStore::FindPublicExportObjectUnchecked

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2587 · function

```
UObject * FGlobalImportStore::FindPublicExportObjectUnchecked(const FPublicExportKey & Key) const
```

AST · строки 2587–2595

```
2589 Объявляет — FReadLockedPackageRef PackageRef = FindPackageRef(Key.GetPackageId());
2590 Если (!PackageRef)
2592   Возвращает nullptr
2594 Возвращает PackageRef->GetPublicExport(Key.GetExportHash())
```

<a id="sym-1240047"></a>

## FGlobalImportStore::FindPublicExportObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2597 · function

```
UObject * FGlobalImportStore::FindPublicExportObject(const FPublicExportKey & Key) const
```

AST · строки 2597–2602

```
2599 Объявляет — UObject* Object = FindPublicExportObjectUnchecked(Key);
2600 Вызывает checkf(!Object || !Object->IsUnreachable(), TEXT("%s"), Object ? *Object->GetFullName() : TEXT("null"))
2601 Возвращает Object
```

<a id="sym-1240048"></a>

## FGlobalImportStore::FindScriptImportObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2604 · function

```
UObject * FGlobalImportStore::FindScriptImportObject(FPackageObjectIndex GlobalIndex) const
```

AST · строки 2604–2610

```
2606 Вызывает check(GlobalIndex.IsScriptImport())
2607 Объявляет — UObject* Object = nullptr;
2608 Записывает в Object значение ScriptObjects.FindRef(GlobalIndex)
2609 Возвращает Object
```

<a id="sym-1240049"></a>

## FGlobalImportStore::FindPublicExportCell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2612 · function

```
Verse::VCell * FGlobalImportStore::FindPublicExportCell(const FPublicExportKey & Key) const
```

AST · строки 2612–2622

```
2614 Объявляет — Verse::VCell* Cell = nullptr;
2615 Вызывает PackageCells.FindAndApply(Key.GetPackageId(), [&Key, &Cell](const FLoadedPackageCellsRef& PackageCellsRef) { Cell = PackageCellsRef.GetPublicCellExport(Key.GetExportHash()); } )
2621 Возвращает Cell
```

<a id="sym-1240050"></a>

## FGlobalImportStore::FindPublicExportCell::__anonf11948721102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2617 · function

```
FGlobalImportStore::FindPublicExportCell::__anonf11948721102(const FLoadedPackageCellsRef& PackageCellsRef)
```

Лямбда AST · строки 2617–2619

```
2616 Захват лямбды — [&Key, &Cell]
2618 Записывает в Cell значение PackageCellsRef.GetPublicCellExport(Key.GetExportHash())
```

<a id="sym-1240051"></a>

## FGlobalImportStore::FindScriptImportCell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2624 · function

```
Verse::VCell * FGlobalImportStore::FindScriptImportCell(FPackageObjectIndex GlobalIndex) const
```

AST · строки 2624–2628

```
2626 Вызывает check(GlobalIndex.IsScriptImport())
2627 Возвращает ScriptCells.FindRef(GlobalIndex)
```

<a id="sym-1240052"></a>

## FGlobalImportStore::StoreGlobalObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2630 · function

```
void FGlobalImportStore::StoreGlobalObject(FPackageId PackageId,uint64 ExportHash,UObject * Object)
```

AST · строки 2630–2693

```
2632 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2634 Вызывает check(PackageId.IsValid())
2635 Вызывает check(ExportHash != 0)
2636 Объявляет — int32 ObjectIndex = GUObjectArray.ObjectToIndex(Object);
2637 Объявляет — FPublicExportKey Key = FPublicExportKey::MakeKey(PackageId, ExportHash);
2638 Объявляет — FPublicExportKey ExistingKey;
2640 Объявляет — bool bPreviousExportRemoved = false;
2642 Объявляет — FWriteLockedPackageRef PackageRef = FindPackageRefCheckedForWrite(Key.GetPackageId());
2644 Объявляет — int32 HashIndex = INDEX_NONE;
2645 Объявляет — UObject* ExistingObject = PackageRef->GetPublicExport(Key.GetExportHash(), &HashIndex);
2646 Если (ExistingObject && ExistingObject != Object)
2648   Объявляет — int32 ExistingObjectIndex = GUObjectArray.ObjectToIndex(ExistingObject);
2650   Вызывает UE_LOGF(LogStreaming, Verbose, "FGlobalImportStore::StoreGlobalObject: The constructed public export object '%ls' with index %d and id %ls:0x%llX collides with object '%ls' (ObjectFlags=%X, InternalObjectFlags=%x) with index %d in GlobalImportStore. " "The existing object will be replaced since it or its package was most likely renamed after it was loaded the first time.", Object ? *Object->GetFullName() : TEXT("null"), ObjectIndex, *FormatPackageId(Key.GetPackageId()), Key.GetExportHash(), *ExistingObject->GetFullName(), ExistingObject->GetFlags(), int(ExistingObject->GetInternalFlags()), ExistingObjectIndex)
2661   Вызывает ExistingObject->AtomicallyClearInternalFlags(EInternalObjectFlags::LoaderImport)
2662   Вызывает ObjectIndexToPublicExport.Remove(ExistingObjectIndex)
2665 Записывает в bPreviousExportRemoved значение ObjectIndexToPublicExport.RemoveIf(ObjectIndex, [this, ObjectIndex, Object, &Key, &ExistingKey](const FPublicExportKey& InExistingKey) { ExistingKey = InExistingKey; return InExistingKey != Key; } ) > 0
2673 Вызывает PackageRef->StorePublicExport(ExportHash, HashIndex, Object)
2674 Вызывает ObjectIndexToPublicExport.Add(ObjectIndex, Key)
2677 Если (bPreviousExportRemoved)
2679   Вызывает UE_LOGF(LogStreaming, Verbose, "FGlobalImportStore::StoreGlobalObject: The constructed public export object '%ls' with index %d and id %ls:0x%llX already exists in GlobalImportStore but with a different key %ls:0x%llX." "The existing object will be replaced since it or its package was most likely renamed after it was loaded the first time.", Object ? *Object->GetFullName() : TEXT("null"), ObjectIndex, *FormatPackageId(Key.GetPackageId()), Key.GetExportHash(), *FormatPackageId(ExistingKey.GetPackageId()), ExistingKey.GetExportHash())
2688   Если (FWriteLockedPackageRef ExistingPackageRef = FindPackageRefForWrite(ExistingKey.GetPackageId()))
2690     Вызывает ExistingPackageRef->RemovePublicExport(ExistingKey.GetExportHash())
```

<a id="sym-1240053"></a>

## FGlobalImportStore::StoreGlobalObject::__anonf11948721202

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2667 · function

```
FGlobalImportStore::StoreGlobalObject::__anonf11948721202(const FPublicExportKey& InExistingKey)
```

Лямбда AST · строки 2667–2670

```
2666 Захват лямбды — [this, ObjectIndex, Object, &Key, &ExistingKey]
2668 Записывает в ExistingKey значение InExistingKey
2669 Возвращает InExistingKey != Key
```

<a id="sym-1240054"></a>

## FGlobalImportStore::StoreGlobalCell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2695 · function

```
void FGlobalImportStore::StoreGlobalCell(FPackageId PackageId,uint64 ExportHash,Verse::VCell * Cell)
```

AST · строки 2695–2708

```
2697 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2698 Вызывает PackageCells.FindOrProduceAndApplyForWrite(PackageId, []() { return InPlace; }, [ExportHash, Cell](FLoadedPackageCellsRef& PackageCellsRef) { PackageCellsRef.StorePublicCellExport(ExportHash, Cell); } )
```

<a id="sym-1240055"></a>

## FGlobalImportStore::StoreGlobalCell::__anonf11948721302

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2700 · function

```
FGlobalImportStore::StoreGlobalCell::__anonf11948721302()
```

Лямбда AST · строки 2700–2702

```
2699 Захват лямбды — []
2701 Возвращает InPlace
```

<a id="sym-1240056"></a>

## FGlobalImportStore::StoreGlobalCell::__anonf11948721402

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2704 · function

```
FGlobalImportStore::StoreGlobalCell::__anonf11948721402(FLoadedPackageCellsRef& PackageCellsRef)
```

Лямбда AST · строки 2704–2706

```
2703 Захват лямбды — [ExportHash, Cell]
2705 Вызывает PackageCellsRef.StorePublicCellExport(ExportHash, Cell)
```

<a id="sym-1240057"></a>

## FGlobalImportStore::FindAllScriptObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2710 · prototype

```
void FGlobalImportStore::FindAllScriptObjects(bool bVerifyOnly)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240414)

<a id="sym-1240058"></a>

## FGlobalImportStore::RegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2711 · prototype

```
void FGlobalImportStore::RegistrationComplete()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240425)

<a id="sym-1240059"></a>

## FGlobalImportStore::AddScriptObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2713 · function

```
void FGlobalImportStore::AddScriptObject(FStringView PackageName,FStringView Name,UObject * Object)
```

AST · строки 2713–2740

```
2715 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2716 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalImportStore::AddScriptObject)
2718 Объявляет — TStringBuilder<FName::StringBufferSize> FullName;
2719 Вызывает FPathViews::Append(FullName, PackageName)
2720 Вызывает FPathViews::Append(FullName, Name)
2721 Объявляет — FPackageObjectIndex GlobalImportIndex = FPackageObjectIndex::FromScriptPath(FullName);
2723 Ветка препроцессора — #if WITH_EDITOR
2724   Объявляет — FPackageObjectIndex PackageGlobalImportIndex = FPackageObjectIndex::FromScriptPath(PackageName);
2725   Вызывает ScriptObjects.Add(PackageGlobalImportIndex, Object->GetOutermost())
2727 Вызывает ScriptObjects.Add(GlobalImportIndex, Object)
2729 Объявляет — TStringBuilder<FName::StringBufferSize> SubObjectName;
2730 Вызывает ForEachObjectWithOuter(Object, [this, &SubObjectName](UObject* SubObject) { if (SubObject->HasAnyFlags(RF_Public)) { SubObjectName.Reset(); SubObject->GetPathName(nullptr, SubObjectName); FPackageObjectIndex SubObjectGlobalImportIndex = FPackageObjectIndex::FromScriptPath(SubObjectName); ScriptObjects.Add(SubObjectGlobalImportIndex, SubObject); } }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-1240060"></a>

## FGlobalImportStore::AddScriptObject::__anonf11948721502

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2731 · function

```
FGlobalImportStore::AddScriptObject::__anonf11948721502(UObject* SubObject)
```

Лямбда AST · строки 2731–2739

```
2730 Захват лямбды — [this, &SubObjectName]
2732 Если (SubObject->HasAnyFlags(RF_Public))
2734   Вызывает SubObjectName.Reset()
2735   Вызывает SubObject->GetPathName(nullptr, SubObjectName)
2736   Объявляет — FPackageObjectIndex SubObjectGlobalImportIndex = FPackageObjectIndex::FromScriptPath(SubObjectName);
2737   Вызывает ScriptObjects.Add(SubObjectGlobalImportIndex, SubObject)
```

<a id="sym-1240061"></a>

## FGlobalImportStore::RemoveUnreachableScriptObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2742 · function

```
void FGlobalImportStore::RemoveUnreachableScriptObjects()
```

AST · строки 2742–2763

```
2744 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveUnreachableScriptObjects)
2746 Объявляет — const int32 RemovedCount = ScriptObjects.ParallelRemoveIf([](const TPair<FPackageObjectIndex, UObject*>& Entry) { const UObject* ScriptObject = Entry.Value; ensure(ScriptObject->IsValidLowLevel()); if (ScriptObject->IsUnreachable()) { UE_LOGF(LogStreaming, Verbose, "RemoveUnreachableScriptObjects: %ls", *ScriptObject->GetName()); return true; } else { return false; } });
2762 Вызывает UE_CLOGF(RemovedCount, LogStreaming, Display, "RemoveUnreachableScriptObjects: removed %d entries", RemovedCount)
```

<a id="sym-1240062"></a>

## FGlobalImportStore::RemoveUnreachableScriptObjects::__anonf11948721602

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2747 · function

```
FGlobalImportStore::RemoveUnreachableScriptObjects::__anonf11948721602(const TPair<FPackageObjectIndex, UObject*>& Entry)
```

Лямбда AST · строки 2747–2760

```
2746 Захват лямбды — []
2748 Объявляет — const UObject* ScriptObject = Entry.Value;
2749 Вызывает ensure(ScriptObject->IsValidLowLevel())
2751 Если (ScriptObject->IsUnreachable())
2753   Вызывает UE_LOGF(LogStreaming, Verbose, "RemoveUnreachableScriptObjects: %ls", *ScriptObject->GetName())
2754   Возвращает true
2756 Иначе
2758   Возвращает false
```

<a id="sym-1240063"></a>

## FGlobalImportStore::Shrink

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2765 · function

```
void FGlobalImportStore::Shrink()
```

AST · строки 2765–2774

```
2767 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2768 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalImportStore::Shrink)
2769 Вызывает Packages.Shrink()
2770 Вызывает PackageCells.Shrink()
2771 Вызывает ScriptObjects.Shrink()
2772 Вызывает ScriptCells.Shrink()
2773 Вызывает ObjectIndexToPublicExport.Shrink()
```

<a id="sym-1240064"></a>

## FGlobalImportStore::AddScriptCellPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2777 · function

```
void FGlobalImportStore::AddScriptCellPackage(Verse::VPackage * Package)
```

AST · строки 2777–2787

```
2779 Вызывает LLM_SCOPE_BYTAG(AsyncLoading_GlobalImportStore)
2780 Цикл — for (int32 I = 0; I < Package->NumDefinitions(); ++I)
2782   Объявляет — FUtf8StringView VersePath = Package->GetDefinitionName(I).AsStringView();
2783   Объявляет — Verse::VCell* Cell = Package->GetDefinition(I).ExtractCell();
2784   Объявляет — FPackageObjectIndex GlobalImportIndex = FPackageObjectIndex::FromVersePath(VersePath);
2785   Вызывает ScriptCells.Add(GlobalImportIndex, Cell)
```

<a id="sym-1240065"></a>

## FPackageImportStore::FPackageImportStore

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2812 · function

```
FPackageImportStore::FPackageImportStore(FGlobalImportStore & InGlobalImportStore)
```

AST · строки 2812–2815

```
2813 Инициализирует — : GlobalImportStore(InGlobalImportStore)
2814 Пустое тело функции.
```

<a id="sym-1240066"></a>

## FPackageImportStore::GetGlobalImportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2817 · function

```
FPackageObjectIndex FPackageImportStore::GetGlobalImportIndex(const FAsyncPackageHeaderData & Header,FPackageIndex LocalIndex)
```

AST · строки 2817–2823

```
2819 Вызывает check(LocalIndex.IsImport())
2820 Вызывает check(Header.ImportMap.Num() > 0)
2821 Объявляет — const int32 LocalImportIndex = LocalIndex.ToImport();
2822 Возвращает LocalImportIndex < Header.ImportMap.Num() ? Header.ImportMap[LocalImportIndex] : FPackageObjectIndex()
```

<a id="sym-1240067"></a>

## FPackageImportStore::GetImportObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2825 · function

```
UObject * FPackageImportStore::GetImportObject(const FAsyncPackageHeaderData & Header,FPackageObjectIndex GlobalIndex)
```

AST · строки 2825–2850

```
2827 Вызывает check(GlobalIndex.IsImport())
2828 Объявляет — UObject* Object = nullptr;
2829 Если (GlobalIndex.IsScriptImport())
2831   Записывает в Object значение GlobalImportStore.FindScriptImportObject(GlobalIndex)
2833 Иначе
2833   Если (GlobalIndex.IsPackageImport())
2835     Записывает в Object значение GlobalImportStore.FindPublicExportObject(FPublicExportKey::FromPackageImport(GlobalIndex, Header.ImportedPackageIds, Header.ImportedPublicExportHashes))
2836     Ветка препроцессора — #if WITH_EDITOR
2837       Если (UObjectRedirector* Redirector = dynamic_cast<UObjectRedirector*>(Object))
2839         Вызывает Redirector->ConditionalPreload()
2841         Записывает в Object значение Redirector->DestinationObject
2845   Иначе
2847     Вызывает check(GlobalIndex.IsNull())
2849 Возвращает Object
```

<a id="sym-1240068"></a>

## FPackageImportStore::GetImportName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2852 · function

```
FString FPackageImportStore::GetImportName(const FAsyncPackageHeaderData & Header,FPackageObjectIndex GlobalIndex)
```

AST с фрагментами · строки 2852–2867

```
2854 Объявляет — bool bIsInvalidPackageImport = GlobalIndex.IsPackageImport() && !Header.ImportedPackageIds.IsValidIndex(GlobalIndex.ToPackageImportRef().GetImportedPackageIndex());
2855 Объявляет — const UObject* Import = bIsInvalidPackageImport ? nullptr : GetImportObject(Header, GlobalIndex);
2856 Если (Import)
2858   Возвращает Import->GetFName().ToString()
2860 Ветка препроцессора — #if ALT2_ENABLE_SCRIPT_IMPORTS_DEBUGGING
2861   Объявляет — else if (GlobalIndex.IsScriptImport())
2863   Возвращает GlobalImportStore.CookedScriptObjectsDebug.GetPathName(GlobalIndex)
2866 Возвращает FString()
```

<a id="sym-1240069"></a>

## FPackageImportStore::GetUnresolvedCDOs

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2869 · function

```
void FPackageImportStore::GetUnresolvedCDOs(const FAsyncPackageHeaderData & Header,TArray<UClass *,TInlineAllocator<8>> & Classes)
```

AST · строки 2869–2906

```
2871 Перебор — for (const FPackageObjectIndex& Index : Header.ImportMap)
2873   Если (!Index.IsScriptImport())
2875     Переходит к следующей итерации — continue;
2878   Объявляет — UObject* Object = GlobalImportStore.FindScriptImportObject(Index);
2879   Если (!Object)
2881     Переходит к следующей итерации — continue;
2884   Объявляет — UClass* Class = Cast<UClass>(Object);
2885   Если (!Class)
2887     Переходит к следующей итерации — continue;
2892   Если (Class->HasAnyFlags(RF_ClassDefaultObject))
2894     Переходит к следующей итерации — continue;
2898   Объявляет — UObject* CDO = Class->GetDefaultObject(/*bCreateIfNeeded*/ false);
2899   Если (!CDO || CDO->HasAnyFlags(RF_NeedInitialization))
2901     Вызывает UE_LOGF(LogStreaming, Log, "Package %ls has a dependency on pending script CDO for '%ls' (0x%llX)", *Header.PackageName.ToString(), *Class->GetFullName(), Index.Value())
2903     Вызывает Classes.AddUnique(Class)
```

<a id="sym-1240070"></a>

## FPackageImportStore::StoreGlobalObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2908 · function

```
void FPackageImportStore::StoreGlobalObject(FPackageId PackageId,uint64 ExportHash,UObject * Object)
```

Передаёт управление GlobalImportStore.StoreGlobalObject с аргументами PackageId, ExportHash, Object. Сам вызов записан как отдельная инструкция.

AST · строки 2908–2911

```
2910 Вызывает GlobalImportStore.StoreGlobalObject(PackageId, ExportHash, Object)
```

<a id="sym-1240071"></a>

## FPackageImportStore::FindOrGetImportCell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2913 · function

```
Verse::VCell * FPackageImportStore::FindOrGetImportCell(const FAsyncPackageHeaderData & Header,FPackageObjectIndex GlobalIndex)
```

AST · строки 2913–2930

```
2915 Вызывает check(GlobalIndex.IsImport())
2916 Объявляет — Verse::VCell* Cell = nullptr;
2917 Если (GlobalIndex.IsScriptImport())
2919   Записывает в Cell значение GlobalImportStore.FindScriptImportCell(GlobalIndex)
2921 Иначе
2921   Если (GlobalIndex.IsPackageImport())
2923     Записывает в Cell значение GlobalImportStore.FindPublicExportCell(FPublicExportKey::FromPackageImport(GlobalIndex, Header.ImportedPackageIds, Header.ImportedPublicExportHashes))
2925   Иначе
2927     Вызывает check(GlobalIndex.IsNull())
2929 Возвращает Cell
```

<a id="sym-1240072"></a>

## FPackageImportStore::StoreGlobalCell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2932 · function

```
void FPackageImportStore::StoreGlobalCell(FPackageId PackageId,uint64 ExportHash,Verse::VCell * Cell)
```

Передаёт управление GlobalImportStore.StoreGlobalCell с аргументами PackageId, ExportHash, Cell. Сам вызов записан как отдельная инструкция.

AST · строки 2932–2935

```
2934 Вызывает GlobalImportStore.StoreGlobalCell(PackageId, ExportHash, Cell)
```

<a id="sym-1240073"></a>

## FPackageImportStore::ContainsImportedPackageReference

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2938 · function

```
bool FPackageImportStore::ContainsImportedPackageReference(FPackageId ImportedPackageId)
```

AST · строки 2938–2941

```
2940 Возвращает !!GlobalImportStore.FindPackageRef(ImportedPackageId)
```

<a id="sym-1240074"></a>

## FPackageImportStore::AddImportedPackageReference

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2943 · function

```
FWriteLockedPackageRef FPackageImportStore::AddImportedPackageReference(FPackageId ImportedPackageId,FName PackageNameIfKnown,EPackageLoader PackageLoaderIfKnown,EPackageExtension PackageHeaderExtensionIfKnown)
```

Возвращает результат GlobalImportStore.AddPackageRef с аргументами ImportedPackageId, PackageNameIfKnown, PackageLoaderIfKnown, PackageHeaderExtensionIfKnown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2943–2946

```
2945 Возвращает GlobalImportStore.AddPackageRef(ImportedPackageId, PackageNameIfKnown, PackageLoaderIfKnown, PackageHeaderExtensionIfKnown)
```

<a id="sym-1240075"></a>

## FPackageImportStore::AddPackageReference

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2948 · function

```
void FPackageImportStore::AddPackageReference(const FAsyncPackageDesc2 & Desc)
```

AST · строки 2948–2955

```
2950 Если (Desc.bCanBeImported)
2952   Объявляет — FWriteLockedPackageRef PackageRef = GlobalImportStore.AddPackageRef(Desc.UPackageId, Desc.UPackageName, Desc.Loader, Desc.PackagePathToLoad.GetHeaderExtension());
2953   Вызывает PackageRef->ClearErrorFlags()
```

<a id="sym-1240076"></a>

## FPackageImportStore::ReleaseImportedPackageReferences

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2957 · function

```
void FPackageImportStore::ReleaseImportedPackageReferences(const FAsyncPackageDesc2 & Desc,const TArrayView<const FPackageId> & ImportedPackageIds)
```

AST · строки 2957–2963

```
2959 Перебор — for (const FPackageId& ImportedPackageId : ImportedPackageIds)
2961   Вызывает GlobalImportStore.ReleasePackageRef(ImportedPackageId, Desc.UPackageId)
```

<a id="sym-1240077"></a>

## FPackageImportStore::ReleasePackageReference

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2965 · function

```
void FPackageImportStore::ReleasePackageReference(const FAsyncPackageDesc2 & Desc)
```

AST · строки 2965–2971

```
2967 Если (Desc.bCanBeImported)
2969   Вызывает GlobalImportStore.ReleasePackageRef(Desc.UPackageId)
```

<a id="sym-1240078"></a>

## FExportArchive::FExportArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2977 · function

```
FExportArchive::FExportArchive(const FIoBuffer & IoBuffer)
```

AST · строки 2977–2986

```
2978 Инициализирует — : IoDispatcher(FIoDispatcher::Get())
2980 Ветка препроцессора — #if (!DEVIRTUALIZE_FLinkerLoad_Serialize)
2981   Записывает в ActiveFPLB значение &InlineFPLB
2983 Записывает в ActiveFPLB->OriginalFastPathLoadBuffer значение IoBuffer.Data()
2984 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение ActiveFPLB->OriginalFastPathLoadBuffer
2985 Записывает в ActiveFPLB->EndFastPathLoadBuffer значение IoBuffer.Data() + IoBuffer.DataSize()
```

<a id="sym-1240079"></a>

## FExportArchive::~FExportArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2988 · function

```
FExportArchive::~FExportArchive()
```

AST · строки 2988–2990

```
2989 Пустое тело функции.
```

<a id="sym-1240080"></a>

## FExportArchive::ExportBufferBegin

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2991 · function

```
void FExportArchive::ExportBufferBegin(UObject * Object,uint64 InExportSerialOffset,uint64 InExportSerialSize)
```

AST · строки 2991–2997

```
2993 Записывает в CurrentExport значение Object
2994 Записывает в ExportSerialOffset значение HeaderData->PackageSummary->HeaderSize + InExportSerialOffset
2995 Записывает в ExportSerialSize значение InExportSerialSize
2996 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение ActiveFPLB->OriginalFastPathLoadBuffer + ExportSerialOffset
```

<a id="sym-1240081"></a>

## FExportArchive::ExportBufferEnd

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 2999 · function

```
void FExportArchive::ExportBufferEnd()
```

AST · строки 2999–3005

```
3001 Записывает в CurrentExport значение nullptr
3002 Записывает в ExportSerialOffset значение 0
3003 Записывает в ExportSerialSize значение 0
3004 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение ActiveFPLB->OriginalFastPathLoadBuffer
```

<a id="sym-1240082"></a>

## FExportArchive::CheckBufferPosition

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3007 · function

```
void FExportArchive::CheckBufferPosition(const TCHAR * Text,uint64 Offset=0)
```

AST · строки 3007–3022

```
3009 Ветка препроцессора — #if DO_CHECK
3010   Объявляет — const uint64 BufferPosition = (ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer) + Offset;
3011   Объявляет — const bool bIsInsideExportBuffer = (ExportSerialOffset <= BufferPosition) && (BufferPosition <= ExportSerialOffset + ExportSerialSize);
3014   Вызывает UE_ASYNC_PACKAGE_CLOG( !bIsInsideExportBuffer, Error, *PackageDesc, TEXT("FExportArchive::InvalidPosition"), TEXT("%s: Position %llu is outside of the current export buffer (%lld,%lld)."), Text, BufferPosition, ExportSerialOffset, ExportSerialOffset + ExportSerialSize)
```

<a id="sym-1240083"></a>

## FExportArchive::Skip

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3024 · function

```
void FExportArchive::Skip(int64 InBytes)
```

AST · строки 3024–3028

```
3026 Вызывает CheckBufferPosition(TEXT("InvalidSkip"), InBytes)
3027 Обновляет ActiveFPLB->StartFastPathLoadBuffer операцией += с InBytes
```

<a id="sym-1240084"></a>

## FExportArchive::TotalSize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3030 · function

```
int64 FExportArchive::TotalSize()
```

AST · строки 3030–3033

```
3032 Возвращает ExportSerialSize
```

<a id="sym-1240085"></a>

## FExportArchive::Tell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3035 · function

```
int64 FExportArchive::Tell()
```

AST · строки 3035–3038

```
3037 Возвращает (ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer) - ExportSerialOffset
```

<a id="sym-1240086"></a>

## FExportArchive::Seek

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3040 · function

```
void FExportArchive::Seek(int64 Position)
```

AST · строки 3040–3044

```
3042 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение ActiveFPLB->OriginalFastPathLoadBuffer + ExportSerialOffset + Position
3043 Вызывает CheckBufferPosition(TEXT("InvalidSeek"))
```

<a id="sym-1240087"></a>

## FExportArchive::Serialize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3046 · function

```
void FExportArchive::Serialize(void * Data,int64 Length)
```

AST · строки 3046–3055

```
3048 Если (!Length || ArIsError)
3050   Завершает вызов без значения
3052 Вызывает CheckBufferPosition(TEXT("InvalidSerialize"), (uint64)Length)
3053 Вызывает FMemory::Memcpy(Data, ActiveFPLB->StartFastPathLoadBuffer, Length)
3054 Обновляет ActiveFPLB->StartFastPathLoadBuffer операцией += с Length
```

<a id="sym-1240088"></a>

## FExportArchive::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3057 · function

```
FString FExportArchive::GetArchiveName() const
```

AST · строки 3057–3060

```
3059 Возвращает PackageDesc ? PackageDesc->UPackageName.ToString() : TEXT("FExportArchive")
```

<a id="sym-1240089"></a>

## FExportArchive::UsingCustomVersion

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3062 · function

```
void FExportArchive::UsingCustomVersion(const FGuid & Key)
```

Границы Ctags · строки 3062–3062

```
3062 Пустое тело функции.
```

<a id="sym-1240090"></a>

## FExportArchive::GetCacheableArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3066 · function

```
FArchive * FExportArchive::GetCacheableArchive()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3066–3069

```
3068 Возвращает nullptr
```

<a id="sym-1240091"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3072 · function

```
FArchive & FExportArchive::operator <<(FObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3072–3072

```
3072 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Value)
```

<a id="sym-1240092"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3073 · function

```
FArchive & FExportArchive::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3073–3073

```
3073 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-1240093"></a>

## FExportArchive::GetArchetypeFromLoader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3077 · function

```
UObject * FExportArchive::GetArchetypeFromLoader(const UObject * Obj)
```

AST · строки 3077–3077

```
3077 Возвращает TemplateForGetArchetypeFromLoader
```

<a id="sym-1240094"></a>

## FExportArchive::AttachExternalReadDependency

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3079 · function

```
bool FExportArchive::AttachExternalReadDependency(FExternalReadCallback & ReadCallback)
```

AST · строки 3079–3083

```
3081 Вызывает ExternalReadDependencies->Add(ReadCallback)
3082 Возвращает true
```

<a id="sym-1240095"></a>

## FExportArchive::HandleBadExportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3085 · function

```
FORCENOINLINE void FExportArchive::HandleBadExportIndex(int32 ExportIndex,UObject * & Object)
```

AST · строки 3085–3092

```
3087 Вызывает UE_ASYNC_PACKAGE_LOG(Fatal, *PackageDesc, TEXT("ObjectSerializationError"), TEXT("%s: Bad export index %d/%d."), CurrentExport ? *CurrentExport->GetFullName() : TEXT("null"), ExportIndex, HeaderData->ExportsView.Num())
3091 Записывает в Object значение nullptr
```

<a id="sym-1240096"></a>

## FExportArchive::HandleBadImportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3094 · function

```
FORCENOINLINE void FExportArchive::HandleBadImportIndex(int32 ImportIndex,UObject * & Object)
```

AST · строки 3094–3100

```
3096 Вызывает UE_ASYNC_PACKAGE_LOG(Fatal, *PackageDesc, TEXT("ObjectSerializationError"), TEXT("%s: Bad import index %d/%d."), CurrentExport ? *CurrentExport->GetFullName() : TEXT("null"), ImportIndex, HeaderData->ImportMap.Num())
3099 Записывает в Object значение nullptr
```

<a id="sym-1240097"></a>

## FExportArchive::HandleBadExportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3102 · function

```
FORCENOINLINE void FExportArchive::HandleBadExportIndex(int32 CellExportIndex,Verse::VCell * & Cell)
```

AST · строки 3102–3108

```
3104 Вызывает UE_ASYNC_PACKAGE_LOG(Fatal, *PackageDesc, TEXT("ObjectSerializationError"), TEXT("%s: Bad cell export index %d/%d."), CurrentExport ? *CurrentExport->GetFullName() : TEXT("null"), CellExportIndex, HeaderData->CellExportsView.Num())
3107 Записывает в Cell значение nullptr
```

<a id="sym-1240098"></a>

## FExportArchive::HandleBadImportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3110 · function

```
FORCENOINLINE void FExportArchive::HandleBadImportIndex(int32 ImportIndex,Verse::VCell * & Cell)
```

AST · строки 3110–3116

```
3112 Вызывает UE_ASYNC_PACKAGE_LOG(Fatal, *PackageDesc, TEXT("ObjectSerializationError"), TEXT("%s: Bad import index %d/%d."), CurrentExport ? *CurrentExport->GetFullName() : TEXT("null"), ImportIndex, HeaderData->CellImportMap.Num())
3115 Записывает в Cell значение nullptr
```

<a id="sym-1240099"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3118 · function

```
FArchive & FExportArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 3118–3166

```
3120 Объявляет — FPackageIndex Index;
3121 Объявляет — FArchive& Ar = *this;
3122 Операция — Ar << Index
3124 Если (Index.IsNull())
3126   Записывает в Object значение nullptr
3128 Иначе
3128   Если (Index.IsExport())
3130     Объявляет — const int32 ExportIndex = Index.ToExport();
3131     Если (ExportIndex < HeaderData->ExportsView.Num())
3133       Записывает в Object значение HeaderData->ExportsView[ExportIndex].Object
3135       Ветка препроцессора — #if ALT2_LOG_VERBOSE
3136         Объявляет — const FExportMapEntry& Export = HeaderData->ExportMap[ExportIndex];
3137         Объявляет — FName ObjectName = HeaderData->NameMap.GetName(Export.ObjectName);
3138         Вызывает UE_ASYNC_PACKAGE_CLOG_VERBOSE(!Object, VeryVerbose, *PackageDesc, TEXT("FExportArchive: Object"), TEXT("Export %s at index %d is null."), *ObjectName.ToString(), ExportIndex)
3144     Иначе
3146       Вызывает HandleBadExportIndex(ExportIndex, Object)
3149   Иначе
3151     Объявляет — FPackageObjectIndex GlobalIndex = ImportStore->GetGlobalImportIndex(*HeaderData, Index);
3152     Если (!GlobalIndex.IsNull())
3154       Записывает в Object значение ImportStore->GetImportObject(*HeaderData, GlobalIndex)
3156       Вызывает UE_ASYNC_PACKAGE_CLOG(!Object, Log, *PackageDesc, TEXT("FExportArchive: Object"), TEXT("Import index %d is null (0x%llX - '%s')"), Index.ToImport(), GlobalIndex.Value(), *ImportStore->GetImportName(*HeaderData, GlobalIndex))
3160     Иначе
3162       Вызывает HandleBadImportIndex(Index.ToImport(), Object)
3165 Возвращает *this
```

<a id="sym-1240100"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3169 · function

```
FArchive & FExportArchive::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 3169–3206

```
3171 Объявляет — FPackageIndex Index;
3172 Объявляет — FArchive& Ar = *this;
3173 Операция — Ar << Index
3175 Если (Index.IsNull())
3177   Записывает в Cell значение nullptr
3179 Иначе
3179   Если (Index.IsExport())
3181     Объявляет — int32 CellExportIndex = Index.ToExport() - HeaderData->ExportsView.Num();
3182     Если (HeaderData->CellExportsView.IsValidIndex(CellExportIndex))
3184       Записывает в Cell значение HeaderData->CellExportsView[CellExportIndex].Cell
3186     Иначе
3188       Вызывает HandleBadExportIndex(CellExportIndex, Cell)
3191   Иначе
3193     Объявляет — int32 CellImportIndex = Index.ToImport() - HeaderData->ImportMap.Num();
3194     Если (HeaderData->CellImportMap.IsValidIndex(CellImportIndex))
3196       Объявляет — FPackageObjectIndex GlobalIndex = HeaderData->CellImportMap[CellImportIndex];
3197       Записывает в Cell значение ImportStore->FindOrGetImportCell(*HeaderData, GlobalIndex)
3198       Вызывает check(Cell)
3200     Иначе
3202       Вызывает HandleBadImportIndex(Index.ToImport(), Cell)
3205 Возвращает *this
```

<a id="sym-1240101"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3209 · function

```
FArchive & FExportArchive::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 3209–3216

```
3211 Объявляет — FArchive& Ar = *this;
3212 Объявляет — FUniqueObjectGuid ID;
3213 Операция — Ar << ID
3214 Записывает в LazyObjectPtr значение ID
3215 Возвращает Ar
```

<a id="sym-1240102"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3218 · function

```
FArchive & FExportArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 3218–3225

```
3220 Объявляет — FArchive& Ar = *this;
3221 Объявляет — FSoftObjectPath ID;
3222 Вызывает ID.Serialize(Ar)
3223 Записывает в Value значение ID
3224 Возвращает Ar
```

<a id="sym-1240103"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3227 · function

```
FArchive & FExportArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 3227–3232

```
3229 Объявляет — FArchive& Ar = FArchiveUObject::SerializeSoftObjectPath(*this, Value);
3230 Вызывает FixupSoftObjectPathForInstancedPackage(Value)
3231 Возвращает Ar
```

<a id="sym-1240104"></a>

## FExportArchive::HandleBadNameIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3234 · function

```
FORCENOINLINE void FExportArchive::HandleBadNameIndex(int32 NameIndex,FName & Name)
```

AST · строки 3234–3241

```
3236 Вызывает UE_ASYNC_PACKAGE_LOG(Fatal, *PackageDesc, TEXT("ObjectSerializationError"), TEXT("%s: Bad name index %d/%d."), CurrentExport ? *CurrentExport->GetFullName() : TEXT("null"), NameIndex, HeaderData->NameMap.Num())
3239 Записывает в Name значение FName()
3240 Вызывает SetCriticalError()
```

<a id="sym-1240105"></a>

## FExportArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3243 · function

```
FArchive & FExportArchive::operator <<(FName & Name)
```

Границы Ctags · строки 3243–3257

```
3245 Объявляет — FArchive& Ar = *this;
3246 Объявляет — uint32 NameIndex;
3247 Операция — Ar << NameIndex
3248 Объявляет — uint32 Number = 0;
3249 Операция — Ar << Number
3251 Объявляет — FMappedName MappedName = FMappedName::Create(NameIndex, Number, FMappedName::EType::Package);
3252 Если (!HeaderData->NameMap.TryGetName(MappedName, Name))
3254   Вызывает HandleBadNameIndex(NameIndex, Name)
3256 Возвращает *this
```

<a id="sym-1240106"></a>

## FExportArchive::SerializeBulkData

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3259 · function

```
bool FExportArchive::SerializeBulkData(FBulkData & BulkData,const FBulkDataSerializationParams & Params)
```

AST с фрагментами · строки 3259–3333

```
3261 Объявляет — const FPackageId& PackageId = PackageDesc->PackageIdToLoad;
3262 Объявляет — const uint16 ChunkIndex = bIsOptionalSegment ? 1 : 0;
3264 Объявляет — UE::BulkData::Private::FBulkMetaData& Meta = BulkData.BulkMeta;
3265 Объявляет — FBulkDataCookedIndex CookedIndex;
3266 Объявляет — int64 DuplicateSerialOffset = -1;
3267 Вызывает SerializeBulkMeta(Meta, CookedIndex, DuplicateSerialOffset, Params.ElementSize)
3269 Объявляет — const bool bIsInline = Meta.HasAnyFlags(BULKDATA_PayloadAtEndOfFile) == false;
3270 Если (bIsInline)
3272   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (int64 PayloadSize = Meta.GetSize();
3273   Фрагмент с неоднозначным синтаксисом — PayloadSize > 0 && Meta.HasAnyFlags(BULKDATA_Unused) == false)
3274   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // Set the offset from the beginning of the I/O chunk in order to make inline bulk data reloadable const int64 ExportBundleChunkOffset = (ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer); Meta.SetOffset(ExportBundleChunkOffset); BulkData.BulkChunkId = CreateIoChunkId(PackageId.Value(), ChunkIndex, EIoChunkType::ExportBundleData); Serialize(BulkData.ReallocateData(PayloadSize), PayloadSize)
```

<a id="sym-1240107"></a>

## FExportArchive::SerializeBulkMeta

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3337 · function

```
void FExportArchive::SerializeBulkMeta(UE::BulkData::Private::FBulkMetaData & Meta,FBulkDataCookedIndex & CookedIndex,int64 & DuplicateSerialOffset,int32 ElementSize)
```

AST · строки 3337–3378

```
3339 Объявляет — using namespace UE::BulkData::Private;
3340 Объявляет — FArchive& Ar = *this;
3342 Если (UNLIKELY(HeaderData->BulkDataMap.IsEmpty()))
3344   Вызывает FBulkMetaData::FromSerialized(Ar, ElementSize, Meta, DuplicateSerialOffset)
3346 Иначе
3348   Объявляет — const int32 Size = sizeof(FBulkDataMapEntry);
3349   Объявляет — int32 EntryIndex = INDEX_NONE;
3350   Операция — Ar << EntryIndex
3351   Объявляет — const FBulkDataMapEntry& Entry = HeaderData->BulkDataMap[EntryIndex];
3352   Вызывает Meta.SetFlags(static_cast<EBulkDataFlags>(Entry.Flags))
3353   Вызывает Meta.SetOffset(Entry.SerialOffset)
3354   Вызывает Meta.SetSize(Entry.SerialSize)
3356   Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
3361     Вызывает checkf(Meta.HasAnyFlags(BULKDATA_SerializeCompressed) == false, TEXT("Package level compression is not supported by the IoDispatcher: '%s'"), *PackageDesc->UPackageName.ToString())
3364     Вызывает Meta.SetSizeOnDisk(Entry.SerialSize)
3367   Записывает в DuplicateSerialOffset значение Entry.DuplicateSerialOffset
3368   Записывает в CookedIndex значение Entry.CookedIndex
3371 Вызывает Meta.AddFlags(static_cast<EBulkDataFlags>(BULKDATA_UsesIoDispatcher | BULKDATA_LazyLoadable))
3372 Ветка препроцессора — #if WITH_EDITOR
3373   Если (GIsEditor)
3375     Вызывает Meta.ClearFlags(BULKDATA_SingleUse)
```

<a id="sym-1240108"></a>

## FExportArchive::FixupSoftObjectPathForInstancedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3399 · function

```
void FExportArchive::FixupSoftObjectPathForInstancedPackage(FSoftObjectPath & InOutSoftObjectPath)
```

AST · строки 3399–3405

```
3401 Если (InstanceContext)
3403   Вызывает InstanceContext->FixupSoftObjectPath(InOutSoftObjectPath)
```

<a id="sym-1240109"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3433 · function

```
const TCHAR * LexToString(EAsyncPackageLoadingState2 AsyncPackageLoadingState)
```

AST · строки 3433–3462

```
3435 Выбор ветви — switch (AsyncPackageLoadingState)
3437   Ветка EAsyncPackageLoadingState2::NewPackage
3437     Возвращает TEXT("NewPackage")
3438   Ветка EAsyncPackageLoadingState2::WaitingForIo
3438     Возвращает TEXT("WaitingForIo")
3439   Ветка EAsyncPackageLoadingState2::ProcessPackageSummary
3439     Возвращает TEXT("ProcessPackageSummary")
3440   Ветка EAsyncPackageLoadingState2::ProcessDependencies
3440     Возвращает TEXT("ProcessDependencies")
3441   Ветка EAsyncPackageLoadingState2::WaitingForDependencies
3441     Возвращает TEXT("WaitingForDependencies")
3442   Ветка EAsyncPackageLoadingState2::DependenciesReady
3442     Возвращает TEXT("DependenciesReady")
3443   Ветка EAsyncPackageLoadingState2::CreateExports
3443     Возвращает TEXT("CreateExports")
3444   Ветка EAsyncPackageLoadingState2::WaitingForImportDependencies
3444     Возвращает TEXT("WaitingForImportDependencies")
3445   Ветка EAsyncPackageLoadingState2::ResolveImports
3445     Возвращает TEXT("ResolveImports")
3446   Ветка EAsyncPackageLoadingState2::PreloadExports
3446     Возвращает TEXT("PreloadExports")
3447   Ветка EAsyncPackageLoadingState2::WaitingForExternalReads
3447     Возвращает TEXT("WaitingForExternalReads")
3448   Ветка EAsyncPackageLoadingState2::ExportsDone
3448     Возвращает TEXT("ExportsDone")
3449   Ветка EAsyncPackageLoadingState2::PostLoad
3449     Возвращает TEXT("PostLoad")
3450   Ветка EAsyncPackageLoadingState2::DeferredPostLoad
3450     Возвращает TEXT("DeferredPostLoad")
3451   Ветка EAsyncPackageLoadingState2::DeferredPostLoadDone
3451     Возвращает TEXT("DeferredPostLoadDone")
3452   Ветка EAsyncPackageLoadingState2::Finalize
3452     Возвращает TEXT("Finalize")
3453   Ветка EAsyncPackageLoadingState2::PostLoadInstances
3453     Возвращает TEXT("PostLoadInstances")
3454   Ветка EAsyncPackageLoadingState2::CreateClusters
3454     Возвращает TEXT("CreateClusters")
3455   Ветка EAsyncPackageLoadingState2::Complete
3455     Возвращает TEXT("Complete")
3456   Ветка EAsyncPackageLoadingState2::DeferredClearImportedPackages
3456     Возвращает TEXT("DeferredClearImportedPackages")
3457   Ветка EAsyncPackageLoadingState2::DeferredDelete
3457     Возвращает TEXT("DeferredDelete")
3458   Ветка default
3459     Вызывает checkNoEntry()
3460     Возвращает TEXT("Unknown")
```

<a id="sym-1240110"></a>

## FEventLoadNode2::FEventLoadNode2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3480 · prototype

```
FEventLoadNode2::FEventLoadNode2(const FAsyncLoadEventSpec * InSpec,FAsyncPackage2 * InPackage,int32 InBarrierCount)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240387)

<a id="sym-1240111"></a>

## FEventLoadNode2::DependsOn

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3481 · prototype

```
void FEventLoadNode2::DependsOn(FEventLoadNode2 * Other)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240388)

<a id="sym-1240112"></a>

## FEventLoadNode2::AddBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3482 · prototype

```
void FEventLoadNode2::AddBarrier()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240389)

<a id="sym-1240113"></a>

## FEventLoadNode2::AddBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3483 · prototype

```
void FEventLoadNode2::AddBarrier(int32 Count)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240390)

<a id="sym-1240114"></a>

## FEventLoadNode2::ReleaseBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3484 · prototype

```
void FEventLoadNode2::ReleaseBarrier(FAsyncLoadingThreadState2 * ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240391)

<a id="sym-1240115"></a>

## FEventLoadNode2::Execute

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3485 · prototype

```
EEventLoadNodeExecutionResult FEventLoadNode2::Execute(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240399)

<a id="sym-1240116"></a>

## FEventLoadNode2::GetPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3487 · function

```
FAsyncPackage2 * FEventLoadNode2::GetPackage() const
```

AST · строки 3487–3490

```
3489 Возвращает Package
```

<a id="sym-1240117"></a>

## FEventLoadNode2::GetSyncLoadContextId

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3492 · prototype

```
uint64 FEventLoadNode2::GetSyncLoadContextId() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240401)

<a id="sym-1240118"></a>

## FEventLoadNode2::GetSpec

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3494 · function

```
const FAsyncLoadEventSpec * FEventLoadNode2::GetSpec() const
```

AST · строки 3494–3497

```
3496 Возвращает Spec
```

<a id="sym-1240119"></a>

## FEventLoadNode2::FEventLoadNode2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3503 · prototype

```
FEventLoadNode2::FEventLoadNode2()
```

Явное объявление · строки 3503–3503

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240120"></a>

## FEventLoadNode2::ProcessDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3505 · prototype

```
void FEventLoadNode2::ProcessDependencies(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240400)

<a id="sym-1240121"></a>

## FEventLoadNode2::Fire

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3506 · prototype

```
void FEventLoadNode2::Fire(FAsyncLoadingThreadState2 * ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240396)

<a id="sym-1240122"></a>

## FEventLoadNode2::ParallelLoadingWork

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3507 · prototype

```
void FEventLoadNode2::ParallelLoadingWork(FAsyncLoadingThreadState2 * InParentState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240395)

<a id="sym-1240123"></a>

## FAsyncLoadEventGraphAllocator::AllocArcs

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3536 · function

```
FEventLoadNode2 ** FAsyncLoadEventGraphAllocator::AllocArcs(uint32 Count)
```

AST · строки 3536–3543

```
3539 Объявляет — SIZE_T Size = Count * sizeof(FEventLoadNode2*);
3540 Обновляет TotalArcCount операцией += с Count
3541 Обновляет TotalAllocated операцией += с Size
3542 Возвращает reinterpret_cast<FEventLoadNode2**>(FMemory::Malloc(Size))
```

<a id="sym-1240124"></a>

## FAsyncLoadEventGraphAllocator::FreeArcs

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3545 · function

```
void FAsyncLoadEventGraphAllocator::FreeArcs(FEventLoadNode2 ** Arcs,uint32 Count)
```

AST · строки 3545–3552

```
3548 Вызывает FMemory::Free(Arcs)
3549 Объявляет — SIZE_T Size = Count * sizeof(FEventLoadNode2*);
3550 Обновляет TotalAllocated операцией -= с Size
3551 Обновляет TotalArcCount операцией -= с Count
```

<a id="sym-1240125"></a>

## FAsyncLoadEventQueue2::FAsyncLoadEventQueue2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3565 · prototype

```
FAsyncLoadEventQueue2::FAsyncLoadEventQueue2()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240402)

<a id="sym-1240126"></a>

## FAsyncLoadEventQueue2::~FAsyncLoadEventQueue2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3566 · prototype

```
FAsyncLoadEventQueue2::~FAsyncLoadEventQueue2()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240403)

<a id="sym-1240127"></a>

## FAsyncLoadEventQueue2::SetZenaphore

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3568 · function

```
void FAsyncLoadEventQueue2::SetZenaphore(FZenaphore * InZenaphore)
```

Выполняет присваивание Zenaphore из InZenaphore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3568–3571

```
3570 Записывает в Zenaphore значение InZenaphore
```

<a id="sym-1240128"></a>

## FAsyncLoadEventQueue2::SetWakeEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3573 · function

```
void FAsyncLoadEventQueue2::SetWakeEvent(UE::FManualResetEvent * InEvent)
```

Выполняет присваивание WakeEvent из InEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3573–3576

```
3575 Записывает в WakeEvent значение InEvent
```

<a id="sym-1240129"></a>

## FAsyncLoadEventQueue2::SetOwnerThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3578 · function

```
void FAsyncLoadEventQueue2::SetOwnerThread(const FAsyncLoadingThreadState2 * InOwnerThread)
```

Выполняет присваивание OwnerThread из InOwnerThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3578–3581

```
3580 Записывает в OwnerThread значение InOwnerThread
```

<a id="sym-1240130"></a>

## FAsyncLoadEventQueue2::PopAndExecute

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3583 · prototype

```
bool FAsyncLoadEventQueue2::PopAndExecute(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240407)

<a id="sym-1240131"></a>

## FAsyncLoadEventQueue2::Push

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3584 · prototype

```
void FAsyncLoadEventQueue2::Push(FAsyncLoadingThreadState2 * ThreadState,FEventLoadNode2 * Node)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240404)

<a id="sym-1240132"></a>

## FAsyncLoadEventQueue2::ExecuteSyncLoadEvents

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3585 · prototype

```
bool FAsyncLoadEventQueue2::ExecuteSyncLoadEvents(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240408)

<a id="sym-1240133"></a>

## FAsyncLoadEventQueue2::UpdatePackagePriority

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3586 · prototype

```
void FAsyncLoadEventQueue2::UpdatePackagePriority(FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240410)

<a id="sym-1240134"></a>

## FAsyncLoadEventQueue2::IsEmptyForDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3587 · function

```
bool FAsyncLoadEventQueue2::IsEmptyForDebug()
```

AST · строки 3587–3591

```
3589 Объявляет — FScopeLock Lock(&ExternalCritical);
3590 Возвращает LocalQueue.IsEmpty() && ExternalQueue.IsEmpty()
```

<a id="sym-1240135"></a>

## FAsyncLoadEventQueue2::PushLocal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3593 · prototype

```
void FAsyncLoadEventQueue2::PushLocal(FEventLoadNode2 * Node)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240405)

<a id="sym-1240136"></a>

## FAsyncLoadEventQueue2::PushExternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3594 · prototype

```
void FAsyncLoadEventQueue2::PushExternal(FEventLoadNode2 * Node)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240406)

<a id="sym-1240137"></a>

## FAsyncLoadEventQueue2::GetMaxPriorityInExternalQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3595 · function

```
bool FAsyncLoadEventQueue2::GetMaxPriorityInExternalQueue(int32 & OutMaxPriority)
```

AST · строки 3595–3607

```
3597 Объявляет — int64 StateValue = ExternalQueueState.load();
3598 Если (StateValue == MIN_int64)
3600   Возвращает false
3602 Иначе
3604   Записывает в OutMaxPriority значение static_cast<int32>(StateValue)
3605   Возвращает true
```

<a id="sym-1240138"></a>

## FAsyncLoadEventQueue2::UpdateExternalQueueState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3608 · function

```
void FAsyncLoadEventQueue2::UpdateExternalQueueState()
```

AST · строки 3608–3618

```
3610 Если (ExternalQueue.IsEmpty())
3612   Вызывает ExternalQueueState.store(MIN_int64)
3614 Иначе
3616   Вызывает ExternalQueueState.store(ExternalQueue.GetMaxPriority())
```

<a id="sym-1240139"></a>

## FAsyncLoadingThreadState2::FTimeLimitScope::FTimeLimitScope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3656 · function

```
FAsyncLoadingThreadState2::FTimeLimitScope::FTimeLimitScope(FAsyncLoadingThreadState2 & InThreadState,bool bInUseTimeLimit,double InTimeLimit,bool bCondition=true)
```

AST · строки 3656–3676

```
3657 Инициализирует — : ThreadState(InThreadState)
3659 Записывает в bUseTimeLimit значение ThreadState.bUseTimeLimit
3660 Записывает в TimeLimit значение ThreadState.TimeLimit
3661 Записывает в StartTime значение ThreadState.StartTime
3663 Если (bCondition)
3665   Записывает в ThreadState.bUseTimeLimit значение bInUseTimeLimit
3666   Записывает в ThreadState.TimeLimit значение InTimeLimit
3667   Если (bInUseTimeLimit)
3669     Записывает в ThreadState.StartTime значение FPlatformTime::Seconds()
3671   Иначе
3673     Записывает в ThreadState.StartTime значение 0.0
```

<a id="sym-1240140"></a>

## FAsyncLoadingThreadState2::FTimeLimitScope::~FTimeLimitScope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3678 · function

```
FAsyncLoadingThreadState2::FTimeLimitScope::~FTimeLimitScope()
```

AST · строки 3678–3683

```
3680 Записывает в ThreadState.bUseTimeLimit значение bUseTimeLimit
3681 Записывает в ThreadState.TimeLimit значение TimeLimit
3682 Записывает в ThreadState.StartTime значение StartTime
```

<a id="sym-1240141"></a>

## FAsyncLoadingThreadState2::Set

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3686 · function

```
void FAsyncLoadingThreadState2::Set(FAsyncLoadingThreadState2 * State)
```

AST · строки 3686–3691

```
3688 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
3689 Вызывает check(!FPlatformTLS::GetTlsValue(TlsSlot))
3690 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, State)
```

<a id="sym-1240142"></a>

## FAsyncLoadingThreadState2::Reset

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3693 · function

```
void FAsyncLoadingThreadState2::Reset()
```

AST · строки 3693–3697

```
3695 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
3696 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, nullptr)
```

<a id="sym-1240143"></a>

## FAsyncLoadingThreadState2::Get

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3699 · function

```
FAsyncLoadingThreadState2 * FAsyncLoadingThreadState2::Get()
```

AST · строки 3699–3703

```
3701 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
3702 Возвращает static_cast<FAsyncLoadingThreadState2*>(FPlatformTLS::GetTlsValue(TlsSlot))
```

<a id="sym-1240144"></a>

## FAsyncLoadingThreadState2::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3705 · function

```
bool FAsyncLoadingThreadState2::IsTimeLimitExceeded(const TCHAR * InLastTypeOfWorkPerformed=nullptr,UObject * InLastObjectWorkWasPerformedOn=nullptr)
```

AST · строки 3705–3735

```
3707 Объявляет — bool bTimeLimitExceeded = false;
3709 Если (bUseTimeLimit)
3711   Объявляет — double CurrentTime = FPlatformTime::Seconds();
3712   Записывает в bTimeLimitExceeded значение CurrentTime - StartTime > TimeLimit
3714   Если (bTimeLimitExceeded && GWarnIfTimeLimitExceeded)
3716     Вызывает IsTimeLimitExceededPrint(StartTime, CurrentTime, LastTestTime, TimeLimit, InLastTypeOfWorkPerformed, InLastObjectWorkWasPerformedOn)
3719   Записывает в LastTestTime значение CurrentTime
3722 Если (!bTimeLimitExceeded)
3724   Объявляет — const bool bGCIsWaiting = IsGarbageCollectionWaiting();
3727   Если (bGCIsWaiting && SyncLoadContextStack.IsEmpty() && !IsInParallelLoadingThread())
3729     Записывает в bTimeLimitExceeded значение true
3730     Вызывает UE_LOGF(LogStreaming, Verbose, "Timing out async loading (last work %ls) due to Garbage Collection request", InLastTypeOfWorkPerformed)
3734 Возвращает bTimeLimitExceeded
```

<a id="sym-1240145"></a>

## FAsyncLoadingThreadState2::UseTimeLimit

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3737 · function

```
bool FAsyncLoadingThreadState2::UseTimeLimit() const
```

AST · строки 3737–3740

```
3739 Возвращает bUseTimeLimit
```

<a id="sym-1240146"></a>

## FAsyncLoadingThreadState2::MarkAsActive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3742 · function

```
void FAsyncLoadingThreadState2::MarkAsActive()
```

AST · строки 3742–3752

```
3744 Если (ParentState)
3746   Вызывает ParentState->MarkAsActive()
3748 Иначе
3750   Вызывает bIsActive.store(true, std::memory_order_relaxed)
```

<a id="sym-1240147"></a>

## FAsyncLoadingThreadState2::ResetActivity

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3754 · function

```
void FAsyncLoadingThreadState2::ResetActivity()
```

Передаёт управление bIsActive.store с аргументами false, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 3754–3757

```
3756 Вызывает bIsActive.store(false, std::memory_order_relaxed)
```

<a id="sym-1240148"></a>

## FAsyncLoadingThreadState2::IsActive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3759 · function

```
bool FAsyncLoadingThreadState2::IsActive() const
```

Возвращает результат bIsActive.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3759–3762

```
3761 Возвращает bIsActive.load(std::memory_order_relaxed)
```

<a id="sym-1240149"></a>

## FAsyncPackageSerializationState::ReleaseIoRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3821 · function

```
void FAsyncPackageSerializationState::ReleaseIoRequest()
```

Передаёт управление IoRequest.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3821–3824

```
3823 Вызывает IoRequest.Release()
```

<a id="sym-1240150"></a>

## FLinkerLoadArchive2::FLinkerLoadArchive2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3832 · function

```
FLinkerLoadArchive2::FLinkerLoadArchive2(const FPackagePath & InPackagePath)
```

AST · строки 3832–3861

```
3834 Объявляет — FOpenAsyncPackageResult UassetOpenResult = IPackageResourceManager::Get().OpenAsyncReadPackage(InPackagePath, EPackageSegment::Header);
3835 Записывает в UassetFileHandle значение UassetOpenResult.Handle.Release()
3836 Вызывает check(UassetFileHandle)
3837 Если (UassetOpenResult.Format != EPackageFormat::Binary)
3839   Вызывает UE_LOGF(LogStreaming, Fatal, "Only binary assets are supported")
3840   Вызывает SetError()
3841   Завершает вызов без значения
3843 Записывает в bNeedsEngineVersionChecks значение UassetOpenResult.bNeedsEngineVersionChecks
3845 Если (FPlatformProperties::RequiresCookedData())
3847   Объявляет — FOpenAsyncPackageResult UexpOpenResult = IPackageResourceManager::Get().OpenAsyncReadPackage(InPackagePath, EPackageSegment::Exports);
3848   Записывает в UexpFileHandle значение UexpOpenResult.Handle.Release()
3849   Вызывает check(UexpFileHandle)
3850   Если (UexpOpenResult.Format != EPackageFormat::Binary)
3852     Вызывает UE_LOGF(LogStreaming, Fatal, "Only binary assets are supported")
3853     Вызывает SetError()
3854     Завершает вызов без значения
3857 Иначе
3859   Записывает в UexpSize значение 0
```

<a id="sym-1240151"></a>

## FLinkerLoadArchive2::~FLinkerLoadArchive2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3863 · function

```
FLinkerLoadArchive2::~FLinkerLoadArchive2()
```

AST · строки 3863–3868

```
3865 Вызывает WaitForRequests()
3866 Операция — delete UassetFileHandle
3867 Операция — delete UexpFileHandle
```

<a id="sym-1240152"></a>

## FLinkerLoadArchive2::NeedsEngineVersionChecks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3870 · function

```
bool FLinkerLoadArchive2::NeedsEngineVersionChecks() const
```

AST · строки 3870–3873

```
3872 Возвращает bNeedsEngineVersionChecks
```

<a id="sym-1240153"></a>

## FLinkerLoadArchive2::BeginRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3875 · function

```
void FLinkerLoadArchive2::BeginRead(FEventLoadNode2 * InDependentNode)
```

AST · строки 3875–3892

```
3877 Вызывает check(PendingSizeRequests == 0)
3878 Вызывает check(PendingReadRequests == 0)
3879 Вызывает check(!DependentNode)
3880 Если (UexpFileHandle)
3882   Записывает в PendingSizeRequests значение 2
3883   Записывает в PendingReadRequests значение 2
3885 Иначе
3887   Записывает в PendingSizeRequests значение 1
3888   Записывает в PendingReadRequests значение 1
3890 Записывает в DependentNode значение InDependentNode
3891 Вызывает StartSizeRequests()
```

<a id="sym-1240154"></a>

## FLinkerLoadArchive2::TotalSize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3894 · function

```
int64 FLinkerLoadArchive2::TotalSize()
```

AST · строки 3894–3898

```
3896 Вызывает check(bDone)
3897 Возвращает ActiveFPLB->EndFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer
```

<a id="sym-1240155"></a>

## FLinkerLoadArchive2::Tell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3900 · function

```
int64 FLinkerLoadArchive2::Tell()
```

AST · строки 3900–3904

```
3902 Вызывает check(bDone)
3903 Возвращает ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer
```

<a id="sym-1240156"></a>

## FLinkerLoadArchive2::Seek

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3906 · function

```
void FLinkerLoadArchive2::Seek(int64 InPos)
```

AST · строки 3906–3911

```
3908 Вызывает check(bDone)
3909 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение ActiveFPLB->OriginalFastPathLoadBuffer + InPos
3910 Вызывает check(ActiveFPLB->StartFastPathLoadBuffer <= ActiveFPLB->EndFastPathLoadBuffer)
```

<a id="sym-1240157"></a>

## FLinkerLoadArchive2::Serialize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3913 · function

```
void FLinkerLoadArchive2::Serialize(void * Data,int64 Length)
```

AST · строки 3913–3923

```
3915 Вызывает check(bDone)
3916 Если (!Length || IsError())
3918   Завершает вызов без значения
3920 Вызывает check(ActiveFPLB->StartFastPathLoadBuffer + Length <= ActiveFPLB->EndFastPathLoadBuffer)
3921 Вызывает FMemory::Memcpy(Data, ActiveFPLB->StartFastPathLoadBuffer, Length)
3922 Обновляет ActiveFPLB->StartFastPathLoadBuffer операцией += с Length
```

<a id="sym-1240158"></a>

## FLinkerLoadArchive2::StartSizeRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3930 · function

```
void FLinkerLoadArchive2::StartSizeRequests()
```

AST · строки 3930–3959

```
3932 Объявляет — FAsyncFileCallBack UassetSizeRequestCallbackFunction = [this](bool bWasCancelled, IAsyncReadRequest* Request) { if (!bWasCancelled) { UassetSize = Request->GetSizeResults(); } if (--PendingSizeRequests == 0) { StartReadRequests(); } };
3943 Записывает в UassetSizeRequest значение UassetFileHandle->SizeRequest(&UassetSizeRequestCallbackFunction)
3944 Если (UexpFileHandle)
3946   Объявляет — FAsyncFileCallBack UexpSizeRequestCallbackFunction = [this](bool bWasCancelled, IAsyncReadRequest* Request) { if (!bWasCancelled) { UexpSize = Request->GetSizeResults(); } if (--PendingSizeRequests == 0) { StartReadRequests(); } };
3957   Записывает в UexpSizeRequest значение UexpFileHandle->SizeRequest(&UexpSizeRequestCallbackFunction)
```

<a id="sym-1240159"></a>

## FLinkerLoadArchive2::StartSizeRequests::__anonf11948721802

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3933 · function

```
FLinkerLoadArchive2::StartSizeRequests::__anonf11948721802(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 3933–3942

```
3932 Захват лямбды — [this]
3934 Если (!bWasCancelled)
3936   Записывает в UassetSize значение Request->GetSizeResults()
3938 Если (--PendingSizeRequests == 0)
3940   Вызывает StartReadRequests()
```

<a id="sym-1240160"></a>

## FLinkerLoadArchive2::StartSizeRequests::__anonf11948721902

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3947 · function

```
FLinkerLoadArchive2::StartSizeRequests::__anonf11948721902(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 3947–3956

```
3946 Захват лямбды — [this]
3948 Если (!bWasCancelled)
3950   Записывает в UexpSize значение Request->GetSizeResults()
3952 Если (--PendingSizeRequests == 0)
3954   Вызывает StartReadRequests()
```

<a id="sym-1240161"></a>

## FLinkerLoadArchive2::StartReadRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3961 · function

```
void FLinkerLoadArchive2::StartReadRequests()
```

AST · строки 3961–3986

```
3963 Объявляет — FAsyncFileCallBack ReadRequestCallbackFunction = [this](bool bWasCancelled, IAsyncReadRequest* Request) { if (bWasCancelled) { bFailed = true; } if (--PendingReadRequests == 0) { FinishedReading(); } };
3974 Если (UassetSize <= 0 || (UexpFileHandle && UexpSize <= 0))
3976   Вызывает SetError()
3977   Вызывает FinishedReading()
3978   Завершает вызов без значения
3980 Записывает в IoBuffer значение FIoBuffer(UassetSize + UexpSize)
3981 Записывает в UassetReadRequest значение UassetFileHandle->ReadRequest(0, UassetSize, AIOP_Normal, &ReadRequestCallbackFunction, IoBuffer.Data())
3982 Если (UexpFileHandle)
3984   Записывает в UexpReadRequest значение UexpFileHandle->ReadRequest(0, UexpSize, AIOP_Normal, &ReadRequestCallbackFunction, IoBuffer.Data() + UassetSize)
```

<a id="sym-1240162"></a>

## FLinkerLoadArchive2::StartReadRequests::__anonf11948721a02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3964 · function

```
FLinkerLoadArchive2::StartReadRequests::__anonf11948721a02(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 3964–3973

```
3963 Захват лямбды — [this]
3965 Если (bWasCancelled)
3967   Записывает в bFailed значение true
3969 Если (--PendingReadRequests == 0)
3971   Вызывает FinishedReading()
```

<a id="sym-1240163"></a>

## FLinkerLoadArchive2::FinishedReading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3988 · function

```
void FLinkerLoadArchive2::FinishedReading()
```

AST · строки 3988–3996

```
3990 Записывает в ActiveFPLB->OriginalFastPathLoadBuffer значение IoBuffer.Data()
3991 Записывает в ActiveFPLB->StartFastPathLoadBuffer значение IoBuffer.Data()
3992 Записывает в ActiveFPLB->EndFastPathLoadBuffer значение IoBuffer.Data() + IoBuffer.DataSize()
3993 Записывает в bDone значение true
3994 Вызывает DependentNode->ReleaseBarrier()
3995 Записывает в DependentNode значение nullptr
```

<a id="sym-1240164"></a>

## FLinkerLoadArchive2::WaitForRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 3998 · function

```
void FLinkerLoadArchive2::WaitForRequests()
```

AST · строки 3998–4024

```
4000 Если (UassetSizeRequest)
4002   Вызывает UassetSizeRequest->WaitCompletion()
4003   Операция — delete UassetSizeRequest
4004   Записывает в UassetSizeRequest значение nullptr
4006 Если (UexpSizeRequest)
4008   Вызывает UexpSizeRequest->WaitCompletion()
4009   Операция — delete UexpSizeRequest
4010   Записывает в UexpSizeRequest значение nullptr
4012 Если (UassetReadRequest)
4014   Вызывает UassetReadRequest->WaitCompletion()
4015   Операция — delete UassetReadRequest
4016   Записывает в UassetReadRequest значение nullptr
4018 Если (UexpReadRequest)
4020   Вызывает UexpReadRequest->WaitCompletion()
4021   Операция — delete UexpReadRequest
4022   Записывает в UexpReadRequest значение nullptr
```

<a id="sym-1240165"></a>

## CallProgressCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4064 · function

```
void CallProgressCallback(FProgressCallbackEntry & Entry,FName PackageName,UPackage * LoadedPackage,EAsyncLoadingProgress CurrentProgress)
```

AST · строки 4064–4094

```
4067 Объявляет — static constexpr EAsyncLoadingProgress ProgressOrder[] = { EAsyncLoadingProgress::Started, EAsyncLoadingProgress::Read, EAsyncLoadingProgress::Serialized, EAsyncLoadingProgress::FullyLoaded };
4076 Объявляет — UE::TUniqueLock Lock(Entry.InvocationLock);
4077 Если (CurrentProgress > Entry.LastNotifiedProgress)
4079   Перебор — for (EAsyncLoadingProgress Progress : ProgressOrder)
4081     Если (Progress > Entry.LastNotifiedProgress && Progress <= CurrentProgress)
4083       Объявляет — FLoadPackageAsyncProgressParams Params { .PackageName = PackageName, .LoadedPackage = LoadedPackage, .ProgressType = Progress };
4089       Вызывает Entry.Delegate->Invoke(Params)
4092   Записывает в Entry.LastNotifiedProgress значение CurrentProgress
```

<a id="sym-1240166"></a>

## GetLoadingProgressFromState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4096 · function

```
EAsyncLoadingProgress GetLoadingProgressFromState(EAsyncPackageLoadingState2 AsyncPackageLoadingState)
```

AST · строки 4096–4112

```
4098 Если (AsyncPackageLoadingState >= EAsyncPackageLoadingState2::ExportsDone)
4100   Возвращает EAsyncLoadingProgress::Serialized
4102 Если (AsyncPackageLoadingState >= EAsyncPackageLoadingState2::ProcessPackageSummary)
4104   Возвращает EAsyncLoadingProgress::Read
4106 Если (AsyncPackageLoadingState >= EAsyncPackageLoadingState2::WaitingForIo)
4108   Возвращает EAsyncLoadingProgress::Started
4111 Возвращает EAsyncLoadingProgress::Failed
```

<a id="sym-1240167"></a>

## FAsyncPackage2::FAsyncPackage2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4125 · prototype

```
FAsyncPackage2::FAsyncPackage2(FAsyncLoadingThreadState2 & ThreadState,const FAsyncPackageDesc2 & InDesc,FAsyncLoadingThread2 & InAsyncLoadingThread,FAsyncLoadEventGraphAllocator & InGraphAllocator,const FAsyncLoadEventSpec * EventSpecs)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240540)

<a id="sym-1240168"></a>

## FAsyncPackage2::~FAsyncPackage2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4131 · prototype

```
FAsyncPackage2::~FAsyncPackage2()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240542)

<a id="sym-1240169"></a>

## FAsyncPackage2::AddRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4134 · function

```
void FAsyncPackage2::AddRef()
```

Передаёт управление RefCount.fetch_add с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 4134–4137

```
4136 Вызывает RefCount.fetch_add(1)
```

<a id="sym-1240170"></a>

## FAsyncPackage2::TryAddRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4139 · function

```
bool FAsyncPackage2::TryAddRef()
```

AST · строки 4139–4153

```
4141 Цикл — for (;;)
4143   Объявляет — int32 CurrentRefCount = RefCount.load();
4144   Если (CurrentRefCount == 0)
4146     Возвращает false
4148   Если (RefCount.compare_exchange_strong(CurrentRefCount, CurrentRefCount + 1))
4150     Возвращает true
```

<a id="sym-1240171"></a>

## FAsyncPackage2::Release

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4155 · prototype

```
void FAsyncPackage2::Release()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240543)

<a id="sym-1240172"></a>

## FAsyncPackage2::TryAddHeaderRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4157 · function

```
bool FAsyncPackage2::TryAddHeaderRef()
```

AST · строки 4157–4172

```
4159 Цикл — for (;;)
4161   Объявляет — int32 CurrentRefCount = HeaderRefCount.load(std::memory_order_relaxed);
4162   Если (CurrentRefCount == 0)
4164     Возвращает false
4167   Если (HeaderRefCount.compare_exchange_strong(CurrentRefCount, CurrentRefCount + 1))
4169     Возвращает true
```

<a id="sym-1240173"></a>

## FAsyncPackage2::ReleaseHeaderRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4174 · function

```
void FAsyncPackage2::ReleaseHeaderRef()
```

AST · строки 4174–4191

```
4176 Объявляет — int32 OldRefCount = HeaderRefCount.fetch_sub(1);
4177 Вызывает check(OldRefCount > 0)
4178 Если (OldRefCount == 1)
4180   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncPackage2::ReleaseHeaderRef)
4181   Вызывает HeaderData.Reset()
4182   Вызывает SerializationState.ReleaseIoRequest()
4183   Ветка препроцессора — #if WITH_EDITOR
4184     Если (OptionalSegmentHeaderData.IsSet())
4186       Вызывает OptionalSegmentHeaderData->Reset()
4187       Вызывает OptionalSegmentSerializationState->ReleaseIoRequest()
```

<a id="sym-1240174"></a>

## FAsyncPackage2::ClearImportedPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4193 · prototype

```
void FAsyncPackage2::ClearImportedPackages()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240544)

<a id="sym-1240175"></a>

## FAsyncPackage2::GetLoadStartTime

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4198 · prototype

```
double FAsyncPackage2::GetLoadStartTime() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240548)

Комментарий исходника

```
@return Time load begun. This is NOT the time the load was requested in the case of other pending requests.
```

<a id="sym-1240176"></a>

## FAsyncPackage2::AddCompletionCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4200 · prototype

```
void FAsyncPackage2::AddCompletionCallback(TUniquePtr<FLoadPackageAsyncDelegate> && Callback)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240557)

<a id="sym-1240177"></a>

## FAsyncPackage2::AddProgressCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4201 · prototype

```
void FAsyncPackage2::AddProgressCallback(TSharedPtr<FLoadPackageAsyncProgressDelegate> Callback)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240558)

<a id="sym-1240178"></a>

## FAsyncPackage2::GetLinkerRoot

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4203 · function

```
UPackage * FAsyncPackage2::GetLinkerRoot() const
```

AST · строки 4203–4206

```
4205 Возвращает LinkerRoot
```

<a id="sym-1240179"></a>

## FAsyncPackage2::HasLoadFailed

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4209 · function

```
bool FAsyncPackage2::HasLoadFailed() const
```

Результат определяет оператор != для левого операнда LoadStatus и правого операнда EAsyncLoadingResult::Succeeded.

AST · строки 4209–4212

```
4211 Возвращает LoadStatus != EAsyncLoadingResult::Succeeded
```

<a id="sym-1240180"></a>

## FAsyncPackage2::GetLoadStatus

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4214 · function

```
EAsyncLoadingResult::Type FAsyncPackage2::GetLoadStatus() const
```

Границы Ctags · строки 4214–4217

```
4216 Возвращает LoadStatus
```

<a id="sym-1240181"></a>

## FAsyncPackage2::AddRequestID

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4220 · prototype

```
void FAsyncPackage2::AddRequestID(FAsyncLoadingThreadState2 & ThreadState,int32 Id)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240547)

Комментарий исходника

```
Adds new request ID to the existing package
```

<a id="sym-1240182"></a>

## FAsyncPackage2::GetSyncLoadContextId

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4222 · function

```
uint64 FAsyncPackage2::GetSyncLoadContextId() const
```

AST · строки 4222–4225

```
4224 Возвращает SyncLoadContextId
```

<a id="sym-1240183"></a>

## FAsyncPackage2::AddConstructedObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4227 · function

```
void FAsyncPackage2::AddConstructedObject(UObject * Object,bool bSubObjectThatAlreadyExists)
```

AST · строки 4227–4263

```
4229 Объявляет — UE::TUniqueLock ScopeLock(ConstructedObjectsMutex);
4235 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ConstructedObjectsAccessDetector)
4237 Если (bSubObjectThatAlreadyExists)
4239   Вызывает ConstructedObjects.AddUnique(Object)
4241 Иначе
4249   Если (ObjectsNowInPhase2)
4251     Вызывает Object->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase2 | EInternalObjectFlags::Async)
4254     Вызывает Object->ClearInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)
4256   Иначе
4258     Вызывает Object->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1 | EInternalObjectFlags::Async)
4261   Вызывает ConstructedObjects.Add(Object)
```

<a id="sym-1240184"></a>

## FAsyncPackage2::MoveConstructedObjectsToPhase2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4265 · prototype

```
void FAsyncPackage2::MoveConstructedObjectsToPhase2()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240545)

<a id="sym-1240185"></a>

## FAsyncPackage2::ClearConstructedObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4266 · prototype

```
void FAsyncPackage2::ClearConstructedObjects()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240546)

<a id="sym-1240186"></a>

## FAsyncPackage2::PostLoadInstances

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4269 · prototype

```
EAsyncPackageState::Type FAsyncPackage2::PostLoadInstances(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240553)

Комментарий исходника

```
Class specific callback for initializing non-native objects
```

<a id="sym-1240187"></a>

## FAsyncPackage2::CreateClusters

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4272 · prototype

```
EAsyncPackageState::Type FAsyncPackage2::CreateClusters(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240554)

Комментарий исходника

```
Creates GC clusters from loaded objects
```

<a id="sym-1240188"></a>

## FAsyncPackage2::ImportPackagesRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4274 · prototype

```
void FAsyncPackage2::ImportPackagesRecursive(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch,FPackageStore & PackageStore)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240428)

<a id="sym-1240189"></a>

## FAsyncPackage2::StartLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4275 · prototype

```
void FAsyncPackage2::StartLoading(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240434)

<a id="sym-1240190"></a>

## FAsyncPackage2::InitializeLinkerLoadState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4277 · prototype

```
void FAsyncPackage2::InitializeLinkerLoadState(const FLinkerInstancingContext * InstancingContext)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240429)

<a id="sym-1240191"></a>

## FAsyncPackage2::CreateLinker

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4278 · prototype

```
void FAsyncPackage2::CreateLinker(const FLinkerInstancingContext * InstancingContext)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240430)

<a id="sym-1240192"></a>

## FAsyncPackage2::DetachLinker

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4279 · prototype

```
void FAsyncPackage2::DetachLinker()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240432)

<a id="sym-1240193"></a>

## FAsyncPackage2::ImportPackagesRecursiveInner

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4282 · prototype

```
void FAsyncPackage2::ImportPackagesRecursiveInner(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch,FPackageStore & PackageStore,FAsyncPackageHeaderData & Header)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240426)

<a id="sym-1240194"></a>

## FAsyncPackage2::FAllDependenciesState::UpdateTick

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4361 · function

```
void FAsyncPackage2::FAllDependenciesState::UpdateTick(int32 CurrentTick)
```

AST · строки 4361–4369

```
4363 Если (LastTick != CurrentTick)
4365   Записывает в LastTick значение CurrentTick
4366   Записывает в PreOrderNumber значение -1
4367   Записывает в bAssignedToStronglyConnectedComponent значение false
```

<a id="sym-1240195"></a>

## FAsyncPackage2::FAllDependenciesState::AddToWaitList

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4371 · function

```
void FAsyncPackage2::FAllDependenciesState::AddToWaitList(FAllDependenciesState FAsyncPackage2::* StateMemberPtr,FAsyncPackage2 * WaitListPackage,FAsyncPackage2 * PackageToAdd)
```

AST с фрагментами · строки 4371–4406

```
4373 Вызывает check(WaitListPackage)
4374 Вызывает check(PackageToAdd)
4375 Вызывает check(WaitListPackage != PackageToAdd)
4376 Объявляет — FAllDependenciesState& WaitListPackageState = WaitListPackage->*StateMemberPtr;
4377 Объявляет — FAllDependenciesState& PackageToAddState = PackageToAdd->*StateMemberPtr;
4379 Если (PackageToAddState.WaitingForPackage == WaitListPackage)
4381   Завершает вызов без значения
4383 Если (PackageToAddState.WaitingForPackage)
4385   Вызывает FAllDependenciesState::RemoveFromWaitList(StateMemberPtr, PackageToAddState.WaitingForPackage, PackageToAdd)
4388 Вызывает check(!PackageToAddState.PrevLink)
4389 Вызывает check(!PackageToAddState.NextLink)
4390 Если (WaitListPackageState.PackagesWaitingForThisTail)
4392   Объявляет — FAllDependenciesState& WaitListTailState = WaitListPackageState.PackagesWaitingForThisTail->*StateMemberPtr;
4393   Вызывает check(!WaitListTailState.NextLink)
4394   Записывает в WaitListTailState.NextLink значение PackageToAdd
4395   Записывает в PackageToAddState.PrevLink значение WaitListPackageState.PackagesWaitingForThisTail
4397 Иначе
4399   Вызывает check(!WaitListPackageState.PackagesWaitingForThisHead)
4400   Записывает в WaitListPackageState.PackagesWaitingForThisHead значение PackageToAdd
4403 Записывает в WaitListPackageState.PackagesWaitingForThisTail значение PackageToAdd
4404 Вызывает WaitListPackage->AddRef()
4405 Записывает в PackageToAddState.WaitingForPackage значение WaitListPackage
```

<a id="sym-1240196"></a>

## FAsyncPackage2::FAllDependenciesState::RemoveFromWaitList

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4408 · function

```
void FAsyncPackage2::FAllDependenciesState::RemoveFromWaitList(FAllDependenciesState FAsyncPackage2::* StateMemberPtr,FAsyncPackage2 * WaitListPackage,FAsyncPackage2 * PackageToRemove)
```

AST с фрагментами · строки 4408–4444

```
4410 Вызывает check(WaitListPackage)
4411 Вызывает check(PackageToRemove)
4413 Объявляет — FAllDependenciesState& WaitListPackageState = WaitListPackage->*StateMemberPtr;
4414 Объявляет — FAllDependenciesState& PackageToRemoveState = PackageToRemove->*StateMemberPtr;
4416 Вызывает check(PackageToRemoveState.WaitingForPackage == WaitListPackage)
4417 Если (PackageToRemoveState.PrevLink)
4419   Объявляет — FAllDependenciesState& PrevLinkState = PackageToRemoveState.PrevLink->*StateMemberPtr;
4420   Записывает в PrevLinkState.NextLink значение PackageToRemoveState.NextLink
4422 Иначе
4424   Вызывает check(WaitListPackageState.PackagesWaitingForThisHead == PackageToRemove)
4425   Записывает в WaitListPackageState.PackagesWaitingForThisHead значение PackageToRemoveState.NextLink
4428 Если (PackageToRemoveState.NextLink)
4430   Объявляет — FAllDependenciesState& NextLinkState = PackageToRemoveState.NextLink->*StateMemberPtr;
4431   Записывает в NextLinkState.PrevLink значение PackageToRemoveState.PrevLink
4433 Иначе
4435   Вызывает check(WaitListPackageState.PackagesWaitingForThisTail == PackageToRemove)
4436   Записывает в WaitListPackageState.PackagesWaitingForThisTail значение PackageToRemoveState.PrevLink
4439 Записывает в PackageToRemoveState.PrevLink значение nullptr
4440 Записывает в PackageToRemoveState.NextLink значение nullptr
4441 Объявляет — FAsyncPackage2* WaitingForPackage = PackageToRemoveState.WaitingForPackage;
4442 Записывает в PackageToRemoveState.WaitingForPackage значение nullptr
4443 Вызывает WaitingForPackage->Release()
```

<a id="sym-1240197"></a>

## FAsyncPackage2::UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4465 · prototype

```
FAsyncPackage2::UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR(ConstructedObjectsAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1948)

Комментарий исходника

```
Detects if the constructed objects are improperly accessed by different threads at the same time.
```

<a id="sym-1240198"></a>

## FAsyncPackage2::GetAsyncLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4479 · function

```
FAsyncLoadingThread2 & FAsyncPackage2::GetAsyncLoadingThread()
```

Границы Ctags · строки 4479–4482

```
4481 Возвращает AsyncLoadingThread
```

<a id="sym-1240199"></a>

## FAsyncPackage2::GetGraphAllocator

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4484 · function

```
FAsyncLoadEventGraphAllocator & FAsyncPackage2::GetGraphAllocator()
```

Границы Ctags · строки 4484–4487

```
4486 Возвращает GraphAllocator
```

<a id="sym-1240200"></a>

## FAsyncPackage2::GetCurrentlyExecutingPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4489 · prototype

```
FAsyncPackage2 * FAsyncPackage2::GetCurrentlyExecutingPackage(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * PackageToFilter=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240487)

<a id="sym-1240201"></a>

## FAsyncPackage2::Event_CreateExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4491 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_CreateExports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240445)

<a id="sym-1240202"></a>

## FAsyncPackage2::Event_ResolveImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4492 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ResolveImports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240450)

<a id="sym-1240203"></a>

## FAsyncPackage2::Event_PreloadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4493 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_PreloadExports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240451)

<a id="sym-1240204"></a>

## FAsyncPackage2::Event_ProcessPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4494 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ProcessPackageSummary(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240452)

<a id="sym-1240205"></a>

## FAsyncPackage2::Event_ProcessDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4495 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ProcessDependencies(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240453)

<a id="sym-1240206"></a>

## FAsyncPackage2::Event_DependenciesReady

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4496 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_DependenciesReady(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240454)

<a id="sym-1240207"></a>

## FAsyncPackage2::Event_ExportsDone

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4497 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ExportsDone(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240490)

<a id="sym-1240208"></a>

## FAsyncPackage2::Event_PostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4498 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_PostLoad(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240500)

<a id="sym-1240209"></a>

## FAsyncPackage2::Event_DeferredPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4499 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_DeferredPostLoad(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240501)

<a id="sym-1240210"></a>

## FAsyncPackage2::CanRunNodeAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4501 · prototype

```
bool FAsyncPackage2::CanRunNodeAsync(const FAsyncLoadEventSpec * Spec) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240480)

<a id="sym-1240211"></a>

## FAsyncPackage2::EventDrivenCreateExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4503 · prototype

```
void FAsyncPackage2::EventDrivenCreateExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240483)

<a id="sym-1240212"></a>

## FAsyncPackage2::EventDrivenSerializeExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4504 · prototype

```
void FAsyncPackage2::EventDrivenSerializeExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240484)

<a id="sym-1240213"></a>

## FAsyncPackage2::EventDrivenCreateCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4506 · prototype

```
void FAsyncPackage2::EventDrivenCreateCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240485)

<a id="sym-1240214"></a>

## FAsyncPackage2::EventDrivenSerializeCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4507 · prototype

```
void FAsyncPackage2::EventDrivenSerializeCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240486)

<a id="sym-1240215"></a>

## FAsyncPackage2::EventDrivenIndexToObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4509 · prototype

```
UObject * FAsyncPackage2::EventDrivenIndexToObject(const FAsyncPackageHeaderData & Header,FPackageObjectIndex Index,bool bCheckSerialized)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240460)

<a id="sym-1240216"></a>

## FAsyncPackage2::CastEventDrivenIndexToObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4511 · function

```
T * FAsyncPackage2::CastEventDrivenIndexToObject(const FAsyncPackageHeaderData & Header,FPackageObjectIndex Index,bool bCheckSerialized)
```

AST · строки 4511–4519

```
4513 Объявляет — UObject* Result = EventDrivenIndexToObject(Header, Index, bCheckSerialized);
4514 Если (!Result)
4516   Возвращает nullptr
4518 Возвращает CastChecked<T>(Result)
```

<a id="sym-1240217"></a>

## FAsyncPackage2::GetPackageNode

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4521 · prototype

```
FEventLoadNode2 & FAsyncPackage2::GetPackageNode(EEventLoadNode2 Phase)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240502)

<a id="sym-1240218"></a>

## FAsyncPackage2::CallProgressCallbacks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4525 · prototype

```
void FAsyncPackage2::CallProgressCallbacks()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240455)

<a id="sym-1240219"></a>

## FAsyncPackage2::InitializeExportArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4527 · prototype

```
void FAsyncPackage2::InitializeExportArchive(FExportArchive & Ar,bool bIsOptionalSegment)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240456)

<a id="sym-1240220"></a>

## FAsyncPackage2::CreatePackageNodes

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4528 · prototype

```
void FAsyncPackage2::CreatePackageNodes(const FAsyncLoadEventSpec * EventSpecs)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240541)

<a id="sym-1240221"></a>

## FAsyncPackage2::SetupScriptDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4529 · prototype

```
void FAsyncPackage2::SetupScriptDependencies()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240413)

<a id="sym-1240222"></a>

## FAsyncPackage2::HasDependencyToPackageDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4531 · prototype

```
bool FAsyncPackage2::HasDependencyToPackageDebug(FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240491)

<a id="sym-1240223"></a>

## FAsyncPackage2::CheckThatAllDependenciesHaveReachedStateDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4532 · prototype

```
void FAsyncPackage2::CheckThatAllDependenciesHaveReachedStateDebug(FAsyncLoadingThreadState2 & ThreadState,EAsyncPackageLoadingState2 PackageState,EAsyncPackageLoadingState2 PackageStateForCircularDependencies)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240492)

<a id="sym-1240224"></a>

## FAsyncPackage2::FUpdateDependenciesStateRecursiveContext::FUpdateDependenciesStateRecursiveContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4536 · function

```
FAsyncPackage2::FUpdateDependenciesStateRecursiveContext::FUpdateDependenciesStateRecursiveContext(FAllDependenciesState FAsyncPackage2::* InStateMemberPtr,EAsyncPackageLoadingState2 InWaitForPackageState,uint32 InCurrentTick,TFunctionRef<void (FAsyncPackage2 *)> InOnStateReached)
```

AST · строки 4536–4543

```
4537 Инициализирует — : StateMemberPtr(InStateMemberPtr) , WaitForPackageState(InWaitForPackageState) , OnStateReached(InOnStateReached) , CurrentTick(InCurrentTick)
4541 Пустое тело функции.
```

<a id="sym-1240225"></a>

## FAsyncPackage2::UpdateDependenciesStateRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4553 · prototype

```
FAsyncPackage2 * FAsyncPackage2::UpdateDependenciesStateRecursive(FAsyncLoadingThreadState2 & ThreadState,FUpdateDependenciesStateRecursiveContext & Context)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240493)

<a id="sym-1240226"></a>

## FAsyncPackage2::WaitForAllDependenciesToReachState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4554 · prototype

```
void FAsyncPackage2::WaitForAllDependenciesToReachState(FAsyncLoadingThreadState2 & ThreadState,FAllDependenciesState FAsyncPackage2::* StateMemberPtr,EAsyncPackageLoadingState2 WaitForPackageState,uint32 & CurrentTickVariable,TFunctionRef<void (FAsyncPackage2 *)> OnStateReached)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240495)

<a id="sym-1240227"></a>

## FAsyncPackage2::ConditionalBeginProcessPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4555 · prototype

```
void FAsyncPackage2::ConditionalBeginProcessPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240496)

<a id="sym-1240228"></a>

## FAsyncPackage2::ConditionalFinishLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4556 · prototype

```
void FAsyncPackage2::ConditionalFinishLoading(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240498)

<a id="sym-1240229"></a>

## FAsyncPackage2::ConditionalBeginPostLoadPhase

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4557 · prototype

```
void FAsyncPackage2::ConditionalBeginPostLoadPhase(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240448)

<a id="sym-1240230"></a>

## FAsyncPackage2::ConditionalReleasePartialRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4558 · prototype

```
void FAsyncPackage2::ConditionalReleasePartialRequests(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240488)

<a id="sym-1240231"></a>

## FAsyncPackage2::ConditionalBeginPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4559 · prototype

```
void FAsyncPackage2::ConditionalBeginPostLoad(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240380)

<a id="sym-1240232"></a>

## FAsyncPackage2::ConditionalBeginDeferredPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4560 · prototype

```
void FAsyncPackage2::ConditionalBeginDeferredPostLoad(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240381)

<a id="sym-1240233"></a>

## FAsyncPackage2::ProcessLinkerLoadPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4561 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::ProcessLinkerLoadPackageSummary(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240439)

<a id="sym-1240234"></a>

## FAsyncPackage2::CreateLinkerLoadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4562 · prototype

```
bool FAsyncPackage2::CreateLinkerLoadExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240442)

<a id="sym-1240235"></a>

## FAsyncPackage2::CreateRuntimeExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4563 · prototype

```
bool FAsyncPackage2::CreateRuntimeExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240458)

<a id="sym-1240236"></a>

## FAsyncPackage2::ConditionalBeginResolveImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4564 · prototype

```
void FAsyncPackage2::ConditionalBeginResolveImports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240446)

<a id="sym-1240237"></a>

## FAsyncPackage2::ResolveLinkerLoadImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4565 · prototype

```
bool FAsyncPackage2::ResolveLinkerLoadImports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240441)

<a id="sym-1240238"></a>

## FAsyncPackage2::ResolveRuntimeImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4566 · prototype

```
bool FAsyncPackage2::ResolveRuntimeImports(FAsyncLoadingThreadState2 & ThreadState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1240239"></a>

## FAsyncPackage2::PreloadLinkerLoadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4567 · prototype

```
bool FAsyncPackage2::PreloadLinkerLoadExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240440)

<a id="sym-1240240"></a>

## FAsyncPackage2::PreloadRuntimeExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4568 · prototype

```
bool FAsyncPackage2::PreloadRuntimeExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240459)

<a id="sym-1240241"></a>

## FAsyncPackage2::ExecutePostLoadLinkerLoadPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4569 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::ExecutePostLoadLinkerLoadPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240443)

<a id="sym-1240242"></a>

## FAsyncPackage2::ExecuteDeferredPostLoadLinkerLoadPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4570 · prototype

```
EEventLoadNodeExecutionResult FAsyncPackage2::ExecuteDeferredPostLoadLinkerLoadPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240444)

<a id="sym-1240243"></a>

## FAsyncPackage2::ProcessExportDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4572 · prototype

```
void FAsyncPackage2::ProcessExportDependencies(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportBundleEntry::EExportCommandType CommandType)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240461)

<a id="sym-1240244"></a>

## FAsyncPackage2::GetPublicExportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4573 · prototype

```
int32 FAsyncPackage2::GetPublicExportIndex(uint64 ExportHash,FAsyncPackageHeaderData * & OutHeader)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240462)

<a id="sym-1240245"></a>

## FAsyncPackage2::GetNameFromPackageObjectIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4574 · prototype

```
FString FAsyncPackage2::GetNameFromPackageObjectIndex(const FAsyncPackageHeaderData & Header,FPackageObjectIndex Index)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240472)

<a id="sym-1240246"></a>

## FAsyncPackage2::ConditionalCreateExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4575 · prototype

```
void FAsyncPackage2::ConditionalCreateExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240463)

<a id="sym-1240247"></a>

## FAsyncPackage2::ConditionalSerializeExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4576 · prototype

```
void FAsyncPackage2::ConditionalSerializeExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240464)

<a id="sym-1240248"></a>

## FAsyncPackage2::ConditionalCreateImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4577 · prototype

```
void FAsyncPackage2::ConditionalCreateImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240465)

<a id="sym-1240249"></a>

## FAsyncPackage2::ConditionalSerializeImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4578 · prototype

```
void FAsyncPackage2::ConditionalSerializeImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240466)

<a id="sym-1240250"></a>

## FAsyncPackage2::GetPublicCellExportIndexAsLocalIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4579 · prototype

```
int32 FAsyncPackage2::GetPublicCellExportIndexAsLocalIndex(uint64 CellExportHash,FAsyncPackageHeaderData * & OutHeader)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240467)

<a id="sym-1240251"></a>

## FAsyncPackage2::ConditionalCreateCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4580 · prototype

```
void FAsyncPackage2::ConditionalCreateCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240468)

<a id="sym-1240252"></a>

## FAsyncPackage2::ConditionalSerializeCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4581 · prototype

```
void FAsyncPackage2::ConditionalSerializeCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240469)

<a id="sym-1240253"></a>

## FAsyncPackage2::ConditionalCreateCellImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4582 · prototype

```
void FAsyncPackage2::ConditionalCreateCellImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240470)

<a id="sym-1240254"></a>

## FAsyncPackage2::ConditionalSerializeCellImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4583 · prototype

```
void FAsyncPackage2::ConditionalSerializeCellImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240471)

<a id="sym-1240255"></a>

## FAsyncPackage2::BeginAsyncLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4590 · prototype

```
void FAsyncPackage2::BeginAsyncLoad()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240549)

Комментарий исходника

```
Begin async loading process. Simulates parts of BeginLoad.

Objects created during BeginAsyncLoad and EndAsyncLoad will have EInternalObjectFlags::AsyncLoading set
```

<a id="sym-1240256"></a>

## FAsyncPackage2::EndAsyncLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4594 · prototype

```
void FAsyncPackage2::EndAsyncLoad()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240550)

Комментарий исходника

```
End async loading process. Simulates parts of EndLoad().
```

<a id="sym-1240257"></a>

## FAsyncPackage2::CreateUPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4600 · prototype

```
void FAsyncPackage2::CreateUPackage()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240551)

Комментарий исходника

```
Create UPackage

@return true
```

<a id="sym-1240258"></a>

## FAsyncPackage2::FinishUPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4607 · prototype

```
void FAsyncPackage2::FinishUPackage()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240555)

Комментарий исходника

```
Finish up UPackage

@return true
```

<a id="sym-1240259"></a>

## FAsyncPackage2::ProcessExternalReads

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4615 · prototype

```
EAsyncPackageState::Type FAsyncPackage2::ProcessExternalReads(FAsyncLoadingThreadState2 & ThreadState,EExternalReadAction Action)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240552)

<a id="sym-1240260"></a>

## FAsyncPackage2::DumpStateImpl

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4618 · prototype

```
void FAsyncPackage2::DumpStateImpl(TSet<FAsyncPackage2 * > & Set,int32 Indent=0,TMultiMap<FEventLoadNode2 *,FEventLoadNode2 * > * MappedNodes=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240576)

<a id="sym-1240261"></a>

## FAsyncPackage2::DumpState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4622 · prototype

```
void FAsyncPackage2::DumpState()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240575)

<a id="sym-1240262"></a>

## FAsyncPackage2::GetSerializeContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4626 · prototype

```
FUObjectSerializeContext * FAsyncPackage2::GetSerializeContext()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240412)

Комментарий исходника

```
Serialization context for this package
```

<a id="sym-1240263"></a>

## FAsyncLoadingSyncLoadContext::FAsyncLoadingSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4632 · function

```
FAsyncLoadingSyncLoadContext::FAsyncLoadingSyncLoadContext(TConstArrayView<int32> InRequestIDs,FAsyncPackage2 * CurrentlyExecutingPackage)
```

AST · строки 4632–4647

```
4633 Инициализирует — : RequestIDs(InRequestIDs)
4636 Если (CurrentlyExecutingPackage && CurrentlyExecutingPackage->TryAddRef())
4638   Записывает в RequestingPackage значение CurrentlyExecutingPackage
4641 Вызывает RequestedPackages.AddZeroed(RequestIDs.Num())
4642 Записывает в ContextId значение NextContextId++
4643 Если (NextContextId == 0)
4645   Записывает в NextContextId значение 1
```

<a id="sym-1240264"></a>

## FAsyncLoadingSyncLoadContext::~FAsyncLoadingSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4649 · function

```
FAsyncLoadingSyncLoadContext::~FAsyncLoadingSyncLoadContext()
```

AST · строки 4649–4663

```
4651 Если (RequestingPackage)
4653   Вызывает RequestingPackage->Release()
4656 Перебор — for (FAsyncPackage2* RequestedPackage : RequestedPackages)
4658   Если (RequestedPackage)
4660     Вызывает RequestedPackage->Release()
```

<a id="sym-1240265"></a>

## FAsyncLoadingSyncLoadContext::AddRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4665 · function

```
void FAsyncLoadingSyncLoadContext::AddRef()
```

AST · строки 4665–4668

```
4667 Операция — ++RefCount
```

<a id="sym-1240266"></a>

## FAsyncLoadingSyncLoadContext::ReleaseRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4670 · function

```
void FAsyncLoadingSyncLoadContext::ReleaseRef()
```

AST · строки 4670–4678

```
4672 Объявляет — int32 NewRefCount = --RefCount;
4673 Вызывает check(NewRefCount >= 0)
4674 Если (NewRefCount == 0)
4676   Операция — delete this
```

<a id="sym-1240267"></a>

## FAsyncLoadingSyncLoadContext::GetRequestingPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4680 · function

```
FAsyncPackage2 * FAsyncLoadingSyncLoadContext::GetRequestingPackage()
```

AST · строки 4680–4683

```
4682 Возвращает RequestingPackage
```

<a id="sym-1240268"></a>

## FAsyncLoadingSyncLoadContext::GetRequestedPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4685 · function

```
TArray<FAsyncPackage2 *,TInlineAllocator<4>> & FAsyncLoadingSyncLoadContext::GetRequestedPackages()
```

Границы Ctags · строки 4685–4688

```
4687 Возвращает RequestedPackages
```

<a id="sym-1240269"></a>

## FAsyncLoadingSyncLoadContext::GetRequestedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4690 · function

```
FAsyncPackage2 * FAsyncLoadingSyncLoadContext::GetRequestedPackage(int32 Index)
```

Возвращает результат индексирования RequestedPackages значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RequestedPackages.

AST · строки 4690–4693

```
4692 Возвращает RequestedPackages[Index]
```

<a id="sym-1240270"></a>

## FAsyncLoadingSyncLoadContext::SetRequestedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4695 · function

```
void FAsyncLoadingSyncLoadContext::SetRequestedPackage(int32 Index,FAsyncPackage2 * RequestedPackage)
```

AST · строки 4695–4704

```
4697 Вызывает check(RequestedPackage)
4700 Если (RequestedPackage->TryAddRef())
4702   Записывает в RequestedPackages[Index] значение RequestedPackage
```

<a id="sym-1240271"></a>

## FAsyncLoadingSyncLoadContext::IsRequestedPackageValid

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4706 · function

```
bool FAsyncLoadingSyncLoadContext::IsRequestedPackageValid(int32 Index) const
```

AST · строки 4706–4709

```
4708 Возвращает RequestedPackages[Index] != nullptr
```

<a id="sym-1240272"></a>

## FAsyncLoadingSyncLoadContext::FindRequestedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4711 · function

```
int32 FAsyncLoadingSyncLoadContext::FindRequestedPackage(FAsyncPackage2 * Package)
```

Возвращает результат RequestedPackages.Find с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4711–4714

```
4713 Возвращает RequestedPackages.Find(Package)
```

<a id="sym-1240273"></a>

## FAsyncLoadingThread2::FAsyncLoadingThread2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4737 · prototype

```
FAsyncLoadingThread2::FAsyncLoadingThread2(FIoDispatcher & IoDispatcher)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240510)

<a id="sym-1240274"></a>

## FAsyncLoadingThread2::~FAsyncLoadingThread2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4738 · prototype

```
FAsyncLoadingThread2::~FAsyncLoadingThread2()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240511)

<a id="sym-1240275"></a>

## FAsyncLoadingThread2::GetLoaderType

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4740 · function

```
ELoaderType FAsyncLoadingThread2::GetLoaderType() const
```

AST · строки 4740–4743

```
4742 Возвращает ELoaderType::ZenLoader
```

<a id="sym-1240276"></a>

## FAsyncLoadingThread2::FCompletedPackageRequest::FromUnreslovedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4796 · function

```
FCompletedPackageRequest FAsyncLoadingThread2::FCompletedPackageRequest::FromUnreslovedPackage(const FAsyncPackageDesc2 & Desc,EAsyncLoadingResult::Type Result,TUniquePtr<FLoadPackageAsyncDelegate> && CompletionCallback)
```

AST · строки 4796–4809

```
4801 Объявляет — FCompletedPackageRequest Res = { .PackageName = Desc.UPackageName, .Result = Result };
4806 Вызывает Res.CompletionCallbacks.Add(MoveTemp(CompletionCallback))
4807 Вызывает Res.RequestIDs.Add(Desc.RequestID)
4808 Возвращает Res
```

<a id="sym-1240277"></a>

## FAsyncLoadingThread2::FCompletedPackageRequest::FromLoadedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4811 · function

```
FCompletedPackageRequest FAsyncLoadingThread2::FCompletedPackageRequest::FromLoadedPackage(FAsyncPackage2 * Package)
```

AST · строки 4811–4827

```
4814 Объявляет — FCompletedPackageRequest Request { .PackageName = Package->Desc.UPackageName, .Result = Package->GetLoadStatus(), .UPackage = Package->LinkerRoot, .AsyncPackage = Package, .RequestIDs = Package->RequestIDs, // must be a copy as this array is accessed after the package marked as completed .CompletionCallbacks = MoveTemp(Package->CompletionCallbacks), .ProgressCallbacksHead = Package->ProgressCallbacksHead.exchange(nullptr, std::memory_order_acquire), .ImportRequestIDs = MoveTemp(Package->ImportRequestIDs) };
4826 Возвращает Request
```

<a id="sym-1240278"></a>

## FAsyncLoadingThread2::FCompletedPackageRequest::CallCompletionCallbacks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4829 · function

```
void FAsyncLoadingThread2::FCompletedPackageRequest::CallCompletionCallbacks()
```

AST · строки 4829–4874

```
4831 Вызывает checkSlow(IsInGameThread())
4833 Ветка препроцессора — #if WITH_EDITOR
4834   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(AsyncPackage ? AsyncPackage->Desc.PIEInstanceID : INDEX_NONE);
4837 Если (CompletionCallbacks.Num() != 0)
4839   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PackageCompletionCallbacks)
4840   Перебор — for (TUniquePtr<FLoadPackageAsyncDelegate>& CompletionCallback : CompletionCallbacks)
4842     Вызывает CompletionCallback->ExecuteIfBound(PackageName, UPackage, Result)
4844   Вызывает CompletionCallbacks.Empty()
4847 Если (ProgressCallbacksHead)
4849   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PackageProgressCallbacks_Completion)
4851   Объявляет — FProgressCallbackEntry* Entry = ProgressCallbacksHead;
4852   Цикл с условием — while (Entry)
4854     Если (Result == EAsyncLoadingResult::Succeeded)
4856       Вызывает CallProgressCallback(*Entry, PackageName, UPackage, EAsyncLoadingProgress::FullyLoaded)
4858     Иначе
4860       Объявляет — FLoadPackageAsyncProgressParams Params { .PackageName = PackageName, .LoadedPackage = UPackage, .ProgressType = EAsyncLoadingProgress::Failed };
4866       Вызывает Entry->Delegate->Invoke(Params)
4869     Объявляет — FProgressCallbackEntry* Next = Entry->Next;
4870     Операция — delete Entry
4871     Записывает в Entry значение Next
```

<a id="sym-1240279"></a>

## FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::SetWakeEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4907 · function

```
void FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::SetWakeEvent(UE::FManualResetEvent * InWakeEvent)
```

Выполняет присваивание WakeEvent из InWakeEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4907–4907

```
4907 Записывает в WakeEvent значение InWakeEvent
```

<a id="sym-1240280"></a>

## FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator ++

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4908 · function

```
int32 FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator ++()
```

AST · строки 4908–4908

```
4908 Возвращает ++PackagesWithRemainingWorkCounter
```

<a id="sym-1240281"></a>

## FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator ++

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4909 · function

```
int32 FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator ++(int)
```

AST · строки 4909–4909

```
4909 Возвращает PackagesWithRemainingWorkCounter++
```

<a id="sym-1240282"></a>

## FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator int32

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4910 · function

```
FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator int32() const
```

Границы Ctags · строки 4910–4910

```
4910 Возвращает PackagesWithRemainingWorkCounter
```

<a id="sym-1240283"></a>

## FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator --

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4913 · function

```
int32 FAsyncLoadingThread2::FPackagesWithRemainingWorkCounter::operator --()
```

AST · строки 4913–4924

```
4915 Объявляет — int32 newValue = --PackagesWithRemainingWorkCounter;
4916 Если (newValue == 0)
4918   Если (WakeEvent)
4920     Вызывает WakeEvent->Notify()
4923 Возвращает newValue
```

<a id="sym-1240284"></a>

## FAsyncLoadingThread2::Init

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4969 · prototype

```
bool FAsyncLoadingThread2::Init()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240514)

Комментарий исходника

```
~ Begin FRunnable Interface.
```

<a id="sym-1240285"></a>

## FAsyncLoadingThread2::Run

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4970 · prototype

```
uint32 FAsyncLoadingThread2::Run()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240515)

<a id="sym-1240286"></a>

## FAsyncLoadingThread2::Stop

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4971 · prototype

```
void FAsyncLoadingThread2::Stop()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240517)

<a id="sym-1240287"></a>

## FAsyncLoadingThread2::StartThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4975 · prototype

```
void FAsyncLoadingThread2::StartThread()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240513)

Комментарий исходника

```
Start the async loading thread
```

<a id="sym-1240288"></a>

## FAsyncLoadingThread2::IsMultithreaded

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4985 · function

```
bool FAsyncLoadingThread2::IsMultithreaded()
```

Возвращает результат bThreadStarted.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4985–4988

```
4987 Возвращает bThreadStarted.load(std::memory_order_acquire)
```

<a id="sym-1240289"></a>

## FAsyncLoadingThread2::EnterAsyncLoadingTick

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4991 · function

```
void FAsyncLoadingThread2::EnterAsyncLoadingTick()
```

AST · строки 4991–4994

```
4993 Операция — AsyncLoadingTickCounter++
```

<a id="sym-1240290"></a>

## FAsyncLoadingThread2::LeaveAsyncLoadingTick

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 4996 · function

```
void FAsyncLoadingThread2::LeaveAsyncLoadingTick()
```

AST · строки 4996–5000

```
4998 Операция — AsyncLoadingTickCounter--
4999 Вызывает check(AsyncLoadingTickCounter >= 0)
```

<a id="sym-1240291"></a>

## FAsyncLoadingThread2::GetIsInAsyncLoadingTick

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5003 · function

```
bool FAsyncLoadingThread2::GetIsInAsyncLoadingTick() const
```

AST · строки 5003–5006

```
5005 Возвращает !!AsyncLoadingTickCounter
```

<a id="sym-1240292"></a>

## FAsyncLoadingThread2::IsAsyncLoadingPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5009 · function

```
bool FAsyncLoadingThread2::IsAsyncLoadingPackages()
```

Результат определяет оператор != для левого операнда PackagesWithRemainingWorkCounter и правого операнда 0.

AST · строки 5009–5012

```
5011 Возвращает PackagesWithRemainingWorkCounter != 0
```

<a id="sym-1240293"></a>

## FAsyncLoadingThread2::IsInAsyncLoadThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5015 · function

```
bool FAsyncLoadingThread2::IsInAsyncLoadThread()
```

AST · строки 5015–5034

```
5017 Если (IsMultithreaded())
5022   Объявляет — uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
5023   Если (CurrentThreadId == AsyncLoadingThreadID || (IsInGameThread() && GetIsInAsyncLoadingTick()))
5026     Возвращает true
5028   Возвращает false
5030 Иначе
5032   Возвращает IsInGameThread() && GetIsInAsyncLoadingTick()
```

<a id="sym-1240294"></a>

## FAsyncLoadingThread2::IsAsyncLoadingSuspended

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5037 · function

```
bool FAsyncLoadingThread2::IsAsyncLoadingSuspended()
```

AST · строки 5037–5040

```
5039 Возвращает SuspendRequestedCount.load(std::memory_order_relaxed) > 0
```

<a id="sym-1240295"></a>

## FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5042 · prototype

```
void FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading(UObject * Object,bool bSubObjectThatAlreadyExists)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240531)

<a id="sym-1240296"></a>

## FAsyncLoadingThread2::NotifyUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5044 · prototype

```
void FAsyncLoadingThread2::NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240529)

<a id="sym-1240297"></a>

## FAsyncLoadingThread2::NotifyRegistrationEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5046 · prototype

```
void FAsyncLoadingThread2::NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * InRegister,bool InbDynamic,UObject * FinishedObject)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240534)

<a id="sym-1240298"></a>

## FAsyncLoadingThread2::NotifyScriptVersePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5048 · prototype

```
void FAsyncLoadingThread2::NotifyScriptVersePackage(Verse::VPackage * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240535)

<a id="sym-1240299"></a>

## FAsyncLoadingThread2::NotifyCompiledVersePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5050 · prototype

```
void FAsyncLoadingThread2::NotifyCompiledVersePackage(Verse::VPackage * VersePackage,UPackage * Package,TArrayView<UObject * > Exports)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240536)

<a id="sym-1240300"></a>

## FAsyncLoadingThread2::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5052 · prototype

```
void FAsyncLoadingThread2::NotifyRegistrationComplete()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240537)

<a id="sym-1240301"></a>

## FAsyncLoadingThread2::GetAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5056 · function

```
FAsyncPackage2 * FAsyncLoadingThread2::GetAsyncPackage(const FPackageId & PackageId)
```

Возвращает результат AsyncPackageLookup.FindRef с аргументами PackageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5056–5059

```
5058 Возвращает AsyncPackageLookup.FindRef(PackageId)
```

<a id="sym-1240302"></a>

## FAsyncLoadingThread2::UpdatePackagePriority

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5061 · prototype

```
void FAsyncLoadingThread2::UpdatePackagePriority(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240378)

<a id="sym-1240303"></a>

## FAsyncLoadingThread2::UpdatePackagePriorityRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5062 · prototype

```
void FAsyncLoadingThread2::UpdatePackagePriorityRecursive(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240379)

<a id="sym-1240304"></a>

## FAsyncLoadingThread2::FindOrInsertPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5064 · prototype

```
FAsyncPackage2 * FAsyncLoadingThread2::FindOrInsertPackage(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackageDesc2 & InDesc,bool & bInserted,FAsyncPackage2 * ImportedByPackage,TUniquePtr<FLoadPackageAsyncDelegate> && PackageLoadedDelegate=TUniquePtr<FLoadPackageAsyncDelegate> (),TSharedPtr<FLoadPackageAsyncProgressDelegate> PackageProgressDelegate=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240382)

<a id="sym-1240305"></a>

## FAsyncLoadingThread2::QueueUnresolvedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5065 · prototype

```
void FAsyncLoadingThread2::QueueUnresolvedPackage(FAsyncLoadingThreadState2 & ThreadState,EPackageStoreEntryStatus PackageStatus,FAsyncPackageDesc2 & PackageDesc,TUniquePtr<FLoadPackageAsyncDelegate> && LoadPackageAsyncDelegate,TSharedPtr<FLoadPackageAsyncProgressDelegate> LoadPackageAsyncProgressDelegate)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240562)

<a id="sym-1240306"></a>

## FAsyncLoadingThread2::ProcessAsyncLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5073 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessAsyncLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240505)

Комментарий исходника

```
[ASYNC* THREAD] Loads all packages

@param OutPackagesProcessed Number of packages processed in this call.
@return The current state of async loading
```

<a id="sym-1240307"></a>

## FAsyncLoadingThread2::TickAsyncLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5084 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::TickAsyncLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit,TConstArrayView<int32> FlushRequestIDs,bool & bDidSomething)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240509)

Комментарий исходника

```
[GAME THREAD] Ticks game thread side of async loading.

@param bUseTimeLimit True if time limit should be used [time-slicing].
@param bUseFullTimeLimit True if full time limit should be used [time-slicing].
@param TimeLimit Maximum amount of time that can be spent in this call [time-slicing].
@param FlushTree Package dependency tree to be flushed
@return The current state of async loading
```

<a id="sym-1240308"></a>

## FAsyncLoadingThread2::TickAsyncThreadFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5094 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::TickAsyncThreadFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240516)

Комментарий исходника

```
[ASYNC THREAD] Main thread loop

@param bUseTimeLimit True if time limit should be used [time-slicing].
@param bUseFullTimeLimit True if full time limit should be used [time-slicing].
@param TimeLimit Maximum amount of time that can be spent in this call [time-slicing].
@param FlushTree Package dependency tree to be flushed
```

<a id="sym-1240309"></a>

## FAsyncLoadingThread2::InitializeLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5097 · prototype

```
void FAsyncLoadingThread2::InitializeLoading()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240376)

Комментарий исходника

```
Initializes async loading thread
```

<a id="sym-1240310"></a>

## FAsyncLoadingThread2::ShutdownLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5099 · prototype

```
void FAsyncLoadingThread2::ShutdownLoading()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240512)

<a id="sym-1240311"></a>

## FAsyncLoadingThread2::ShouldAlwaysLoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5101 · function

```
bool FAsyncLoadingThread2::ShouldAlwaysLoadPackageAsync(const FPackagePath & PackagePath)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5101–5104

```
5103 Возвращает true
```

<a id="sym-1240312"></a>

## FAsyncLoadingThread2::LoadPackageInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5106 · prototype

```
int32 FAsyncLoadingThread2::LoadPackageInternal(const FPackagePath & InPackagePath,FName InCustomName,TUniquePtr<FLoadPackageAsyncDelegate> && InCompletionDelegate,TSharedPtr<FLoadPackageAsyncProgressDelegate> InProgressDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InInstancingContext,uint32 InLoadFlags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 12695](symbols-1241.md#sym-1240560) · [строка 12705](symbols-1241.md#sym-1240561)

<a id="sym-1240313"></a>

## FAsyncLoadingThread2::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5108 · prototype

```
int32 FAsyncLoadingThread2::LoadPackage(const FPackagePath & InPackagePath,FName InCustomName,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InstancingContext=nullptr,uint32 InLoadFlags=LOAD_None)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240561)

<a id="sym-1240314"></a>

## FAsyncLoadingThread2::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5118 · prototype

```
int32 FAsyncLoadingThread2::LoadPackage(const FPackagePath & InPackagePath,FLoadPackageAsyncOptionalParams Params)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240560)

<a id="sym-1240315"></a>

## FAsyncLoadingThread2::ProcessLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5122 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240563)

<a id="sym-1240316"></a>

## FAsyncLoadingThread2::ProcessLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5124 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoading(bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

AST · строки 5124–5128

```
5126 Объявляет — FAsyncLoadingThreadState2& ThreadState = *FAsyncLoadingThreadState2::Get();
5127 Возвращает ProcessLoadingFromGameThread(ThreadState, bUseTimeLimit, bUseFullTimeLimit, TimeLimit)
```

<a id="sym-1240317"></a>

## FAsyncLoadingThread2::ProcessLoadingUntilCompleteFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5130 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadingUntilCompleteFromGameThread(FAsyncLoadingThreadState2 & ThreadState,TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240569)

<a id="sym-1240318"></a>

## FAsyncLoadingThread2::ProcessLoadingUntilComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5132 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadingUntilComplete(TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

AST · строки 5132–5136

```
5134 Объявляет — FAsyncLoadingThreadState2& ThreadState = *FAsyncLoadingThreadState2::Get();
5135 Возвращает ProcessLoadingUntilCompleteFromGameThread(ThreadState, CompletionPredicate, TimeLimit)
```

<a id="sym-1240319"></a>

## FAsyncLoadingThread2::CancelLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5138 · prototype

```
void FAsyncLoadingThread2::CancelLoading()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240518)

<a id="sym-1240320"></a>

## FAsyncLoadingThread2::SuspendLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5140 · prototype

```
void FAsyncLoadingThread2::SuspendLoading()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240519)

<a id="sym-1240321"></a>

## FAsyncLoadingThread2::ResumeLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5142 · prototype

```
void FAsyncLoadingThread2::ResumeLoading()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240520)

<a id="sym-1240322"></a>

## FAsyncLoadingThread2::FlushLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5144 · prototype

```
void FAsyncLoadingThread2::FlushLoading(TConstArrayView<int32> RequestIds)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240567)

<a id="sym-1240323"></a>

## FAsyncLoadingThread2::FlushLoadingFromLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5146 · prototype

```
void FAsyncLoadingThread2::FlushLoadingFromLoadingThread(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> RequestIds)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240566)

<a id="sym-1240324"></a>

## FAsyncLoadingThread2::FlushLoadingFromParallelLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5147 · prototype

```
void FAsyncLoadingThread2::FlushLoadingFromParallelLoadingThread(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> RequestIds)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240565)

<a id="sym-1240325"></a>

## FAsyncLoadingThread2::WarnAboutPotentialSyncLoadStall

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5148 · prototype

```
void FAsyncLoadingThread2::WarnAboutPotentialSyncLoadStall(FAsyncLoadingSyncLoadContext * SyncLoadContext)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240564)

<a id="sym-1240326"></a>

## FAsyncLoadingThread2::GetNumQueuedPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5150 · function

```
int32 FAsyncLoadingThread2::GetNumQueuedPackages()
```

AST · строки 5150–5153

```
5152 Возвращает QueuedPackagesCounter
```

<a id="sym-1240327"></a>

## FAsyncLoadingThread2::GetNumAsyncPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5155 · function

```
int32 FAsyncLoadingThread2::GetNumAsyncPackages()
```

AST · строки 5155–5158

```
5157 Возвращает LoadingPackagesCounter
```

<a id="sym-1240328"></a>

## FAsyncLoadingThread2::GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5165 · prototype

```
float FAsyncLoadingThread2::GetAsyncLoadPercentage(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240521)

Комментарий исходника

```
[GAME THREAD] Gets the load percentage of the specified package
@param PackageName Name of the package to return async load percentage for
@return Percentage (0-100) of the async package load or -1 of package has not been found
```

<a id="sym-1240329"></a>

## FAsyncLoadingThread2::ContainsRequestID

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5170 · function

```
bool FAsyncLoadingThread2::ContainsRequestID(int32 RequestID)
```

AST · строки 5170–5174

```
5172 Объявляет — FScopeLock Lock(&PendingRequestsCritical);
5173 Возвращает PendingRequests.Contains(RequestID)
```

<a id="sym-1240330"></a>

## FAsyncLoadingThread2::ContainsAnyPendingRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5179 · function

```
bool FAsyncLoadingThread2::ContainsAnyPendingRequests()
```

AST · строки 5179–5183

```
5181 Объявляет — FScopeLock Lock(&PendingRequestsCritical);
5182 Возвращает !PendingRequests.IsEmpty()
```

<a id="sym-1240331"></a>

## FAsyncLoadingThread2::ContainsAnyRequestID

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5188 · function

```
bool FAsyncLoadingThread2::ContainsAnyRequestID(TConstArrayView<int32> RequestIDs)
```

AST · строки 5188–5192

```
5190 Объявляет — FScopeLock Lock(&PendingRequestsCritical);
5191 Возвращает Algo::AnyOf(RequestIDs, [this](int32 RequestID) { return PendingRequests.Contains(RequestID); })
```

<a id="sym-1240332"></a>

## FAsyncLoadingThread2::ContainsAnyRequestID::__anonf11948721b02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5191 · function

```
FAsyncLoadingThread2::ContainsAnyRequestID::__anonf11948721b02(int32 RequestID)
```

Лямбда AST · строки 5191–5191

```
5191 Захват лямбды — [this]
5191 Возвращает PendingRequests.Contains(RequestID)
```

<a id="sym-1240333"></a>

## FAsyncLoadingThread2::AddPendingRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5197 · function

```
void FAsyncLoadingThread2::AddPendingRequest(int32 RequestID)
```

AST · строки 5197–5201

```
5199 Объявляет — FScopeLock Lock(&PendingRequestsCritical);
5200 Вызывает PendingRequests.Add(RequestID)
```

<a id="sym-1240334"></a>

## FAsyncLoadingThread2::RemovePendingRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5206 · function

```
void FAsyncLoadingThread2::RemovePendingRequests(FAsyncLoadingThreadState2 & ThreadState,const FAsyncPackage2::FRequestIDs & RequestIDs)
```

AST · строки 5206–5235

```
5208 Объявляет — int32 RemovedCount = 0;
5210 Объявляет — FScopeLock Lock(&PendingRequestsCritical);
5211 Перебор — for (int32 ID : RequestIDs)
5213   Обновляет RemovedCount операцией += с PendingRequests.Remove(ID)
5214   Вызывает TRACE_LOADTIME_END_REQUEST(ID)
5216 Если (PendingRequests.IsEmpty())
5218   Вызывает PendingRequests.Empty(DefaultAsyncPackagesReserveCount)
5222 Если (RemovedCount > 0)
5225   Если (ThreadState.bIsAsyncLoadingThread)
5227     Вызывает MainThreadWakeEvent.Notify()
5230   Иначе
5230     Если (IsMultithreaded())
5232       Вызывает AltZenaphore.NotifyOne()
```

<a id="sym-1240335"></a>

## FAsyncLoadingThread2::AddPendingCDOs

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5237 · function

```
void FAsyncLoadingThread2::AddPendingCDOs(FAsyncPackage2 * Package,TArray<UClass *,TInlineAllocator<8>> & Classes)
```

AST · строки 5237–5254

```
5239 Вызывает check(IsInGameThread())
5240 Перебор — for (UClass* Class : Classes)
5246   Если (!PendingCDOsRecursiveStack.Contains(Class))
5248     Объявляет — TArray<FEventLoadNode2*>& Nodes = PendingCDOs.FindOrAdd(Class);
5249     Объявляет — FEventLoadNode2& Node = Package->GetPackageNode(Package_DependenciesReady);
5250     Вызывает Node.AddBarrier()
5251     Вызывает Nodes.Add(&Node)
```

<a id="sym-1240336"></a>

## FAsyncLoadingThread2::TryGetExistingLoadedPackagePath

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5257 · function

```
bool FAsyncLoadingThread2::TryGetExistingLoadedPackagePath(FPackageId InPackageIdToLoad,FName InPackageNameToLoad,EPackageExtension & OutPackageExtension,EPackageLoader & OutPackageLoader,FPackageStoreEntry & OutZenStoreEntry)
```

AST · строки 5257–5281

```
5260 Если (FReadLockedPackageRef PackageRef = GlobalImportStore.FindPackageRef(InPackageIdToLoad))
5266   Если (!PackageRef->HasErrors() && PackageRef->GetPackageLoader() != EPackageLoader::Unknown && (PackageRef->GetPackage() == nullptr || !PackageRef->GetPackage()->HasAnyFlags(RF_NewerVersionExists)))
5269     Записывает в OutPackageLoader значение PackageRef->GetPackageLoader()
5270     Записывает в OutPackageExtension значение PackageRef->GetPackageHeaderExtension()
5272     Если (OutPackageLoader == EPackageLoader::Zen)
5275       Вызывает PackageStore.GetPackageStoreEntry(InPackageIdToLoad, InPackageNameToLoad, OutZenStoreEntry)
5277     Возвращает true
5280 Возвращает false
```

<a id="sym-1240337"></a>

## FAsyncLoadingThread2::TryGetPackageInfoFromPackageStore

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5283 · function

```
EPackageStoreEntryStatus FAsyncLoadingThread2::TryGetPackageInfoFromPackageStore(FPackageId & InOutPackageIdToLoad,FName & InOutPackageNameToLoad,FName & InOutUPackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 5283–5390

```
5285 Объявляет — EPackageStoreEntryStatus PackageStatus = PackageStore.GetPackageStoreEntry(InOutPackageIdToLoad, InOutPackageNameToLoad, OutPackageStoreEntry);
5287 Если (PackageStatus != EPackageStoreEntryStatus::Missing)
5289   Если (PackageStatus == EPackageStoreEntryStatus::Ok && (GFailLoadOnMissingImport || GFailLoadOnNotInstalledImport))
5293     Объявляет — bool bFoundMissing = false;
5294     Объявляет — bool bFoundNotInstalled = false;
5295     Объявляет — const bool bLocalFailLoadOnMissingImport = GFailLoadOnMissingImport;
5296     Объявляет — const bool bLocalFailLoadOnNotInstalledImport = GFailLoadOnNotInstalledImport;
5297     Объявляет — FPackageId UnloadableImportPackageId;
5298     Объявляет — TArray<FPackageId> ImportsToCheck(OutPackageStoreEntry.ImportedPackageIds);
5299     Объявляет — TSet<FPackageId> ImportsSeen(OutPackageStoreEntry.ImportedPackageIds);
5300     Цикл с условием — while (!ImportsToCheck.IsEmpty() && !UnloadableImportPackageId.IsValid())
5302       Объявляет — FPackageId ImportId = ImportsToCheck.Pop();
5303       Если (FReadLockedPackageRef PackageRef = GlobalImportStore.FindPackageRef(ImportId))
5305         Если (!PackageRef->HasErrors())
5307           Переходит к следующей итерации — continue;
5309         Иначе
5309           Если (bLocalFailLoadOnMissingImport && PackageRef->IsMissing())
5311             Обновляет bFoundMissing операцией |= с PackageRef->IsMissing()
5312             Записывает в UnloadableImportPackageId значение ImportId
5313             Выходит из ближайшего цикла или switch — break;
5315           Иначе
5315             Если (bLocalFailLoadOnNotInstalledImport && PackageRef->IsNotInstalled())
5317               Обновляет bFoundNotInstalled операцией |= с PackageRef->IsNotInstalled()
5318               Записывает в UnloadableImportPackageId значение ImportId
5319               Выходит из ближайшего цикла или switch — break;
5323       Объявляет — FPackageStoreEntry ImportEntry;
5324       Объявляет — FName ImportName;
5325       Объявляет — EPackageStoreEntryStatus ImportStatus = PackageStore.GetPackageStoreEntry(ImportId, ImportName, ImportEntry);
5326       Обновляет bFoundMissing операцией |= с bLocalFailLoadOnMissingImport && (ImportStatus == EPackageStoreEntryStatus::Missing)
5327       Обновляет bFoundNotInstalled операцией |= с bLocalFailLoadOnNotInstalledImport && (ImportStatus == EPackageStoreEntryStatus::NotInstalled)
5328       Если (bFoundMissing || bFoundNotInstalled)
5330         Записывает в UnloadableImportPackageId значение ImportId
5331         Выходит из ближайшего цикла или switch — break;
5335       Перебор — for (FPackageId ImportToAdd : ImportEntry.ImportedPackageIds)
5337         Объявляет — bool bIsAlreadyInSet = false;
5338         Вызывает ImportsSeen.Add(ImportToAdd, &bIsAlreadyInSet)
5339         Если (!bIsAlreadyInSet)
5341           Вызывает ImportsToCheck.Add(ImportToAdd)
5346     Если (UnloadableImportPackageId.IsValid())
5348       Вызывает check(bFoundMissing || bFoundNotInstalled)
5352       Если (bFoundMissing)
5354         Вызывает UE_LOGF(LogStreaming, Display, "Package %ls (0x%ls) will not be loaded due to Missing imported package (0x%ls)", *InOutPackageNameToLoad.ToString(), *LexToString(InOutPackageIdToLoad), *LexToString(UnloadableImportPackageId))
5356         Возвращает EPackageStoreEntryStatus::Missing
5358       Иначе
5360         Вызывает UE_LOGF(LogStreaming, Display, "Package %ls (0x%ls) will not be loaded due to the NotInstalled imported package (0x%ls), however it may become available later.", *InOutPackageNameToLoad.ToString(), *LexToString(InOutPackageIdToLoad), *LexToString(UnloadableImportPackageId))
5362         Возвращает EPackageStoreEntryStatus::NotInstalled
5367   Ветка препроцессора — #if WITH_EDITORONLY_DATA
5368     Если (OutPackageStoreEntry.LoaderType == EPackageLoader::LinkerLoad)
5371       Если (InOutUPackageName == InOutPackageNameToLoad)
5373         Записывает в InOutUPackageName значение OutPackageStoreEntry.LinkerLoadCaseCorrectedPackageName
5375       Записывает в InOutPackageNameToLoad значение OutPackageStoreEntry.LinkerLoadCaseCorrectedPackageName
5378   Если (OutPackageStoreEntry.LoaderType == EPackageLoader::LinkerLoad)
5380     Вызывает TRACE_COUNTER_INCREMENT(AsyncLoadingFileSystemLoads)
5382   Иначе
5384     Вызывает TRACE_COUNTER_INCREMENT(AsyncLoadingIoStoreLoads)
5388 Возвращает PackageStatus
```

<a id="sym-1240338"></a>

## FAsyncLoadingThread2::ConditionalProcessCallbacks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5392 · prototype

```
void FAsyncLoadingThread2::ConditionalProcessCallbacks()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240556)

<a id="sym-1240339"></a>

## FAsyncLoadingThread2::ProcessDeferredCleanupPackagesQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5395 · function

```
bool FAsyncLoadingThread2::ProcessDeferredCleanupPackagesQueue(int32 MaxCount=MAX_int32)
```

AST · строки 5395–5421

```
5397 Объявляет — bool bDidSomething = false;
5398 Если (!DeferredCleanupPackages.IsEmpty())
5400   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessDeferredCleanupPackagesQueue)
5401   Объявляет — UE::TUniqueLock ScopeLock(DeferredCleanupPackagesLock);
5403   Объявляет — FAsyncPackage2* Package = nullptr;
5404   Объявляет — int32 Count = 0;
5405   Цикл с условием — while (++Count <= MaxCount && DeferredCleanupPackages.Dequeue(Package))
5407     Если (Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredClearImportedPackages)
5409       Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DeferredDelete
5410       Вызывает Package->ClearImportedPackages()
5412     Иначе
5414       Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredDelete)
5415       Вызывает DeleteAsyncPackage(Package)
5417     Записывает в bDidSomething значение true
5420 Возвращает bDidSomething
```

<a id="sym-1240340"></a>

## FAsyncLoadingThread2::OnGarbageCollectStarted

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5424 · prototype

```
void FAsyncLoadingThread2::OnGarbageCollectStarted()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240527)

<a id="sym-1240341"></a>

## FAsyncLoadingThread2::OnLoadedObjectRenamed

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5427 · prototype

```
void FAsyncLoadingThread2::OnLoadedObjectRenamed(UObject * Obj,UObject * OldOuter,FName OldName)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240538)

<a id="sym-1240342"></a>

## FAsyncLoadingThread2::FlushDeferredLoadedObjectRenameQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5429 · prototype

```
void FAsyncLoadingThread2::FlushDeferredLoadedObjectRenameQueue()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240539)

<a id="sym-1240343"></a>

## FAsyncLoadingThread2::CollectUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5431 · prototype

```
void FAsyncLoadingThread2::CollectUnreachableObjects(TArrayView<FUObjectItem * > UnreachableObjectItems,FUnreachableObjects & OutUnreachableObjects)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240524)

<a id="sym-1240344"></a>

## FAsyncLoadingThread2::RemoveUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5433 · prototype

```
void FAsyncLoadingThread2::RemoveUnreachableObjects(FUnreachableObjects & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240528)

<a id="sym-1240345"></a>

## FAsyncLoadingThread2::ProcessPendingCDOs

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5435 · function

```
bool FAsyncLoadingThread2::ProcessPendingCDOs(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 5435–5504

```
5437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessPendingCDOs)
5439 Объявляет — bool bDidSomething = false;
5440 Объявляет — UClass* Class = nullptr;
5441 Объявляет — const uint64 SyncLoadContextId = ThreadState.SyncLoadContextStack.Num() > 0 ? ThreadState.SyncLoadContextStack.Top()->ContextId : 0;
5442 Цикл — for (TMap<UClass*, TArray<FEventLoadNode2*>>::TIterator It = PendingCDOs.CreateIterator(); It; ++It)
5444   Объявляет — UClass* CurrentClass = It.Key();
5445   Если (PendingCDOsRecursiveStack.Num() > 0)
5447     Объявляет — bool bAnyParentOnStack = false;
5448     Объявляет — UClass* Super = CurrentClass;
5449     Цикл с условием — while (Super)
5451       Если (PendingCDOsRecursiveStack.Contains(Super))
5453         Записывает в bAnyParentOnStack значение true
5454         Выходит из ближайшего цикла или switch — break;
5456       Записывает в Super значение Super->GetSuperClass()
5458     Если (bAnyParentOnStack)
5460       Переходит к следующей итерации — continue;
5464   Объявляет — const TArray<FEventLoadNode2*>& Nodes = It.Value();
5465   Перебор — for (const FEventLoadNode2* Node : Nodes)
5467     Объявляет — const uint64 NodeContextId = Node->GetSyncLoadContextId();
5468     Если (NodeContextId >= SyncLoadContextId)
5470       Записывает в Class значение CurrentClass
5471       Выходит из ближайшего цикла или switch — break;
5475   Если (Class != nullptr)
5477     Выходит из ближайшего цикла или switch — break;
5481 Если (Class)
5483   Объявляет — TArray<FEventLoadNode2*> Nodes;
5484   Вызывает PendingCDOs.RemoveAndCopyValue(Class, Nodes)
5486   Вызывает UE_LOGF(LogStreaming, Log, "ProcessPendingCDOs: Creating CDO for '%ls' for SyncLoadContextId %llu, releasing %d nodes. %d CDOs remaining.", *Class->GetFullName(), SyncLoadContextId, Nodes.Num(), PendingCDOs.Num())
5489   Вызывает PendingCDOsRecursiveStack.Push(Class)
5490   Объявляет — UObject* CDO = Class->GetDefaultObject(/*bCreateIfNeeded*/ true);
5491   Вызывает verify(PendingCDOsRecursiveStack.Pop() == Class)
5493   Вызывает ensureAlwaysMsgf(CDO, TEXT("Failed to create CDO for %s"), *Class->GetFullName())
5494   Вызывает UE_LOGF(LogStreaming, Verbose, "ProcessPendingCDOs: Created CDO for '%ls'.", *Class->GetFullName())
5496   Перебор — for (FEventLoadNode2* Node : Nodes)
5498     Вызывает Node->ReleaseBarrier(&ThreadState)
5501   Записывает в bDidSomething значение true
5503 Возвращает bDidSomething
```

<a id="sym-1240346"></a>

## FAsyncLoadingThread2::ProcessLoadedPackagesFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5515 · prototype

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadedPackagesFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething,TConstArrayView<int32> FlushRequestIDs={})
```

[Разбор связанной реализации](symbols-1241.md#sym-1240506)

Комментарий исходника

```
[GAME THREAD] Performs game-thread specific operations on loaded packages (not-thread-safe PostLoad, callbacks)

@param bUseTimeLimit True if time limit should be used [time-slicing].
@param bUseFullTimeLimit True if full time limit should be used [time-slicing].
@param TimeLimit Maximum amount of time that can be spent in this call [time-slicing].
@param FlushTree Package dependency tree to be flushed
@return The current state of async loading
```

<a id="sym-1240347"></a>

## FAsyncLoadingThread2::GatherCompletedPackagesToFlush

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5517 · prototype

```
void FAsyncLoadingThread2::GatherCompletedPackagesToFlush(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> FlushRequestIDs,TArray<FCompletedPackageRequest> & OutRequestsToProcess)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240507)

<a id="sym-1240348"></a>

## FAsyncLoadingThread2::IncludePackageInSyncLoadContextRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5518 · prototype

```
void FAsyncLoadingThread2::IncludePackageInSyncLoadContextRecursive(FAsyncLoadingThreadState2 & ThreadState,uint64 ContextId,FAsyncPackage2 * Package)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240385)

<a id="sym-1240349"></a>

## FAsyncLoadingThread2::UpdateSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5519 · prototype

```
void FAsyncLoadingThread2::UpdateSyncLoadContext(FAsyncLoadingThreadState2 & ThreadState,bool bAutoHandleSyncLoadContext=true)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240504)

<a id="sym-1240350"></a>

## FAsyncLoadingThread2::CleanupSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5520 · prototype

```
void FAsyncLoadingThread2::CleanupSyncLoadContext(FAsyncLoadingThreadState2 & ThreadState)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240503)

<a id="sym-1240351"></a>

## FAsyncLoadingThread2::CreateAsyncPackagesFromQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5521 · prototype

```
bool FAsyncLoadingThread2::CreateAsyncPackagesFromQueue(FAsyncLoadingThreadState2 & ThreadState,bool bForceExitForGarbageCollect=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 10577](symbols-1241.md#sym-1240504)

<a id="sym-1240352"></a>

## FAsyncLoadingThread2::CreateAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5523 · function

```
FAsyncPackage2 * FAsyncLoadingThread2::CreateAsyncPackage(FAsyncLoadingThreadState2 & ThreadState,const FAsyncPackageDesc2 & Desc)
```

AST · строки 5523–5528

```
5525 Вызывает UE_ASYNC_PACKAGE_DEBUG(Desc)
5527 Возвращает new FAsyncPackage2(ThreadState, Desc, *this, GraphAllocator, EventSpecs.GetData())
```

<a id="sym-1240353"></a>

## FAsyncLoadingThread2::InitializeAsyncPackageFromPackageStore

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5530 · function

```
void FAsyncLoadingThread2::InitializeAsyncPackageFromPackageStore(FAsyncLoadingThreadState2 & ThreadState,FIoBatch * IoBatch,FAsyncPackage2 * AsyncPackage,const FPackageStoreEntry & PackageStoreEntry)
```

AST с фрагментами · строки 5530–5612

```
5532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeAsyncPackageFromPackageStore)
5533 Вызывает UE_ASYNC_PACKAGE_DEBUG(AsyncPackage->Desc)
5534 Вызывает UE_TRACE_METADATA_SCOPE_PACKAGE_ID(AsyncPackage->Desc.UPackageId)
5535 Вызывает UE_TRACE_PACKAGE_NAME(AsyncPackage->Desc.UPackageId, AsyncPackage->Desc.UPackageName)
5537 Объявляет — FAsyncPackageData& Data = AsyncPackage->Data;
5539 Объявляет — const int32 ImportedPackagesCount = PackageStoreEntry.ImportedPackageIds.Num();
5540 Объявляет — const uint64 ImportedPackageIdsMemSize = Align(sizeof(FPackageId) * ImportedPackagesCount, 8);
5541 Ветка препроцессора — #if WITH_EDITOR
5542   Объявляет — const bool bRequestOptionalChunk = PackageStoreEntry.bReplaceChunkWithOptional;
5543   Объявляет — const bool bHasOptionalSegment = PackageStoreEntry.bHasOptionalSegment;
5544   Объявляет — const int32 OptionalSegmentImportedPackagesCount = PackageStoreEntry.OptionalSegmentImportedPackageIds.Num();
5545   Объявляет — const uint64 OptionalSegmentImportedPackageIdsMemSize = Align(sizeof(FPackageId) * OptionalSegmentImportedPackagesCount, 8);
5547   Объявляет — const int32 TotalImportedPackagesCount = ImportedPackagesCount + OptionalSegmentImportedPackagesCount;
5548   Объявляет — const int32 TotalExportBundleCount = bHasOptionalSegment ? 2 : 1;
5549   Ветка препроцессора — #else
5550     Объявляет — const int32 TotalImportedPackagesCount = ImportedPackagesCount;
5551     Объявляет — const int32 TotalExportBundleCount = 1;
5553 Объявляет — const int32 ShaderMapHashesCount = PackageStoreEntry.ShaderMapHashes.Num();
5555 Объявляет — const uint64 ImportedPackagesMemSize = Align(sizeof(FAsyncPackage2*) * TotalImportedPackagesCount, 8);
5556 Объявляет — const uint64 ShaderMapHashesMemSize = Align(sizeof(FShaderHash) * ShaderMapHashesCount, 8);
5557 Фрагмент с неоднозначным синтаксисом — const uint64 MemoryBufferSize =
5558 Ветка препроцессора — #if WITH_EDITOR
5559   Операция — OptionalSegmentImportedPackageIdsMemSize + #endif ImportedPackageIdsMemSize + ImportedPackagesMemSize + ShaderMapHashesMemSize
5565   Записывает в Data.MemoryBuffer0 значение reinterpret_cast<uint8*>(FMemory::Malloc(MemoryBufferSize))
5567   Объявляет — uint8* DataPtr = Data.MemoryBuffer0;
5569   Записывает в Data.TotalExportBundleCount значение TotalExportBundleCount
5571   Записывает в Data.ShaderMapHashes значение MakeArrayView(reinterpret_cast<const FShaderHash*>(DataPtr), ShaderMapHashesCount)
5572   Вызывает FMemory::Memcpy((void*)Data.ShaderMapHashes.GetData(), PackageStoreEntry.ShaderMapHashes.GetData(), sizeof(FShaderHash) * ShaderMapHashesCount)
5573   Обновляет DataPtr операцией += с ShaderMapHashesMemSize
5574   Записывает в Data.ImportedAsyncPackages значение MakeArrayView(reinterpret_cast<FAsyncPackage2**>(DataPtr), TotalImportedPackagesCount)
5575   Вызывает FMemory::Memzero(DataPtr, ImportedPackagesMemSize)
5576   Обновляет DataPtr операцией += с ImportedPackagesMemSize
5578   Объявляет — FAsyncPackageHeaderData& HeaderData = AsyncPackage->HeaderData;
5579   Записывает в HeaderData.ImportedPackageIds значение MakeArrayView(reinterpret_cast<FPackageId*>(DataPtr), ImportedPackagesCount)
5580   Вызывает FMemory::Memcpy((void*)HeaderData.ImportedPackageIds.GetData(), PackageStoreEntry.ImportedPackageIds.GetData(), sizeof(FPackageId) * ImportedPackagesCount)
5581   Обновляет DataPtr операцией += с ImportedPackageIdsMemSize
5583   Записывает в HeaderData.ImportedAsyncPackagesView значение Data.ImportedAsyncPackages
5584   Ветка препроцессора — #if WITH_EDITOR
5585     Если (bHasOptionalSegment)
5587       Вызывает AsyncPackage->OptionalSegmentSerializationState.Emplace()
5588       Объявляет — FAsyncPackageHeaderData& OptionalSegmentHeaderData = AsyncPackage->OptionalSegmentHeaderData.Emplace();
5589       Записывает в OptionalSegmentHeaderData.ImportedPackageIds значение MakeArrayView(reinterpret_cast<FPackageId*>(DataPtr), OptionalSegmentImportedPackagesCount)
5590       Вызывает FMemory::Memcpy((void*)OptionalSegmentHeaderData.ImportedPackageIds.GetData(), PackageStoreEntry.OptionalSegmentImportedPackageIds.GetData(), sizeof(FPackageId) * OptionalSegmentImportedPackagesCount)
5591       Обновляет DataPtr операцией += с OptionalSegmentImportedPackageIdsMemSize
5593       Записывает в HeaderData.ImportedAsyncPackagesView значение Data.ImportedAsyncPackages.Left(ImportedPackagesCount)
5594       Записывает в OptionalSegmentHeaderData.ImportedAsyncPackagesView значение Data.ImportedAsyncPackages.Right(OptionalSegmentImportedPackagesCount)
5597     Записывает в AsyncPackage->bRequestOptionalChunk значение bRequestOptionalChunk
5599   Вызывает check(DataPtr - Data.MemoryBuffer0 == MemoryBufferSize)
5601   Ветка препроцессора — #if WITH_EDITOR
5602     Объявляет — const bool bCanImportPackagesWithIdsOnly = false;
5603     Ветка препроцессора — #else
5604       Объявляет — const bool bIsZenPackage = !AsyncPackage->LinkerLoadState.IsSet();
5605       Объявляет — bool bCanImportPackagesWithIdsOnly = bIsZenPackage;
5607   Если (bCanImportPackagesWithIdsOnly)
5609     Вызывает check(IoBatch)
5610     Вызывает AsyncPackage->ImportPackagesRecursive(ThreadState, *IoBatch, PackageStore)
```

<a id="sym-1240354"></a>

## FAsyncLoadingThread2::FinishInitializeAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5614 · function

```
void FAsyncLoadingThread2::FinishInitializeAsyncPackage(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * AsyncPackage)
```

AST с фрагментами · строки 5614–5680

```
5616 Объявляет — FAsyncPackageData& Data = AsyncPackage->Data;
5617 Объявляет — FAsyncPackageHeaderData& HeaderData = AsyncPackage->HeaderData;
5618 Объявляет — int32 TotalExportCount = HeaderData.ExportMap.Num();
5619 Объявляет — const uint64 ExportBundleEntriesCopyMemSize = Align(HeaderData.ExportBundleEntries.Num() * sizeof(FExportBundleEntry), 8);
5620 Ветка препроцессора — #if WITH_EDITOR
5621   Объявляет — FAsyncPackageHeaderData* OptionalSegmentHeaderData = AsyncPackage->OptionalSegmentHeaderData.GetPtrOrNull();
5622   Объявляет — uint64 OptionalSegmentExportBundleEntriesCopyMemSize = 0;
5623   Если (OptionalSegmentHeaderData)
5625     Обновляет TotalExportCount операцией += с OptionalSegmentHeaderData->ExportMap.Num()
5626     Записывает в OptionalSegmentExportBundleEntriesCopyMemSize значение Align(OptionalSegmentHeaderData->ExportBundleEntries.Num() * sizeof(FExportBundleEntry), 8)
5629 Объявляет — const uint64 ExportsMemSize = Align(sizeof(FExportObject) * TotalExportCount, 8);
5630 Объявляет — const uint64 CellExportsMemSize = Align(sizeof(FExportCell) * HeaderData.CellExportMap.Num(), 8);
5632 Объявляет — const uint64 MemoryBufferSize = ExportsMemSize + CellExportsMemSize + #if WITH_EDITOR OptionalSegmentExportBundleEntriesCopyMemSize + #endif ExportBundleEntriesCopyMemSize;
5640 Записывает в Data.MemoryBuffer1 значение reinterpret_cast<uint8*>(FMemory::Malloc(MemoryBufferSize))
5642 Объявляет — uint8* DataPtr = Data.MemoryBuffer1;
5644 Записывает в Data.Exports значение MakeArrayView(reinterpret_cast<FExportObject*>(DataPtr), TotalExportCount)
5645 Обновляет DataPtr операцией += с ExportsMemSize
5646 Записывает в Data.CellExports значение MakeArrayView(reinterpret_cast<FExportCell*>(DataPtr), HeaderData.CellExportMap.Num())
5647 Обновляет DataPtr операцией += с CellExportsMemSize
5648 Записывает в HeaderData.ExportBundleEntriesCopyForPostLoad значение MakeArrayView(reinterpret_cast<FExportBundleEntry*>(DataPtr), HeaderData.ExportBundleEntries.Num())
5649 Вызывает FMemory::Memcpy(DataPtr, HeaderData.ExportBundleEntries.GetData(), HeaderData.ExportBundleEntries.Num() * sizeof(FExportBundleEntry))
5650 Обновляет DataPtr операцией += с ExportBundleEntriesCopyMemSize
5652 Записывает в HeaderData.ExportsView значение Data.Exports
5654 Ветка препроцессора — #if WITH_EDITOR
5655   Если (OptionalSegmentHeaderData)
5657     Записывает в OptionalSegmentHeaderData->ExportBundleEntriesCopyForPostLoad значение MakeArrayView(reinterpret_cast<FExportBundleEntry*>(DataPtr), OptionalSegmentHeaderData->ExportBundleEntries.Num())
5658     Вызывает FMemory::Memcpy(DataPtr, OptionalSegmentHeaderData->ExportBundleEntries.GetData(), OptionalSegmentHeaderData->ExportBundleEntries.Num() * sizeof(FExportBundleEntry))
5659     Обновляет DataPtr операцией += с OptionalSegmentExportBundleEntriesCopyMemSize
5661     Записывает в HeaderData.ExportsView значение Data.Exports.Left(HeaderData.ExportCount)
5662     Записывает в OptionalSegmentHeaderData->ExportsView значение Data.Exports.Right(OptionalSegmentHeaderData->ExportCount)
5666 Записывает в HeaderData.CellExportsView значение Data.CellExports
5668 Вызывает check(DataPtr - Data.MemoryBuffer1 == MemoryBufferSize)
5670 Вызывает AsyncPackage->ConstructedObjects.Reserve(Data.Exports.Num() + 1)
5671 Перебор — for (FExportObject& Export : Data.Exports)
5673   Записывает в Export значение FExportObject()
5675 Перебор — for (FExportCell& CellExport : Data.CellExports)
5677   Записывает в CellExport значение FExportCell()
5679 Вызывает Data.bCellExportsInitialized.store(true, std::memory_order_release)
```

<a id="sym-1240355"></a>

## FAsyncLoadingThread2::FinishImportingPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5682 · function

```
void FAsyncLoadingThread2::FinishImportingPackages(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * AsyncPackage)
```

AST · строки 5682–5697

```
5684 Если (!AsyncPackage->bHasStartedImportingPackages)
5686   Ветка препроцессора — #if WITH_EDITOR
5687     Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(AsyncPackage ? AsyncPackage->Desc.PIEInstanceID : INDEX_NONE);
5690   Объявляет — FIoBatch IoBatch = IoDispatcher.NewBatch();
5692   Объявляет — FPackageStoreReadScope _(PackageStore);
5693   Вызывает AsyncPackage->ImportPackagesRecursive(ThreadState, IoBatch, PackageStore)
5695   Вызывает IoBatch.Issue()
```

<a id="sym-1240356"></a>

## FAsyncLoadingThread2::DeleteAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5699 · function

```
void FAsyncLoadingThread2::DeleteAsyncPackage(FAsyncPackage2 * Package)
```

AST · строки 5699–5714

```
5701 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeleteAsyncPackage)
5702 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
5703 Перебор — for (int32 RequestId : Package->RequestIDs)
5705   Вызывает RequestIdToPackageMap.Remove(RequestId)
5707 Если (RequestIdToPackageMap.IsEmpty())
5709   Вызывает RequestIdToPackageMap.Empty(DefaultAsyncPackagesReserveCount)
5711 Операция — delete Package
5712 Операция — --PackagesWithRemainingWorkCounter
5713 Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, PackagesWithRemainingWorkCounter)
```

<a id="sym-1240357"></a>

## FAsyncLoadingThread2::FLoaderStats::FPartialFlushInfo::operator ==

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5730 · function

```
bool FAsyncLoadingThread2::FLoaderStats::FPartialFlushInfo::operator ==(const FPartialFlushInfo & Other) const
```

AST · строки 5730–5734

```
5732 Возвращает RequestedPackage == Other.RequestedPackage && RequestingPackage == Other.RequestingPackage
```

<a id="sym-1240358"></a>

## FAsyncLoadingThread2::FLoaderStats::GetTypeHash

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5736 · function

```
uint32 FAsyncLoadingThread2::FLoaderStats::GetTypeHash(const FPartialFlushInfo & Info)
```

AST · строки 5736–5739

```
5738 Возвращает HashCombine(GetTypeHash(Info.RequestedPackageState), GetTypeHash(Info.RequestingPackageState))
```

<a id="sym-1240359"></a>

## FAsyncLoadingThread2::FLoaderStats::Clear

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5750 · prototype

```
void FAsyncLoadingThread2::FLoaderStats::Clear()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240571)

<a id="sym-1240360"></a>

## FAsyncLoadingThread2::FLoaderStats::DumpToLog

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5751 · prototype

```
void FAsyncLoadingThread2::FLoaderStats::DumpToLog()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240572)

<a id="sym-1240361"></a>

## FAsyncLoadingThread2::FLoaderStats::RecordPartialFlush

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5752 · prototype

```
void FAsyncLoadingThread2::FLoaderStats::RecordPartialFlush(const FAsyncPackage2 * RequestedPackage,const FAsyncPackage2 * RequestingPackage)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240573)

<a id="sym-1240362"></a>

## FAsyncLoadingThread2::FLoaderStats::Log

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5753 · prototype

```
void FAsyncLoadingThread2::FLoaderStats::Log(FStringBuilderBase & Builder,const FPartialFlushInfo & PartialFlush)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240574)

<a id="sym-1240363"></a>

## FAsyncLoadingThread2::FLoaderStats::SetLogMode

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5755 · function

```
void FAsyncLoadingThread2::FLoaderStats::SetLogMode(ELogMode Mode)
```

AST · строки 5755–5760

```
5757 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5758   Записывает в LogMode значение Mode
```

<a id="sym-1240364"></a>

## FAsyncLoadingVerseRoot::SetAsyncLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5784 · function

```
void FAsyncLoadingVerseRoot::SetAsyncLoadingThread(FAsyncLoadingThread2 * InAsyncLoadingThread)
```

AST · строки 5784–5788

```
5786 Объявляет — UE::TUniqueLock Lock(Mutex);
5787 Записывает в AsyncLoadingThread значение InAsyncLoadingThread
```

<a id="sym-1240365"></a>

## FAsyncLoadingVerseRoot::Visit

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5790 · function

```
void FAsyncLoadingVerseRoot::Visit(Verse::FMarkStackVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 5790–5790

```
5790 Вызывает VisitImpl(Visitor)
```

<a id="sym-1240366"></a>

## FAsyncLoadingVerseRoot::Visit

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5791 · function

```
void FAsyncLoadingVerseRoot::Visit(Verse::FAbstractVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 5791–5791

```
5791 Вызывает VisitImpl(Visitor)
```

<a id="sym-1240367"></a>

## FAsyncLoadingVerseRoot::VisitImpl

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5795 · function

```
void FAsyncLoadingVerseRoot::VisitImpl(VisitorType & Visitor)
```

AST · строки 5795–5838

```
5797 Объявляет — UE::TUniqueLock Lock(Mutex);
5798 Если (AsyncLoadingThread == nullptr)
5800   Завершает вызов без значения
5806 Вызывает AsyncLoadingThread->AsyncPackageLookup.ForEach( [&Visitor](TPair<FPackageId, FAsyncPackage2*>& Pair) { if (Pair.Value->Data.bCellExportsInitialized.load(std::memory_order_acquire)) { for (FExportCell& CellExport : Pair.Value->Data.CellExports) { Visitor.Visit(CellExport.Cell, TEXT("")); } } } )
5823 Объявляет — FGlobalImportStore& GlobalImportStore = AsyncLoadingThread->GlobalImportStore;
5824 Вызывает GlobalImportStore.PackageCells.ForEach( [&Visitor](const TPair<FPackageId, FLoadedPackageCellsRef>& PackageCellsRef) { if (PackageCellsRef.Value.bPinned.load(std::memory_order_acquire)) { UE::TUniqueLock PackageCellsRefLock(PackageCellsRef.Value.Mutex); for (const TPair<uint64, Verse::VCell*>& CellExport : PackageCellsRef.Value.PublicExportMap) { Visitor.Visit(CellExport.Value, TEXT("")); } } } )
```

<a id="sym-1240368"></a>

## FAsyncLoadingVerseRoot::VisitImpl::__anonf11948721c02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5808 · function

```
FAsyncLoadingVerseRoot::VisitImpl::__anonf11948721c02(TPair<FPackageId, FAsyncPackage2*>& Pair)
```

Лямбда AST · строки 5808–5816

```
5807 Захват лямбды — [&Visitor]
5809 Если (Pair.Value->Data.bCellExportsInitialized.load(std::memory_order_acquire))
5811   Перебор — for (FExportCell& CellExport : Pair.Value->Data.CellExports)
5813     Вызывает Visitor.Visit(CellExport.Cell, TEXT(""))
```

<a id="sym-1240369"></a>

## FAsyncLoadingVerseRoot::VisitImpl::__anonf11948721d02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5826 · function

```
FAsyncLoadingVerseRoot::VisitImpl::__anonf11948721d02(const TPair<FPackageId, FLoadedPackageCellsRef>& PackageCellsRef)
```

Лямбда AST · строки 5826–5835

```
5825 Захват лямбды — [&Visitor]
5827 Если (PackageCellsRef.Value.bPinned.load(std::memory_order_acquire))
5829   Объявляет — UE::TUniqueLock PackageCellsRefLock(PackageCellsRef.Value.Mutex);
5830   Перебор — for (const TPair<uint64, Verse::VCell*>& CellExport : PackageCellsRef.Value.PublicExportMap)
5832     Вызывает Visitor.Visit(CellExport.Value, TEXT(""))
```

<a id="sym-1240370"></a>

## FAsyncLoadingVerseRoot::ConductCensus

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5840 · function

```
void FAsyncLoadingVerseRoot::ConductCensus()
```

AST · строки 5840–5871

```
5842 Объявляет — UE::TUniqueLock Lock(Mutex);
5843 Если (AsyncLoadingThread == nullptr)
5845   Завершает вызов без значения
5853 Объявляет — FGlobalImportStore& GlobalImportStore = AsyncLoadingThread->GlobalImportStore;
5854 Вызывает GlobalImportStore.PackageCells.ForEach( [](TPair<FPackageId, FLoadedPackageCellsRef>& PackageCellsRef) { if (!PackageCellsRef.Value.bPinned.load(std::memory_order_acquire)) { UE::TUniqueLock PackageCellsRefLock(PackageCellsRef.Value.Mutex); for (auto It = PackageCellsRef.Value.PublicExportMap.CreateIterator(); It; ++It) { if (!Verse::FHeap::IsMarked(It->Value)) { It.RemoveCurrent(); } } } } )
```

<a id="sym-1240371"></a>

## FAsyncLoadingVerseRoot::ConductCensus::__anonf11948721e02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5856 · function

```
FAsyncLoadingVerseRoot::ConductCensus::__anonf11948721e02(TPair<FPackageId, FLoadedPackageCellsRef>& PackageCellsRef)
```

Лямбда AST · строки 5856–5868

```
5855 Захват лямбды — []
5857 Если (!PackageCellsRef.Value.bPinned.load(std::memory_order_acquire))
5859   Объявляет — UE::TUniqueLock PackageCellsRefLock(PackageCellsRef.Value.Mutex);
5860   Цикл — for (auto It = PackageCellsRef.Value.PublicExportMap.CreateIterator(); It; ++It)
5862     Если (!Verse::FHeap::IsMarked(It->Value))
5864       Вызывает It.RemoveCurrent()
```

<a id="sym-1240372"></a>

## FAsyncPackageScope2::FAsyncPackageScope2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5892 · function

```
FAsyncPackageScope2::FAsyncPackageScope2(FAsyncPackage2 * InPackage)
```

AST · строки 5892–5899

```
5893 Инициализирует — : ThreadContext(FUObjectThreadContext::Get())
5895 Записывает в PreviousPackage значение ThreadContext.AsyncPackage
5896 Записывает в ThreadContext.AsyncPackage значение InPackage
5897 Записывает в PreviousAsyncPackageLoader значение ThreadContext.AsyncPackageLoader
5898 Записывает в ThreadContext.AsyncPackageLoader значение &InPackage->AsyncLoadingThread
```

<a id="sym-1240373"></a>

## FAsyncPackageScope2::~FAsyncPackageScope2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5900 · function

```
FAsyncPackageScope2::~FAsyncPackageScope2()
```

AST · строки 5900–5904

```
5902 Записывает в ThreadContext.AsyncPackage значение PreviousPackage
5903 Записывает в ThreadContext.AsyncPackageLoader значение PreviousAsyncPackageLoader
```

<a id="sym-1240374"></a>

## FAsyncLoadingTickScope2::FAsyncLoadingTickScope2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5913 · function

```
FAsyncLoadingTickScope2::FAsyncLoadingTickScope2(FAsyncLoadingThread2 & InAsyncLoadingThread)
```

AST · строки 5913–5922

```
5914 Инициализирует — : AsyncLoadingThread(InAsyncLoadingThread) , bNeedsToLeaveAsyncTick(false)
5917 Если (IsInGameThread())
5919   Вызывает AsyncLoadingThread.EnterAsyncLoadingTick()
5920   Записывает в bNeedsToLeaveAsyncTick значение true
```

<a id="sym-1240375"></a>

## FAsyncLoadingTickScope2::~FAsyncLoadingTickScope2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5923 · function

```
FAsyncLoadingTickScope2::~FAsyncLoadingTickScope2()
```

AST · строки 5923–5929

```
5925 Если (bNeedsToLeaveAsyncTick)
5927   Вызывает AsyncLoadingThread.LeaveAsyncLoadingTick()
```

<a id="sym-1240376"></a>

## FAsyncLoadingThread2::InitializeLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5932 · function

```
void FAsyncLoadingThread2::InitializeLoading()
```

AST · строки 5932–5970

```
5934 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5936   Объявляет — FString DebugPackageNamesString;
5937   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-s.DebugPackageNames="), DebugPackageNamesString)
5938   Вызывает ParsePackageNames(DebugPackageNamesString, GAsyncLoading2_DebugPackageIds)
5939   Объявляет — FString VerbosePackageNamesString;
5940   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-s.VerbosePackageNames="), VerbosePackageNamesString)
5941   Вызывает ParsePackageNames(VerbosePackageNamesString, GAsyncLoading2_VerbosePackageIds)
5942   Вызывает ParsePackageNames(DebugPackageNamesString, GAsyncLoading2_VerbosePackageIds)
5943   Записывает в GAsyncLoading2_VerboseLogFilter значение GAsyncLoading2_VerbosePackageIds.Num() > 0 ? 1 : 2
5946   Записывает в FileOpenLogWrapper значение (FPlatformFileOpenLog*)(FPlatformFileManager::Get().FindPlatformFile(FPlatformFileOpenLog::GetTypeName()))
5948   Если (IsRunningCookCommandlet())
5952     Вызывает LoaderStats.SetLogMode(FLoaderStats::ELogMode::DumpWithCallstack)
5954   Иначе
5958     Вызывает LoaderStats.SetLogMode(FLoaderStats::ELogMode::Inline)
5962 Вызывает PackageStore.OnPendingEntriesAdded().AddLambda([this]() { AltZenaphore.NotifyOne(); })
5967 Вызывает AsyncThreadReady.fetch_add(1)
5969 Вызывает UE_LOGF(LogStreaming, Log, "AsyncLoading2 - Initialized")
```

<a id="sym-1240377"></a>

## FAsyncLoadingThread2::InitializeLoading::__anonf11948721f02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5963 · function

```
FAsyncLoadingThread2::InitializeLoading::__anonf11948721f02()
```

Лямбда AST · строки 5963–5965

```
5962 Захват лямбды — [this]
5964 Вызывает AltZenaphore.NotifyOne()
```

<a id="sym-1240378"></a>

## FAsyncLoadingThread2::UpdatePackagePriority

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 5972 · function

```
void FAsyncLoadingThread2::UpdatePackagePriority(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 5972–6009

```
5974 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdatePackagePriority)
5975 Объявляет — EAsyncPackageLoadingState2 LoadingState = Package->AsyncPackageLoadingState;
5978 Если (LoadingState <= EAsyncPackageLoadingState2::WaitingForIo)
5980   Вызывает Package->SerializationState.IoRequest.UpdatePriority(Package->Desc.Priority)
5981   Ветка препроцессора — #if WITH_EDITOR
5982     Если (Package->OptionalSegmentSerializationState.IsSet())
5984       Вызывает Package->OptionalSegmentSerializationState->IoRequest.UpdatePriority(Package->Desc.Priority)
5988 Если (LoadingState <= EAsyncPackageLoadingState2::PostLoad)
5990   Вызывает EventQueue.UpdatePackagePriority(Package)
5992 Если (LoadingState == EAsyncPackageLoadingState2::DeferredPostLoad)
5994   Если (ThreadState.bIsAsyncLoadingThread || IsInParallelLoadingThread())
5996     Если (Package->TryAddRef())
5998       Вызывает GameThreadState->PackagesToReprioritize.Enqueue(Package)
6001       Вызывает MainThreadWakeEvent.Notify()
6004   Иначе
6006     Вызывает MainThreadEventQueue.UpdatePackagePriority(Package)
```

<a id="sym-1240379"></a>

## FAsyncLoadingThread2::UpdatePackagePriorityRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6011 · function

```
void FAsyncLoadingThread2::UpdatePackagePriorityRecursive(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package,int32 NewPriority)
```

AST · строки 6011–6041

```
6013 Если (Package->Desc.Priority >= NewPriority)
6015   Завершает вызов без значения
6018 Записывает в Package->Desc.Priority значение NewPriority
6019 Вызывает UpdatePackagePriority(ThreadState, Package)
6023 Если (Package->LinkerLoadState.IsSet() && Package->AsyncPackageLoadingState <= EAsyncPackageLoadingState2::ProcessPackageSummary)
6026   Завершает вызов без значения
6029 Перебор — for (FAsyncPackage2* ImportedPackage : Package->Data.ImportedAsyncPackages)
6031   Если (ImportedPackage)
6033     Вызывает UpdatePackagePriorityRecursive(ThreadState, ImportedPackage, NewPriority)
6037 Перебор — for (FAsyncPackage2* ImportedPackage : Package->AdditionalImportedAsyncPackages)
6039   Вызывает UpdatePackagePriorityRecursive(ThreadState, ImportedPackage, NewPriority)
```

<a id="sym-1240380"></a>

## FAsyncPackage2::ConditionalBeginPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6043 · function

```
void FAsyncPackage2::ConditionalBeginPostLoad(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6043–6051

```
6045 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginPostLoad)
6047 Вызывает check(AsyncPackageLoadingState == EAsyncPackageLoadingState2::ExportsDone)
6048 Записывает в AsyncPackageLoadingState значение EAsyncPackageLoadingState2::PostLoad
6049 Вызывает ConditionalReleasePartialRequests(ThreadState)
6050 Вызывает ConditionalBeginPostLoadPhase(ThreadState)
```

<a id="sym-1240381"></a>

## FAsyncPackage2::ConditionalBeginDeferredPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6053 · function

```
void FAsyncPackage2::ConditionalBeginDeferredPostLoad(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6053–6066

```
6055 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginDeferredPostLoad)
6059 Вызывает MoveConstructedObjectsToPhase2()
6061 Вызывает check(AsyncPackageLoadingState == EAsyncPackageLoadingState2::PostLoad)
6062 Записывает в AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DeferredPostLoad
6063 Вызывает ConditionalReleasePartialRequests(ThreadState)
6065 Вызывает GetPackageNode(Package_DeferredPostLoad).ReleaseBarrier(&ThreadState)
```

<a id="sym-1240382"></a>

## FAsyncLoadingThread2::FindOrInsertPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6068 · function

```
FAsyncPackage2 * FAsyncLoadingThread2::FindOrInsertPackage(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackageDesc2 & Desc,bool & bInserted,FAsyncPackage2 * ImportedByPackage,TUniquePtr<FLoadPackageAsyncDelegate> && PackageLoadedDelegate,TSharedPtr<FLoadPackageAsyncProgressDelegate> PackageProgressDelegate)
```

AST · строки 6068–6116

```
6070 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindOrInsertPackage)
6071 Объявляет — FAsyncPackage2* Package = nullptr;
6072 Записывает в bInserted значение false
6074 Вызывает AsyncPackageLookup.FindOrProduceAndApplyForWrite(Desc.UPackageId, [&]() -> FAsyncPackage2* { Package = CreateAsyncPackage(ThreadState, Desc); checkf(Package, TEXT("Failed to create async package %s"), *Desc.UPackageName.ToString()); ++LoadingPackagesCounter; TRACE_COUNTER_SET(AsyncLoadingLoadingPackages, LoadingPackagesCounter); bInserted = true; return Package; }, [&](FAsyncPackage2* InPackage) { Package = InPackage; if (Desc.RequestID > 0) { Package->AddRequestID(ThreadState, Desc.RequestID); } if (ImportedByPackage) { Package->ImportRequestIDs.Append(ImportedByPackage->RequestIDs); } if (Desc.Priority > Package->Desc.Priority) { TRACE_CPUPROFILER_EVENT_SCOPE(UpdatePackagePriority); UpdatePackagePriorityRecursive(ThreadState, Package, Desc.Priority); } if (PackageLoadedDelegate.IsValid()) { Package->AddCompletionCallback(MoveTemp(PackageLoadedDelegate)); } if (PackageProgressDelegate.IsValid()) { Package->AddProgressCallback(PackageProgressDelegate); } } )
6115 Возвращает Package
```

<a id="sym-1240383"></a>

## FAsyncLoadingThread2::FindOrInsertPackage::__anonf11948722002

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6076 · function

```
FAsyncPackage2 * FAsyncLoadingThread2::FindOrInsertPackage::__anonf11948722002()
```

Лямбда AST · строки 6076–6083

```
6075 Захват лямбды — [&]
6077 Записывает в Package значение CreateAsyncPackage(ThreadState, Desc)
6078 Вызывает checkf(Package, TEXT("Failed to create async package %s"), *Desc.UPackageName.ToString())
6079 Операция — ++LoadingPackagesCounter
6080 Вызывает TRACE_COUNTER_SET(AsyncLoadingLoadingPackages, LoadingPackagesCounter)
6081 Записывает в bInserted значение true
6082 Возвращает Package
```

<a id="sym-1240384"></a>

## FAsyncLoadingThread2::FindOrInsertPackage::__anonf11948722102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6085 · function

```
FAsyncLoadingThread2::FindOrInsertPackage::__anonf11948722102(FAsyncPackage2* InPackage)
```

Лямбда AST · строки 6085–6111

```
6084 Захват лямбды — [&]
6086 Записывает в Package значение InPackage
6088 Если (Desc.RequestID > 0)
6090   Вызывает Package->AddRequestID(ThreadState, Desc.RequestID)
6092 Если (ImportedByPackage)
6094   Вызывает Package->ImportRequestIDs.Append(ImportedByPackage->RequestIDs)
6096 Если (Desc.Priority > Package->Desc.Priority)
6098   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdatePackagePriority)
6099   Вызывает UpdatePackagePriorityRecursive(ThreadState, Package, Desc.Priority)
6102 Если (PackageLoadedDelegate.IsValid())
6104   Вызывает Package->AddCompletionCallback(MoveTemp(PackageLoadedDelegate))
6107 Если (PackageProgressDelegate.IsValid())
6109   Вызывает Package->AddProgressCallback(PackageProgressDelegate)
```

<a id="sym-1240385"></a>

## FAsyncLoadingThread2::IncludePackageInSyncLoadContextRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6118 · function

```
void FAsyncLoadingThread2::IncludePackageInSyncLoadContextRecursive(FAsyncLoadingThreadState2 & ThreadState,uint64 ContextId,FAsyncPackage2 * Package)
```

AST с фрагментами · строки 6118–6163

```
6120 Если (Package->SyncLoadContextId >= ContextId)
6122   Завершает вызов без значения
6125 Если (Package->AsyncPackageLoadingState >= EAsyncPackageLoadingState2::Complete)
6127   Завершает вызов без значения
6130 Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Package->Desc, TEXT("IncludePackageInSyncLoadContextRecursive"), TEXT("Setting SyncLoadContextId to %" UINT64_FMT), ContextId)
6132 Записывает в Package->SyncLoadContextId значение ContextId
6134 Если (Package->Desc.Priority < MAX_int32)
6136   Записывает в Package->Desc.Priority значение MAX_int32
6137   Вызывает UpdatePackagePriority(ThreadState, Package)
6142 Если (Package->LinkerLoadState.IsSet() && Package->AsyncPackageLoadingState <= EAsyncPackageLoadingState2::ProcessPackageSummary)
6145   Завершает вызов без значения
6148 Перебор — for (FAsyncPackage2* ImportedPackage : Package->Data.ImportedAsyncPackages)
6150   Если (ImportedPackage && ImportedPackage->SyncLoadContextId < ContextId)
6152     Вызывает IncludePackageInSyncLoadContextRecursive(ThreadState, ContextId, ImportedPackage)
6156 Перебор — for (FAsyncPackage2* ImportedPackage : Package->AdditionalImportedAsyncPackages)
6158   Если (ImportedPackage->SyncLoadContextId < ContextId)
6160     Вызывает IncludePackageInSyncLoadContextRecursive(ThreadState, ContextId, ImportedPackage)
```

<a id="sym-1240386"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6165 · function

```
UE_TRACE_EVENT_BEGIN(CUSTOM_LOADTIMER_LOG,CreateAsyncPackage,NoSync)
```

Границы Ctags с фрагментами · строки 6165–6402

```
6172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateAsyncPackagesFromQueue)
6175 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::None);
6177 Объявляет — bool bPackagesCreated = false;
6178 Объявляет — const int32 TimeSliceGranularity = (ThreadState.UseTimeLimit() || bForceExitForGarbageCollect) ? 4 : MAX_int32;
6180 Объявляет — FIoBatch IoBatch = IoDispatcher.NewBatch();
6182 Объявляет — FPackageStoreReadScope _(PackageStore);
6184 Цикл — for (auto It = PendingPackages.CreateIterator(); It; ++It)
6186   Вызывает ThreadState.MarkAsActive()
6188   Объявляет — FAsyncPackage2* PendingPackage = *It;
6189   Объявляет — FPackageStoreEntry PackageEntry;
6190   Объявляет — EPackageStoreEntryStatus PendingPackageStatus = PackageStore.GetPackageStoreEntry(PendingPackage->Desc.PackageIdToLoad, PendingPackage->Desc.UPackageName, PackageEntry);
6192   Если (PendingPackageStatus == EPackageStoreEntryStatus::Ok)
6194     Вызывает SCOPED_CUSTOM_LOADTIMER(CreateAsyncPackage)
6195     Вызывает ADD_CUSTOM_LOADTIMER_META(CreateAsyncPackage, PackageId, PendingPackage->Desc.UPackageId.Value())
6196     Вызывает ADD_CUSTOM_LOADTIMER_META(CreateAsyncPackage, PackageName, *WriteToString<256>(PendingPackage->Desc.UPackageName))
6197     Вызывает InitializeAsyncPackageFromPackageStore(ThreadState, &IoBatch, PendingPackage, PackageEntry)
6198     Вызывает PendingPackage->StartLoading(ThreadState, IoBatch)
6199     Вызывает It.RemoveCurrent()
6201   Иначе
6201     Если (PendingPackageStatus == EPackageStoreEntryStatus::Missing)
6204       Объявляет — FPackageStoreEntry FakePackageEntry;
6205       Вызывает InitializeAsyncPackageFromPackageStore(ThreadState, &IoBatch, PendingPackage, FakePackageEntry)
6207       Записывает в PendingPackage->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::WaitingForIo
6208       Записывает в PendingPackage->LoadStatus значение EAsyncLoadingResult::FailedMissing
6209       Вызывает PendingPackage->GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(&ThreadState)
6211       Вызывает It.RemoveCurrent()
6213     Иначе
6213       Если (PendingPackageStatus == EPackageStoreEntryStatus::NotInstalled)
6216         Объявляет — FPackageStoreEntry FakePackageEntry;
6217         Вызывает InitializeAsyncPackageFromPackageStore(ThreadState, &IoBatch, PendingPackage, FakePackageEntry)
6219         Записывает в PendingPackage->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::WaitingForIo
6220         Записывает в PendingPackage->LoadStatus значение EAsyncLoadingResult::FailedNotInstalled
6221         Вызывает PendingPackage->GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(&ThreadState)
6223         Вызывает It.RemoveCurrent()
6226 Цикл — for (;;)
6228   Объявляет — int32 NumDequeued = 0;
6229   Цикл с условием — while (NumDequeued < TimeSliceGranularity)
6231     Вызывает ThreadState.MarkAsActive()
6233     Объявляет — TOptional<FPackageRequest> OptionalRequest = PackageRequestQueue.Dequeue();
6234     Если (!OptionalRequest.IsSet())
6236       Выходит из ближайшего цикла или switch — break;
6239     Операция — --QueuedPackagesCounter
6240     Операция — ++NumDequeued
6241     Вызывает TRACE_COUNTER_SET(AsyncLoadingQueuedPackages, QueuedPackagesCounter)
6243     Объявляет — FPackageRequest& Request = OptionalRequest.GetValue();
6244     Объявляет — EPackageStoreEntryStatus PackageStatus = EPackageStoreEntryStatus::Missing;
6245     Объявляет — EPackageLoader PackageLoader = EPackageLoader::Zen;
6246     Объявляет — FPackageStoreEntry PackageEntry;
6247     Объявляет — FName PackageNameToLoad = Request.PackagePath.GetPackageFName();
6248     Объявляет — TCHAR NameBuffer[FName::StringBufferSize];
6249     Объявляет — uint32 NameLen = PackageNameToLoad.ToString(NameBuffer);
6250     Объявляет — FStringView PackageNameStr = FStringView(NameBuffer, NameLen);
6251     Если (!FPackageName::IsValidLongPackageName(PackageNameStr))
6253       Объявляет — FString NewPackageNameStr;
6254       Если (FPackageName::TryConvertFilenameToLongPackageName(FString(PackageNameStr), NewPackageNameStr))
6256         Записывает в PackageNameToLoad значение *NewPackageNameStr
6260     Объявляет — FName UPackageName = PackageNameToLoad;
6262     Если (GAllowPackageRedirectorSupport)
6265       Записывает в PackageNameToLoad значение ApplyPackageNameRedirections(PackageNameToLoad)
6266       Записывает в UPackageName значение PackageNameToLoad
6270     Записывает в PackageNameToLoad значение ApplyLooseFileLocalizationPackageNameRedirects(PackageNameToLoad)
6272     Объявляет — FPackageId PackageIdToLoad = FPackageId::FromName(PackageNameToLoad);
6274     Объявляет — FName SourcePackageName;
6275     Объявляет — FPackageId RedirectedToPackageId;
6276     Если (PackageStore.GetPackageRedirectInfo(PackageIdToLoad, SourcePackageName, RedirectedToPackageId))
6278       Записывает в PackageIdToLoad значение RedirectedToPackageId
6279       Вызывает Request.PackagePath.Empty()
6280       Записывает в PackageNameToLoad значение NAME_None
6281       Записывает в UPackageName значение SourcePackageName
6285     Вызывает FPackagePath::TryFromPackageName(PackageNameToLoad, Request.PackagePath)
6286     Объявляет — EPackageExtension Extension;
6287     Если (!PackageNameToLoad.IsNone() && TryGetExistingLoadedPackagePath(PackageIdToLoad, PackageNameToLoad, Extension, PackageLoader, PackageEntry))
6289       Вызывает Request.PackagePath.SetHeaderExtension(Extension)
6290       Записывает в PackageStatus значение EPackageStoreEntryStatus::Ok
6292     Иначе
6294       Записывает в PackageStatus значение TryGetPackageInfoFromPackageStore(PackageIdToLoad, PackageNameToLoad, UPackageName, PackageEntry)
6297       Если (PackageStatus == EPackageStoreEntryStatus::Missing)
6301         Объявляет — FAsyncPackage2* Package = GetAsyncPackage(PackageIdToLoad);
6302         Если (Package)
6304           Записывает в PackageIdToLoad значение Package->Desc.PackageIdToLoad
6305           Записывает в PackageNameToLoad значение Request.PackagePath.GetPackageFName()
6306           Записывает в PackageStatus значение TryGetPackageInfoFromPackageStore(PackageIdToLoad, PackageNameToLoad, UPackageName, PackageEntry)
6310       Если (PackageStatus != EPackageStoreEntryStatus::Missing)
6312         Вызывает Request.PackagePath.SetHeaderExtension(PackageEntry.PackageExtension)
6313         Записывает в PackageLoader значение PackageEntry.LoaderType
6317     Если (!Request.CustomName.IsNone())
6319       Записывает в NameLen значение Request.CustomName.ToString(NameBuffer)
6320       Записывает в PackageNameStr значение FStringView(NameBuffer, NameLen)
6321       Если (!FPackageName::IsValidLongPackageName(PackageNameStr))
6323         Объявляет — FString NewPackageNameStr;
6324         Если (FPackageName::TryConvertFilenameToLongPackageName(FString(PackageNameStr), NewPackageNameStr))
6326           Записывает в Request.CustomName значение *NewPackageNameStr
6329       Записывает в UPackageName значение Request.CustomName
6332     Объявляет — FAsyncPackageDesc2 PackageDesc = FAsyncPackageDesc2::FromPackageRequest(Request, UPackageName, PackageIdToLoad, PackageLoader);
6333     Если (PackageStatus == EPackageStoreEntryStatus::Missing || PackageStatus == EPackageStoreEntryStatus::NotInstalled)
6335       Вызывает QueueUnresolvedPackage(ThreadState, PackageStatus, PackageDesc, MoveTemp(Request.PackageLoadedDelegate), MoveTemp(Request.PackageProgressDelegate))
6337     Иначе
6339       Объявляет — bool bInserted;
6340       Объявляет — FAsyncPackage2* Package = FindOrInsertPackage(ThreadState, PackageDesc, bInserted, nullptr, MoveTemp(Request.PackageLoadedDelegate), MoveTemp(Request.PackageProgressDelegate));
6341       Вызывает checkf(Package, TEXT("Failed to find or insert package %s"), *PackageDesc.UPackageName.ToString())
6343       Если (bInserted)
6345         Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, PackageDesc, TEXT("CreateAsyncPackages: AddPackage"), TEXT("Start loading package."))
6347         Ветка препроцессора — #if !UE_BUILD_SHIPPING
6348           Если (FileOpenLogWrapper)
6350             Вызывает FileOpenLogWrapper->AddPackageToOpenLog(*PackageDesc.UPackageName.ToString())
6353         Если (PackageStatus == EPackageStoreEntryStatus::Pending)
6355           Вызывает PendingPackages.Add(Package)
6357         Иначе
6359           Вызывает SCOPED_CUSTOM_LOADTIMER(CreateAsyncPackage)
6360           Вызывает ADD_CUSTOM_LOADTIMER_META(CreateAsyncPackage, PackageId, PackageDesc.UPackageId.Value())
6361           Вызывает ADD_CUSTOM_LOADTIMER_META(CreateAsyncPackage, PackageName, NameBuffer)
6363           Вызывает check(PackageStatus == EPackageStoreEntryStatus::Ok)
6364           Вызывает check(PackageLoader != EPackageLoader::Unknown)
6366           Если (PackageLoader == EPackageLoader::LinkerLoad)
6368             Вызывает Package->InitializeLinkerLoadState(&PackageDesc.InstancingContext)
6370           Иначе
6372             Вызывает check(PackageLoader == EPackageLoader::Zen)
6373             Записывает в Package->Desc.InstancingContext значение PackageDesc.InstancingContext
6374             Вызывает InitializeAsyncPackageFromPackageStore(ThreadState, &IoBatch, Package, PackageEntry)
6376           Вызывает Package->StartLoading(ThreadState, IoBatch)
6379       Иначе
6381         Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(Verbose, PackageDesc, TEXT("CreateAsyncPackages: UpdatePackage"), TEXT("Package is already being loaded."))
6383         Операция — --PackagesWithRemainingWorkCounter
6384         Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, PackagesWithRemainingWorkCounter)
6387       Вызывает RequestIdToPackageMap.Add(PackageDesc.RequestID, Package)
6391   Обновляет bPackagesCreated операцией |= с NumDequeued > 0
6393   Если (!NumDequeued || ThreadState.IsTimeLimitExceeded(TEXT("CreateAsyncPackagesFromQueue")))
6395     Выходит из ближайшего цикла или switch — break;
6399 Вызывает IoBatch.Issue()
6401 Возвращает bPackagesCreated
```

<a id="sym-1240387"></a>

## FEventLoadNode2::FEventLoadNode2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6404 · function

```
FEventLoadNode2::FEventLoadNode2(const FAsyncLoadEventSpec * InSpec,FAsyncPackage2 * InPackage,int32 InBarrierCount)
```

AST · строки 6404–6411

```
6405 Инициализирует — : Spec(InSpec) , Package(InPackage) , BarrierCount(InBarrierCount)
6409 Вызывает check(Spec)
6410 Вызывает check(Package)
```

<a id="sym-1240388"></a>

## FEventLoadNode2::DependsOn

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6413 · function

```
void FEventLoadNode2::DependsOn(FEventLoadNode2 * Other)
```

AST · строки 6413–6461

```
6415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependsOn)
6416 Вызывает check(!bIsDone.load(std::memory_order_relaxed))
6417 Объявляет — bool bExpected = false;
6421 Цикл с условием — while (!Other->bIsUpdatingDependencies.compare_exchange_strong(bExpected, true))
6424   Записывает в bExpected значение false
6426 Если (!Other->bIsDone.load())
6428   Операция — ++BarrierCount
6429   Если (Other->DependenciesCount == 0)
6431     Записывает в Other->SingleDependent значение this
6432     Записывает в Other->DependenciesCount значение 1
6434   Иначе
6436     Если (Other->DependenciesCount == 1)
6438       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependsOnAlloc)
6439       Объявляет — FEventLoadNode2* FirstDependency = Other->SingleDependent;
6440       Объявляет — uint32 NewDependenciesCapacity = 4;
6441       Записывает в Other->DependenciesCapacity значение NewDependenciesCapacity
6442       Записывает в Other->MultipleDependents значение Package->GetGraphAllocator().AllocArcs(NewDependenciesCapacity)
6443       Записывает в Other->MultipleDependents[0] значение FirstDependency
6445     Иначе
6445       Если (Other->DependenciesCount == Other->DependenciesCapacity)
6447         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependsOnRealloc)
6448         Объявляет — FEventLoadNode2** OriginalDependents = Other->MultipleDependents;
6449         Объявляет — uint32 OldDependenciesCapcity = Other->DependenciesCapacity;
6450         Объявляет — SIZE_T OldDependenciesSize = OldDependenciesCapcity * sizeof(FEventLoadNode2*);
6451         Объявляет — uint32 NewDependenciesCapacity = OldDependenciesCapcity * 2;
6452         Записывает в Other->DependenciesCapacity значение NewDependenciesCapacity
6453         Записывает в Other->MultipleDependents значение Package->GetGraphAllocator().AllocArcs(NewDependenciesCapacity)
6454         Вызывает FMemory::Memcpy(Other->MultipleDependents, OriginalDependents, OldDependenciesSize)
6455         Вызывает Package->GetGraphAllocator().FreeArcs(OriginalDependents, OldDependenciesCapcity)
6457     Записывает в Other->MultipleDependents[Other->DependenciesCount++] значение this
6460 Вызывает Other->bIsUpdatingDependencies.store(false)
```

<a id="sym-1240389"></a>

## FEventLoadNode2::AddBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6463 · function

```
void FEventLoadNode2::AddBarrier()
```

AST · строки 6463–6467

```
6465 Вызывает check(!bIsDone.load(std::memory_order_relaxed))
6466 Операция — ++BarrierCount
```

<a id="sym-1240390"></a>

## FEventLoadNode2::AddBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6469 · function

```
void FEventLoadNode2::AddBarrier(int32 Count)
```

AST · строки 6469–6473

```
6471 Вызывает check(!bIsDone.load(std::memory_order_relaxed))
6472 Обновляет BarrierCount операцией += с Count
```

<a id="sym-1240391"></a>

## FEventLoadNode2::ReleaseBarrier

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6475 · function

```
void FEventLoadNode2::ReleaseBarrier(FAsyncLoadingThreadState2 * ThreadState)
```

AST · строки 6475–6482

```
6477 Вызывает check(BarrierCount > 0)
6478 Если (--BarrierCount == 0)
6480   Вызывает Fire(ThreadState)
```

<a id="sym-1240392"></a>

## FAsyncLoadingThreadState2Scope::FAsyncLoadingThreadState2Scope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6487 · function

```
FAsyncLoadingThreadState2Scope::FAsyncLoadingThreadState2Scope(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6487–6491

```
6489 Вызывает check(FAsyncLoadingThreadState2::Get() == nullptr)
6490 Вызывает FAsyncLoadingThreadState2::Set(&ThreadState)
```

<a id="sym-1240393"></a>

## FAsyncLoadingThreadState2Scope::~FAsyncLoadingThreadState2Scope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6493 · function

```
FAsyncLoadingThreadState2Scope::~FAsyncLoadingThreadState2Scope()
```

AST · строки 6493–6497

```
6495 Вызывает check(FAsyncLoadingThreadState2::Get()->CurrentlyExecutingEventNodeStack.Num() == 0)
6496 Вызывает FAsyncLoadingThreadState2::Reset()
```

<a id="sym-1240394"></a>

## FAsyncLoadingThreadState2Scope::Get

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6499 · function

```
FAsyncLoadingThreadState2 & FAsyncLoadingThreadState2Scope::Get()
```

Границы Ctags · строки 6499–6502

```
6501 Возвращает *FAsyncLoadingThreadState2::Get()
```

<a id="sym-1240395"></a>

## FEventLoadNode2::ParallelLoadingWork

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6505 · function

```
void FEventLoadNode2::ParallelLoadingWork(FAsyncLoadingThreadState2 * InParentState)
```

AST · строки 6505–6541

```
6507 Ветка препроцессора — #if USING_INSTRUMENTATION
6508   Если (GDetectRaceDuringLoading)
6510     Вызывает UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads(true)
6512   Объявляет — UE::Sanitizer::RaceDetector::FRaceDetectorScope RaceDetectorScope(GDetectRaceDuringLoading, GDetectRaceGracePeriod);
6515 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
6516 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelLoadingThread);
6517 Объявляет — FAsyncLoadingThreadState2 LocalThreadState{ .ParentState = InParentState, .bIsWorkerThread = true };
6519 Объявляет — FAsyncLoadingThreadState2Scope WorkerStateScope(LocalThreadState);
6521 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
6524 Объявляет — TGuardValue GuardVisibilityFilter(ThreadContext.AsyncVisibilityFilter, EInternalObjectFlags::None);
6528 Записывает в ThreadContext.AsyncPackage значение Package
6530 Объявляет — EEventLoadNodeExecutionResult Result = Execute(LocalThreadState);
6531 Вызывает check(Result == EEventLoadNodeExecutionResult::Complete)
6533 Записывает в ThreadContext.AsyncPackage значение nullptr
6536 Вызывает check(LocalThreadState.NodesToFire.Num() == 0)
6540 Вызывает ThreadContext.GetSerializeContext()->PRIVATE_GetObjectsLoadedInternalUseOnly().Reset()
```

<a id="sym-1240396"></a>

## FEventLoadNode2::Fire

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6543 · function

```
void FEventLoadNode2::Fire(FAsyncLoadingThreadState2 * ThreadState)
```

AST · строки 6543–6585

```
6545 Если (Spec->ExecutionType == EExecutionType::Immediate && ThreadState)
6548   Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::None);
6550   Объявляет — EEventLoadNodeExecutionResult Result = Execute(*ThreadState);
6551   Вызывает check(Result == EEventLoadNodeExecutionResult::Complete)
6553   Завершает вызов без значения
6555 Иначе
6555   Если (GAllowMultithreadedLoading && Spec->ExecutionType == EExecutionType::Parallel && Package->CanRunNodeAsync(Spec))
6560     Объявляет — constexpr bool bShouldLock = true;
6562     Если (FGCCSyncObject::Get().TryLockAsync(bShouldLock))
6564       Вызывает UE::Tasks::Launch( TEXT("ParallelLoadingWork"), [this, ParentState = ThreadState]() { #if WITH_VERSE_VM Verse::FRunningContext::Create([this, ParentState](Verse::FRunningContext Context) { ParallelLoadingWork(ParentState); }); #else ParallelLoadingWork(ParentState); #endif FGCCSyncObject::Get().UnlockAsync(bShouldLock); } )
6578       Завершает вызов без значения
6584 Вызывает Spec->EventQueue->Push(ThreadState, this)
```

<a id="sym-1240397"></a>

## FEventLoadNode2::Fire::__anonf11948722202

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6567 · function

```
FEventLoadNode2::Fire::__anonf11948722202()
```

Лямбда AST · строки 6567–6575

```
6566 Захват лямбды — [this, ParentState = ThreadState]
6568 Ветка препроцессора — #if WITH_VERSE_VM
6569   Вызывает Verse::FRunningContext::Create([this, ParentState](Verse::FRunningContext Context) { ParallelLoadingWork(ParentState); })
6570   Ветка препроцессора — #else
6571     Вызывает ParallelLoadingWork(ParentState)
6574 Вызывает FGCCSyncObject::Get().UnlockAsync(bShouldLock)
```

<a id="sym-1240398"></a>

## FEventLoadNode2::Fire::__anonf11948722202::__anonf11948722302

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6569 · function

```
FEventLoadNode2::Fire::__anonf11948722202::__anonf11948722302(Verse::FRunningContext Context)
```

Лямбда AST · строки 6569–6569

```
6569 Захват лямбды — [this, ParentState]
6569 Вызывает ParallelLoadingWork(ParentState)
```

<a id="sym-1240399"></a>

## FEventLoadNode2::Execute

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6587 · function

```
EEventLoadNodeExecutionResult FEventLoadNode2::Execute(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6587–6618

```
6589 Вызывает ThreadState.MarkAsActive()
6596 Если (ThreadState.bIsWorkerThread)
6598   Вызывает Package->AddRef()
6601 Вызывает check(BarrierCount.load(std::memory_order_relaxed) == 0)
6602 Объявляет — EEventLoadNodeExecutionResult Result;
6604 Вызывает ThreadState.CurrentlyExecutingEventNodeStack.Push(this)
6605 Записывает в Result значение Spec->Func(ThreadState, Package)
6606 Вызывает ThreadState.CurrentlyExecutingEventNodeStack.Pop()
6608 Если (Result == EEventLoadNodeExecutionResult::Complete)
6610   Вызывает ProcessDependencies(ThreadState)
6613 Если (ThreadState.bIsWorkerThread)
6615   Вызывает Package->Release()
6617 Возвращает Result
```

<a id="sym-1240400"></a>

## FEventLoadNode2::ProcessDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6620 · function

```
void FEventLoadNode2::ProcessDependencies(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6620–6662

```
6624 Вызывает bIsDone.store(true)
6625 Цикл с условием — while (bIsUpdatingDependencies.load())
6627   Вызывает FPlatformProcess::Sleep(0)
6630 Если (DependenciesCount == 1)
6632   Вызывает check(SingleDependent->BarrierCount > 0)
6633   Если (--SingleDependent->BarrierCount == 0)
6635     Вызывает ThreadState.NodesToFire.Push(SingleDependent)
6638 Иначе
6638   Если (DependenciesCount != 0)
6640     Объявляет — FEventLoadNode2** Current = MultipleDependents;
6641     Объявляет — FEventLoadNode2** End = MultipleDependents + DependenciesCount;
6642     Цикл — for (; Current < End; ++Current)
6644       Объявляет — FEventLoadNode2* Dependent = *Current;
6645       Вызывает check(Dependent->BarrierCount > 0)
6646       Если (--Dependent->BarrierCount == 0)
6648         Вызывает ThreadState.NodesToFire.Push(Dependent)
6651     Вызывает Package->GetGraphAllocator().FreeArcs(MultipleDependents, DependenciesCapacity)
6653 Если (ThreadState.bShouldFireNodes)
6655   Записывает в ThreadState.bShouldFireNodes значение false
6656   Цикл с условием — while (ThreadState.NodesToFire.Num())
6658     Вызывает ThreadState.NodesToFire.Pop(EAllowShrinking::No)->Fire(&ThreadState)
6660   Записывает в ThreadState.bShouldFireNodes значение true
```

<a id="sym-1240401"></a>

## FEventLoadNode2::GetSyncLoadContextId

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6664 · function

```
uint64 FEventLoadNode2::GetSyncLoadContextId() const
```

Возвращает результат Package->GetSyncLoadContextId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6664–6667

```
6666 Возвращает Package->GetSyncLoadContextId()
```

<a id="sym-1240402"></a>

## FAsyncLoadEventQueue2::FAsyncLoadEventQueue2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6669 · function

```
FAsyncLoadEventQueue2::FAsyncLoadEventQueue2()
```

AST · строки 6669–6671

```
6670 Пустое тело функции.
```

<a id="sym-1240403"></a>

## FAsyncLoadEventQueue2::~FAsyncLoadEventQueue2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6673 · function

```
FAsyncLoadEventQueue2::~FAsyncLoadEventQueue2()
```

AST · строки 6673–6675

```
6674 Пустое тело функции.
```

<a id="sym-1240404"></a>

## FAsyncLoadEventQueue2::Push

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6677 · function

```
void FAsyncLoadEventQueue2::Push(FAsyncLoadingThreadState2 * ThreadState,FEventLoadNode2 * Node)
```

AST · строки 6677–6687

```
6679 Если (OwnerThread == ThreadState)
6681   Вызывает PushLocal(Node)
6683 Иначе
6685   Вызывает PushExternal(Node)
```

<a id="sym-1240405"></a>

## FAsyncLoadEventQueue2::PushLocal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6689 · function

```
void FAsyncLoadEventQueue2::PushLocal(FEventLoadNode2 * Node)
```

AST · строки 6689–6695

```
6691 Вызывает check(!Node->QueueStatus)
6692 Объявляет — int32 Priority = Node->Package->Desc.Priority;
6693 Записывает в Node->QueueStatus значение FEventLoadNode2::QueueStatus_Local
6694 Вызывает LocalQueue.Push(Node, Priority)
```

<a id="sym-1240406"></a>

## FAsyncLoadEventQueue2::PushExternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6697 · function

```
void FAsyncLoadEventQueue2::PushExternal(FEventLoadNode2 * Node)
```

AST · строки 6697–6715

```
6700 Объявляет — int32 Priority = Node->Package->Desc.Priority;
6701 Объявляет — FScopeLock Lock(&ExternalCritical);
6702 Вызывает check(!Node->QueueStatus)
6703 Записывает в Node->QueueStatus значение FEventLoadNode2::QueueStatus_External
6704 Вызывает ExternalQueue.Push(Node, Priority)
6705 Вызывает UpdateExternalQueueState()
6707 Если (Zenaphore)
6709   Вызывает Zenaphore->NotifyOne()
6711 Если (WakeEvent)
6713   Вызывает WakeEvent->Notify()
```

<a id="sym-1240407"></a>

## FAsyncLoadEventQueue2::PopAndExecute

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6717 · function

```
bool FAsyncLoadEventQueue2::PopAndExecute(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6717–6769

```
6720 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::None);
6722 Если (TimedOutEventNode)
6725   Объявляет — FEventLoadNode2* LocalTimedOutEventNode = TimedOutEventNode;
6726   Записывает в TimedOutEventNode значение nullptr
6728   Объявляет — EEventLoadNodeExecutionResult Result = LocalTimedOutEventNode->Execute(ThreadState);
6729   Если (Result == EEventLoadNodeExecutionResult::Timeout)
6731     Записывает в TimedOutEventNode значение LocalTimedOutEventNode
6733   Возвращает true
6736 Объявляет — bool bPopFromExternalQueue = false;
6737 Объявляет — int32 MaxPriorityInExternalQueue;
6738 Если (GetMaxPriorityInExternalQueue(MaxPriorityInExternalQueue))
6740   Если (LocalQueue.IsEmpty() || MaxPriorityInExternalQueue > LocalQueue.GetMaxPriority())
6742     Записывает в bPopFromExternalQueue значение true
6745 Объявляет — FEventLoadNode2* Node;
6746 Если (bPopFromExternalQueue)
6748   Объявляет — FScopeLock Lock(&ExternalCritical);
6749   Записывает в Node значение ExternalQueue.Pop()
6750   Вызывает check(Node)
6751   Вызывает UpdateExternalQueueState()
6753 Иначе
6755   Записывает в Node значение LocalQueue.Pop()
6757 Если (!Node)
6759   Возвращает false
6761 Записывает в Node->QueueStatus значение FEventLoadNode2::QueueStatus_None
6763 Объявляет — EEventLoadNodeExecutionResult Result = Node->Execute(ThreadState);
6764 Если (Result == EEventLoadNodeExecutionResult::Timeout)
6766   Записывает в TimedOutEventNode значение Node
6768 Возвращает true
```

<a id="sym-1240408"></a>

## FAsyncLoadEventQueue2::ExecuteSyncLoadEvents

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6771 · function

```
bool FAsyncLoadEventQueue2::ExecuteSyncLoadEvents(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 6771–6831

```
6774 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::None);
6776 Вызывает check(!ThreadState.SyncLoadContextStack.IsEmpty())
6777 Объявляет — FAsyncLoadingSyncLoadContext& SyncLoadContext = *ThreadState.SyncLoadContextStack.Top();
6779 Объявляет — int32 ThisCallCounter = ++ExecuteSyncLoadEventsCallCounter;
6781 Объявляет — auto ShouldExecuteNode = [&SyncLoadContext](FEventLoadNode2& Node) -> bool { return Node.Package->SyncLoadContextId >= SyncLoadContext.ContextId; };
6786 Объявляет — bool bDidSomething = false;
6787 Если (TimedOutEventNode && ShouldExecuteNode(*TimedOutEventNode))
6790   Объявляет — FEventLoadNode2* LocalTimedOutEventNode = TimedOutEventNode;
6791   Записывает в TimedOutEventNode значение nullptr
6793   Объявляет — EEventLoadNodeExecutionResult Result = LocalTimedOutEventNode->Execute(ThreadState);
6794   Вызывает check(Result == EEventLoadNodeExecutionResult::Complete)
6795   Записывает в bDidSomething значение true
6798 Объявляет — int32 MaxPriorityInExternalQueue;
6799 Объявляет — bool bTakeFromExternalQueue = GetMaxPriorityInExternalQueue(MaxPriorityInExternalQueue) && MaxPriorityInExternalQueue == MAX_int32;
6800 Если (bTakeFromExternalQueue)
6802   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MergeIntoLocalQueue)
6805   Объявляет — FScopeLock Lock(&ExternalCritical);
6806   Вызывает ExternalQueue.MergeInto(LocalQueue, MAX_int32)
6807   Вызывает UpdateExternalQueueState()
6809 Цикл — for (auto It = LocalQueue.CreateIterator(MAX_int32); It; ++It)
6811   Объявляет — FEventLoadNode2& Node = *It;
6812   Если (ShouldExecuteNode(Node))
6814     Вызывает It.RemoveCurrent()
6815     Записывает в Node.QueueStatus значение FEventLoadNode2::QueueStatus_None
6816     Объявляет — EEventLoadNodeExecutionResult Result = Node.Execute(ThreadState);
6817     Вызывает check(Result == EEventLoadNodeExecutionResult::Complete)
6818     Если (ExecuteSyncLoadEventsCallCounter != ThisCallCounter)
6821       Возвращает true
6823     Записывает в bDidSomething значение true
6826 Если (!bDidSomething && ThreadState.bIsAsyncLoadingThread)
6828   Возвращает PopAndExecute(ThreadState)
6830 Возвращает bDidSomething
```

<a id="sym-1240409"></a>

## FAsyncLoadEventQueue2::ExecuteSyncLoadEvents::__anonf11948722402

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6782 · function

```
bool FAsyncLoadEventQueue2::ExecuteSyncLoadEvents::__anonf11948722402(FEventLoadNode2& Node)
```

Лямбда AST · строки 6782–6784

```
6781 Захват лямбды — [&SyncLoadContext]
6783 Возвращает Node.Package->SyncLoadContextId >= SyncLoadContext.ContextId
```

<a id="sym-1240410"></a>

## FAsyncLoadEventQueue2::UpdatePackagePriority

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6833 · function

```
void FAsyncLoadEventQueue2::UpdatePackagePriority(FAsyncPackage2 * Package)
```

AST · строки 6833–6856

```
6835 Объявляет — FScopeLock Lock(&ExternalCritical);
6836 Объявляет — auto ReprioritizeNode = [this](FEventLoadNode2& Node) { if (Node.Spec->EventQueue == this && Node.Priority < Node.Package->Desc.Priority) { if (Node.QueueStatus == FEventLoadNode2::QueueStatus_Local) { LocalQueue.Reprioritize(&Node, Node.Package->Desc.Priority); } else if (Node.QueueStatus == FEventLoadNode2::QueueStatus_External) { ExternalQueue.Reprioritize(&Node, Node.Package->Desc.Priority); } } };
6851 Перебор — for (FEventLoadNode2& Node : Package->PackageNodes)
6853   Вызывает ReprioritizeNode(Node)
6855 Вызывает UpdateExternalQueueState()
```

<a id="sym-1240411"></a>

## FAsyncLoadEventQueue2::UpdatePackagePriority::__anonf11948722502

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6837 · function

```
FAsyncLoadEventQueue2::UpdatePackagePriority::__anonf11948722502(FEventLoadNode2& Node)
```

Лямбда AST · строки 6837–6849

```
6836 Захват лямбды — [this]
6838 Если (Node.Spec->EventQueue == this && Node.Priority < Node.Package->Desc.Priority)
6840   Если (Node.QueueStatus == FEventLoadNode2::QueueStatus_Local)
6842     Вызывает LocalQueue.Reprioritize(&Node, Node.Package->Desc.Priority)
6844   Иначе
6844     Если (Node.QueueStatus == FEventLoadNode2::QueueStatus_External)
6846       Вызывает ExternalQueue.Reprioritize(&Node, Node.Package->Desc.Priority)
```

<a id="sym-1240412"></a>

## FAsyncPackage2::GetSerializeContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6858 · function

```
FUObjectSerializeContext * FAsyncPackage2::GetSerializeContext()
```

AST · строки 6858–6861

```
6860 Возвращает FUObjectThreadContext::Get().GetSerializeContext()
```

<a id="sym-1240413"></a>

## FAsyncPackage2::SetupScriptDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6863 · function

```
void FAsyncPackage2::SetupScriptDependencies()
```

AST · строки 6863–6882

```
6865 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetupScriptDependencies)
6870 Объявляет — TArray<UClass*, TInlineAllocator<8>> UnresolvedCDOs;
6871 Вызывает ImportStore.GetUnresolvedCDOs(HeaderData, UnresolvedCDOs)
6872 Ветка препроцессора — #if WITH_EDITOR
6873   Если (OptionalSegmentHeaderData.IsSet())
6875     Вызывает ImportStore.GetUnresolvedCDOs(*OptionalSegmentHeaderData, UnresolvedCDOs)
6878 Если (!UnresolvedCDOs.IsEmpty())
6880   Вызывает AsyncLoadingThread.AddPendingCDOs(this, UnresolvedCDOs)
```

<a id="sym-1240414"></a>

## FGlobalImportStore::FindAllScriptObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6884 · function

```
void FGlobalImportStore::FindAllScriptObjects(bool bVerifyOnly)
```

AST · строки 6884–6952

```
6886 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalImportStore::FindAllScriptObjects)
6888 Объявляет — TStringBuilder<FName::StringBufferSize> Name;
6889 Объявляет — TArray<UObject*> Objects;
6890 Объявляет — FRuntimeScriptPackages ScriptPackages;
6891 Вызывает FindAllRuntimeScriptPackages(ScriptPackages)
6893 Объявляет — auto FindAllScriptObjectsInPackages = [this, bVerifyOnly, &Name, &Objects](const TArray<UPackage*>& InPackages, bool bIsVerseVNIPackage) { for (UPackage* Package : InPackages) { #if WITH_EDITOR Name.Reset(); Package->GetPathName(nullptr, Name); FPackageObjectIndex PackageGlobalImportIndex = FPackageObjectIndex::FromScriptPath(Name); if (bVerifyOnly) { if (!ScriptObjects.Contains(PackageGlobalImportIndex)) { UE_LOGF(LogStreaming, Display, "Script package %ls (0x%016llX) is missing a NotifyRegistrationEvent from the initial load phase.", *Package->GetFullName(), PackageGlobalImportIndex.Value()); } } else { ScriptObjects.Add(PackageGlobalImportIndex, Package); } #endif Objects.Reset(); GetObjectsWithOuter(Package, Objects, EGetObjectsFlags::IncludeNestedObjects); for (UObject* Object : Objects) { if (Object->HasAnyFlags(RF_Public)) { // Unlike things in /Scripts/, with Verse VNI objects, there is a mix of UHT generated types, which will always be // available, and Verse compiler generated types which need to be cooked and packaged. We don't want the compiler // generated types to be included in this collection. if (bIsVerseVNIPackage && !Verse::VerseVM::IsUHTGeneratedVerseVNIObject(Object)) { continue; } Name.Reset(); Object->GetPathName(nullptr, Name); FPackageObjectIndex GlobalImportIndex = FPackageObjectIndex::FromScriptPath(Name); if (bVerifyOnly) { if (!ScriptObjects.Contains(GlobalImportIndex)) { UE_LOGF(LogStreaming, Warning, "Script object %ls (0x%016llX) is missing a NotifyRegistrationEvent from the initial load phase.", *Object->GetFullName(), GlobalImportIndex.Value()); } } else { ScriptObjects.Add(GlobalImportIndex, Object); } } } } };
6950 Вызывает FindAllScriptObjectsInPackages(ScriptPackages.Script, false)
6951 Вызывает FindAllScriptObjectsInPackages(ScriptPackages.VerseVNI, true)
```

<a id="sym-1240415"></a>

## FGlobalImportStore::FindAllScriptObjects::__anonf11948722602

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6894 · function

```
FGlobalImportStore::FindAllScriptObjects::__anonf11948722602(const TArray<UPackage*>& InPackages, bool bIsVerseVNIPackage)
```

Лямбда AST · строки 6894–6948

```
6893 Захват лямбды — [this, bVerifyOnly, &Name, &Objects]
6895 Перебор — for (UPackage* Package : InPackages)
6897   Ветка препроцессора — #if WITH_EDITOR
6898     Вызывает Name.Reset()
6899     Вызывает Package->GetPathName(nullptr, Name)
6900     Объявляет — FPackageObjectIndex PackageGlobalImportIndex = FPackageObjectIndex::FromScriptPath(Name);
6902     Если (bVerifyOnly)
6904       Если (!ScriptObjects.Contains(PackageGlobalImportIndex))
6906         Вызывает UE_LOGF(LogStreaming, Display, "Script package %ls (0x%016llX) is missing a NotifyRegistrationEvent from the initial load phase.", *Package->GetFullName(), PackageGlobalImportIndex.Value())
6911     Иначе
6913       Вызывает ScriptObjects.Add(PackageGlobalImportIndex, Package)
6916   Вызывает Objects.Reset()
6917   Вызывает GetObjectsWithOuter(Package, Objects, EGetObjectsFlags::IncludeNestedObjects)
6918   Перебор — for (UObject* Object : Objects)
6920     Если (Object->HasAnyFlags(RF_Public))
6925       Если (bIsVerseVNIPackage && !Verse::VerseVM::IsUHTGeneratedVerseVNIObject(Object))
6927         Переходит к следующей итерации — continue;
6929       Вызывает Name.Reset()
6930       Вызывает Object->GetPathName(nullptr, Name)
6931       Объявляет — FPackageObjectIndex GlobalImportIndex = FPackageObjectIndex::FromScriptPath(Name);
6932       Если (bVerifyOnly)
6934         Если (!ScriptObjects.Contains(GlobalImportIndex))
6936           Вызывает UE_LOGF(LogStreaming, Warning, "Script object %ls (0x%016llX) is missing a NotifyRegistrationEvent from the initial load phase.", *Object->GetFullName(), GlobalImportIndex.Value())
6941       Иначе
6943         Вызывает ScriptObjects.Add(GlobalImportIndex, Object)
```

<a id="sym-1240416"></a>

## FCookedScriptObjectsDebug::FCookedScriptObjectsDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6956 · function

```
FCookedScriptObjectsDebug::FCookedScriptObjectsDebug()
```

AST · строки 6956–6964

```
6958 Если (FPlatformProperties::RequiresCookedData())
6962   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.AddRaw(this, &FCookedScriptObjectsDebug::OnCompiledInUObjectsRegistered)
```

<a id="sym-1240417"></a>

## FCookedScriptObjectsDebug::~FCookedScriptObjectsDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6966 · function

```
FCookedScriptObjectsDebug::~FCookedScriptObjectsDebug()
```

Передаёт управление FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 6966–6969

```
6968 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.RemoveAll(this)
```

<a id="sym-1240418"></a>

## FCookedScriptObjectsDebug::OnCompiledInUObjectsRegistered

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6971 · function

```
void FCookedScriptObjectsDebug::OnCompiledInUObjectsRegistered(FName,ECompiledInUObjectsRegisteredStatus Status)
```

AST · строки 6971–6981

```
6973 Если (Status == ECompiledInUObjectsRegisteredStatus::PreCDO)
6975   Если (GEnableScriptImportsDebugging)
6977     Вызывает LoadDebugData()
6979   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.RemoveAll(this)
```

<a id="sym-1240419"></a>

## FCookedScriptObjectsDebug::LoadDebugData

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 6983 · function

```
void FCookedScriptObjectsDebug::LoadDebugData()
```

AST · строки 6983–7019

```
6985 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCookedScriptObjectsDebug::LoadDebugData)
6987 Объявляет — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
6988 Объявляет — FIoChunkId ChunkId = CreateIoChunkId(0, 0, EIoChunkType::ScriptObjects);
6991 Если (!IoDispatcher.DoesChunkExist(ChunkId))
6993   Завершает вызов без значения
6996 Объявляет — FIoBatch IoBatch = IoDispatcher.NewBatch();
6997 Объявляет — FIoRequest Request = IoBatch.Read(ChunkId, FIoReadOptions(), IoDispatcherPriority_Max);
6998 Объявляет — FEventRef Event;
6999 Вызывает IoBatch.IssueAndTriggerEvent(Event.Get())
7000 Вызывает Event->Wait()
7002 Если (const FIoBuffer* Buffer = Request.GetResult())
7004   Объявляет — FLargeMemoryReader Ar(Buffer->Data(), Buffer->DataSize());
7005   Объявляет — TArray<FDisplayNameEntryId> NameMap = LoadNameBatch(Ar);
7006   Объявляет — int32 NumObjects = 0;
7007   Операция — Ar << NumObjects
7008   Вызывает Objects.Reserve(NumObjects)
7009   Объявляет — TConstArrayView<FScriptObjectEntry> Entries = MakeConstArrayView(reinterpret_cast<const FScriptObjectEntry*>(Buffer->Data() + Ar.Tell()), NumObjects);
7011   Перебор — for (const FScriptObjectEntry& Entry : Entries)
7013     Объявляет — FName Name = NameMap[Entry.Mapped.GetIndex()].ToName(Entry.Mapped.GetNumber());
7014     Вызывает Objects.Emplace(Entry.GlobalIndex, { FMinimalName(Name), Entry.OuterIndex })
7016   Вызывает UE_LOGF(LogStreaming, Log, "AsyncLoading2 - LoadDebugData: Loaded %d cooked script object entries (%.2f KB)", Objects.Num(), (float)Objects.GetAllocatedSize() / 1024.f)
```

<a id="sym-1240420"></a>

## FCookedScriptObjectsDebug::TrimDebugData

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7021 · function

```
void FCookedScriptObjectsDebug::TrimDebugData(const TAsyncLoadingStripedMap<4,FPackageObjectIndex,UObject * > & RuntimeScriptObjects)
```

AST · строки 7021–7096

```
7023 Если (!IsEnabled())
7025   Завершает вызов без значения
7027 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCookedScriptObjectsDebug::TrimDebugData)
7030 Объявляет — const int32 Num = Objects.Num();
7031 Объявляет — TBitArray<> Remove(false, Num);
7032 Объявляет — TBitArray<> Visited(false, Num);
7034 Объявляет — int32 NumRemaining = Num;
7035 Объявляет — TFunction<void(int32)> KeepOuters = [this, &KeepOuters, &Remove, &Visited, &NumRemaining](int32 I) { if (!Visited[I]) { Visited[I] = true; if (Remove[I]) { ++NumRemaining; Remove[I] = false; } const TPair<FMinimalName, FPackageObjectIndex>& Entry = Objects.Get(FSetElementId::FromInteger(I)).Value; if (!Entry.Value.IsNull()) { FSetElementId OuterId = Objects.FindId(Entry.Value); KeepOuters(OuterId.AsInteger()); } } };
7054 Вызывает RuntimeScriptObjects.ForEach( [this, &Remove, &NumRemaining](const TPair<FPackageObjectIndex, UObject*>& Runtime) { FSetElementId Id = Objects.FindId(Runtime.Key); if (Id.IsValidId()) { Remove[Id.AsInteger()] = true; --NumRemaining; } } )
7067 Цикл — for (int I = 0; I < Num; ++I)
7069   Если (!Remove[I])
7071     Вызывает KeepOuters(I)
7076 Если (NumRemaining != Num)
7078   Объявляет — TMap<FPackageObjectIndex, TPair<FMinimalName, FPackageObjectIndex>> RemainingObjects;
7079   Вызывает RemainingObjects.Reserve(NumRemaining)
7081   Цикл — for (int I = 0; I < Num; ++I)
7083     Если (!Remove[I])
7085       Вызывает RemainingObjects.Add(Objects.Get(FSetElementId::FromInteger(I)))
7089   Вызывает check(RemainingObjects.Num() == NumRemaining)
7091   Вызывает Swap(RemainingObjects, Objects)
7094 Вызывает UE_LOGF(LogStreaming, Log, "AsyncLoading2 - TrimDebugData: Kept %d/%d cooked script object entries (%.2f KB)", NumRemaining, Num, (float)Objects.GetAllocatedSize() / 1024.f)
```

<a id="sym-1240421"></a>

## FCookedScriptObjectsDebug::TrimDebugData::__anonf11948722702

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7036 · function

```
FCookedScriptObjectsDebug::TrimDebugData::__anonf11948722702(int32 I)
```

Лямбда AST · строки 7036–7052

```
7035 Захват лямбды — [this, &KeepOuters, &Remove, &Visited, &NumRemaining]
7037 Если (!Visited[I])
7039   Записывает в Visited[I] значение true
7040   Если (Remove[I])
7042     Операция — ++NumRemaining
7043     Записывает в Remove[I] значение false
7045   Объявляет — const TPair<FMinimalName, FPackageObjectIndex>& Entry = Objects.Get(FSetElementId::FromInteger(I)).Value;
7046   Если (!Entry.Value.IsNull())
7048     Объявляет — FSetElementId OuterId = Objects.FindId(Entry.Value);
7049     Вызывает KeepOuters(OuterId.AsInteger())
```

<a id="sym-1240422"></a>

## FCookedScriptObjectsDebug::TrimDebugData::__anonf11948722802

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7056 · function

```
FCookedScriptObjectsDebug::TrimDebugData::__anonf11948722802(const TPair<FPackageObjectIndex, UObject*>& Runtime)
```

Лямбда AST · строки 7056–7063

```
7055 Захват лямбды — [this, &Remove, &NumRemaining]
7057 Объявляет — FSetElementId Id = Objects.FindId(Runtime.Key);
7058 Если (Id.IsValidId())
7060   Записывает в Remove[Id.AsInteger()] значение true
7061   Операция — --NumRemaining
```

<a id="sym-1240423"></a>

## FCookedScriptObjectsDebug::GetPathNameInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7098 · function

```
void FCookedScriptObjectsDebug::GetPathNameInternal(const TPair<FMinimalName,FPackageObjectIndex> & Entry,FStringBuilderBase & PathName,int32 & NumParts) const
```

AST · строки 7098–7121

```
7100 Объявляет — const TPair<FMinimalName, FPackageObjectIndex>* Outer = Objects.Find(Entry.Value);
7101 Если (Outer)
7103   Вызывает GetPathNameInternal(*Outer, PathName, NumParts)
7105   Если (NumParts == 1)
7107     Вызывает PathName.AppendChar('.')
7109   Иначе
7109     Если (NumParts == 2)
7111       Вызывает PathName.AppendChar(SUBOBJECT_DELIMITER_CHAR)
7113     Иначе
7113       Если (NumParts > 2)
7116         Вызывает PathName.AppendChar('?')
7119 Вызывает FName(Entry.Key).AppendString(PathName)
7120 Операция — ++NumParts
```

<a id="sym-1240424"></a>

## FCookedScriptObjectsDebug::GetPathName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7123 · function

```
FString FCookedScriptObjectsDebug::GetPathName(FPackageObjectIndex Index) const
```

AST · строки 7123–7134

```
7125 Объявляет — const TPair<FMinimalName, FPackageObjectIndex>* Entry = Objects.Find(Index);
7126 Если (Entry)
7128   Объявляет — TStringBuilder<256> PathName;
7129   Объявляет — int32 NumParts = 0;
7130   Вызывает GetPathNameInternal(*Entry, PathName, NumParts)
7131   Возвращает PathName.ToString()
7133 Возвращает FString()
```

<a id="sym-1240425"></a>

## FGlobalImportStore::RegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7138 · function

```
void FGlobalImportStore::RegistrationComplete()
```

AST · строки 7138–7156

```
7140 Ветка препроцессора — #if WITH_EDITOR
7142   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindAllScriptObjects)
7143   Вызывает FindAllScriptObjects(/*bVerifyOnly*/false)
7145   Ветка препроцессора — #elif DO_CHECK
7147     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindAllScriptObjectsVerify)
7148     Вызывает FindAllScriptObjects(/*bVerifyOnly*/true)
7152 Вызывает ScriptObjects.Shrink()
7153 Ветка препроцессора — #if ALT2_ENABLE_SCRIPT_IMPORTS_DEBUGGING
7154   Вызывает CookedScriptObjectsDebug.TrimDebugData(ScriptObjects)
```

<a id="sym-1240426"></a>

## FAsyncPackage2::ImportPackagesRecursiveInner

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7158 · function

```
void FAsyncPackage2::ImportPackagesRecursiveInner(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch,FPackageStore & PackageStore,FAsyncPackageHeaderData & Header)
```

AST · строки 7158–7441

```
7160 Объявляет — const TArrayView<FPackageId>& ImportedPackageIds = Header.ImportedPackageIds;
7161 Объявляет — const int32 ImportedPackageCount = ImportedPackageIds.Num();
7162 Если (!ImportedPackageCount)
7164   Завершает вызов без значения
7166 Объявляет — TArray<FName>& ImportedPackageNames = Header.ImportedPackageNames;
7167 Объявляет — bool bHasImportedPackageNames = !ImportedPackageNames.IsEmpty();
7168 Вызывает check(ImportedPackageNames.Num() == 0 || ImportedPackageNames.Num() == ImportedPackageCount)
7169 Цикл — for (int32 LocalImportedPackageIndex = 0; LocalImportedPackageIndex < ImportedPackageCount; ++LocalImportedPackageIndex)
7171   Объявляет — FPackageId ImportedPackageId = ImportedPackageIds[LocalImportedPackageIndex];
7172   Объявляет — EPackageStoreEntryStatus ImportedPackageStatus = EPackageStoreEntryStatus::Missing;
7173   Объявляет — EPackageLoader ImportedPackageLoader = EPackageLoader::Unknown;
7174   Объявляет — FPackageStoreEntry ImportedPackageEntry;
7175   Объявляет — FName ImportedPackageUPackageName = bHasImportedPackageNames ? ImportedPackageNames[LocalImportedPackageIndex] : NAME_None;
7176   Объявляет — FName ImportedPackageNameToLoad = ImportedPackageUPackageName;
7177   Объявляет — FPackageId ImportedPackageIdToLoad = ImportedPackageId;
7179   Если (GAllowPackageRedirectorSupport)
7181     Если (!ImportedPackageNameToLoad.IsNone())
7184       Объявляет — const FName NewPackageNameToLoad = ApplyPackageNameRedirections(ImportedPackageNameToLoad);
7185       Если (ImportedPackageNameToLoad != NewPackageNameToLoad)
7187         Записывает в ImportedPackageNameToLoad значение NewPackageNameToLoad
7188         Записывает в ImportedPackageIdToLoad значение FPackageId::FromName(ImportedPackageNameToLoad)
7189         Записывает в ImportedPackageUPackageName значение ImportedPackageNameToLoad
7190         Записывает в ImportedPackageId значение ImportedPackageIdToLoad
7192         Записывает в ImportedPackageIds[LocalImportedPackageIndex] значение ImportedPackageId
7193         Записывает в ImportedPackageNames[LocalImportedPackageIndex] значение ImportedPackageUPackageName
7198   Объявляет — bool bIsInstanced = false;
7199   Если (bHasImportedPackageNames && LinkerLoadState.IsSet())
7202     Объявляет — const FLinkerInstancingContext& InstancingContext = LinkerLoadState->Linker->GetInstancingContext();
7203     Записывает в ImportedPackageUPackageName значение InstancingContext.RemapPackage(ImportedPackageNameToLoad)
7204     Если (ImportedPackageUPackageName != ImportedPackageNameToLoad)
7206       Записывает в bIsInstanced значение true
7207       Если (ImportedPackageUPackageName.IsNone())
7209         Записывает в ImportedPackageIdToLoad значение FPackageId::FromName(NAME_None)
7210         Записывает в ImportedPackageNameToLoad значение NAME_None
7212       Записывает в ImportedPackageId значение FPackageId::FromName(ImportedPackageUPackageName)
7214       Записывает в ImportedPackageIds[LocalImportedPackageIndex] значение ImportedPackageId
7215       Записывает в ImportedPackageNames[LocalImportedPackageIndex] значение ImportedPackageUPackageName
7218   Иначе
7221     Объявляет — const FLinkerInstancingContext& InstancingContext = Desc.InstancingContext;
7223     Объявляет — FPackageId RemappedImportedPackageId = InstancingContext.RemapPackageId(ImportedPackageId);
7225     Если (RemappedImportedPackageId != ImportedPackageId)
7227       Записывает в bIsInstanced значение true
7228       Записывает в ImportedPackageId значение RemappedImportedPackageId
7230       Записывает в ImportedPackageIds[LocalImportedPackageIndex] значение ImportedPackageId
7236   Объявляет — FName LocalizedPackageNameToLoad = ApplyLooseFileLocalizationPackageNameRedirects(ImportedPackageNameToLoad);
7237   Если (LocalizedPackageNameToLoad != ImportedPackageNameToLoad)
7240     Записывает в ImportedPackageNameToLoad значение LocalizedPackageNameToLoad
7241     Записывает в ImportedPackageIdToLoad значение FPackageId::FromName(ImportedPackageNameToLoad)
7246   Объявляет — FName SourcePackageName;
7247   Объявляет — FPackageId RedirectedToPackageId;
7248   Если (PackageStore.GetPackageRedirectInfo(ImportedPackageIdToLoad, SourcePackageName, RedirectedToPackageId))
7250     Если (ImportedPackageUPackageName.IsNone())
7252       Записывает в ImportedPackageUPackageName значение SourcePackageName
7254     Записывает в ImportedPackageIdToLoad значение RedirectedToPackageId
7255     Записывает в ImportedPackageNameToLoad значение NAME_None
7259   Объявляет — FPackagePath ImportedPackagePath;
7260   Объявляет — EPackageLoader PackageLoader = EPackageLoader::Zen;
7261   Объявляет — EPackageExtension ImportedPackageExtension = EPackageExtension::Unspecified;
7263   Вызывает FPackagePath::TryFromPackageName(ImportedPackageNameToLoad, ImportedPackagePath)
7264   Записывает в PackageLoader значение LinkerLoadState.IsSet() ? EPackageLoader::LinkerLoad : PackageLoader
7266   Если (!ImportedPackageNameToLoad.IsNone() && AsyncLoadingThread.TryGetExistingLoadedPackagePath(ImportedPackageId, ImportedPackageNameToLoad, ImportedPackageExtension, ImportedPackageLoader, ImportedPackageEntry))
7268     Записывает в ImportedPackageStatus значение EPackageStoreEntryStatus::Ok
7270   Иначе
7272     Записывает в ImportedPackageStatus значение AsyncLoadingThread.TryGetPackageInfoFromPackageStore(ImportedPackageIdToLoad, ImportedPackageNameToLoad, ImportedPackageUPackageName, ImportedPackageEntry)
7273     Если (ImportedPackageStatus != EPackageStoreEntryStatus::Missing)
7275       Записывает в ImportedPackageExtension значение ImportedPackageEntry.PackageExtension
7276       Записывает в ImportedPackageLoader значение ImportedPackageEntry.LoaderType
7278     Иначе
7280       Записывает в ImportedPackageLoader значение EPackageLoader::Unknown
7283   Вызывает ImportedPackagePath.SetHeaderExtension(ImportedPackageExtension)
7285   Объявляет — FAsyncPackage2* ImportedPackage = nullptr;
7286   Объявляет — bool bInserted = false;
7287   Объявляет — bool bIsFullyLoaded = false;
7291   Объявляет — FWriteLockedPackageRef ImportedPackageRef = ImportStore.AddImportedPackageReference(ImportedPackageId, ImportedPackageUPackageName, ImportedPackageLoader, ImportedPackagePath.GetHeaderExtension());
7292   Вызывает checkf((ImportedPackageStatus == EPackageStoreEntryStatus::Missing || ImportedPackageStatus == EPackageStoreEntryStatus::NotInstalled) || ImportedPackageRef->GetPackageLoader() == ImportedPackageLoader, TEXT("ImportPackageStatus=%s, ImportedPackageRef.GetPackageLoader()=%s, ImportedPackageLoader=%s"), LexToString(ImportedPackageStatus), LexToString(ImportedPackageRef->GetPackageLoader()), LexToString(ImportedPackageLoader))
7296   Вызывает checkf((ImportedPackageStatus == EPackageStoreEntryStatus::Missing || ImportedPackageStatus == EPackageStoreEntryStatus::NotInstalled) || ImportedPackageRef->GetPackageHeaderExtension() == ImportedPackagePath.GetHeaderExtension(), TEXT("ImportPackageStatus=%s, ImportedPackageRef.GetPackageHeaderExtension()=%s, ImportedPackagePath.GetHeaderExtension()=%s"), LexToString(ImportedPackageStatus), LexToString(ImportedPackageRef->GetPackageHeaderExtension()), LexToString(ImportedPackagePath.GetHeaderExtension()))
7301   Записывает в bIsFullyLoaded значение ImportedPackageRef->AreAllPublicExportsLoaded()
7303   Если (ImportedPackageLoader == EPackageLoader::LinkerLoad && (!ImportedPackageRef->HasPackage() || (!ImportedPackageRef->GetPackage()->GetLinker() && !ImportedPackageRef->GetPackage()->HasAnyPackageFlags(PKG_InMemoryOnly))))
7307     Записывает в bIsFullyLoaded значение false
7310   Объявляет — const bool bIsNotInstalled = ImportedPackageStatus == EPackageStoreEntryStatus::NotInstalled;
7311   Объявляет — const bool bIsMissing = ImportedPackageStatus == EPackageStoreEntryStatus::Missing;
7312   Если (bIsFullyLoaded)
7314     Записывает в ImportedPackage значение AsyncLoadingThread.GetAsyncPackage(ImportedPackageId)
7315     Если (!ImportedPackage)
7317       Переходит к следующей итерации — continue;
7319     Записывает в bInserted значение false
7321   Иначе
7321     Если (bIsNotInstalled)
7323       Вызывает UE_ASYNC_PACKAGE_LOG(Log, Desc, TEXT("ImportPackages: SkipPackage"), TEXT("Skipping imported package %s (0x%s) because it or one of its dependencies is not installed"), *ImportedPackageNameToLoad.ToString(), *LexToString(ImportedPackageId))
7325       Вызывает ImportedPackageRef->SetIsNotInstalledPackage()
7326       Переходит к следующей итерации — continue;
7328     Иначе
7328       Если (bIsMissing)
7330         Если (!ImportedPackageRef->HasPackage())
7332           Вызывает UE_ASYNC_PACKAGE_LOG(Log, Desc, TEXT("ImportPackages: SkipPackage"), TEXT("Skipping non mounted imported package %s (0x%s)"), *ImportedPackageNameToLoad.ToString(), *LexToString(ImportedPackageId))
7334           Если (!FLinkerLoad::IsKnownMissingPackage(ImportedPackageNameToLoad))
7336             Объявляет — FName PackagePathToLoadName = Desc.PackagePathToLoad.GetPackageFName();
7337             Вызывает ExecuteOnGameThread(TEXT("GetExplanationForUnavailablePackage"), [ImportedPackageNameToLoad, ImportedPackageId, PackagePathToLoadName]() { FString ImportedPackageNameToLoadString = ImportedPackageNameToLoad.ToString(); FString PackagePathToLoadString = PackagePathToLoadName.ToString(); TStringBuilder<2048> Explanation; FPackageName::GetExplanationForUnavailablePackage(ImportedPackageNameToLoad, Explanation); if (Explanation.Len()) { FMessageLog("LoadErrors").Info(FText::FormatNamed(NSLOCTEXT("Core", "AsyncLoading_SkippedPackage_Explanation", "While trying to load package {MissingPackage}, a dependent package {DependentPackage} ({DependentPackageId}) was not available. Additional explanatory information follows:\n{Explanation}"), TEXT("MissingPackage"), FText::FromString(PackagePathToLoadString), TEXT("DependentPackage"), FText::FromString(ImportedPackageNameToLoadString), TEXT("DependentPackageId"), FText::FromString(LexToString(ImportedPackageId)), TEXT("Explanation"), FText::FromString(Explanation.ToString()))); } else { FMessageLog("LoadErrors").Info(FText::FormatNamed(NSLOCTEXT("Core", "AsyncLoading_SkippedPackage_NoExplanation", "While trying to load package {MissingPackage}, a dependent package {DependentPackage} ({DependentPackageId}) was not available. No additional explanation was available."), TEXT("MissingPackage"), FText::FromString(PackagePathToLoadString), TEXT("DependentPackage"), FText::FromString(ImportedPackageNameToLoadString), TEXT("DependentPackageId"), FText::FromString(LexToString(ImportedPackageId)))); } return false; })
7362           Вызывает ImportedPackageRef->SetIsMissingPackage()
7364         Переходит к следующей итерации — continue;
7366       Иначе
7369         Вызывает ImportedPackageRef.Reset()
7370         Объявляет — FAsyncPackageDesc2 PackageDesc = FAsyncPackageDesc2::FromPackageImport(Desc, ImportedPackageUPackageName, ImportedPackageId, ImportedPackageIdToLoad, MoveTemp(ImportedPackagePath), ImportedPackageLoader);
7371         Записывает в ImportedPackage значение AsyncLoadingThread.FindOrInsertPackage(ThreadState, PackageDesc, bInserted, this)
7375   Вызывает checkf(ImportedPackage, TEXT("Failed to find or insert imported package with id '%s'"), *FormatPackageId(ImportedPackageId))
7376   Вызывает TRACE_LOADTIME_ASYNC_PACKAGE_IMPORT_DEPENDENCY(this, ImportedPackage)
7378   Если (bInserted)
7380     Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Desc, TEXT("ImportPackages: AddPackage"), TEXT("Start loading imported package with id '%s'"), *FormatPackageId(ImportedPackageId))
7382     Операция — ++AsyncLoadingThread.PackagesWithRemainingWorkCounter
7383     Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, AsyncLoadingThread.PackagesWithRemainingWorkCounter)
7386     Вызывает ImportedPackage->AddRef()
7388   Иначе
7390     Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("ImportPackages: UpdatePackage"), TEXT("Imported package with id '%s' is already being loaded."), *FormatPackageId(ImportedPackageId))
7395     Если (!ImportedPackage->TryAddRef())
7397       Вызывает ensureMsgf(bIsFullyLoaded, TEXT("Found a package being destructed that is not marked as fully loaded"))
7398       Переходит к следующей итерации — continue;
7402   Записывает в Header.ImportedAsyncPackagesView[LocalImportedPackageIndex] значение ImportedPackage
7404   Если (PackageLoader != ImportedPackageLoader)
7406     Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("ImportPackages: AddDependency"), TEXT("Adding package dependency to %s import '%s'."), LexToString(ImportedPackageLoader), *ImportedPackage->Desc.UPackageName.ToString())
7411     Вызывает GetPackageNode(Package_DependenciesReady).DependsOn(&ImportedPackage->GetPackageNode(Package_ExportsSerialized))
7414   Если (bInserted)
7416     Если (ImportedPackageStatus == EPackageStoreEntryStatus::Pending)
7418       Вызывает AsyncLoadingThread.PendingPackages.Add(ImportedPackage)
7420     Иначе
7422       Вызывает check(ImportedPackageStatus == EPackageStoreEntryStatus::Ok)
7424       Если (ImportedPackageLoader == EPackageLoader::LinkerLoad)
7427         Вызывает ImportedPackage->InitializeLinkerLoadState(bIsInstanced ? &LinkerLoadState->Linker->GetInstancingContext() : nullptr)
7429       Иначе
7431         Если (bIsInstanced)
7433           Записывает в ImportedPackage->Desc.InstancingContext значение Desc.InstancingContext
7435         Вызывает AsyncLoadingThread.InitializeAsyncPackageFromPackageStore(ThreadState, &IoBatch, ImportedPackage, ImportedPackageEntry)
7437       Вызывает ImportedPackage->StartLoading(ThreadState, IoBatch)
```

<a id="sym-1240427"></a>

## FAsyncPackage2::ImportPackagesRecursiveInner::__anonf11948722902

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7338 · function

```
FAsyncPackage2::ImportPackagesRecursiveInner::__anonf11948722902()
```

Лямбда AST · строки 7338–7360

```
7337 Захват лямбды — [ImportedPackageNameToLoad, ImportedPackageId, PackagePathToLoadName]
7339 Объявляет — FString ImportedPackageNameToLoadString = ImportedPackageNameToLoad.ToString();
7340 Объявляет — FString PackagePathToLoadString = PackagePathToLoadName.ToString();
7341 Объявляет — TStringBuilder<2048> Explanation;
7342 Вызывает FPackageName::GetExplanationForUnavailablePackage(ImportedPackageNameToLoad, Explanation)
7343 Если (Explanation.Len())
7345   Вызывает FMessageLog("LoadErrors").Info(FText::FormatNamed(NSLOCTEXT("Core", "AsyncLoading_SkippedPackage_Explanation", "While trying to load package {MissingPackage}, a dependent package {DependentPackage} ({DependentPackageId}) was not available. Additional explanatory information follows:\n{Explanation}"), TEXT("MissingPackage"), FText::FromString(PackagePathToLoadString), TEXT("DependentPackage"), FText::FromString(ImportedPackageNameToLoadString), TEXT("DependentPackageId"), FText::FromString(LexToString(ImportedPackageId)), TEXT("Explanation"), FText::FromString(Explanation.ToString())))
7351 Иначе
7353   Вызывает FMessageLog("LoadErrors").Info(FText::FormatNamed(NSLOCTEXT("Core", "AsyncLoading_SkippedPackage_NoExplanation", "While trying to load package {MissingPackage}, a dependent package {DependentPackage} ({DependentPackageId}) was not available. No additional explanation was available."), TEXT("MissingPackage"), FText::FromString(PackagePathToLoadString), TEXT("DependentPackage"), FText::FromString(ImportedPackageNameToLoadString), TEXT("DependentPackageId"), FText::FromString(LexToString(ImportedPackageId))))
7359 Возвращает false
```

<a id="sym-1240428"></a>

## FAsyncPackage2::ImportPackagesRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7443 · function

```
void FAsyncPackage2::ImportPackagesRecursive(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch,FPackageStore & PackageStore)
```

AST · строки 7443–7486

```
7445 Если (bHasStartedImportingPackages)
7447   Завершает вызов без значения
7449 Записывает в bHasStartedImportingPackages значение true
7453 Вызывает check(AdditionalImportedAsyncPackages.IsEmpty())
7455 Если (Data.ImportedAsyncPackages.IsEmpty())
7457   Завершает вызов без значения
7460 Вызывает ImportPackagesRecursiveInner(ThreadState, IoBatch, PackageStore, HeaderData)
7461 Ветка препроцессора — #if WITH_EDITOR
7462   Если (OptionalSegmentHeaderData.IsSet())
7464     Вызывает ImportPackagesRecursiveInner(ThreadState, IoBatch, PackageStore, OptionalSegmentHeaderData.GetValue())
7468 Если (SyncLoadContextId)
7470   Перебор — for (FAsyncPackage2* ImportedPackage : Data.ImportedAsyncPackages)
7472     Если (ImportedPackage)
7474       Вызывает AsyncLoadingThread.IncludePackageInSyncLoadContextRecursive(ThreadState, SyncLoadContextId, ImportedPackage)
7478   Перебор — for (FAsyncPackage2* ImportedPackage : AdditionalImportedAsyncPackages)
7480     Вызывает AsyncLoadingThread.IncludePackageInSyncLoadContextRecursive(ThreadState, SyncLoadContextId, ImportedPackage)
7484 Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("ImportPackages: ImportsDone"), TEXT("All imported packages are now being loaded."))
```

<a id="sym-1240429"></a>

## FAsyncPackage2::InitializeLinkerLoadState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7488 · function

```
void FAsyncPackage2::InitializeLinkerLoadState(const FLinkerInstancingContext * InstancingContext)
```

AST · строки 7488–7493

```
7490 Вызывает LinkerLoadState.Emplace()
7491 Вызывает CreateUPackage()
7492 Вызывает CreateLinker(InstancingContext)
```

<a id="sym-1240430"></a>

## FAsyncPackage2::CreateLinker

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7495 · function

```
void FAsyncPackage2::CreateLinker(const FLinkerInstancingContext * InstancingContext)
```

AST · строки 7495–7531

```
7497 Объявляет — uint32 LinkerFlags = (LOAD_Async | LOAD_NoVerify | LOAD_SkipLoadImportedPackages);
7498 Ветка препроцессора — #if WITH_EDITOR
7499   Обновляет LinkerFlags операцией |= с Desc.LoadFlags
7500   Если ((Desc.PackageFlags & PKG_PlayInEditor) != 0 && (GIsEditor || !FApp::IsGame()))
7502     Обновляет LinkerFlags операцией |= с LOAD_PackageForPIE
7505 Объявляет — FLinkerLoad* Linker = FLinkerLoad::FindExistingLinkerForPackage(LinkerRoot);
7506 Если (!Linker)
7508   Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
7509   Ветка препроцессора — #if ALT2_ENABLE_NEW_ARCHIVE_FOR_LINKERLOAD
7510     Записывает в Linker значение new FLinkerLoad(LinkerRoot, Desc.PackagePathToLoad, LinkerFlags, InstancingContext ? *InstancingContext : FLinkerInstancingContext())
7511     Вызывает LinkerRoot->SetLinker(Linker)
7512     Объявляет — FLinkerLoadArchive2* Loader = new FLinkerLoadArchive2(Desc.PackagePathToLoad);
7513     Вызывает Linker->SetLoader(Loader, Loader->NeedsEngineVersionChecks())
7514     Ветка препроцессора — #else
7515       Записывает в Linker значение FLinkerLoad::CreateLinkerAsync(LoadContext, LinkerRoot, Desc.PackagePathToLoad, LinkerFlags, InstancingContext, TFunction<void()>([]() {}))
7518 Иначе
7520   Обновляет Linker->LoadFlags операцией |= с LinkerFlags
7522 Вызывает check(Linker)
7523 Вызывает check(Linker->LinkerRoot == LinkerRoot)
7524 Вызывает check(!Linker->AsyncRoot)
7525 Вызывает TRACE_LOADTIME_ASYNC_PACKAGE_LINKER_ASSOCIATION(this, Linker)
7526 Записывает в Linker->AsyncRoot значение this
7527 Записывает в LinkerLoadState->Linker значение Linker
7528 Ветка препроцессора — #if ALT2_ENABLE_NEW_ARCHIVE_FOR_LINKERLOAD
7529   Вызывает Linker->ResetStatusInfo()
```

<a id="sym-1240431"></a>

## FAsyncPackage2::CreateLinker::__anonf11948722a02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7515 · function

```
FAsyncPackage2::CreateLinker::__anonf11948722a02()
```

Лямбда AST · строки 7515–7515

```
7515 Захват лямбды — []
7515 Пустое тело функции.
```

<a id="sym-1240432"></a>

## FAsyncPackage2::DetachLinker

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7533 · function

```
void FAsyncPackage2::DetachLinker()
```

AST · строки 7533–7548

```
7535 Если (LinkerLoadState.IsSet() && LinkerLoadState->Linker)
7538   Перебор — for (FObjectImport& ObjectImport : LinkerLoadState->Linker->ImportMap)
7540     Записывает в ObjectImport.XObject значение nullptr
7541     Записывает в ObjectImport.SourceLinker значение nullptr
7542     Записывает в ObjectImport.SourceIndex значение INDEX_NONE
7544   Вызывает check(LinkerLoadState->Linker->AsyncRoot == this)
7545   Записывает в LinkerLoadState->Linker->AsyncRoot значение nullptr
7546   Записывает в LinkerLoadState->Linker значение nullptr
```

<a id="sym-1240433"></a>

## UE::AsyncPackage2::AsyncLoadingResultFromIoError

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7552 · function

```
EAsyncLoadingResult::Type UE::AsyncPackage2::AsyncLoadingResultFromIoError(EIoErrorCode Error)
```

AST · строки 7552–7563

```
7554 Выбор ветви — switch (Error)
7556   Ветка EIoErrorCode::Ok
7557     Возвращает EAsyncLoadingResult::Succeeded
7558   Ветка EIoErrorCode::NotInstalled
7559     Возвращает EAsyncLoadingResult::FailedNotInstalled
7562 Возвращает EAsyncLoadingResult::Failed
```

<a id="sym-1240434"></a>

## FAsyncPackage2::StartLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7566 · function

```
void FAsyncPackage2::StartLoading(FAsyncLoadingThreadState2 & ThreadState,FIoBatch & IoBatch)
```

Текст тела в диапазоне Ctags · строки 7566–7700

```
7568 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE(StartLoading);
7569 Строка реализации — UE_TRACE_METADATA_SCOPE_PACKAGE_ID(Desc.UPackageId);
7570 Строка реализации — UE_TRACE_PACKAGE_NAME(Desc.UPackageId, Desc.UPackageName);
7572 Строка реализации — LoadStartTime = FPlatformTime::Seconds();
7574 Строка реализации — AsyncPackageLoadingState = EAsyncPackageLoadingState2::WaitingForIo;
7578 Строка реализации — CallProgressCallbacks();
7580 Строка реализации — FIoReadOptions ReadOptions;
7581 Условие в исходнике — if (LinkerLoadState.IsSet())
7583 Директива препроцессора — #if ALT2_ENABLE_NEW_ARCHIVE_FOR_LINKERLOAD
7584 Строка реализации — static_cast<FLinkerLoadArchive2*>(LinkerLoadState->Linker->GetLoader())->BeginRead(&GetPackageNode(EEventLoadNode2::Package_ProcessSummary));
7585 Директива препроцессора — #else
7586 Строка реализации — GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(&ThreadState);
7587 Директива препроцессора — #endif
7588 Возвращает — return;
7591 Директива препроцессора — #if WITH_EDITOR
7592 Условие в исходнике — if (OptionalSegmentHeaderData.IsSet())
7594 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_add(1) + 1;
7595 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7597 Строка реализации — GetPackageNode(EEventLoadNode2::Package_ProcessSummary).AddBarrier();
7598 Строка реализации — OptionalSegmentSerializationState->IoRequest = IoBatch.ReadWithCallback(CreateIoChunkId(Desc.PackageIdToLoad.Value(), 1, EIoChunkType::ExportBundleData),
7599 Строка реализации — ReadOptions,
7600 Строка реализации — Desc.Priority,
7601 Строка реализации — [this](TIoStatusOr<FIoBuffer> Result)
7603 Условие в исходнике — if (!Result.IsOk())
7605 Строка реализации — UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("StartBundleIoRequests: FailedRead"),
7606 Строка реализации — TEXT("Failed reading optional chunk for package: %s"), *Result.Status().ToString());
7607 Строка реализации — LoadStatus = UE::AsyncPackage2::AsyncLoadingResultFromIoError(Result.Status().GetErrorCode());
7609 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7610 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7611 Строка реализации — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7612 Строка реализации — GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(nullptr);
7613 Условие в исходнике — if (LocalPendingIoRequestsCounter == 0)
7615 Строка реализации — LocalAsyncLoadingThread.AltZenaphore.NotifyOne();
7617 Строка реализации — });
7619 Директива препроцессора — #endif
7621 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_add(1) + 1;
7622 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7625 Директива препроцессора — #if WITH_EDITOR
7626 Строка реализации — const uint16 ChunkIndex = bRequestOptionalChunk ? 1 : 0;
7627 Директива препроцессора — #else
7628 Строка реализации — const uint16 ChunkIndex = 0;
7629 Директива препроцессора — #endif
7630 Строка реализации — FIoChunkId ChunkId = CreateIoChunkId(Desc.PackageIdToLoad.Value(), ChunkIndex, EIoChunkType::ExportBundleData);
7631 Строка реализации — SerializationState.IoRequest = IoBatch.ReadWithCallback(ChunkId,
7632 Строка реализации — ReadOptions,
7633 Строка реализации — Desc.Priority,
7634 Строка реализации — [this](TIoStatusOr<FIoBuffer> Result)
7636 Условие в исходнике — if (Result.IsOk())
7638 Строка реализации — TRACE_COUNTER_ADD(AsyncLoadingTotalLoaded, Result.ValueOrDie().DataSize());
7639 Строка реализации — CSV_CUSTOM_STAT_DEFINED(FrameCompletedExportBundleLoadsKB, float((double)Result.ValueOrDie().DataSize() / 1024.0), ECsvCustomStatOp::Accumulate);
7641 Альтернативная ветвь — else
7643 Строка реализации — UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("StartBundleIoRequests: FailedRead"),
7644 Строка реализации — TEXT("Failed reading chunk for package: %s"), *Result.Status().ToString());
7645 Строка реализации — LoadStatus = UE::AsyncPackage2::AsyncLoadingResultFromIoError(Result.Status().GetErrorCode());
7647 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7648 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7649 Строка реализации — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7650 Строка реализации — GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(nullptr);
7651 Условие в исходнике — if (LocalPendingIoRequestsCounter == 0)
7653 Строка реализации — LocalAsyncLoadingThread.AltZenaphore.NotifyOne();
7655 Строка реализации — });
7657 Условие в исходнике — if (!Data.ShaderMapHashes.IsEmpty())
7659 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE(StartShaderMapRequests);
7660 Строка реализации — auto ReadShaderMapFunc = [this, &IoBatch](const FIoChunkId& ChunkId, FGraphEventRef GraphEvent)
7662 Директива препроцессора — #if USE_MMAPPED_SHADERARCHIVE
7663 Строка реализации — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
7664 Строка реализации — TIoStatusOr<FIoMappedRegion> MappedRegionStatus = IoDispatcher.OpenMapped(ChunkId, FIoReadOptions());
7665 Условие в исходнике — if (MappedRegionStatus.IsOk())
7667 Строка реализации — GraphEvent->DispatchSubsequents();
7668 Строка реализации — GraphEvent.SafeRelease();
7669 Возвращает — return FCoreDelegates::FShaderReadRequestResult(FIoRequest(), MoveTemp(MappedRegionStatus));
7671 Директива препроцессора — #endif
7672 Строка реализации — GetPackageNode(Package_ExportsSerialized).AddBarrier();
7673 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_add(1) + 1;
7674 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7675 Директива препроцессора — #if USE_MMAPPED_SHADERARCHIVE
7676 Возвращает — return FCoreDelegates::FShaderReadRequestResult(
7677 Директива препроцессора — #else
7678 Возвращает — return (// Avoid calling FIoRequest(FIoRequest...
7679 Директива препроцессора — #endif
7680 Строка реализации — IoBatch.ReadWithCallback(ChunkId, FIoReadOptions(), Desc.Priority,
7681 Строка реализации — [this, GraphEvent](TIoStatusOr<FIoBuffer> Result)
7683 Строка реализации — GraphEvent->DispatchSubsequents();
7684 Строка реализации — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7685 Строка реализации — TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter);
7686 Строка реализации — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7687 Строка реализации — GetPackageNode(Package_ExportsSerialized).ReleaseBarrier(nullptr);
7688 Условие в исходнике — if (LocalPendingIoRequestsCounter == 0)
7690 Строка реализации — LocalAsyncLoadingThread.AltZenaphore.NotifyOne();
7692 Строка реализации — })
7693 Директива препроцессора — #if USE_MMAPPED_SHADERARCHIVE
7694 Строка реализации — , MoveTemp(MappedRegionStatus)
7695 Директива препроцессора — #endif
7696 Строка реализации — );
7698 Строка реализации — FCoreDelegates::PreloadPackageShaderMaps.ExecuteIfBound(Data.ShaderMapHashes, ReadShaderMapFunc);
```

<a id="sym-1240435"></a>

## FAsyncPackage2::StartLoading::__anonf11948722b02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7602 · function

```
FAsyncPackage2::StartLoading::__anonf11948722b02(TIoStatusOr<FIoBuffer> Result)
```

Лямбда AST · строки 7602–7617

```
7601 Захват лямбды — [this]
7603 Если (!Result.IsOk())
7605   Вызывает UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("StartBundleIoRequests: FailedRead"), TEXT("Failed reading optional chunk for package: %s"), *Result.Status().ToString())
7607   Записывает в LoadStatus значение UE::AsyncPackage2::AsyncLoadingResultFromIoError(Result.Status().GetErrorCode())
7609 Объявляет — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7610 Вызывает TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter)
7611 Объявляет — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7612 Вызывает GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(nullptr)
7613 Если (LocalPendingIoRequestsCounter == 0)
7615   Вызывает LocalAsyncLoadingThread.AltZenaphore.NotifyOne()
```

<a id="sym-1240436"></a>

## FAsyncPackage2::StartLoading::__anonf11948722c02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7635 · function

```
FAsyncPackage2::StartLoading::__anonf11948722c02(TIoStatusOr<FIoBuffer> Result)
```

Лямбда AST · строки 7635–7655

```
7634 Захват лямбды — [this]
7636 Если (Result.IsOk())
7638   Вызывает TRACE_COUNTER_ADD(AsyncLoadingTotalLoaded, Result.ValueOrDie().DataSize())
7639   Вызывает CSV_CUSTOM_STAT_DEFINED(FrameCompletedExportBundleLoadsKB, float((double)Result.ValueOrDie().DataSize() / 1024.0), ECsvCustomStatOp::Accumulate)
7641 Иначе
7643   Вызывает UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("StartBundleIoRequests: FailedRead"), TEXT("Failed reading chunk for package: %s"), *Result.Status().ToString())
7645   Записывает в LoadStatus значение UE::AsyncPackage2::AsyncLoadingResultFromIoError(Result.Status().GetErrorCode())
7647 Объявляет — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7648 Вызывает TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter)
7649 Объявляет — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7650 Вызывает GetPackageNode(EEventLoadNode2::Package_ProcessSummary).ReleaseBarrier(nullptr)
7651 Если (LocalPendingIoRequestsCounter == 0)
7653   Вызывает LocalAsyncLoadingThread.AltZenaphore.NotifyOne()
```

<a id="sym-1240437"></a>

## FAsyncPackage2::StartLoading::__anonf11948722d02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7661 · function

```
FAsyncPackage2::StartLoading::__anonf11948722d02(const FIoChunkId& ChunkId, FGraphEventRef GraphEvent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1240437)

<a id="sym-1240438"></a>

## FAsyncPackage2::StartLoading::__anonf11948722d02::__anonf11948722e02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7682 · function

```
FAsyncPackage2::StartLoading::__anonf11948722d02::__anonf11948722e02(TIoStatusOr<FIoBuffer> Result)
```

Лямбда AST · строки 7682–7692

```
7681 Захват лямбды — [this, GraphEvent]
7683 Вызывает GraphEvent->DispatchSubsequents()
7684 Объявляет — int32 LocalPendingIoRequestsCounter = AsyncLoadingThread.PendingIoRequestsCounter.fetch_sub(1) - 1;
7685 Вызывает TRACE_COUNTER_SET(AsyncLoadingPendingIoRequests, LocalPendingIoRequestsCounter)
7686 Объявляет — FAsyncLoadingThread2& LocalAsyncLoadingThread = AsyncLoadingThread;
7687 Вызывает GetPackageNode(Package_ExportsSerialized).ReleaseBarrier(nullptr)
7688 Если (LocalPendingIoRequestsCounter == 0)
7690   Вызывает LocalAsyncLoadingThread.AltZenaphore.NotifyOne()
```

<a id="sym-1240439"></a>

## FAsyncPackage2::ProcessLinkerLoadPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7702 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::ProcessLinkerLoadPackageSummary(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 7702–7898

```
7704 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessLinkerLoadPackageSummary)
7705 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(LinkerLoadState->Linker->GetPackagePath().GetPackageFName(), ELLMTagSet::Assets)
7706 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UPackage::StaticClass(), ELLMTagSet::AssetClasses)
7707 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UPackage::StaticClass()->GetFName(), LinkerLoadState->Linker->GetPackagePath().GetPackageFName())
7708 Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*LinkerLoadState->Linker->GetDebugName())
7710 Ветка препроцессора — #if ALT2_ENABLE_NEW_ARCHIVE_FOR_LINKERLOAD
7711   Объявляет — FLinkerLoad::ELinkerStatus LinkerResult = FLinkerLoad::LINKER_Failed;
7712   Если (!LinkerLoadState->Linker->GetLoader()->IsError())
7714     Записывает в LinkerLoadState->Linker->bUseTimeLimit значение false
7715     Вызывает TRACE_LOADTIME_PROCESS_SUMMARY_SCOPE(LinkerLoadState->Linker)
7716     Записывает в LinkerResult значение LinkerLoadState->Linker->ProcessPackageSummary(nullptr)
7718   Ветка препроцессора — #else
7719     Вызывает TRACE_LOADTIME_PROCESS_SUMMARY_SCOPE(this)
7720     Объявляет — FLinkerLoad::ELinkerStatus LinkerResult = LinkerLoadState->Linker->Tick(/* RemainingTimeLimit */ 0.0, /* bUseTimeLimit */ false, /* bUseFullTimeLimit */ false, nullptr);
7722 Вызывает check(LinkerResult != FLinkerLoad::LINKER_TimedOut)
7723 Если (LinkerResult == FLinkerLoad::LINKER_Failed)
7725   Записывает в LoadStatus значение EAsyncLoadingResult::FailedLinker
7727 Вызывает check(LinkerLoadState->Linker->HasFinishedInitialization() || LinkerResult == FLinkerLoad::LINKER_Failed)
7729 Вызывает LinkerLoadState->LinkerLoadHeaderData.ImportMap.SetNum(LinkerLoadState->Linker->ImportMap.Num())
7730 Объявляет — TArray<FName, TInlineAllocator<128>> ImportedPackageNames;
7731 Объявляет — TArray<FPackageId, TInlineAllocator<128>> ImportedPackageIds;
7732 Цикл — for (int32 ImportIndex = 0; ImportIndex < LinkerLoadState->Linker->ImportMap.Num(); ++ImportIndex)
7734   Объявляет — const FObjectImport& LinkerImport = LinkerLoadState->Linker->ImportMap[ImportIndex];
7735   Объявляет — TArray<int32, TInlineAllocator<128>> PathComponents;
7736   Объявляет — int32 PathIndex = ImportIndex;
7737   Вызывает PathComponents.Push(PathIndex)
7738   Цикл с условием — while (LinkerLoadState->Linker->ImportMap[PathIndex].OuterIndex.IsImport() && !LinkerLoadState->Linker->ImportMap[PathIndex].HasPackageName())
7740     Записывает в PathIndex значение LinkerLoadState->Linker->ImportMap[PathIndex].OuterIndex.ToImport()
7741     Вызывает PathComponents.Push(PathIndex)
7743   Объявляет — int32 PackageImportIndex = PathComponents.Top();
7744   Объявляет — FObjectImport& PackageImport = LinkerLoadState->Linker->ImportMap[PackageImportIndex];
7745   Объявляет — FName ImportPackageName;
7746   Объявляет — const bool bImportHasPackageName = PackageImport.HasPackageName();
7747   Если (bImportHasPackageName)
7749     Записывает в ImportPackageName значение PackageImport.GetPackageName()
7751   Иначе
7753     Записывает в ImportPackageName значение PackageImport.ObjectName
7757   Если (ImportPackageName.IsNone())
7759     Переходит к следующей итерации — continue;
7762   Объявляет — TCHAR NameStr[FName::StringBufferSize];
7763   Объявляет — uint32 NameLen = ImportPackageName.ToString(NameStr);
7764   Объявляет — bool bIsScriptImport = FPackageName::IsScriptPackage(FStringView(NameStr, NameLen));
7765   Если (bIsScriptImport)
7767     Вызывает check(!bImportHasPackageName)
7768     Объявляет — TStringBuilder<256> FullPath;
7769     Цикл с условием — while (!PathComponents.IsEmpty())
7771       Записывает в NameLen значение LinkerLoadState->Linker->ImportMap[PathComponents.Pop(EAllowShrinking::No)].ObjectName.ToString(NameStr)
7772       Вызывает FPathViews::Append(FullPath, FStringView(NameStr, NameLen))
7773       Записывает в LinkerLoadState->LinkerLoadHeaderData.ImportMap[ImportIndex] значение FPackageObjectIndex::FromScriptPath(FullPath)
7776   Иначе
7778     Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
7779       Объявляет — auto AssetRegistry = IAssetRegistryInterface::GetPtr();
7780       Если (UE::LinkerLoad::CanLazyImport(*AssetRegistry, LinkerImport, *LinkerLoadState->Linker))
7782         Переходит к следующей итерации — continue;
7785     Объявляет — FPackageId ImportedPackageId = FPackageId::FromName(ImportPackageName);
7786     Объявляет — int32 ImportedPackageIndex = ImportedPackageIds.AddUnique(ImportedPackageId);
7787     Если (ImportedPackageIndex == ImportedPackageNames.Num())
7789       Вызывает ImportedPackageNames.AddDefaulted()
7791     Записывает в ImportedPackageNames[ImportedPackageIndex] значение ImportPackageName
7792     Объявляет — bool bIsPackageImport = ImportIndex == PackageImportIndex;
7793     Если (!bIsPackageImport || bImportHasPackageName)
7795       Если (!bImportHasPackageName)
7797         Вызывает PathComponents.Pop(EAllowShrinking::No)
7799       Объявляет — TStringBuilder<256> PackageRelativeExportPath;
7800       Цикл с условием — while (!PathComponents.IsEmpty())
7802         Записывает в NameLen значение LinkerLoadState->Linker->ImportMap[PathComponents.Pop(EAllowShrinking::No)].ObjectName.ToString(NameStr)
7803         Цикл — for (uint32 I = 0; I < NameLen; ++I)
7805           Записывает в NameStr[I] значение TChar<TCHAR>::ToLower(NameStr[I])
7807         Вызывает PackageRelativeExportPath.AppendChar('/')
7808         Вызывает PackageRelativeExportPath.Append(FStringView(NameStr, NameLen))
7810       Объявляет — FPackageImportReference PackageImportRef(ImportedPackageIndex, LinkerLoadState->LinkerLoadHeaderData.ImportedPublicExportHashes.Num());
7811       Записывает в LinkerLoadState->LinkerLoadHeaderData.ImportMap[ImportIndex] значение FPackageObjectIndex::FromPackageImportRef(PackageImportRef)
7812       Вызывает LinkerLoadState->LinkerLoadHeaderData.ImportedPublicExportHashes.Add(CityHash64(reinterpret_cast<const char*>(PackageRelativeExportPath.GetData() + 1), (PackageRelativeExportPath.Len() - 1) * sizeof(TCHAR)))
7817 Вызывает LinkerLoadState->LinkerLoadHeaderData.ExportMap.SetNum(LinkerLoadState->Linker->ExportMap.Num())
7818 Цикл — for (int32 ExportIndex = 0; ExportIndex < LinkerLoadState->Linker->ExportMap.Num(); ++ExportIndex)
7820   Объявляет — FObjectExport& ObjectExport = LinkerLoadState->Linker->ExportMap[ExportIndex];
7821   Если ((ObjectExport.ObjectFlags & RF_ClassDefaultObject) != 0)
7823     Обновляет LinkerLoadState->bContainsClasses операцией |= с true
7826   Если ((ObjectExport.ObjectFlags & (RF_Public | RF_GeneratePublicHash)) > 0 || ObjectExport.bGeneratePublicHash || ObjectExport.OuterIndex.IsImport())
7828     Объявляет — TArray<int32, TInlineAllocator<128>> FullPath;
7829     Объявляет — int32 PathIndex = ExportIndex;
7830     Вызывает FullPath.Push(PathIndex)
7831     Цикл с условием — while (LinkerLoadState->Linker->ExportMap[PathIndex].OuterIndex.IsExport())
7833       Записывает в PathIndex значение LinkerLoadState->Linker->ExportMap[PathIndex].OuterIndex.ToExport()
7834       Вызывает FullPath.Push(PathIndex)
7836     Объявляет — TStringBuilder<256> PackageRelativeExportPath;
7837     Цикл с условием — while (!FullPath.IsEmpty())
7839       Объявляет — TCHAR NameStr[FName::StringBufferSize];
7840       Объявляет — uint32 NameLen = LinkerLoadState->Linker->ExportMap[FullPath.Pop(EAllowShrinking::No)].ObjectName.ToString(NameStr);
7841       Цикл — for (uint32 I = 0; I < NameLen; ++I)
7843         Записывает в NameStr[I] значение TChar<TCHAR>::ToLower(NameStr[I])
7845       Вызывает PackageRelativeExportPath.AppendChar('/')
7846       Вызывает PackageRelativeExportPath.Append(FStringView(NameStr, NameLen))
7848     Объявляет — uint64 PublicExportHash = CityHash64(reinterpret_cast<const char*>(PackageRelativeExportPath.GetData() + 1), (PackageRelativeExportPath.Len() - 1) * sizeof(TCHAR));
7849     Записывает в LinkerLoadState->LinkerLoadHeaderData.ExportMap[ExportIndex].PublicExportHash значение PublicExportHash
7853 Объявляет — FPackageStoreEntry PackageStoreEntry;
7854 Записывает в PackageStoreEntry.ImportedPackageIds значение ImportedPackageIds
7855 Вызывает AsyncLoadingThread.InitializeAsyncPackageFromPackageStore(ThreadState, nullptr, this, PackageStoreEntry)
7857 Записывает в HeaderData.ImportedPackageNames значение ImportedPackageNames
7858 Записывает в HeaderData.ImportedPublicExportHashes значение LinkerLoadState->LinkerLoadHeaderData.ImportedPublicExportHashes
7859 Записывает в HeaderData.ImportMap значение LinkerLoadState->LinkerLoadHeaderData.ImportMap
7860 Записывает в HeaderData.ExportMap значение LinkerLoadState->LinkerLoadHeaderData.ExportMap
7862 Вызывает AsyncLoadingThread.FinishInitializeAsyncPackage(ThreadState, this)
7865 Если (Desc.bCanBeImported)
7867   Объявляет — FWriteLockedPackageRef PackageRef = AsyncLoadingThread.GlobalImportStore.FindPackageRefCheckedForWrite(Desc.UPackageId, Desc.UPackageName);
7868   Если (!HasLoadFailed())
7870     Вызывает PackageRef->PreInsertPublicExports({ LinkerLoadState->LinkerLoadHeaderData.ExportMap })
7872     Ветка препроцессора — #if WITH_METADATA
7873       Объявляет — UE::TUniqueLock LinkerLock(LinkerLoadState->Linker->Mutex);
7875       Записывает в LinkerLoadState->MetaDataIndex значение LinkerLoadState->Linker->LoadMetaDataFromExportMap(false)
7876       Если (LinkerLoadState->MetaDataIndex >= 0)
7878         Объявляет — FObjectExport& LinkerExport = LinkerLoadState->Linker->ExportMap[LinkerLoadState->MetaDataIndex];
7879         Объявляет — FExportObject& ExportObject = Data.Exports[LinkerLoadState->MetaDataIndex];
7880         Записывает в ExportObject.Object значение LinkerExport.Object
7882         Записывает в ExportObject.bWasFoundInMemory значение !!LinkerExport.Object
7883         Записывает в ExportObject.bExportLoadFailed значение LinkerExport.bExportLoadFailed
7884         Записывает в ExportObject.bFiltered значение LinkerExport.bWasFiltered
7888   Иначе
7890     Вызывает PackageRef->SetHasFailed()
7894 Записывает в AsyncPackageLoadingState значение EAsyncPackageLoadingState2::ProcessDependencies
7895 Вызывает GetPackageNode(Package_ProcessDependencies).ReleaseBarrier(&ThreadState)
7897 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240440"></a>

## FAsyncPackage2::PreloadLinkerLoadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7900 · function

```
bool FAsyncPackage2::PreloadLinkerLoadExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 7900–7941

```
7903 Объявляет — UE::TUniqueLock LinkerLock(LinkerLoadState->Linker->Mutex);
7905 Объявляет — const int32 ExportCount = LinkerLoadState->Linker->ExportMap.Num();
7906 Вызывает check(LinkerLoadState->Linker->ExportMap.Num() == Data.Exports.Num())
7907 Цикл с условием — while (LinkerLoadState->SerializeExportIndex < ExportCount)
7909   Вызывает ThreadState.MarkAsActive()
7911   Объявляет — const int32 ExportIndex = LinkerLoadState->SerializeExportIndex++;
7912   Объявляет — FExportObject& ExportObject = Data.Exports[ExportIndex];
7913   Объявляет — FObjectExport& LinkerExport = LinkerLoadState->Linker->ExportMap[ExportIndex];
7915   Если (UObject* Object = LinkerExport.Object)
7917     Если (Object->HasAnyFlags(RF_NeedLoad))
7919       Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("PreloadLinkerLoadExports"), TEXT("Preloading export %d: %s"), ExportIndex, *Object->GetPathName())
7920       Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(Object, PackageAccessTrackingOps::NAME_PreLoad)
7921       Вызывает LinkerLoadState->Linker->Preload(Object)
7926   Если (ExportObject.Object != LinkerExport.Object)
7928     Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Desc, TEXT("PreloadLinkerLoadExports"), TEXT("Patching export %d: %s -> %s"), ExportIndex, *GetPathNameSafe(ExportObject.Object), *GetPathNameSafe(LinkerExport.Object))
7929     Записывает в ExportObject.Object значение LinkerExport.Object
7930     Записывает в ExportObject.bWasFoundInMemory значение !!ExportObject.Object
7931     Записывает в ExportObject.bExportLoadFailed значение LinkerExport.bExportLoadFailed
7934   Если (ThreadState.IsTimeLimitExceeded(TEXT("SerializeLinkerLoadExports")))
7936     Возвращает false
7940 Возвращает true
```

<a id="sym-1240441"></a>

## FAsyncPackage2::ResolveLinkerLoadImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 7943 · function

```
bool FAsyncPackage2::ResolveLinkerLoadImports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 7943–8036

```
7945 Вызывает check(AsyncPackageLoadingState >= EAsyncPackageLoadingState2::WaitingForImportDependencies)
7947 Вызывает check(!LinkerLoadState->bIsCurrentlyResolvingImports)
7948 Объявляет — TGuardValue<bool> GuardIsCurrentlyResolvingImports(LinkerLoadState->bIsCurrentlyResolvingImports, true);
7951 Объявляет — const int32 ImportedPackagesCount = Data.ImportedAsyncPackages.Num();
7952 Цикл — for (int32 ImportIndex = 0; ImportIndex < ImportedPackagesCount; ++ImportIndex)
7954   Объявляет — FAsyncPackage2* ImportedPackage = Data.ImportedAsyncPackages[ImportIndex];
7955   Если (ImportedPackage)
7957     Если (ImportedPackage->LinkerLoadState.IsSet())
7959       Если (ImportedPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::WaitingForImportDependencies)
7961         Вызывает check(ThreadState.PackagesOnStack.Contains(ImportedPackage))
7962         Вызывает UE_LOGF(LogStreaming, Warning, "Package %ls might be missing an import from package %ls because of a circular dependency between them.", *Desc.UPackageName.ToString(), *ImportedPackage->Desc.UPackageName.ToString())
7967     Иначе
7972       Если (ImportedPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::ExportsDone)
7974         Вызывает check(ThreadState.PackagesOnStack.Contains(ImportedPackage))
7975         Вызывает UE_LOGF(LogStreaming, Warning, "Package %ls might be missing an import from cooked package %ls because it's exports are not yet ready.", *Desc.UPackageName.ToString(), *ImportedPackage->Desc.UPackageName.ToString())
7983 Объявляет — const int32 ImportCount = HeaderData.ImportMap.Num();
7984 Цикл с условием — while (LinkerLoadState->CreateImportIndex < ImportCount)
7986   Объявляет — const int32 ImportIndex = LinkerLoadState->CreateImportIndex++;
7987   Объявляет — const FPackageObjectIndex& GlobalImportIndex = HeaderData.ImportMap[ImportIndex];
7988   Если (!GlobalImportIndex.IsNull())
7990     Объявляет — UObject* FromImportStore = ImportStore.GetImportObject(HeaderData, GlobalImportIndex);
7991     Ветка препроцессора — #if ALT2_VERIFY_LINKERLOAD_MATCHES_IMPORTSTORE
7996       Объявляет — UObject* FromLinker = LinkerLoadState->Linker->CreateImport(ImportIndex);
7997       Если (FromImportStore != FromLinker)
7999         Объявляет — bool bIsAcceptableDeviation = false;
8000         Объявляет — FObjectImport& LinkerImport = LinkerLoadState->Linker->ImportMap[ImportIndex];
8001         Если (FromLinker)
8003           Вызывает check(LinkerImport.SourceLinker)
8004           Вызывает check(LinkerImport.SourceIndex >= 0)
8005           Объявляет — FObjectExport& SourceExport = LinkerImport.SourceLinker->ExportMap[LinkerImport.SourceIndex];
8006           Если (!FromImportStore && SourceExport.bExportLoadFailed)
8008             Записывает в bIsAcceptableDeviation значение true
8010           Иначе
8010             Если (FromImportStore && FromImportStore->GetName() == FromLinker->GetName() && FromLinker->GetOutermost() == GetTransientPackage())
8012               Записывает в bIsAcceptableDeviation значение true
8015         Вызывает check(bIsAcceptableDeviation)
8018     Объявляет — FObjectImport& LinkerImport = LinkerLoadState->Linker->ImportMap[ImportIndex];
8019     Если (!LinkerImport.XObject && FromImportStore)
8021       Записывает в LinkerImport.XObject значение FromImportStore
8022       Записывает в LinkerImport.SourceIndex значение FromImportStore->GetLinkerIndex()
8023       Записывает в LinkerImport.SourceLinker значение FromImportStore->GetLinker()
8025       Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("ResolveLinkerLoadImports"), TEXT("Resolved import %d: %s"), ImportIndex, *FromImportStore->GetPathName())
8028     Если (FromImportStore == nullptr)
8030       Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Desc, TEXT("ResolveLinkerLoadImports"), TEXT("Could not resolve import %d"), ImportIndex)
8035 Возвращает true
```

<a id="sym-1240442"></a>

## FAsyncPackage2::CreateLinkerLoadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8038 · function

```
bool FAsyncPackage2::CreateLinkerLoadExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 8038–8107

```
8040 Вызывает check(AsyncPackageLoadingState >= EAsyncPackageLoadingState2::DependenciesReady)
8042 Вызывает check(!LinkerLoadState->bIsCurrentlyCreatingExports)
8043 Объявляет — TGuardValue<bool> GuardIsCurrentlyCreatingExports(LinkerLoadState->bIsCurrentlyCreatingExports, true);
8045 Объявляет — UE::TUniqueLock LinkerLock(LinkerLoadState->Linker->Mutex);
8048 Объявляет — const int32 ExportCount = LinkerLoadState->Linker->ExportMap.Num();
8049 Цикл с условием — while (LinkerLoadState->CreateExportIndex < ExportCount)
8051   Объявляет — const int32 ExportIndex = LinkerLoadState->CreateExportIndex++;
8052   Ветка препроцессора — #if WITH_METADATA
8053     Если (ExportIndex == LinkerLoadState->MetaDataIndex)
8055       Переходит к следующей итерации — continue;
8059   Вызывает ThreadState.MarkAsActive()
8061   Объявляет — FObjectExport& LinkerExport = LinkerLoadState->Linker->ExportMap[ExportIndex];
8062   Объявляет — FExportObject& ExportObject = Data.Exports[ExportIndex];
8064   Если (LinkerExport.ClassIndex.IsNull())
8070     Вызывает checkf(LinkerExport.OuterIndex.IsNull() && LinkerExport.ObjectName == NAME_None, TEXT("Trying to create a linker load export that has a null class but non null outer or name"))
8072     Записывает в ExportObject.bWasFoundInMemory значение false
8073     Записывает в ExportObject.Object значение nullptr
8074     Переходит к следующей итерации — continue;
8077   Если (UObject* Object = LinkerLoadState->Linker->CreateExport(ExportIndex))
8079     Вызывает checkf(!Object->IsUnreachable(), TEXT("Trying to store an unreachable object '%s' in the import store"), *Object->GetFullName())
8080     Записывает в ExportObject.Object значение Object
8081     Записывает в ExportObject.bWasFoundInMemory значение true
8082     Объявляет — EInternalObjectFlags FlagsToSet = EInternalObjectFlags::Async;
8083     Объявляет — uint64 PublicExportHash = LinkerLoadState->LinkerLoadHeaderData.ExportMap[ExportIndex].PublicExportHash;
8084     Если (Desc.bCanBeImported && PublicExportHash)
8086       Обновляет FlagsToSet операцией |= с EInternalObjectFlags::LoaderImport
8087       Вызывает ImportStore.StoreGlobalObject(Desc.UPackageId, PublicExportHash, Object)
8089     Вызывает Object->SetInternalFlags(FlagsToSet)
8091   Иначе
8093     Записывает в ExportObject.bExportLoadFailed значение LinkerExport.bExportLoadFailed
8094     Если (!ExportObject.bExportLoadFailed)
8096       Записывает в ExportObject.bFiltered значение true
8100   Если (ThreadState.IsTimeLimitExceeded(TEXT("CreateLinkerLoadExports")))
8102     Возвращает false
8106 Возвращает true
```

<a id="sym-1240443"></a>

## FAsyncPackage2::ExecutePostLoadLinkerLoadPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8109 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::ExecutePostLoadLinkerLoadPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST с фрагментами · строки 8109–8168

```
8111 Ветка препроцессора — #if WITH_EDITOR
8112   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Desc.PIEInstanceID);
8115 Если (!HasLoadFailed())
8117   Вызывает SCOPED_LOADTIMER(PostLoadObjectsTime)
8118   Операция — TRACE_LOADTIME_POSTLOAD_SCOPE
8120   Объявляет — FAsyncLoadingTickScope2 InAsyncLoadingTick(AsyncLoadingThread);
8123   Вызывает BeginAsyncLoad()
8125   Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
8126   Объявляет — TArray<UObject*>& ThreadObjLoaded = LoadContext->PRIVATE_GetObjectsLoadedInternalUseOnly();
8129   Операция — ON_SCOPE_EXIT{ ThreadObjLoaded.Reset()
8129   Вызывает EndAsyncLoad()
8129 Операция — ;
8131 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
8132 Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(ThreadContext.IsRoutingPostLoad, true);
8138 Цикл с условием — while (LinkerLoadState->PostLoadExportIndex < Data.Exports.Num())
8140   Объявляет — const int32 ExportIndex = LinkerLoadState->PostLoadExportIndex++;
8141   Объявляет — const FExportObject& Export = Data.Exports[ExportIndex];
8143   Если (UObject* Object = Export.Object)
8145     Если (Object->HasAnyFlags(RF_NeedPostLoad) && CanPostLoadOnAsyncLoadingThread(Object) && Object->IsReadyForAsyncPostLoad())
8147       Ветка препроцессора — #if WITH_EDITOR
8148         Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*Object->GetPathName())
8150       Записывает в ThreadContext.CurrentlyPostLoadedObjectByALT значение Object
8151       Вызывает Object->ConditionalPostLoad()
8152       Записывает в ThreadContext.CurrentlyPostLoadedObjectByALT значение nullptr
8155     Если (ThreadState.IsTimeLimitExceeded(TEXT("ExecutePostLoadLinkerLoadPackageExports")))
8157       Возвращает EEventLoadNodeExecutionResult::Timeout
```

<a id="sym-1240444"></a>

## FAsyncPackage2::ExecuteDeferredPostLoadLinkerLoadPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8170 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::ExecuteDeferredPostLoadLinkerLoadPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST с фрагментами · строки 8170–8240

```
8172 Вызывает SCOPED_LOADTIMER(PostLoadDeferredObjectsTime)
8173 Операция — TRACE_LOADTIME_POSTLOAD_SCOPE
8175 Объявляет — FAsyncLoadingTickScope2 InAsyncLoadingTick(AsyncLoadingThread);
8177 Ветка препроцессора — #if WITH_EDITOR
8178   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Desc.PIEInstanceID);
8181 Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
8182 Объявляет — TArray<UObject*>& ThreadObjLoaded = LoadContext->PRIVATE_GetObjectsLoadedInternalUseOnly();
8184 Операция — ON_SCOPE_EXIT{ ThreadObjLoaded.Reset(); }
8187 Объявляет — const bool bIsReadyForAsyncPostLoadAllowed = ThreadState.SyncLoadContextStack.IsEmpty() && AsyncLoadingThread.FullFlushCount.load(std::memory_order_relaxed) == 0;
8189 Вызывает UE_MT_SCOPED_READ_ACCESS(ConstructedObjectsAccessDetector)
8194 Объявляет — const int32 ExportsCount = Data.Exports.Num();
8195 Цикл с условием — while (LinkerLoadState->PostLoadExportIndex < ExportsCount + ConstructedObjects.Num())
8197   Объявляет — const int32 ObjectIndex = LinkerLoadState->PostLoadExportIndex++;
8199   Если (ObjectIndex < ExportsCount)
8201     Объявляет — FExportObject& ExportObject = Data.Exports[ObjectIndex];
8202     Объявляет — FObjectExport& LinkerExport = LinkerLoadState->Linker->ExportMap[ObjectIndex];
8204     Если (!LinkerExport.bExportLoadFailed)
8206       Если (ExportObject.Object != LinkerExport.Object)
8208         Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Desc, TEXT("ExecuteDeferredPostLoadLinkerLoadPackageExports"), TEXT("Patching export %d: %s -> %s"), ObjectIndex, *GetPathNameSafe(ExportObject.Object), *GetPathNameSafe(LinkerExport.Object))
8209         Записывает в ExportObject.Object значение LinkerExport.Object
8210         Записывает в ExportObject.bWasFoundInMemory значение !!LinkerExport.Object
8215   Объявляет — UObject* Object = ObjectIndex < ExportsCount ? Data.Exports[ObjectIndex].Object : ConstructedObjects[ObjectIndex - ExportsCount];
8216   Если (Object && Object->HasAnyFlags(RF_NeedPostLoad))
8219     Если (bIsReadyForAsyncPostLoadAllowed && !Object->IsReadyForAsyncPostLoad())
8221       Операция — --LinkerLoadState->PostLoadExportIndex
8222       Возвращает EEventLoadNodeExecutionResult::Timeout
8224     Ветка препроцессора — #if WITH_EDITOR
8225       Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*Object->GetPathName())
8227     Вызывает Object->ConditionalPostLoad()
8230   Если (ThreadState.IsTimeLimitExceeded(TEXT("ExecuteDeferredPostLoadLinkerLoadPackageExports")))
8232     Возвращает EEventLoadNodeExecutionResult::Timeout
8236 Записывает в AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DeferredPostLoadDone
8237 Вызывает ConditionalFinishLoading(ThreadState)
8239 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240445"></a>

## FAsyncPackage2::Event_CreateExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8242 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_CreateExports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 8242–8273

```
8244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_CreateExports)
8245 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
8247 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8248 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::CreateExports)
8250 Объявляет — FAsyncPackageScope2 Scope(Package);
8251 Ветка препроцессора — #if WITH_EDITOR
8252   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
8255 Если (Package->LinkerLoadState.IsSet())
8257   Если (!Package->CreateLinkerLoadExports(ThreadState))
8259     Возвращает EEventLoadNodeExecutionResult::Timeout
8262 Иначе
8264   Если (!Package->CreateRuntimeExports(ThreadState))
8266     Возвращает EEventLoadNodeExecutionResult::Timeout
8270 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::WaitingForImportDependencies
8271 Вызывает Package->ConditionalBeginResolveImports(ThreadState)
8272 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240446"></a>

## FAsyncPackage2::ConditionalBeginResolveImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8275 · function

```
void FAsyncPackage2::ConditionalBeginResolveImports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 8275–8287

```
8277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginResolveImports)
8279 Вызывает WaitForAllDependenciesToReachState(ThreadState, &FAsyncPackage2::AllDependenciesImportState, EAsyncPackageLoadingState2::WaitingForImportDependencies, AsyncLoadingThread.ConditionalBeginResolveImportsTick, [&ThreadState](FAsyncPackage2* Package) { check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForImportDependencies); Package->AsyncPackageLoadingState = EAsyncPackageLoadingState2::ResolveImports; Package->GetPackageNode(Package_ResolveImports).ReleaseBarrier(&ThreadState); } )
```

<a id="sym-1240447"></a>

## FAsyncPackage2::ConditionalBeginResolveImports::__anonf11948722f02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8281 · function

```
FAsyncPackage2::ConditionalBeginResolveImports::__anonf11948722f02(FAsyncPackage2* Package)
```

Лямбда AST · строки 8281–8285

```
8280 Захват лямбды — [&ThreadState]
8282 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForImportDependencies)
8283 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::ResolveImports
8284 Вызывает Package->GetPackageNode(Package_ResolveImports).ReleaseBarrier(&ThreadState)
```

<a id="sym-1240448"></a>

## FAsyncPackage2::ConditionalBeginPostLoadPhase

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8289 · function

```
void FAsyncPackage2::ConditionalBeginPostLoadPhase(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 8289–8304

```
8291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginPostLoadPhase)
8295 Вызывает WaitForAllDependenciesToReachState(ThreadState, &FAsyncPackage2::AllDependenciesPostLoadReadyState, EAsyncPackageLoadingState2::PostLoad, AsyncLoadingThread.ConditionalBeginPostLoadTick, [&ThreadState](FAsyncPackage2* Package) { check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PostLoad); Package->AsyncPackageLoadingState = EAsyncPackageLoadingState2::PostLoad; Package->GetPackageNode(Package_PostLoad).ReleaseBarrier(&ThreadState); } )
```

<a id="sym-1240449"></a>

## FAsyncPackage2::ConditionalBeginPostLoadPhase::__anonf11948723002

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8297 · function

```
FAsyncPackage2::ConditionalBeginPostLoadPhase::__anonf11948723002(FAsyncPackage2* Package)
```

Лямбда AST · строки 8297–8302

```
8296 Захват лямбды — [&ThreadState]
8298 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PostLoad)
8300 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::PostLoad
8301 Вызывает Package->GetPackageNode(Package_PostLoad).ReleaseBarrier(&ThreadState)
```

<a id="sym-1240450"></a>

## FAsyncPackage2::Event_ResolveImports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8306 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ResolveImports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 8306–8330

```
8308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_ResolveImports)
8309 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
8311 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8312 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::ResolveImports)
8314 Объявляет — FAsyncPackageScope2 Scope(Package);
8315 Ветка препроцессора — #if WITH_EDITOR
8316   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
8319 Если (Package->LinkerLoadState.IsSet())
8321   Если (!Package->ResolveLinkerLoadImports(ThreadState))
8323     Возвращает EEventLoadNodeExecutionResult::Timeout
8327 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::PreloadExports
8328 Вызывает Package->GetPackageNode(Package_PreloadExports).ReleaseBarrier(&ThreadState)
8329 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240451"></a>

## FAsyncPackage2::Event_PreloadExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8332 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_PreloadExports(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 8332–8379

```
8334 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_PreloadExports)
8335 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
8337 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8338 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PreloadExports)
8340 Объявляет — FAsyncPackageScope2 Scope(Package);
8341 Ветка препроцессора — #if WITH_EDITOR
8342   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
8345 Если (Package->LinkerLoadState.IsSet())
8347   Если (!Package->PreloadLinkerLoadExports(ThreadState))
8349     Возвращает EEventLoadNodeExecutionResult::Timeout
8352   Если (Package->LinkerLoadState->Linker->ExternalReadDependencies.Num())
8354     Вызывает Package->ExternalReadDependencies.Append(MoveTemp(Package->LinkerLoadState->Linker->ExternalReadDependencies))
8357 Иначе
8359   Если (!Package->PreloadRuntimeExports(ThreadState))
8361     Возвращает EEventLoadNodeExecutionResult::Timeout
8365 Если (Package->ExternalReadDependencies.Num() == 0)
8367   Вызывает Package->GetPackageNode(Package_ExportsSerialized).ReleaseBarrier(&ThreadState)
8369 Иначе
8371   Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::WaitingForExternalReads
8372   Вызывает Package->AsyncLoadingThread.ExternalReadQueue.Enqueue(Package)
8373   Если (IsInParallelLoadingThread())
8375     Вызывает Package->AsyncLoadingThread.AltZenaphore.NotifyOne()
8378 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240452"></a>

## FAsyncPackage2::Event_ProcessPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8381 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ProcessPackageSummary(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST с фрагментами · строки 8381–8492

```
8383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_ProcessPackageSummary)
8384 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
8386 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8387 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForIo)
8388 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::ProcessPackageSummary
8390 Объявляет — FAsyncPackageScope2 Scope(Package);
8392 Ветка препроцессора — #if WITH_EDITOR
8393   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
8396 Вызывает Package->CallProgressCallbacks()
8398 Если (Package->LinkerLoadState.IsSet())
8400   Возвращает Package->ProcessLinkerLoadPackageSummary(ThreadState)
8402 Если (Package->HasLoadFailed())
8404   Если (Package->Desc.bCanBeImported)
8406     Объявляет — FWriteLockedPackageRef PackageRef = Package->AsyncLoadingThread.GlobalImportStore.FindPackageRefCheckedForWrite(Package->Desc.UPackageId, Package->Desc.UPackageName);
8407     Вызывает PackageRef->SetHasFailed()
8410 Иначе
8412   Вызывает TRACE_LOADTIME_PROCESS_SUMMARY_SCOPE(Package)
8413   Вызывает check(Package->ExportBundleEntryIndex == 0)
8415   Записывает в static_cast<FZenPackageHeader&>(Package->HeaderData) значение FZenPackageHeader::MakeView(Package->SerializationState.IoRequest.GetResultOrDie().GetView())
8416   Ветка препроцессора — #if WITH_EDITOR
8417     Объявляет — FAsyncPackageHeaderData* OptionalSegmentHeaderData = Package->OptionalSegmentHeaderData.GetPtrOrNull();
8418     Если (OptionalSegmentHeaderData)
8420       Записывает в static_cast<FZenPackageHeader&>(*OptionalSegmentHeaderData) значение FZenPackageHeader::MakeView(Package->OptionalSegmentSerializationState->IoRequest.GetResultOrDie().GetView())
8423   Если (Package->Desc.bCanBeImported)
8425     Объявляет — FWriteLockedPackageRef PackageRef = Package->AsyncLoadingThread.GlobalImportStore.FindPackageRefCheckedForWrite(Package->Desc.UPackageId, Package->Desc.UPackageName);
8426     Ветка препроцессора — #if WITH_EDITOR
8427       Если (Package->OptionalSegmentHeaderData.IsSet())
8429         Вызывает PackageRef->PreInsertPublicExports({ Package->HeaderData.ExportMap, Package->OptionalSegmentHeaderData->ExportMap })
8431       Фрагмент с неоднозначным синтаксисом — else
8434     Вызывает PackageRef->PreInsertPublicExports({ Package->HeaderData.ExportMap })
8438   Вызывает check(Package->Desc.PackageIdToLoad == FPackageId::FromName(Package->HeaderData.PackageName))
8439   Если (Package->Desc.PackagePathToLoad.IsEmpty())
8441     Записывает в Package->Desc.PackagePathToLoad значение FPackagePath::FromPackageNameUnchecked(Package->HeaderData.PackageName)
8444   Если (Package->Desc.UPackageName.IsNone())
8446     Записывает в Package->Desc.UPackageName значение Package->Desc.InstancingContext.RemapPackage(Package->HeaderData.PackageName)
8448   Вызывает check(Package->Desc.UPackageId == FPackageId::FromName(Package->Desc.UPackageName))
8449   Ветка препроцессора — #if WITH_EDITORONLY_DATA
8453     Если (Package->Desc.Loader != EPackageLoader::LinkerLoad // LinkerLoad handles capitalization in TryGetPackageInfoFromPackageStore && Package->Desc.UPackageName == Package->HeaderData.PackageName)
8456       Записывает в Package->Desc.UPackageName значение Package->HeaderData.PackageName
8459   Вызывает Package->CreateUPackage()
8460   Вызывает Package->LinkerRoot->SetPackageFlags(Package->HeaderData.PackageSummary->PackageFlags)
8461   Ветка препроцессора — #if WITH_EDITOR
8462     Записывает в Package->LinkerRoot->bIsCookedForEditor значение !!(Package->HeaderData.PackageSummary->PackageFlags & PKG_FilterEditorOnly)
8464   Если (const FZenPackageVersioningInfo* VersioningInfo = Package->HeaderData.VersioningInfo.GetPtrOrNull())
8466     Вызывает Package->LinkerRoot->SetLinkerPackageVersion(VersioningInfo->PackageVersion)
8467     Вызывает Package->LinkerRoot->SetLinkerLicenseeVersion(VersioningInfo->LicenseeVersion)
8468     Вызывает Package->LinkerRoot->SetLinkerCustomVersions(VersioningInfo->CustomVersions)
8470   Иначе
8472     Вызывает Package->LinkerRoot->SetLinkerPackageVersion(GPackageFileUEVersion)
8473     Вызывает Package->LinkerRoot->SetLinkerLicenseeVersion(GPackageFileLicenseeUEVersion)
8477   Объявляет — FName PackageNameToLoad = Package->Desc.PackagePathToLoad.GetPackageFName();
8478   Если (Package->Desc.UPackageName != PackageNameToLoad)
8480     Вызывает Package->Desc.InstancingContext.BuildPackageMapping(PackageNameToLoad, Package->Desc.UPackageName)
8483   Вызывает TRACE_LOADTIME_PACKAGE_SUMMARY(Package, Package->HeaderData.PackageName, Package->HeaderData.PackageSummary->HeaderSize, Package->HeaderData.ImportMap.Num(), Package->HeaderData.ExportMap.Num(), Package->Desc.Priority)
8486 Вызывает Package->AsyncLoadingThread.FinishInitializeAsyncPackage(ThreadState, Package)
8488 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::ProcessDependencies
8489 Вызывает Package->GetPackageNode(Package_ProcessDependencies).ReleaseBarrier(&ThreadState)
8491 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240453"></a>

## FAsyncPackage2::Event_ProcessDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8494 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ProcessDependencies(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 8494–8506

```
8496 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::WaitingForDependencies
8498 Вызывает Package->AsyncLoadingThread.FinishImportingPackages(ThreadState, Package)
8500 Если (!Package->AsyncLoadingThread.bHasRegisteredAllScriptObjects)
8502   Вызывает Package->SetupScriptDependencies()
8504 Вызывает Package->GetPackageNode(Package_DependenciesReady).ReleaseBarrier(&ThreadState)
8505 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240454"></a>

## FAsyncPackage2::Event_DependenciesReady

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8508 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_DependenciesReady(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 8508–8519

```
8510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_DependenciesReady)
8511 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
8513 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8514 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForDependencies)
8516 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DependenciesReady
8517 Вызывает Package->ConditionalBeginProcessPackageExports(ThreadState)
8518 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240455"></a>

## FAsyncPackage2::CallProgressCallbacks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8521 · function

```
void FAsyncPackage2::CallProgressCallbacks()
```

AST · строки 8521–8542

```
8523 Объявляет — FProgressCallbackEntry* Entry = ProgressCallbacksHead.load(std::memory_order_acquire);
8524 Если (!Entry)
8526   Завершает вызов без значения
8529 Объявляет — EAsyncLoadingProgress CurrentProgress = GetLoadingProgressFromState(AsyncPackageLoadingState);
8530 Если (CurrentProgress <= EAsyncLoadingProgress::Failed)
8532   Завершает вызов без значения
8535 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncPackage2::CallProgressCallbacks)
8537 Цикл с условием — while (Entry)
8539   Вызывает CallProgressCallback(*Entry, Desc.UPackageName, GetLinkerRoot(), CurrentProgress)
8540   Записывает в Entry значение Entry->Next.load(std::memory_order_relaxed)
```

<a id="sym-1240456"></a>

## FAsyncPackage2::InitializeExportArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8544 · function

```
void FAsyncPackage2::InitializeExportArchive(FExportArchive & Ar,bool bIsOptionalSegment)
```

AST · строки 8544–8577

```
8546 Вызывает Ar.SetUEVer(LinkerRoot->GetLinkerPackageVersion())
8547 Вызывает Ar.SetLicenseeUEVer(LinkerRoot->GetLinkerLicenseeVersion())
8549 Если (!LinkerRoot->GetLinkerCustomVersions().GetAllVersions().IsEmpty())
8551   Вызывает Ar.SetCustomVersions(LinkerRoot->GetLinkerCustomVersions())
8553 Вызывает Ar.SetUseUnversionedPropertySerialization((LinkerRoot->GetPackageFlags() & PKG_UnversionedProperties) != 0)
8554 Вызывает Ar.SetIsLoadingFromCookedPackage((LinkerRoot->GetPackageFlags() & PKG_Cooked) != 0)
8555 Вызывает Ar.SetIsLoading(true)
8556 Вызывает Ar.SetIsPersistent(true)
8557 Если (LinkerRoot->GetPackageFlags() & PKG_FilterEditorOnly)
8559   Вызывает Ar.SetFilterEditorOnly(true)
8561 Записывает в Ar.ArAllowLazyLoading значение true
8564 Записывает в Ar.PackageDesc значение &Desc
8565 Записывает в Ar.HeaderData значение &HeaderData
8566 Ветка препроцессора — #if WITH_EDITOR
8567   Если (bIsOptionalSegment)
8569     Записывает в Ar.HeaderData значение OptionalSegmentHeaderData.GetPtrOrNull()
8570     Вызывает check(Ar.HeaderData)
8573 Записывает в Ar.ImportStore значение &ImportStore
8574 Записывает в Ar.ExternalReadDependencies значение &ExternalReadDependencies
8575 Записывает в Ar.InstanceContext значение &Desc.InstancingContext
8576 Записывает в Ar.bIsOptionalSegment значение bIsOptionalSegment
```

<a id="sym-1240457"></a>

## CanDeferSerialization

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8581 · function

```
bool CanDeferSerialization(FExportObject & Export)
```

AST · строки 8581–8588

```
8583 Возвращает GAllowMultithreadedLoading && // Classes, CDOs and Archetype are serialized during the create export phase since they are required to be loaded by dependencies !Export.Object->GetClass()->IsChildOf(UField::StaticClass()) && !Export.Object->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) && !Export.Object->GetClass()->IsChildOf(UCookedMetaDataBase::StaticClass())
```

<a id="sym-1240458"></a>

## FAsyncPackage2::CreateRuntimeExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8590 · function

```
bool FAsyncPackage2::CreateRuntimeExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 8590–8700

```
8592 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateRuntimeExports)
8593 Вызывает UE_ASYNC_PACKAGE_DEBUG(Desc)
8595 Вызывает check(!LinkerLoadState.IsSet())
8596 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8597 Вызывает check(AsyncPackageLoadingState >= EAsyncPackageLoadingState2::DependenciesReady)
8599 Если (HasLoadFailed())
8601   Возвращает true
8604 Объявляет — FAsyncPackageScope2 Scope(this);
8605 Ветка препроцессора — #if WITH_EDITOR
8606   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Desc.PIEInstanceID);
8609 Цикл с условием — while (ProcessedExportBundlesCount < Data.TotalExportBundleCount)
8611   Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("CreateRuntimeExports"), TEXT("Beginning Creating Exports for runtime bundle %d"), ProcessedExportBundlesCount)
8613   Объявляет — bool bIsOptionalSegment = false;
8614   Ветка препроцессора — #if WITH_EDITOR
8615     Объявляет — const FAsyncPackageHeaderData* LocalHeaderData;
8616     Объявляет — FAsyncPackageSerializationState* LocalSerializationState;
8617     Записывает в bIsOptionalSegment значение ProcessedExportBundlesCount == 1
8619     Если (bIsOptionalSegment)
8621       Записывает в LocalHeaderData значение OptionalSegmentHeaderData.GetPtrOrNull()
8622       Вызывает check(LocalHeaderData)
8623       Записывает в LocalSerializationState значение OptionalSegmentSerializationState.GetPtrOrNull()
8624       Вызывает check(LocalSerializationState)
8626     Иначе
8628       Вызывает check(ProcessedExportBundlesCount == 0)
8629       Записывает в LocalHeaderData значение &HeaderData
8630       Записывает в LocalSerializationState значение &SerializationState
8632     Ветка препроцессора — #else
8633       Объявляет — const FAsyncPackageHeaderData* LocalHeaderData = &HeaderData;
8634       Объявляет — FAsyncPackageSerializationState* LocalSerializationState = &SerializationState;
8636   Объявляет — const FIoBuffer& IoBuffer = LocalSerializationState->IoRequest.GetResultOrDie();
8637   Объявляет — FExportArchive Ar(IoBuffer);
8638   Вызывает InitializeExportArchive(Ar, bIsOptionalSegment)
8640   Цикл с условием — while (ExportBundleEntryIndex < LocalHeaderData->ExportBundleEntries.Num())
8642     Объявляет — const FExportBundleEntry& BundleEntry = LocalHeaderData->ExportBundleEntries[ExportBundleEntryIndex];
8643     Если (BundleEntry.LocalExportIndex < uint32(LocalHeaderData->ExportMap.Num()))
8645       Объявляет — const FExportMapEntry& ExportMapEntry = LocalHeaderData->ExportMap[BundleEntry.LocalExportIndex];
8646       Объявляет — FExportObject& Export = LocalHeaderData->ExportsView[BundleEntry.LocalExportIndex];
8648       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Create)
8650         Если (!Export.Object)
8652           Вызывает EventDrivenCreateExport(*LocalHeaderData, BundleEntry.LocalExportIndex)
8658       Иначе
8658         Если (Export.Object && !Export.Object->HasAnyFlags(RF_LoadCompleted, std::memory_order_acquire) && !CanDeferSerialization(Export))
8660           Вызывает check(BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
8662           Вызывает EventDrivenSerializeExport(*LocalHeaderData, BundleEntry.LocalExportIndex, &Ar)
8665     Иначе
8667       Объявляет — uint32 CellExportIndex = BundleEntry.LocalExportIndex - LocalHeaderData->ExportMap.Num();
8668       Объявляет — const FCellExportMapEntry& CellExportMapEntry = LocalHeaderData->CellExportMap[CellExportIndex];
8669       Объявляет — FExportCell& CellExport = LocalHeaderData->CellExportsView[CellExportIndex];
8671       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Create)
8673         Если (!CellExport.Cell)
8675           Вызывает EventDrivenCreateCellExport(*LocalHeaderData, BundleEntry.LocalExportIndex, &Ar)
8678       Иначе
8680         Вызывает check(BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
8681         Вызывает check(CellExport.Cell)
8682         Вызывает EventDrivenSerializeCellExport(*LocalHeaderData, BundleEntry.LocalExportIndex, &Ar)
8685     Операция — ++ExportBundleEntryIndex
8688   Записывает в ExportBundleEntryIndex значение 0
8690   Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("CreateRuntimeExports"), TEXT("Finished Creating Exports for runtime bundle %d"), ProcessedExportBundlesCount)
8692   Если (++ProcessedExportBundlesCount == Data.TotalExportBundleCount)
8694     Записывает в ProcessedExportBundlesCount значение 0
8695     Возвращает true
8699 Возвращает false
```

<a id="sym-1240459"></a>

## FAsyncPackage2::PreloadRuntimeExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8702 · function

```
bool FAsyncPackage2::PreloadRuntimeExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 8702–8802

```
8704 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PreloadRuntimeExports)
8705 Вызывает UE_ASYNC_PACKAGE_DEBUG(Desc)
8707 Вызывает check(!LinkerLoadState.IsSet())
8708 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
8709 Вызывает check(AsyncPackageLoadingState >= EAsyncPackageLoadingState2::ResolveImports)
8711 Если (HasLoadFailed())
8713   Возвращает true
8716 Объявляет — FAsyncPackageScope2 Scope(this);
8717 Ветка препроцессора — #if WITH_EDITOR
8718   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Desc.PIEInstanceID);
8721 Цикл с условием — while (ProcessedExportBundlesCount < Data.TotalExportBundleCount)
8723   Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("PreloadRuntimeExports"), TEXT("Beginning Preloads of runtime export bundle %d"), ProcessedExportBundlesCount)
8725   Объявляет — bool bIsOptionalSegment = false;
8726   Ветка препроцессора — #if WITH_EDITOR
8727     Объявляет — const FAsyncPackageHeaderData* LocalHeaderData;
8728     Объявляет — FAsyncPackageSerializationState* LocalSerializationState;
8729     Записывает в bIsOptionalSegment значение ProcessedExportBundlesCount == 1
8731     Если (bIsOptionalSegment)
8733       Записывает в LocalHeaderData значение OptionalSegmentHeaderData.GetPtrOrNull()
8734       Вызывает check(LocalHeaderData)
8735       Записывает в LocalSerializationState значение OptionalSegmentSerializationState.GetPtrOrNull()
8736       Вызывает check(LocalSerializationState)
8738     Иначе
8740       Вызывает check(ProcessedExportBundlesCount == 0)
8741       Записывает в LocalHeaderData значение &HeaderData
8742       Записывает в LocalSerializationState значение &SerializationState
8744     Ветка препроцессора — #else
8745       Объявляет — const FAsyncPackageHeaderData* LocalHeaderData = &HeaderData;
8746       Объявляет — FAsyncPackageSerializationState* LocalSerializationState = &SerializationState;
8748   Объявляет — const FIoBuffer& IoBuffer = LocalSerializationState->IoRequest.GetResultOrDie();
8749   Объявляет — FExportArchive Ar(IoBuffer);
8750   Вызывает InitializeExportArchive(Ar, bIsOptionalSegment)
8752   Цикл с условием — while (ExportBundleEntryIndex < LocalHeaderData->ExportBundleEntries.Num())
8754     Объявляет — const FExportBundleEntry& BundleEntry = LocalHeaderData->ExportBundleEntries[ExportBundleEntryIndex];
8755     Если (BundleEntry.LocalExportIndex < uint32(LocalHeaderData->ExportMap.Num()))
8757       Объявляет — const FExportMapEntry& ExportMapEntry = LocalHeaderData->ExportMap[BundleEntry.LocalExportIndex];
8758       Объявляет — FExportObject& Export = LocalHeaderData->ExportsView[BundleEntry.LocalExportIndex];
8760       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
8765         Если (Export.Object && !Export.Object->HasAnyFlags(RF_LoadCompleted, std::memory_order_acquire))
8767           Вызывает EventDrivenSerializeExport(*LocalHeaderData, BundleEntry.LocalExportIndex, &Ar)
8771     Иначе
8773       Объявляет — uint32 CellExportIndex = BundleEntry.LocalExportIndex - LocalHeaderData->ExportMap.Num();
8774       Объявляет — const FCellExportMapEntry& CellExportMapEntry = LocalHeaderData->CellExportMap[CellExportIndex];
8775       Объявляет — FExportCell& CellExport = LocalHeaderData->CellExportsView[CellExportIndex];
8777       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
8779         Если (!CellExport.bSerialized)
8781           Вызывает EventDrivenSerializeCellExport(*LocalHeaderData, BundleEntry.LocalExportIndex, &Ar)
8785     Операция — ++ExportBundleEntryIndex
8788   Записывает в ExportBundleEntryIndex значение 0
8790   Вызывает UE_ASYNC_PACKAGE_LOG(VeryVerbose, Desc, TEXT("PreloadRuntimeExports"), TEXT("Finished Preloads of runtime export bundle %d"), ProcessedExportBundlesCount)
8792   Если (++ProcessedExportBundlesCount == Data.TotalExportBundleCount)
8794     Записывает в ProcessedExportBundlesCount значение 0
8796     Вызывает ReleaseHeaderRef()
8797     Возвращает true
8801 Возвращает false
```

<a id="sym-1240460"></a>

## FAsyncPackage2::EventDrivenIndexToObject

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8804 · function

```
UObject * FAsyncPackage2::EventDrivenIndexToObject(const FAsyncPackageHeaderData & Header,FPackageObjectIndex Index,bool bCheckSerialized)
```

AST · строки 8804–8853

```
8806 Объявляет — UObject* Result = nullptr;
8807 Если (Index.IsNull())
8809   Возвращает Result
8811 Если (Index.IsExport())
8813   Объявляет — const FExportObject& Export = Header.ExportsView[Index.ToExport()];
8814   Записывает в Result значение Export.Object
8815   Вызывает UE_CLOGF(!Result, LogStreaming, Warning, "Missing Dependency, missing export (%ls) in package %ls. \n\tExport Details - Index: 0x%llX, Super: '%ls', Template: '%ls', LoadFailed: %ls, Filtered: %ls (%ls), FoundInMemory: %ls", *Header.NameMap.GetName(Header.ExportMap[Index.ToExport()].ObjectName).ToString(), *Desc.PackagePathToLoad.GetPackageFName().ToString(), Index.Value(), (Export.SuperObject ? *Export.SuperObject->GetPathName() : TEXT("null")), (Export.TemplateObject ? *Export.TemplateObject->GetPathName() : TEXT("null")), (Export.bExportLoadFailed ? TEXT("true") : TEXT("false")), (Export.bFiltered ? TEXT("true") : TEXT("false")), LexToString(Header.ExportMap[Index.ToExport()].FilterFlags), (Export.bWasFoundInMemory ? TEXT("true") : TEXT("false")))
8826 Иначе
8826   Если (Index.IsImport())
8828     Записывает в Result значение ImportStore.GetImportObject(Header, Index)
8829     Вызывает UE_CLOGF(!Result, LogStreaming, Warning, "Missing Dependency, missing %ls import %ls(0x%llX) for package %ls", Index.IsScriptImport() ? TEXT("script") : TEXT("package"), *ImportStore.GetImportName(Header, Index), Index.Value(), *Desc.PackagePathToLoad.GetPackageFName().ToString())
8835 Ветка препроцессора — #if DO_CHECK
8836   Если (Result && bCheckSerialized)
8838     Объявляет — bool bIsSerialized = Index.IsScriptImport() || Result->IsA(UPackage::StaticClass()) || Result->HasAllFlags(RF_WasLoaded | RF_LoadCompleted);
8839     Если (!bIsSerialized)
8841       Вызывает UE_LOGF(LogStreaming, Warning, "Missing Dependency, '%ls' (0x%llX) for package %ls has not been serialized yet.", *Result->GetFullName(), Index.Value(), *Desc.PackagePathToLoad.GetPackageFName().ToString())
8847   Если (Result)
8849     Вызывает UE_CLOGF(Result->IsUnreachable(), LogStreaming, Fatal, "Returning an object  (%ls) from EventDrivenIndexToObject that is unreachable.", *Result->GetFullName())
8852 Возвращает Result
```

<a id="sym-1240461"></a>

## FAsyncPackage2::ProcessExportDependencies

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8855 · function

```
void FAsyncPackage2::ProcessExportDependencies(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportBundleEntry::EExportCommandType CommandType)
```

AST · строки 8855–8928

```
8857 Операция — static_assert(FExportBundleEntry::ExportCommandType_Count == 2, "Expected the only export command types fo be Create and Serialize");
8859 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessExportDependencies)
8860 Объявляет — const FDependencyBundleHeader& DependencyBundle = Header.DependencyBundleHeaders[LocalExportIndex];
8861 Если (DependencyBundle.FirstEntryIndex < 0)
8863   Завершает вызов без значения
8865 Объявляет — int32 RunningIndex = DependencyBundle.FirstEntryIndex;
8866 Если (CommandType == FExportBundleEntry::ExportCommandType_Serialize)
8869   Цикл — for (int32 Index = 0; Index < FExportBundleEntry::ExportCommandType_Count; ++Index)
8871     Обновляет RunningIndex операцией += с DependencyBundle.EntryCount[FExportBundleEntry::ExportCommandType_Create][Index]
8875 Цикл — for (int32 Index = DependencyBundle.EntryCount[CommandType][FExportBundleEntry::ExportCommandType_Create]; Index > 0; --Index)
8877   Объявляет — const FDependencyBundleEntry& Dep = Header.DependencyBundleEntries[RunningIndex++];
8878   Если (Dep.LocalImportOrExportIndex.IsExport())
8880     Если (Dep.LocalImportOrExportIndex.ToExport() < Header.ExportsView.Num())
8882       Вызывает ConditionalCreateExport(Header, Dep.LocalImportOrExportIndex.ToExport())
8884     Иначе
8886       Вызывает ConditionalCreateCellExport(Header, Dep.LocalImportOrExportIndex.ToExport())
8889   Иначе
8891     Если (Dep.LocalImportOrExportIndex.ToImport() < Header.ImportMap.Num())
8893       Вызывает ConditionalCreateImport(Header, Dep.LocalImportOrExportIndex.ToImport())
8895     Иначе
8897       Вызывает ConditionalCreateCellImport(Header, Dep.LocalImportOrExportIndex.ToImport())
8902 Цикл — for (int32 Index = DependencyBundle.EntryCount[CommandType][FExportBundleEntry::ExportCommandType_Serialize]; Index > 0; Index--)
8904   Объявляет — const FDependencyBundleEntry& Dep = Header.DependencyBundleEntries[RunningIndex++];
8905   Если (Dep.LocalImportOrExportIndex.IsExport())
8907     Если (Dep.LocalImportOrExportIndex.ToExport() < Header.ExportsView.Num())
8909       Вызывает ConditionalSerializeExport(Header, Dep.LocalImportOrExportIndex.ToExport())
8911     Иначе
8913       Вызывает ConditionalSerializeCellExport(Header, Dep.LocalImportOrExportIndex.ToExport())
8916   Иначе
8918     Если (Dep.LocalImportOrExportIndex.ToImport() < Header.ImportMap.Num())
8920       Вызывает ConditionalSerializeImport(Header, Dep.LocalImportOrExportIndex.ToImport())
8922     Иначе
8924       Вызывает ConditionalSerializeCellImport(Header, Dep.LocalImportOrExportIndex.ToImport())
```

<a id="sym-1240462"></a>

## FAsyncPackage2::GetPublicExportIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8930 · function

```
int32 FAsyncPackage2::GetPublicExportIndex(uint64 ExportHash,FAsyncPackageHeaderData * & OutHeader)
```

AST · строки 8930–8954

```
8932 Цикл — for (int32 ExportIndex = 0; ExportIndex < HeaderData.ExportMap.Num(); ++ExportIndex)
8934   Если (HeaderData.ExportMap[ExportIndex].PublicExportHash == ExportHash)
8936     Записывает в OutHeader значение &HeaderData
8937     Возвращает ExportIndex
8940 Ветка препроцессора — #if WITH_EDITOR
8941   Если (FAsyncPackageHeaderData* OptionalSegmentHeaderDataPtr = OptionalSegmentHeaderData.GetPtrOrNull())
8943     Цикл — for (int32 ExportIndex = 0; ExportIndex < OptionalSegmentHeaderDataPtr->ExportMap.Num(); ++ExportIndex)
8945       Если (OptionalSegmentHeaderDataPtr->ExportMap[ExportIndex].PublicExportHash == ExportHash)
8947         Записывает в OutHeader значение OptionalSegmentHeaderDataPtr
8948         Возвращает HeaderData.ExportMap.Num() + ExportIndex
8953 Возвращает -1
```

<a id="sym-1240463"></a>

## FAsyncPackage2::ConditionalCreateExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8956 · function

```
void FAsyncPackage2::ConditionalCreateExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

AST · строки 8956–8963

```
8958 Если (!Header.ExportsView[LocalExportIndex].Object)
8960   Объявляет — FAsyncPackageScope2 Scope(this);
8961   Вызывает EventDrivenCreateExport(Header, LocalExportIndex)
```

<a id="sym-1240464"></a>

## FAsyncPackage2::ConditionalSerializeExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8965 · function

```
void FAsyncPackage2::ConditionalSerializeExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

AST · строки 8965–8987

```
8967 Объявляет — FExportObject& Export = Header.ExportsView[LocalExportIndex];
8969 Если (!Export.Object && !(Export.bFiltered || Export.bExportLoadFailed))
8971   Вызывает ConditionalCreateExport(Header, LocalExportIndex)
8974 Если (!Export.Object || (Export.bFiltered || Export.bExportLoadFailed))
8976   Завершает вызов без значения
8982 Если (!Export.Object->HasAllFlags(RF_LoadCompleted, std::memory_order_acquire))
8984   Объявляет — FAsyncPackageScope2 Scope(this);
8985   Вызывает EventDrivenSerializeExport(Header, LocalExportIndex, nullptr)
```

<a id="sym-1240465"></a>

## FAsyncPackage2::ConditionalCreateImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 8989 · function

```
void FAsyncPackage2::ConditionalCreateImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

AST · строки 8989–9017

```
8991 Объявляет — const FPackageObjectIndex& ObjectIndex = Header.ImportMap[LocalImportIndex];
8992 Вызывает check(ObjectIndex.IsPackageImport())
8993 Если (UObject* FromImportStore = ImportStore.GetImportObject(Header, ObjectIndex))
8995   Завершает вызов без значения
8998 Объявляет — FPackageImportReference PackageImportRef = ObjectIndex.ToPackageImportRef();
8999 Объявляет — FAsyncPackage2* SourcePackage = Header.ImportedAsyncPackagesView[PackageImportRef.GetImportedPackageIndex()];
9000 Если (!SourcePackage)
9002   Завершает вызов без значения
9004 Объявляет — uint64 ExportHash = Header.ImportedPublicExportHashes[PackageImportRef.GetImportedPublicExportHashIndex()];
9005 Объявляет — FAsyncPackageHeaderData* SourcePackageHeader = nullptr;
9008 Если (SourcePackage->TryAddHeaderRef())
9010   Объявляет — int32 ExportIndex = SourcePackage->GetPublicExportIndex(ExportHash, SourcePackageHeader);
9011   Если (ExportIndex >= 0)
9013     Вызывает SourcePackage->ConditionalCreateExport(*SourcePackageHeader, ExportIndex)
9015   Вызывает SourcePackage->ReleaseHeaderRef()
```

<a id="sym-1240466"></a>

## FAsyncPackage2::ConditionalSerializeImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9019 · function

```
void FAsyncPackage2::ConditionalSerializeImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

AST · строки 9019–9054

```
9021 Объявляет — const FPackageObjectIndex& ObjectIndex = Header.ImportMap[LocalImportIndex];
9022 Вызывает check(ObjectIndex.IsPackageImport())
9024 Если (UObject* FromImportStore = ImportStore.GetImportObject(Header, ObjectIndex))
9029   Если (FromImportStore->HasAllFlags(RF_LoadCompleted, std::memory_order_acquire))
9031     Завершает вызов без значения
9035 Объявляет — FPackageImportReference PackageImportRef = ObjectIndex.ToPackageImportRef();
9036 Объявляет — FAsyncPackage2* SourcePackage = Header.ImportedAsyncPackagesView[PackageImportRef.GetImportedPackageIndex()];
9037 Если (!SourcePackage)
9039   Завершает вызов без значения
9041 Объявляет — uint64 ExportHash = Header.ImportedPublicExportHashes[PackageImportRef.GetImportedPublicExportHashIndex()];
9042 Объявляет — FAsyncPackageHeaderData* SourcePackageHeader = nullptr;
9045 Если (SourcePackage->TryAddHeaderRef())
9047   Объявляет — int32 ExportIndex = SourcePackage->GetPublicExportIndex(ExportHash, SourcePackageHeader);
9048   Если (ExportIndex >= 0)
9050     Вызывает SourcePackage->ConditionalSerializeExport(*SourcePackageHeader, ExportIndex)
9052   Вызывает SourcePackage->ReleaseHeaderRef()
```

<a id="sym-1240467"></a>

## FAsyncPackage2::GetPublicCellExportIndexAsLocalIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9056 · function

```
int32 FAsyncPackage2::GetPublicCellExportIndexAsLocalIndex(uint64 CellExportHash,FAsyncPackageHeaderData * & OutHeader)
```

AST · строки 9056–9067

```
9058 Цикл — for (int32 CellExportIndex = 0; CellExportIndex < HeaderData.CellExportMap.Num(); ++CellExportIndex)
9060   Если (HeaderData.CellExportMap[CellExportIndex].PublicExportHash == CellExportHash)
9062     Записывает в OutHeader значение &HeaderData
9063     Возвращает CellExportIndex + HeaderData.ExportMap.Num()
9066 Возвращает -1
```

<a id="sym-1240468"></a>

## FAsyncPackage2::ConditionalCreateCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9069 · function

```
void FAsyncPackage2::ConditionalCreateCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

AST · строки 9069–9077

```
9071 Объявляет — const int32 CellExportIndex = LocalExportIndex - Header.ExportMap.Num();
9072 Если (!Header.CellExportsView[CellExportIndex].Cell)
9074   Объявляет — FAsyncPackageScope2 Scope(this);
9075   Вызывает EventDrivenCreateCellExport(Header, LocalExportIndex, nullptr)
```

<a id="sym-1240469"></a>

## FAsyncPackage2::ConditionalSerializeCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9079 · function

```
void FAsyncPackage2::ConditionalSerializeCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

AST · строки 9079–9089

```
9081 Вызывает ConditionalCreateCellExport(Header, LocalExportIndex)
9083 Объявляет — const int32 CellExportIndex = LocalExportIndex - Header.ExportMap.Num();
9084 Если (!Header.CellExportsView[CellExportIndex].bSerialized)
9086   Объявляет — FAsyncPackageScope2 Scope(this);
9087   Вызывает EventDrivenSerializeCellExport(Header, LocalExportIndex, nullptr)
```

<a id="sym-1240470"></a>

## FAsyncPackage2::ConditionalCreateCellImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9091 · function

```
void FAsyncPackage2::ConditionalCreateCellImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

AST · строки 9091–9120

```
9093 Объявляет — const int32 CellImportIndex = LocalImportIndex - Header.ImportMap.Num();
9094 Объявляет — const FPackageObjectIndex& CellIndex = Header.CellImportMap[CellImportIndex];
9095 Вызывает check(CellIndex.IsPackageImport())
9096 Если (Verse::VCell* FromImportStore = ImportStore.FindOrGetImportCell(Header, CellIndex))
9098   Завершает вызов без значения
9101 Объявляет — FPackageImportReference PackageImportRef = CellIndex.ToPackageImportRef();
9102 Объявляет — FAsyncPackage2* SourcePackage = Header.ImportedAsyncPackagesView[PackageImportRef.GetImportedPackageIndex()];
9103 Если (!SourcePackage)
9105   Завершает вызов без значения
9107 Объявляет — uint64 CellExportHash = Header.ImportedPublicExportHashes[PackageImportRef.GetImportedPublicExportHashIndex()];
9108 Объявляет — FAsyncPackageHeaderData* SourcePackageHeader = nullptr;
9111 Если (SourcePackage->TryAddHeaderRef())
9113   Объявляет — const int32 LocalExportIndex = SourcePackage->GetPublicCellExportIndexAsLocalIndex(CellExportHash, SourcePackageHeader);
9114   Если (LocalExportIndex >= 0)
9116     Вызывает SourcePackage->ConditionalCreateCellExport(*SourcePackageHeader, LocalExportIndex)
9118   Вызывает SourcePackage->ReleaseHeaderRef()
```

<a id="sym-1240471"></a>

## FAsyncPackage2::ConditionalSerializeCellImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9122 · function

```
void FAsyncPackage2::ConditionalSerializeCellImport(const FAsyncPackageHeaderData & Header,int32 LocalImportIndex)
```

AST · строки 9122–9147

```
9124 Объявляет — const int32 CellImportIndex = LocalImportIndex - Header.ImportMap.Num();
9125 Объявляет — const FPackageObjectIndex& CellIndex = Header.CellImportMap[CellImportIndex];
9126 Вызывает check(CellIndex.IsPackageImport())
9128 Объявляет — FPackageImportReference PackageImportRef = CellIndex.ToPackageImportRef();
9129 Объявляет — FAsyncPackage2* SourcePackage = Header.ImportedAsyncPackagesView[PackageImportRef.GetImportedPackageIndex()];
9130 Если (!SourcePackage)
9132   Завершает вызов без значения
9134 Объявляет — uint64 CellExportHash = Header.ImportedPublicExportHashes[PackageImportRef.GetImportedPublicExportHashIndex()];
9135 Объявляет — FAsyncPackageHeaderData* SourcePackageHeader = nullptr;
9138 Если (SourcePackage->TryAddHeaderRef())
9140   Объявляет — const int32 LocalExportIndex = SourcePackage->GetPublicCellExportIndexAsLocalIndex(CellExportHash, SourcePackageHeader);
9141   Если (LocalExportIndex >= 0)
9143     Вызывает SourcePackage->ConditionalSerializeCellExport(*SourcePackageHeader, LocalExportIndex)
9145   Вызывает SourcePackage->ReleaseHeaderRef()
```

<a id="sym-1240472"></a>

## FAsyncPackage2::GetNameFromPackageObjectIndex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9149 · function

```
FString FAsyncPackage2::GetNameFromPackageObjectIndex(const FAsyncPackageHeaderData & Header,FPackageObjectIndex Index)
```

AST · строки 9149–9171

```
9151 Объявляет — FString Out;
9152 Если (Index.IsExport())
9154   Если (LinkerLoadState.IsSet())
9156     Записывает в Out значение LinkerLoadState->Linker->ExportMap[Index.ToExport()].ObjectName.ToString()
9158   Иначе
9160     Объявляет — FName Name(NAME_None);
9161     Вызывает Header.NameMap.TryGetName(Header.ExportMap[Index.ToExport()].ObjectName, Name)
9162     Записывает в Out значение Name.ToString()
9165 Иначе
9165   Если (Index.IsImport())
9167     Записывает в Out значение ImportStore.GetImportName(Header, Index)
9170 Возвращает Out
```

<a id="sym-1240473"></a>

## AsyncLoading2::Private::FExcludedClassSet::UpdateClasses

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9186 · function

```
void AsyncLoading2::Private::FExcludedClassSet::UpdateClasses()
```

AST · строки 9186–9218

```
9188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExcludedClassSet::UpdateClasses)
9190 Объявляет — FWriteScopeLock ScopeLock(Lock);
9192 Объявляет — uint64 CurrentVersion = GetRegisteredClassesVersionNumber();
9194 Если (ExcludedClassNames.Num())
9196   Вызывает ExcludedClasses.Reset()
9198   Цикл — for (auto It = ExcludedClassNames.CreateIterator(); It; ++It)
9200     Если (UClass* Class = FindObject<UClass>(nullptr, *It))
9202       Если (Class->IsNative())
9204         Вызывает ExcludedNativeClasses.Add(Class)
9207         Вызывает It.RemoveCurrent()
9209       Иначе
9211         Вызывает ExcludedClasses.Add(Class)
9217 Записывает в ClassesVersionNumber значение CurrentVersion
```

<a id="sym-1240474"></a>

## AsyncLoading2::Private::FExcludedClassSet::ResetNoLock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9220 · function

```
void AsyncLoading2::Private::FExcludedClassSet::ResetNoLock()
```

AST · строки 9220–9226

```
9222 Вызывает ExcludedClassNames.Reset()
9223 Вызывает ExcludedClasses.Reset()
9224 Вызывает ExcludedNativeClasses.Reset()
9225 Записывает в ClassesVersionNumber значение 0
```

<a id="sym-1240475"></a>

## AsyncLoading2::Private::FExcludedClassSet::OnConfigSectionChanged

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9228 · function

```
void AsyncLoading2::Private::FExcludedClassSet::OnConfigSectionChanged()
```

AST · строки 9228–9251

```
9230 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExcludedClassSet::OnConfigSectionChanged)
9232 Объявляет — FWriteScopeLock ScopeLock(Lock);
9234 Вызывает ResetNoLock()
9236 Если (GConfig && GConfig->IsReadyForUse())
9238   Объявляет — const TCHAR* SectionName = FPlatformProperties::RequiresCookedData() ? TEXT("/Script/Engine.StreamingSettings") : TEXT("/Script/Engine.EditorStreamingSettings");
9240   Если (const FConfigSection* ConfigSection = GConfig->GetSection(SectionName, false, GEngineIni))
9242     Перебор — for (const auto& It : *ConfigSection)
9244       Если (It.Key == Name)
9246         Вызывает ExcludedClassNames.Add(It.Value.GetValue())
```

<a id="sym-1240476"></a>

## AsyncLoading2::Private::FExcludedClassSet::FExcludedClassSet

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9253 · function

```
AsyncLoading2::Private::FExcludedClassSet::FExcludedClassSet(const TCHAR * InName)
```

AST · строки 9253–9264

```
9254 Инициализирует — : Name(InName)
9256 Записывает в ConfigDelegate значение FCoreDelegates::TSOnConfigSectionsChanged().AddLambda( [this](const FString&, const TSet<FString>&) { OnConfigSectionChanged(); } )
9263 Вызывает OnConfigSectionChanged()
```

<a id="sym-1240477"></a>

## AsyncLoading2::Private::FExcludedClassSet::FExcludedClassSet::__anonf11948723102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9258 · function

```
AsyncLoading2::Private::FExcludedClassSet::FExcludedClassSet::__anonf11948723102(const FString&, const TSet<FString>&)
```

Лямбда AST · строки 9258–9260

```
9257 Захват лямбды — [this]
9259 Вызывает OnConfigSectionChanged()
```

<a id="sym-1240478"></a>

## AsyncLoading2::Private::FExcludedClassSet::~FExcludedClassSet

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9266 · function

```
AsyncLoading2::Private::FExcludedClassSet::~FExcludedClassSet()
```

AST · строки 9266–9269

```
9268 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().Remove(ConfigDelegate)
```

<a id="sym-1240479"></a>

## AsyncLoading2::Private::FExcludedClassSet::IsExcluded

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9271 · function

```
bool AsyncLoading2::Private::FExcludedClassSet::IsExcluded(UClass * Class)
```

AST · строки 9271–9306

```
9273 Цикл с условием — while (true)
9275   Объявляет — UE::TReadScopeLock ScopeLock(Lock);
9277   Объявляет — uint64 CurrentVersion = GetRegisteredClassesVersionNumber();
9278   Если (ClassesVersionNumber != CurrentVersion)
9281     Вызывает ScopeLock.ReadUnlock()
9283     Вызывает UpdateClasses()
9285     Переходит к следующей итерации — continue;
9288   Перебор — for (UClass* ExcludedClass : ExcludedClasses)
9290     Если (Class->IsChildOf(ExcludedClass))
9292       Возвращает true
9296   Перебор — for (UClass* ExcludedClass : ExcludedNativeClasses)
9298     Если (Class->IsChildOf(ExcludedClass))
9300       Возвращает true
9304   Возвращает false
```

<a id="sym-1240480"></a>

## FAsyncPackage2::CanRunNodeAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9311 · function

```
bool FAsyncPackage2::CanRunNodeAsync(const FAsyncLoadEventSpec * Spec) const
```

AST · строки 9311–9335

```
9313 Если (Spec->Func == &FAsyncPackage2::Event_PreloadExports)
9315   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncPackage2::CanRunNodeAsync)
9317   Объявляет — static AsyncLoading2::Private::FExcludedClassSet ParallelPreloadExclusions(TEXT("ParallelPreloadExclusions"));
9319   Объявляет — const int32 ExportCount = Data.Exports.Num();
9320   Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportCount; ++ExportIndex)
9322     Объявляет — FExportObject& Export = Data.Exports[ExportIndex];
9324     Если (Export.Object)
9326       Если (ParallelPreloadExclusions.IsExcluded(Export.Object->GetClass()))
9328         Возвращает false
9334 Возвращает true
```

<a id="sym-1240481"></a>

## FSerializationMutex::FSerializationMutex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9342 · function

```
FSerializationMutex::FSerializationMutex(UE::FMutex & InMutex)
```

AST · строки 9342–9350

```
9343 Инициализирует — : Mutex(InMutex)
9345 Если (!Mutex.TryLock())
9347   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializationMutexContention)
9348   Вызывает Mutex.Lock()
```

<a id="sym-1240482"></a>

## FSerializationMutex::~FSerializationMutex

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9352 · function

```
FSerializationMutex::~FSerializationMutex()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9352–9355

```
9354 Вызывает Mutex.Unlock()
```

<a id="sym-1240483"></a>

## FAsyncPackage2::EventDrivenCreateExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9358 · function

```
void FAsyncPackage2::EventDrivenCreateExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex)
```

AST · строки 9358–9587

```
9360 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateExport)
9362 Объявляет — const FExportMapEntry& Export = Header.ExportMap[LocalExportIndex];
9363 Объявляет — FExportObject& ExportObject = Header.ExportsView[LocalExportIndex];
9364 Объявляет — UObject*& Object = ExportObject.Object;
9366 Вызывает TRACE_LOADTIME_CREATE_EXPORT_SCOPE(this, &Object)
9368 Объявляет — FName ObjectName;
9370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ObjectNameFixup)
9371 Записывает в ObjectName значение Header.NameMap.GetName(Export.ObjectName)
9374 Записывает в ExportObject.bFiltered значение AsyncLoading2_ShouldSkipLoadingExport(Export.FilterFlags)
9375 Если (ExportObject.bFiltered || ExportObject.bExportLoadFailed)
9377   Если (ExportObject.bExportLoadFailed)
9379     Вызывает UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("CreateExport"), TEXT("Skipped failed export %s"), *ObjectName.ToString())
9381   Иначе
9383     Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(Verbose, Desc, TEXT("CreateExport"), TEXT("Skipped filtered export %s"), *ObjectName.ToString())
9385   Завершает вызов без значения
9388 Вызывает ProcessExportDependencies(Header, LocalExportIndex, FExportBundleEntry::ExportCommandType_Create)
9390 Объявляет — FSerializationMutex ScopeLock(SerializationMutex);
9393 Если (Object)
9395   Завершает вызов без значения
9398 Объявляет — bool bIsCompleteyLoaded = false;
9399 Объявляет — UClass* LoadClass = Export.ClassIndex.IsNull() ? UClass::StaticClass() : CastEventDrivenIndexToObject<UClass>(Header, Export.ClassIndex, true);
9400 Объявляет — UObject* ThisParent = Export.OuterIndex.IsNull() ? LinkerRoot : EventDrivenIndexToObject(Header, Export.OuterIndex, false);
9402 Если (!LoadClass)
9404   Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("CreateExport"), TEXT("Could not find class object (0x%llX - '%s') for %s"), Export.ClassIndex.Value(), *GetNameFromPackageObjectIndex(Header, Export.ClassIndex), *ObjectName.ToString())
9405   Записывает в ExportObject.bExportLoadFailed значение true
9406   Завершает вызов без значения
9408 Если (!ThisParent)
9410   Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("CreateExport"), TEXT("Could not find outer (0x%llX - '%s') object for %s"), Export.OuterIndex.Value(), *GetNameFromPackageObjectIndex(Header, Export.OuterIndex), *ObjectName.ToString())
9411   Записывает в ExportObject.bExportLoadFailed значение true
9412   Завершает вызов без значения
9414 Вызывает check(!dynamic_cast<UObjectRedirector*>(ThisParent))
9415 Если (!Export.SuperIndex.IsNull())
9417   Записывает в ExportObject.SuperObject значение EventDrivenIndexToObject(Header, Export.SuperIndex, false)
9418   Если (!ExportObject.SuperObject)
9420     Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("CreateExport"), TEXT("Could not find SuperStruct object (0x%llX - '%s') for %s"), Export.SuperIndex.Value(), *GetNameFromPackageObjectIndex(Header, Export.SuperIndex), *ObjectName.ToString())
9421     Записывает в ExportObject.bExportLoadFailed значение true
9422     Завершает вызов без значения
9426 Вызывает check(!Export.TemplateIndex.IsNull())
9427 Записывает в ExportObject.TemplateObject значение EventDrivenIndexToObject(Header, Export.TemplateIndex, true)
9428 Если (!ExportObject.TemplateObject)
9430   Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("CreateExport"), TEXT("Could not find template object (0x%llX - '%s') for %s"), Export.TemplateIndex.Value(), *GetNameFromPackageObjectIndex(Header, Export.TemplateIndex), *ObjectName.ToString())
9431   Записывает в ExportObject.bExportLoadFailed значение true
9432   Завершает вызов без значения
9435 Если ((Export.ObjectFlags & RF_ClassDefaultObject) == 0 && !ExportObject.TemplateObject->IsA(LoadClass))
9438   Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("CreateExport"), TEXT("Export class type (%s) differs from the template object type (%s)"), *(LoadClass->GetFullName()), *(ExportObject.TemplateObject->GetClass()->GetFullName()))
9441   Записывает в ExportObject.bExportLoadFailed значение true
9442   Завершает вызов без значения
9445 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetLinkerRoot(), ELLMTagSet::Assets)
9446 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(LoadClass, ELLMTagSet::AssetClasses)
9447 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(ObjectName, LoadClass->GetFName(), GetLinkerRoot()->GetFName())
9451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindExport)
9452 Записывает в Object значение StaticFindObjectFastInternal(nullptr, ThisParent, ObjectName, EFindObjectFlags::ExactClass)
9455 Объявляет — const bool bIsNewObject = !Object;
9458 Если (Object)
9461   Если (!Object->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
9463     Записывает в ExportObject.bWasFoundInMemory значение true
9467   Объявляет — const EObjectFlags ObjectFlags = Object->GetFlags();
9468   Записывает в bIsCompleteyLoaded значение !!(ObjectFlags & RF_LoadCompleted)
9469   Если (!bIsCompleteyLoaded)
9471     Вызывает check(!(ObjectFlags & (RF_NeedLoad | RF_WasLoaded)))
9472     Если (ObjectFlags & RF_ClassDefaultObject)
9477       Вызывает Object->SetFlags(RF_NeedLoad | RF_NeedPostLoad | RF_WasLoaded)
9479     Иначе
9481       Вызывает Object->SetFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WasLoaded)
9485 Иначе
9488   Вызывает ExportObject.TemplateObject->ConditionalPostLoadSubobjects()
9490   Вызывает check(!GVerifyObjectReferencesOnly)
9493   Объявляет — EObjectFlags ObjectLoadFlags = Export.ObjectFlags;
9494   Записывает в ObjectLoadFlags значение EObjectFlags(ObjectLoadFlags | RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WasLoaded)
9498   Ветка препроцессора — #if DO_CHECK
9499     Если ((ObjectLoadFlags & RF_ClassDefaultObject) != 0)
9501       Объявляет — UClass* SuperClass = LoadClass->GetSuperClass();
9502       Объявляет — UObject* SuperCDO = SuperClass ? SuperClass->GetDefaultObject() : nullptr;
9503       Вызывает check(!SuperCDO || ExportObject.TemplateObject == SuperCDO)
9504       Если (SuperClass && !SuperClass->IsNative())
9506         Вызывает check(SuperCDO)
9507         Если (SuperClass->HasAnyFlags(RF_NeedLoad))
9509           Вызывает UE_LOGF(LogStreaming, Fatal, "Super %ls had RF_NeedLoad while creating %ls", *SuperClass->GetFullName(), *ObjectName.ToString())
9510           Завершает вызов без значения
9512         Если (SuperCDO->HasAnyFlags(RF_NeedLoad))
9514           Вызывает UE_LOGF(LogStreaming, Fatal, "Super CDO %ls had RF_NeedLoad while creating %ls", *SuperCDO->GetFullName(), *ObjectName.ToString())
9515           Завершает вызов без значения
9517         Объявляет — TArray<UObject*> SuperSubObjects;
9518         Вызывает GetObjectsWithOuter(SuperCDO, SuperSubObjects, EGetObjectsFlags::None, /*ExclusionFlags=*/ RF_NoFlags, /*InternalExclusionFlags=*/ EInternalObjectFlags::Native)
9520         Перебор — for (UObject* SubObject : SuperSubObjects)
9522           Если (SubObject->HasAnyFlags(RF_NeedLoad))
9524             Вызывает UE_LOGF(LogStreaming, Fatal, "Super CDO subobject %ls had RF_NeedLoad while creating %ls", *SubObject->GetFullName(), *ObjectName.ToString())
9525             Завершает вызов без значения
9529       Иначе
9531         Вызывает checkf(ExportObject.TemplateObject->IsA(LoadClass), TEXT("ExportObject.TemplateObject: '%s' is not a child of class: '%s'"), *GetNameSafe(ExportObject.TemplateObject), *GetNameSafe(LoadClass))
9538   Вызывает checkf(!LoadClass->HasAnyFlags(RF_NeedLoad), TEXT("LoadClass %s had RF_NeedLoad while creating %s"), *LoadClass->GetFullName(), *ObjectName.ToString())
9540   Вызывает checkf(!(LoadClass->GetDefaultObject() && LoadClass->GetDefaultObject()->HasAnyFlags(RF_NeedLoad)), TEXT("Class CDO %s had RF_NeedLoad while creating %s"), *LoadClass->GetDefaultObject()->GetFullName(), *ObjectName.ToString())
9542   Вызывает checkf(!ExportObject.TemplateObject->HasAnyFlags(RF_NeedLoad), TEXT("Template %s had RF_NeedLoad while creating %s"), *ExportObject.TemplateObject->GetFullName(), *ObjectName.ToString())
9546   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConstructObject)
9547   Объявляет — FStaticConstructObjectParameters Params(LoadClass);
9548   Записывает в Params.Outer значение ThisParent
9549   Записывает в Params.Name значение ObjectName
9550   Записывает в Params.SetFlags значение ObjectLoadFlags
9551   Записывает в Params.Template значение ExportObject.TemplateObject
9552   Записывает в Params.bAssumeTemplateIsArchetype значение true
9553   Записывает в Object значение StaticConstructObject_Internal(Params)
9556   Если (GIsInitialLoad || GUObjectArray.IsOpenForDisregardForGC())
9558     Вызывает Object->AddToRoot()
9561   Вызывает check(Object->GetClass() == LoadClass)
9562   Вызывает check(Object->GetFName() == ObjectName)
9565 Вызывает check(Object)
9566 Объявляет — EInternalObjectFlags FlagsToSet = EInternalObjectFlags::Async;
9568 Если (Export.OuterIndex.IsImport())
9570   Вызывает Object->SetExternalPackage(LinkerRoot)
9573 Если (Desc.bCanBeImported && Export.PublicExportHash)
9575   Обновляет FlagsToSet операцией |= с EInternalObjectFlags::LoaderImport
9576   Вызывает ImportStore.StoreGlobalObject(Desc.UPackageId, Export.PublicExportHash, Object)
9578   Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("CreateExport"), TEXT("Created %s export %s. Tracked as %s:0x%llX"), Object->HasAnyFlags(RF_Public) ? TEXT("public") : TEXT("private"), *Object->GetPathName(), *FormatPackageId(Desc.UPackageId), Export.PublicExportHash)
9581 Иначе
9583   Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("CreateExport"), TEXT("Created %s export %s. Not tracked."), Object->HasAnyFlags(RF_Public) ? TEXT("public") : TEXT("private"), *Object->GetPathName())
9586 Вызывает Object->SetInternalFlags(FlagsToSet)
```

<a id="sym-1240484"></a>

## FAsyncPackage2::EventDrivenSerializeExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9589 · function

```
void FAsyncPackage2::EventDrivenSerializeExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

AST с фрагментами · строки 9589–9747

```
9591 Вызывает LLM_SCOPE(ELLMTag::UObject)
9592 Вызывает LLM_SCOPE_BYTAG(UObject_FAsyncPackage2)
9593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeExport)
9595 Объявляет — const FExportMapEntry& Export = Header.ExportMap[LocalExportIndex];
9596 Объявляет — FExportObject& ExportObject = Header.ExportsView[LocalExportIndex];
9597 Объявляет — UObject* Object = ExportObject.Object;
9598 Вызывает check(Object || (ExportObject.bFiltered || ExportObject.bExportLoadFailed))
9600 Вызывает TRACE_LOADTIME_SERIALIZE_EXPORT_SCOPE(Object, Export.CookedSerialSize)
9602 Если (ExportObject.bFiltered || ExportObject.bExportLoadFailed || Object == nullptr)
9604   Если (ExportObject.bExportLoadFailed)
9606     Вызывает UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("SerializeExport"), TEXT("Skipped failed export %s"), *Header.NameMap.GetName(Export.ObjectName).ToString())
9609   Иначе
9609     Если (ExportObject.bFiltered)
9611       Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(Verbose, Desc, TEXT("SerializeExport"), TEXT("Skipped filtered export %s"), *Header.NameMap.GetName(Export.ObjectName).ToString())
9614     Иначе
9616       Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("SerializeExport"), TEXT("Skipped nullptr object for export %s"), *Header.NameMap.GetName(Export.ObjectName).ToString())
9619   Завершает вызов без значения
9625 Если (Object->HasAnyFlags(RF_LoadCompleted, std::memory_order_acquire))
9627   Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("SerializeExport"), TEXT("Skipped already serialized export %s"), *Header.NameMap.GetName(Export.ObjectName).ToString())
9629   Завершает вызов без значения
9632 Вызывает ProcessExportDependencies(Header, LocalExportIndex, FExportBundleEntry::ExportCommandType_Serialize)
9634 Объявляет — FSerializationMutex ScopeLock(SerializationMutex);
9637 Если (ExportObject.Object && !ExportObject.Object->HasAnyFlags(RF_NeedLoad))
9639   Завершает вызов без значения
9642 Объявляет — TOptional<FExportArchive> LocalAr;
9643 Если (!Ar)
9645   Ветка препроцессора — #if WITH_EDITOR
9646     Если (&Header == OptionalSegmentHeaderData.GetPtrOrNull())
9648       Записывает в Ar значение &LocalAr.Emplace(OptionalSegmentSerializationState->IoRequest.GetResultOrDie())
9649       Вызывает InitializeExportArchive(*Ar, true)
9651     Фрагмент с неоднозначным синтаксисом — else
9654   Записывает в Ar значение &LocalAr.Emplace(SerializationState.IoRequest.GetResultOrDie())
9655   Вызывает InitializeExportArchive(*Ar, false)
9660 Если (UStruct* Struct = dynamic_cast<UStruct*>(Object))
9662   Если (UStruct* SuperStruct = dynamic_cast<UStruct*>(ExportObject.SuperObject))
9664     Вызывает Struct->SetSuperStruct(SuperStruct)
9665     Если (UClass* ClassObject = dynamic_cast<UClass*>(Object))
9667       Вызывает ClassObject->Bind()
9672 Объявляет — const UClass* LoadClass = Export.ClassIndex.IsNull() ? UClass::StaticClass() : CastEventDrivenIndexToObject<UClass>(Header, Export.ClassIndex, true);
9673 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Object->GetPackage(), ELLMTagSet::Assets)
9674 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(LoadClass, ELLMTagSet::AssetClasses)
9675 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Object, LoadClass)
9679 Вызывает check(ExportObject.TemplateObject)
9680 Вызывает FObjectArchetypeHelper::CacheArchetypeForObject(Object, ExportObject.TemplateObject)
9682 Вызывает Object->ClearFlags(RF_NeedLoad)
9684 Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
9685 Объявляет — UObject* PrevSerializedObject = LoadContext->SerializedObject;
9686 Записывает в LoadContext->SerializedObject значение Object
9688 Вызывает Ar->ExportBufferBegin(Object, Export.CookedSerialOffset, Export.CookedSerialSize)
9690 Объявляет — const int64 Pos = Ar->Tell();
9692 Вызывает check(!Ar->TemplateForGetArchetypeFromLoader)
9693 Записывает в Ar->TemplateForGetArchetypeFromLoader значение ExportObject.TemplateObject
9695 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
9697   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeDefaultObject)
9698   Вызывает Object->GetClass()->SerializeDefaultObject(Object, *Ar)
9700 Иначе
9702   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeObject)
9703   Вызывает UE_SERIALIZE_ACCCESS_SCOPE(Object)
9704   Вызывает Object->Serialize(*Ar)
9706 Записывает в Ar->TemplateForGetArchetypeFromLoader значение nullptr
9708 Объявляет — const uint64 ReadBytes = uint64(Ar->Tell() - Pos);
9709 Если (Ar->IsError())
9711   Объявляет — const uint64 SeekBytes = Export.CookedSerialSize - ReadBytes;
9712   Вызывает Ar->Seek(SeekBytes)
9713   Вызывает Ar->ClearError()
9714   Вызывает UE_ASYNC_PACKAGE_LOG(Error, Desc, TEXT("ObjectSerializationError"), TEXT("%s: Serialization error handled, %lld of %lld bytes was read, %lld bytes was seeked. The serialized object may be in a bad state."), Object ? *Object->GetFullName() : TEXT("null"), ReadBytes, Export.CookedSerialSize, SeekBytes)
9718 Иначе
9720   Вызывает UE_ASYNC_PACKAGE_CLOG( Export.CookedSerialSize != ReadBytes, Fatal, Desc, TEXT("ObjectSerializationError"), TEXT("%s: Serial size mismatch: Expected read size %lld, Actual read size %lld"), Object ? *Object->GetFullName() : TEXT("null"), Export.CookedSerialSize, ReadBytes)
9726 Вызывает Ar->ExportBufferEnd()
9728 Вызывает Object->SetFlags(RF_LoadCompleted)
9729 Записывает в LoadContext->SerializedObject значение PrevSerializedObject
9731 Если (Object->HasAnyFlags(RF_ClassDefaultObject) && Object->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
9733   Если (CVar_CheckBlueprintCDOWillBePostLoadedAfterPreload.GetValueOnAnyThread())
9735     Вызывает checkObject(Object, Object->HasAllFlags(RF_NeedPostLoad | RF_WasLoaded))
9737   Иначе
9739     Вызывает ensureObject(Object, Object->HasAllFlags(RF_NeedPostLoad | RF_WasLoaded))
9743 Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("SerializeExport"), TEXT("Serialized export %s"), *Object->GetPathName())
9746 Вызывает LLM_PUSH_STATS_FOR_ASSET_TAGS()
```

<a id="sym-1240485"></a>

## FAsyncPackage2::EventDrivenCreateCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9749 · function

```
void FAsyncPackage2::EventDrivenCreateCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

AST · строки 9749–9794

```
9751 Объявляет — const int32 CellExportIndex = LocalExportIndex - Header.ExportMap.Num();
9752 Объявляет — const FCellExportMapEntry& Export = Header.CellExportMap[CellExportIndex];
9753 Объявляет — FExportCell& ExportCell = Header.CellExportsView[CellExportIndex];
9755 Вызывает ProcessExportDependencies(Header, LocalExportIndex, FExportBundleEntry::ExportCommandType_Create)
9757 Объявляет — FSerializationMutex ScopeLock(SerializationMutex);
9760 Если (ExportCell.Cell)
9762   Завершает вызов без значения
9765 Объявляет — Verse::VCell* Cell = ExportCell.Cell;
9766 Объявляет — TOptional<FExportArchive> LocalAr;
9767 Если (!Ar)
9769   Записывает в Ar значение &LocalAr.Emplace(SerializationState.IoRequest.GetResultOrDie())
9770   Вызывает InitializeExportArchive(*Ar, false)
9773 Вызывает Ar->ExportBufferBegin(nullptr, Export.CookedSerialOffset, Export.CookedSerialLayoutSize)
9775 Объявляет — FName CppClassInfoName = Header.NameMap.GetName(Export.CppClassInfo);
9777 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
9778   Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
9779   Объявляет — Verse::VCppClassInfo* CppClassInfo = Verse::VCppClassInfoRegistry::GetCppClassInfo(*CppClassInfoName.ToString());
9780   Объявляет — FStructuredArchiveFromArchive StructuredArchive(*Ar);
9781   Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
9782   Вызывает CppClassInfo->SerializeLayout(Context, Cell, Visitor)
9784   Вызывает Context.RunWriteBarrier(Cell)
9785   Записывает в ExportCell.Cell значение Cell
9788 Вызывает Ar->ExportBufferEnd()
9790 Если (Desc.bCanBeImported && Export.PublicExportHash)
9792   Вызывает ImportStore.StoreGlobalCell(Desc.UPackageId, Export.PublicExportHash, Cell)
```

<a id="sym-1240486"></a>

## FAsyncPackage2::EventDrivenSerializeCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9796 · function

```
void FAsyncPackage2::EventDrivenSerializeCellExport(const FAsyncPackageHeaderData & Header,int32 LocalExportIndex,FExportArchive * Ar)
```

AST · строки 9796–9836

```
9798 Вызывает AutoRTFM::UnreachableIfClosed()
9800 Объявляет — const int32 CellExportIndex = LocalExportIndex - Header.ExportMap.Num();
9801 Объявляет — const FCellExportMapEntry& Export = Header.CellExportMap[CellExportIndex];
9802 Объявляет — FExportCell& ExportCell = Header.CellExportsView[CellExportIndex];
9803 Объявляет — Verse::VCell* Cell = ExportCell.Cell;
9804 Вызывает check(Cell)
9806 Вызывает ProcessExportDependencies(Header, LocalExportIndex, FExportBundleEntry::ExportCommandType_Serialize)
9808 Объявляет — FSerializationMutex ScopeLock(SerializationMutex);
9811 Если (ExportCell.bSerialized)
9813   Завершает вызов без значения
9816 Объявляет — TOptional<FExportArchive> LocalAr;
9817 Если (!Ar)
9819   Записывает в Ar значение &LocalAr.Emplace(SerializationState.IoRequest.GetResultOrDie())
9820   Вызывает InitializeExportArchive(*Ar, false)
9823 Записывает в ExportCell.bSerialized значение true
9825 Вызывает Ar->ExportBufferBegin(nullptr, Export.CookedSerialOffset, Export.CookedSerialSize)
9826 Вызывает Ar->Skip(Export.CookedSerialLayoutSize)
9828 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
9829   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
9830   Объявляет — FStructuredArchiveFromArchive StructuredArchive(*Ar);
9831   Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
9832   Вызывает Cell->Serialize(Context, Visitor)
9835 Вызывает Ar->ExportBufferEnd()
```

<a id="sym-1240487"></a>

## FAsyncPackage2::GetCurrentlyExecutingPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9838 · function

```
FAsyncPackage2 * FAsyncPackage2::GetCurrentlyExecutingPackage(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * PackageToFilter)
```

AST · строки 9838–9851

```
9840 Объявляет — FAsyncPackage2* CurrentlyExecutingPackage = nullptr;
9841 Цикл — for (int32 Index = ThreadState.CurrentlyExecutingEventNodeStack.Num() - 1; Index >= 0; --Index)
9843   Объявляет — FAsyncPackage2* Package = ThreadState.CurrentlyExecutingEventNodeStack[Index]->GetPackage();
9844   Если (Package != nullptr && Package != PackageToFilter)
9846     Записывает в CurrentlyExecutingPackage значение Package
9847     Выходит из ближайшего цикла или switch — break;
9850 Возвращает CurrentlyExecutingPackage
```

<a id="sym-1240488"></a>

## FAsyncPackage2::ConditionalReleasePartialRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9853 · function

```
void FAsyncPackage2::ConditionalReleasePartialRequests(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 9853–9936

```
9855 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalReleasePartialRequests)
9859 Перебор — for (FAsyncLoadingSyncLoadContext* SyncLoadContext : ThreadState.SyncLoadContextStack)
9861   Если (FAsyncPackage2* RequestingPackage = SyncLoadContext->GetRequestingPackage())
9863     Объявляет — EAsyncPackageLoadingState2 RequesterState = RequestingPackage->AsyncPackageLoadingState;
9865     Если (AsyncPackageLoadingState > RequesterState)
9867       Объявляет — int32 Index = SyncLoadContext->FindRequestedPackage(this);
9868       Если (Index != INDEX_NONE)
9870         Объявляет — int32 RequestId = SyncLoadContext->RequestIDs[Index];
9872         Вызывает UE_LOGF(LogStreaming, Log, "Package %ls has reached state %ls > %ls, releasing request %d to allow recursive sync load to finish", *Desc.UPackageName.ToString(), LexToString(AsyncPackageLoadingState), LexToString(RequesterState), RequestId )
9878         Вызывает AsyncLoadingThread.RemovePendingRequests(ThreadState, { RequestId })
9880         Ветка препроцессора — #if WITH_EDITOR
9883           Объявляет — FScopedClassDependencyGather* ClassDependencyGather = FScopedClassDependencyGather::GetAuthoritativeScope();
9884           Если (ClassDependencyGather != nullptr && AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredPostLoad)
9886             Вызывает UE_LOGF(LogStreaming, Display, "Package %ls postload will not proceed until its blueprint has been compiled", *Desc.UPackageName.ToString() )
9890             Вызывает GetPackageNode(EEventLoadNode2::Package_DeferredPostLoad).AddBarrier()
9892             Вызывает ClassDependencyGather->OnScopeExitDelegate.AddLambda( [this, &ThreadState]() { GetPackageNode(EEventLoadNode2::Package_DeferredPostLoad).ReleaseBarrier(&ThreadState); } )
9901         Выбор ветви — switch (AsyncPackageLoadingState)
9903           Ветка EAsyncPackageLoadingState2::ExportsDone
9909             Объявляет — bool bIsAlreadyInSet = false;
9910             Вызывает RequestingPackage->AdditionalImportedAsyncPackages.FindOrAdd(this, &bIsAlreadyInSet)
9911             Если (!bIsAlreadyInSet)
9913               Вызывает this->AddRef()
9915               Вызывает UE_LOGF(LogStreaming, Display, "Package %ls is adding a dynamic import to package %ls because of a recursive sync load", *RequestingPackage->Desc.UPackageName.ToString(), *Desc.UPackageName.ToString() )
9921             Выходит из ближайшего цикла или switch — break;
9922           Ветка EAsyncPackageLoadingState2::PostLoad
9923             Операция — [[fallthrough]];
9924           Ветка EAsyncPackageLoadingState2::DeferredPostLoad
9926             Выходит из ближайшего цикла или switch — break;
9927           Ветка default
9930             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1240489"></a>

## FAsyncPackage2::ConditionalReleasePartialRequests::__anonf11948723202

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9894 · function

```
FAsyncPackage2::ConditionalReleasePartialRequests::__anonf11948723202()
```

Лямбда AST · строки 9894–9896

```
9893 Захват лямбды — [this, &ThreadState]
9895 Вызывает GetPackageNode(EEventLoadNode2::Package_DeferredPostLoad).ReleaseBarrier(&ThreadState)
```

<a id="sym-1240490"></a>

## FAsyncPackage2::Event_ExportsDone

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9938 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_ExportsDone(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 9938–9968

```
9940 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_ExportsDone)
9941 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
9943 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
9945 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForExternalReads || Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PreloadExports)
9948 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::ExportsDone
9950 Если (!Package->HasLoadFailed() && Package->Desc.bCanBeImported)
9952   Объявляет — FWriteLockedPackageRef PackageRef = Package->AsyncLoadingThread.GlobalImportStore.FindPackageRefCheckedForWrite(Package->Desc.UPackageId, Package->Desc.UPackageName);
9953   Объявляет — const bool bSnapshotExportCount = true;
9954   Вызывает PackageRef->SetAllPublicExportsLoaded(bSnapshotExportCount)
9957 Если (!Package->Data.ShaderMapHashes.IsEmpty())
9959   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReleasePreloadedShaderMaps)
9960   Вызывает FCoreDelegates::ReleasePreloadedPackageShaderMaps.ExecuteIfBound(Package->Data.ShaderMapHashes)
9963 Вызывает Package->CallProgressCallbacks()
9965 Вызывает Package->ConditionalReleasePartialRequests(ThreadState)
9966 Вызывает Package->ConditionalBeginPostLoad(ThreadState)
9967 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240491"></a>

## FAsyncPackage2::HasDependencyToPackageDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 9971 · function

```
bool FAsyncPackage2::HasDependencyToPackageDebug(FAsyncPackage2 * Package)
```

AST · строки 9971–10000

```
9973 Объявляет — TSet<FAsyncPackage2*> Visited;
9974 Объявляет — TArray<FAsyncPackage2*> Stack;
9975 Перебор — for (FAsyncPackage2* ImportedPackage : Data.ImportedAsyncPackages)
9977   Если (ImportedPackage)
9979     Вызывает Stack.Push(ImportedPackage)
9982 Цикл с условием — while (!Stack.IsEmpty())
9984   Объявляет — FAsyncPackage2* InnerPackage = Stack.Top();
9985   Вызывает Stack.Pop()
9986   Вызывает Visited.Add(InnerPackage)
9987   Если (InnerPackage == Package)
9989     Возвращает true
9991   Перебор — for (FAsyncPackage2* ImportedPackage : InnerPackage->Data.ImportedAsyncPackages)
9993     Если (ImportedPackage && !Visited.Contains(ImportedPackage))
9995       Вызывает Stack.Push(ImportedPackage)
9999 Возвращает false
```

<a id="sym-1240492"></a>

## FAsyncPackage2::CheckThatAllDependenciesHaveReachedStateDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10002 · function

```
void FAsyncPackage2::CheckThatAllDependenciesHaveReachedStateDebug(FAsyncLoadingThreadState2 & ThreadState,EAsyncPackageLoadingState2 PackageState,EAsyncPackageLoadingState2 PackageStateForCircularDependencies)
```

AST · строки 10002–10036

```
10004 Объявляет — TSet<FAsyncPackage2*> Visited;
10005 Объявляет — TArray<TTuple<FAsyncPackage2*, TArray<FAsyncPackage2*>>> Stack;
10007 Объявляет — TArray<FAsyncPackage2*> DependencyChain;
10008 Вызывает DependencyChain.Add(this)
10009 Вызывает Stack.Push(MakeTuple(this, DependencyChain))
10010 Цикл с условием — while (!Stack.IsEmpty())
10012   Объявляет — TTuple<FAsyncPackage2*, TArray<FAsyncPackage2*>> PackageAndDependencyChain = Stack.Top();
10013   Вызывает Stack.Pop()
10014   Объявляет — FAsyncPackage2* Package = PackageAndDependencyChain.Get<0>();
10015   Записывает в DependencyChain значение PackageAndDependencyChain.Get<1>()
10017   Перебор — for (FAsyncPackage2* ImportedPackage : Package->Data.ImportedAsyncPackages)
10019     Если (ImportedPackage && !Visited.Contains(ImportedPackage) && !ThreadState.PackagesOnStack.Contains(Package))
10021       Объявляет — TArray<FAsyncPackage2*> NextDependencyChain = DependencyChain;
10022       Вызывает NextDependencyChain.Add(ImportedPackage)
10024       Вызывает check(ImportedPackage->AsyncPackageLoadingState >= PackageStateForCircularDependencies)
10025       Если (ImportedPackage->AsyncPackageLoadingState < PackageState)
10027         Объявляет — bool bHasCircularDependencyToPackage = ImportedPackage->HasDependencyToPackageDebug(this);
10028         Вызывает check(bHasCircularDependencyToPackage)
10031       Вызывает Visited.Add(ImportedPackage)
10032       Вызывает Stack.Push(MakeTuple(ImportedPackage, NextDependencyChain))
```

<a id="sym-1240493"></a>

## FAsyncPackage2::UpdateDependenciesStateRecursive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10039 · function

```
FAsyncPackage2 * FAsyncPackage2::UpdateDependenciesStateRecursive(FAsyncLoadingThreadState2 & ThreadState,FUpdateDependenciesStateRecursiveContext & Context)
```

AST с фрагментами · строки 10039–10174

```
10041 Объявляет — FAllDependenciesState& ThisState = this->*Context.StateMemberPtr;
10043 Вызывает check(ThisState.PreOrderNumber < 0)
10045 Если (ThisState.bAllDone)
10047   Возвращает nullptr
10050 Объявляет — FAsyncPackage2* WaitingForPackage = ThisState.WaitingForPackage;
10051 Если (WaitingForPackage)
10053   Если (WaitingForPackage->AsyncPackageLoadingState >= Context.WaitForPackageState)
10055     Вызывает FAllDependenciesState::RemoveFromWaitList(Context.StateMemberPtr, WaitingForPackage, this)
10056     Записывает в WaitingForPackage значение nullptr
10058   Иначе
10058     Если (ThreadState.PackagesOnStack.Contains(WaitingForPackage))
10060       Вызывает FAllDependenciesState::RemoveFromWaitList(Context.StateMemberPtr, WaitingForPackage, this)
10061       Записывает в WaitingForPackage значение nullptr
10063     Иначе
10065       Возвращает WaitingForPackage
10069 Записывает в ThisState.PreOrderNumber значение Context.C
10070 Операция — ++Context.C
10071 Вызывает Context.S.Push(this)
10072 Вызывает Context.P.Push(this)
10074 Объявляет — auto ProcessImportedPackage = [&ThreadState, &Context, &WaitingForPackage](FAsyncPackage2* ImportedPackage) -> bool { if (!ImportedPackage) { return true; } if (ThreadState.PackagesOnStack.Contains(ImportedPackage)) { return true; } FAllDependenciesState& ImportedPackageState = ImportedPackage->*Context.StateMemberPtr; if (ImportedPackageState.bAllDone) { return true; } if (ImportedPackage->AsyncPackageLoadingState < Context.WaitForPackageState) { WaitingForPackage = ImportedPackage; return false; } ImportedPackageState.UpdateTick(Context.CurrentTick); if (ImportedPackageState.PreOrderNumber < 0) { WaitingForPackage = ImportedPackage->UpdateDependenciesStateRecursive(ThreadState, Context); if (WaitingForPackage) { return false; } } else if (!ImportedPackageState.bAssignedToStronglyConnectedComponent) { while ((Context.P.Top()->*Context.StateMemberPtr).PreOrderNumber > ImportedPackageState.PreOrderNumber) { Context.P.Pop(); } } if (ImportedPackageState.WaitingForPackage) { WaitingForPackage = ImportedPackageState.WaitingForPackage; return false; } return true; };
10124 Объявляет — bool bContinueToProcessPackage = true;
10125 Перебор — for (FAsyncPackage2* ImportedPackage : Data.ImportedAsyncPackages)
10127   Если (!ProcessImportedPackage(ImportedPackage))
10129     Записывает в bContinueToProcessPackage значение false
10130     Выходит из ближайшего цикла или switch — break;
10134 Если (bContinueToProcessPackage)
10136   Перебор — for (FAsyncPackage2* ImportedPackage : AdditionalImportedAsyncPackages)
10138     Если (!ProcessImportedPackage(ImportedPackage))
10140       Выходит из ближайшего цикла или switch — break;
10145 Если (Context.P.Top() == this)
10147   Объявляет — FAsyncPackage2* InStronglyConnectedComponent;
10148   Тело цикла — do
10150     Записывает в InStronglyConnectedComponent значение Context.S.Pop()
10151     Объявляет — FAllDependenciesState& InStronglyConnectedComponentState = InStronglyConnectedComponent->*Context.StateMemberPtr;
10152     Записывает в InStronglyConnectedComponentState.bAssignedToStronglyConnectedComponent значение true
10153     Вызывает check(InStronglyConnectedComponent->AsyncPackageLoadingState >= Context.WaitForPackageState)
10154     Если (WaitingForPackage)
10156       Ветка препроцессора — #if ALT2_ENABLE_PACKAGE_DEPENDENCY_DEBUGGING
10157         Вызывает check(HasDependencyToPackageDebug(WaitingForPackage))
10159       Вызывает FAllDependenciesState::AddToWaitList(Context.StateMemberPtr, WaitingForPackage, InStronglyConnectedComponent)
10161     Иначе
10163       Записывает в InStronglyConnectedComponentState.bAllDone значение true
10164       Ветка препроцессора — #if ALT2_ENABLE_PACKAGE_DEPENDENCY_DEBUGGING
10165         Вызывает InStronglyConnectedComponent->CheckThatAllDependenciesHaveReachedStateDebug(ThreadState, InStronglyConnectedComponent->AsyncPackageLoadingState, Context.WaitForPackageState)
10167       Вызывает Context.OnStateReached(InStronglyConnectedComponent)
10148   Условие продолжения — (InStronglyConnectedComponent != this)
10170   Вызывает Context.P.Pop()
10173 Возвращает WaitingForPackage
```

<a id="sym-1240494"></a>

## FAsyncPackage2::UpdateDependenciesStateRecursive::__anonf11948723302

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10076 · function

```
bool FAsyncPackage2::UpdateDependenciesStateRecursive::__anonf11948723302(FAsyncPackage2* ImportedPackage)
```

Лямбда AST с фрагментами · строки 10076–10122

```
10075 Захват лямбды — [&ThreadState, &Context, &WaitingForPackage]
10077 Если (!ImportedPackage)
10079   Возвращает true
10082 Если (ThreadState.PackagesOnStack.Contains(ImportedPackage))
10084   Возвращает true
10087 Объявляет — FAllDependenciesState& ImportedPackageState = ImportedPackage->*Context.StateMemberPtr;
10088 Если (ImportedPackageState.bAllDone)
10090   Возвращает true
10093 Если (ImportedPackage->AsyncPackageLoadingState < Context.WaitForPackageState)
10095   Записывает в WaitingForPackage значение ImportedPackage
10096   Возвращает false
10099 Вызывает ImportedPackageState.UpdateTick(Context.CurrentTick)
10100 Если (ImportedPackageState.PreOrderNumber < 0)
10102   Записывает в WaitingForPackage значение ImportedPackage->UpdateDependenciesStateRecursive(ThreadState, Context)
10103   Если (WaitingForPackage)
10105     Возвращает false
10108 Иначе
10108   Если (!ImportedPackageState.bAssignedToStronglyConnectedComponent)
10110     Цикл с условием — while ((Context.P.Top()->*Context.StateMemberPtr).PreOrderNumber > ImportedPackageState.PreOrderNumber)
10112       Вызывает Context.P.Pop()
10115 Если (ImportedPackageState.WaitingForPackage)
10117   Записывает в WaitingForPackage значение ImportedPackageState.WaitingForPackage
10118   Возвращает false
10121 Возвращает true
```

<a id="sym-1240495"></a>

## FAsyncPackage2::WaitForAllDependenciesToReachState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10176 · function

```
void FAsyncPackage2::WaitForAllDependenciesToReachState(FAsyncLoadingThreadState2 & ThreadState,FAllDependenciesState FAsyncPackage2::* StateMemberPtr,EAsyncPackageLoadingState2 WaitForPackageState,uint32 & CurrentTickVariable,TFunctionRef<void (FAsyncPackage2 *)> OnStateReached)
```

AST с фрагментами · строки 10176–10199

```
10178 Вызывает check(AsyncPackageLoadingState == WaitForPackageState)
10179 Операция — ++CurrentTickVariable
10181 Объявляет — FUpdateDependenciesStateRecursiveContext Context(StateMemberPtr, WaitForPackageState, CurrentTickVariable, OnStateReached);
10183 Объявляет — FAllDependenciesState& ThisState = this->*StateMemberPtr;
10184 Вызывает check(!ThisState.bAllDone)
10185 Вызывает ThisState.UpdateTick(CurrentTickVariable)
10186 Вызывает UpdateDependenciesStateRecursive(ThreadState, Context)
10187 Вызывает check(ThisState.bAllDone || (ThisState.WaitingForPackage && ThisState.WaitingForPackage->AsyncPackageLoadingState < WaitForPackageState))
10189 Цикл с условием — while (FAsyncPackage2* WaitingPackage = ThisState.PackagesWaitingForThisHead)
10191   Объявляет — FAllDependenciesState& WaitingPackageState = WaitingPackage->*StateMemberPtr;
10192   Вызывает WaitingPackageState.UpdateTick(CurrentTickVariable)
10193   Если (WaitingPackageState.PreOrderNumber < 0)
10195     Вызывает WaitingPackage->UpdateDependenciesStateRecursive(ThreadState, Context)
10197   Вызывает check(WaitingPackageState.bAllDone || (WaitingPackageState.WaitingForPackage && WaitingPackageState.WaitingForPackage->AsyncPackageLoadingState < WaitForPackageState))
```

<a id="sym-1240496"></a>

## FAsyncPackage2::ConditionalBeginProcessPackageExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10201 · function

```
void FAsyncPackage2::ConditionalBeginProcessPackageExports(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 10201–10213

```
10203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalBeginProcessPackageExports)
10205 Вызывает WaitForAllDependenciesToReachState(ThreadState, &FAsyncPackage2::AllDependenciesSetupState, EAsyncPackageLoadingState2::DependenciesReady, AsyncLoadingThread.ConditionalBeginProcessExportsTick, [&ThreadState](FAsyncPackage2* Package) { check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DependenciesReady); Package->AsyncPackageLoadingState = EAsyncPackageLoadingState2::CreateExports; Package->GetPackageNode(EEventLoadNode2::Package_CreateExports).ReleaseBarrier(&ThreadState); })
```

<a id="sym-1240497"></a>

## FAsyncPackage2::ConditionalBeginProcessPackageExports::__anonf11948723402

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10207 · function

```
FAsyncPackage2::ConditionalBeginProcessPackageExports::__anonf11948723402(FAsyncPackage2* Package)
```

Лямбда AST · строки 10207–10212

```
10206 Захват лямбды — [&ThreadState]
10208 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DependenciesReady)
10210 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::CreateExports
10211 Вызывает Package->GetPackageNode(EEventLoadNode2::Package_CreateExports).ReleaseBarrier(&ThreadState)
```

<a id="sym-1240498"></a>

## FAsyncPackage2::ConditionalFinishLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10215 · function

```
void FAsyncPackage2::ConditionalFinishLoading(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 10215–10231

```
10217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConditionalFinishLoading)
10218 Вызывает WaitForAllDependenciesToReachState(ThreadState, &FAsyncPackage2::AllDependenciesFullyLoadedState, EAsyncPackageLoadingState2::DeferredPostLoadDone, AsyncLoadingThread.ConditionalFinishLoadingTick, [&ThreadState](FAsyncPackage2* Package) { check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoadDone); Package->AsyncPackageLoadingState = EAsyncPackageLoadingState2::Finalize; Package->AsyncLoadingThread.LoadedPackagesToProcess.Add(Package); // Any update to LoadedPackagesToProcess is of interest to the main thread if we are on ALT. if (ThreadState.bIsAsyncLoadingThread) { Package->AsyncLoadingThread.MainThreadWakeEvent.Notify(); } })
```

<a id="sym-1240499"></a>

## FAsyncPackage2::ConditionalFinishLoading::__anonf11948723502

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10220 · function

```
FAsyncPackage2::ConditionalFinishLoading::__anonf11948723502(FAsyncPackage2* Package)
```

Лямбда AST · строки 10220–10230

```
10219 Захват лямбды — [&ThreadState]
10221 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoadDone)
10222 Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::Finalize
10223 Вызывает Package->AsyncLoadingThread.LoadedPackagesToProcess.Add(Package)
10226 Если (ThreadState.bIsAsyncLoadingThread)
10228   Вызывает Package->AsyncLoadingThread.MainThreadWakeEvent.Notify()
```

<a id="sym-1240500"></a>

## FAsyncPackage2::Event_PostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10233 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_PostLoad(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 10233–10367

```
10235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_PostLoad)
10236 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
10238 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
10239 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PostLoad)
10240 Вызывает check(Package->ExternalReadDependencies.Num() == 0)
10242 Объявляет — FAsyncPackageScope2 PackageScope(Package);
10244 Если (Package->LinkerLoadState.IsSet())
10246   Возвращает Package->ExecutePostLoadLinkerLoadPackageExports(ThreadState)
10249 Ветка препроцессора — #if WITH_EDITOR
10250   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
10253 Объявляет — EEventLoadNodeExecutionResult LoadingState = EEventLoadNodeExecutionResult::Complete;
10255 Если (!Package->HasLoadFailed())
10258   Вызывает Package->BeginAsyncLoad()
10260   Вызывает SCOPED_LOADTIMER(PostLoadObjectsTime)
10261   Операция — TRACE_LOADTIME_POSTLOAD_SCOPE
10263   Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
10264   Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(ThreadContext.IsRoutingPostLoad, true);
10266   Объявляет — const bool bAsyncPostLoadEnabled = FAsyncLoadingThreadSettings::Get().bAsyncPostLoadEnabled;
10267   Объявляет — const bool bIsMultithreaded = Package->AsyncLoadingThread.IsMultithreaded();
10269   Цикл с условием — while (Package->ProcessedExportBundlesCount < Package->Data.TotalExportBundleCount)
10271     Ветка препроцессора — #if WITH_EDITOR
10272       Объявляет — const FAsyncPackageHeaderData* HeaderData;
10273       Если (Package->ProcessedExportBundlesCount == 1)
10275         Записывает в HeaderData значение Package->OptionalSegmentHeaderData.GetPtrOrNull()
10276         Вызывает check(HeaderData)
10278       Иначе
10280         Вызывает check(Package->ProcessedExportBundlesCount == 0)
10281         Записывает в HeaderData значение &Package->HeaderData
10283       Ветка препроцессора — #else
10284         Объявляет — const FAsyncPackageHeaderData* HeaderData = &Package->HeaderData;
10287     Цикл с условием — while (Package->ExportBundleEntryIndex < HeaderData->ExportBundleEntriesCopyForPostLoad.Num())
10289       Объявляет — const FExportBundleEntry& BundleEntry = HeaderData->ExportBundleEntriesCopyForPostLoad[Package->ExportBundleEntryIndex];
10290       Если (ThreadState.IsTimeLimitExceeded(TEXT("Event_PostLoadExportBundle")))
10292         Записывает в LoadingState значение EEventLoadNodeExecutionResult::Timeout
10293         Выходит из ближайшего цикла или switch — break;
10296       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
10298         Тело цикла — do
10300           Если (uint32(HeaderData->ExportsView.Num()) <= BundleEntry.LocalExportIndex)
10302             Выходит из ближайшего цикла или switch — break;
10305           Объявляет — FExportObject& Export = HeaderData->ExportsView[BundleEntry.LocalExportIndex];
10306           Если (Export.bFiltered || Export.bExportLoadFailed)
10308             Выходит из ближайшего цикла или switch — break;
10311           Объявляет — UObject* Object = Export.Object;
10312           Вызывает check(Object)
10313           Вызывает checkObject(Object, !Object->HasAnyFlags(RF_NeedLoad))
10314           Если (!Object->HasAnyFlags(RF_NeedPostLoad))
10316             Выходит из ближайшего цикла или switch — break;
10319           Вызывает check(Object->IsReadyForAsyncPostLoad())
10320           Если (!bIsMultithreaded || (bAsyncPostLoadEnabled && CanPostLoadOnAsyncLoadingThread(Object)))
10322             Ветка препроцессора — #if WITH_EDITOR
10323               Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*Object->GetPathName())
10325             Записывает в ThreadContext.CurrentlyPostLoadedObjectByALT значение Object
10326             Вызывает Object->ConditionalPostLoad()
10327             Записывает в ThreadContext.CurrentlyPostLoadedObjectByALT значение nullptr
10298         Условие продолжения — (false)
10331       Операция — ++Package->ExportBundleEntryIndex
10334     Если (LoadingState == EEventLoadNodeExecutionResult::Timeout)
10336       Выходит из ближайшего цикла или switch — break;
10339     Записывает в Package->ExportBundleEntryIndex значение 0
10340     Операция — Package->ProcessedExportBundlesCount++
10344   Вызывает Package->EndAsyncLoad()
10346 Иначе
10349   Записывает в Package->ProcessedExportBundlesCount значение Package->Data.TotalExportBundleCount
10352 Если (LoadingState == EEventLoadNodeExecutionResult::Timeout)
10354   Возвращает LoadingState
10357 Записывает в Package->ExportBundleEntryIndex значение 0
10359 Если (Package->ProcessedExportBundlesCount == Package->Data.TotalExportBundleCount)
10361   Записывает в Package->ProcessedExportBundlesCount значение 0
10363   Вызывает Package->ConditionalBeginDeferredPostLoad(ThreadState)
10366 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240501"></a>

## FAsyncPackage2::Event_DeferredPostLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10369 · function

```
EEventLoadNodeExecutionResult FAsyncPackage2::Event_DeferredPostLoad(FAsyncLoadingThreadState2 & ThreadState,FAsyncPackage2 * Package)
```

AST · строки 10369–10499

```
10371 Вызывает SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_PostLoadObjectsGameThread)
10372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Event_DeferredPostLoad)
10373 Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
10374 Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoad)
10376 Вызывает check(FUObjectThreadContext::Get().AsyncVisibilityFilter == EInternalObjectFlags::None)
10380 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::AsyncLoadingPhase1);
10382 Объявляет — FAsyncPackageScope2 PackageScope(Package);
10383 Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(PackageScope.ThreadContext.IsRoutingPostLoad, true);
10385 Если (Package->LinkerLoadState.IsSet())
10387   Возвращает Package->ExecuteDeferredPostLoadLinkerLoadPackageExports(ThreadState)
10390 Объявляет — EEventLoadNodeExecutionResult LoadingState = EEventLoadNodeExecutionResult::Complete;
10392 Если (!Package->HasLoadFailed())
10394   Вызывает SCOPED_LOADTIMER(PostLoadDeferredObjectsTime)
10395   Операция — TRACE_LOADTIME_POSTLOAD_SCOPE
10397   Объявляет — FAsyncLoadingTickScope2 InAsyncLoadingTick(Package->AsyncLoadingThread);
10399   Цикл с условием — while (Package->ProcessedExportBundlesCount < Package->Data.TotalExportBundleCount)
10401     Ветка препроцессора — #if WITH_EDITOR
10402       Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(Package->Desc.PIEInstanceID);
10404       Объявляет — const FAsyncPackageHeaderData* HeaderData;
10405       Если (Package->ProcessedExportBundlesCount == 1)
10407         Записывает в HeaderData значение Package->OptionalSegmentHeaderData.GetPtrOrNull()
10408         Вызывает check(HeaderData)
10410       Иначе
10412         Вызывает check(Package->ProcessedExportBundlesCount == 0)
10413         Записывает в HeaderData значение &Package->HeaderData
10415       Ветка препроцессора — #else
10416         Объявляет — const FAsyncPackageHeaderData* HeaderData = &Package->HeaderData;
10419     Цикл с условием — while (Package->ExportBundleEntryIndex < HeaderData->ExportBundleEntriesCopyForPostLoad.Num())
10421       Объявляет — const FExportBundleEntry& BundleEntry = HeaderData->ExportBundleEntriesCopyForPostLoad[Package->ExportBundleEntryIndex];
10422       Если (ThreadState.IsTimeLimitExceeded(TEXT("Event_DeferredPostLoadExportBundle")))
10424         Записывает в LoadingState значение EEventLoadNodeExecutionResult::Timeout
10425         Выходит из ближайшего цикла или switch — break;
10428       Если (BundleEntry.CommandType == FExportBundleEntry::ExportCommandType_Serialize)
10430         Тело цикла — do
10432           Если (uint32(HeaderData->ExportsView.Num()) <= BundleEntry.LocalExportIndex)
10434             Выходит из ближайшего цикла или switch — break;
10437           Объявляет — FExportObject& Export = HeaderData->ExportsView[BundleEntry.LocalExportIndex];
10438           Если (Export.bFiltered || Export.bExportLoadFailed)
10440             Выходит из ближайшего цикла или switch — break;
10443           Объявляет — UObject* Object = Export.Object;
10444           Вызывает check(Object)
10445           Вызывает checkObject(Object, !Object->HasAnyFlags(RF_NeedLoad))
10446           Если (Object->HasAnyFlags(RF_NeedPostLoad))
10448             Ветка препроцессора — #if WITH_EDITOR
10449               Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*Object->GetPathName())
10451             Записывает в PackageScope.ThreadContext.CurrentlyPostLoadedObjectByALT значение Object
10453             Объявляет — FScopeCycleCounterUObject ConstructorScope(Object, GET_STATID(STAT_FAsyncPackage_PostLoadObjectsGameThread));
10454             Вызывает LLM_SCOPE(ELLMTag::UObject)
10455             Вызывает LLM_SCOPE_BYTAG(UObject_FAsyncPackage2)
10456             Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Object->GetPackage(), ELLMTagSet::Assets)
10457             Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Object->GetClass(), ELLMTagSet::AssetClasses)
10458             Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Object, Object->GetClass())
10459             Вызывает Object->ConditionalPostLoad()
10461             Записывает в PackageScope.ThreadContext.CurrentlyPostLoadedObjectByALT значение nullptr
10430         Условие продолжения — (false)
10465       Операция — ++Package->ExportBundleEntryIndex
10468     Если (LoadingState == EEventLoadNodeExecutionResult::Timeout)
10470       Выходит из ближайшего цикла или switch — break;
10473     Записывает в Package->ExportBundleEntryIndex значение 0
10474     Операция — Package->ProcessedExportBundlesCount++
10477 Иначе
10480   Записывает в Package->ProcessedExportBundlesCount значение Package->Data.TotalExportBundleCount
10483 Если (LoadingState == EEventLoadNodeExecutionResult::Timeout)
10485   Возвращает LoadingState
10488 Записывает в Package->ExportBundleEntryIndex значение 0
10490 Если (Package->ProcessedExportBundlesCount == Package->Data.TotalExportBundleCount)
10492   Записывает в Package->ProcessedExportBundlesCount значение 0
10493   Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoad)
10494   Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DeferredPostLoadDone
10495   Вызывает Package->ConditionalFinishLoading(ThreadState)
10498 Возвращает EEventLoadNodeExecutionResult::Complete
```

<a id="sym-1240502"></a>

## FAsyncPackage2::GetPackageNode

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10501 · function

```
FEventLoadNode2 & FAsyncPackage2::GetPackageNode(EEventLoadNode2 Phase)
```

Границы Ctags · строки 10501–10505

```
10503 Вызывает check(Phase < EEventLoadNode2::Package_NumPhases)
10504 Возвращает PackageNodes[Phase]
```

<a id="sym-1240503"></a>

## FAsyncLoadingThread2::CleanupSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10507 · function

```
void FAsyncLoadingThread2::CleanupSyncLoadContext(FAsyncLoadingThreadState2 & ThreadState)
```

AST с фрагментами · строки 10507–10528

```
10509 Если (ThreadState.bIsAsyncLoadingThread)
10511   Цикл с условием — while (!ThreadState.SyncLoadContextStack.IsEmpty())
10513     Объявляет — FAsyncLoadingSyncLoadContext* SyncLoadContext = ThreadState.SyncLoadContextStack.Top();
10515     Если (ContainsAnyRequestID(SyncLoadContext->RequestIDs))
10518       Выходит из ближайшего цикла или switch — break;
10522     Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Popping ALT SyncLoadContext %" UINT64_FMT), SyncLoadContext->ContextId)
10523     Вызывает SyncLoadContext->DoneEvent.Notify()
10524     Вызывает SyncLoadContext->ReleaseRef()
10525     Вызывает ThreadState.SyncLoadContextStack.Pop()
```

<a id="sym-1240504"></a>

## FAsyncLoadingThread2::UpdateSyncLoadContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10530 · function

```
void FAsyncLoadingThread2::UpdateSyncLoadContext(FAsyncLoadingThreadState2 & ThreadState,bool bAutoHandleSyncLoadContext)
```

AST с фрагментами · строки 10530–10639

```
10532 Если (ThreadState.bIsAsyncLoadingThread && bAutoHandleSyncLoadContext)
10536   Вызывает CleanupSyncLoadContext(ThreadState)
10538   Объявляет — bool bRequiresSecondCleanup = false;
10539   Объявляет — FAsyncLoadingSyncLoadContext* CreatedOnOtherThread;
10540   Цикл с условием — while (ThreadState.SyncLoadContextsCreatedOnOtherThreads.Dequeue(CreatedOnOtherThread))
10542     Вызывает ThreadState.SyncLoadContextStack.Push(CreatedOnOtherThread)
10544     Записывает в bRequiresSecondCleanup значение true
10545     Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Pushing ALT SyncLoadContext %" UINT64_FMT), CreatedOnOtherThread->ContextId)
10549   Если (bRequiresSecondCleanup)
10551     Вызывает CleanupSyncLoadContext(ThreadState)
10554 Иначе
10558   Записывает в bAutoHandleSyncLoadContext значение false
10561 Если (ThreadState.SyncLoadContextStack.IsEmpty())
10563   Завершает вызов без значения
10566 Объявляет — FAsyncLoadingSyncLoadContext* SyncLoadContext = ThreadState.SyncLoadContextStack.Top();
10569 Если (!bAutoHandleSyncLoadContext && !ContainsAnyRequestID(SyncLoadContext->RequestIDs))
10571   Завершает вызов без значения
10574 Если (ThreadState.bCanAccessAsyncLoadingThreadData && !SyncLoadContext->bHasFoundRequestedPackages.load(std::memory_order_relaxed))
10577   Вызывает CreateAsyncPackagesFromQueue(ThreadState)
10578   Объявляет — int32 FoundPackages = 0;
10579   Цикл — for (int32 i = 0; i < SyncLoadContext->RequestIDs.Num(); ++i)
10581     Объявляет — int32 RequestID = SyncLoadContext->RequestIDs[i];
10582     Если (SyncLoadContext->IsRequestedPackageValid(i))
10584       Операция — ++FoundPackages
10586     Иначе
10586       Если (FAsyncPackage2* RequestedPackage = RequestIdToPackageMap.FindRef(RequestID))
10590         Вызывает SyncLoadContext->SetRequestedPackage(i, RequestedPackage)
10592         Если (FAsyncPackage2* RequestingPackage = SyncLoadContext->GetRequestingPackage())
10596           Если (RequestingPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredPostLoad && RequestedPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::Complete)
10599             Вызывает LoaderStats.RecordPartialFlush(RequestedPackage, RequestingPackage)
10602             Вызывает RequestedPackage->ConditionalReleasePartialRequests(ThreadState)
10606         Вызывает IncludePackageInSyncLoadContextRecursive(ThreadState, SyncLoadContext->ContextId, RequestedPackage)
10607         Операция — ++FoundPackages
10612   Если (FoundPackages == SyncLoadContext->RequestIDs.Num())
10614     Вызывает SyncLoadContext->bHasFoundRequestedPackages.store(true, std::memory_order_release)
10617 Если (SyncLoadContext->bHasFoundRequestedPackages.load(std::memory_order_acquire))
10619   Объявляет — bool bMayHaveFulfilledRequest = false;
10620   Цикл — for (int32 i = 0; i < SyncLoadContext->RequestIDs.Num(); ++i)
10622     Объявляет — int32 RequestID = SyncLoadContext->RequestIDs[i];
10623     Объявляет — FAsyncPackage2* RequestedPackage = SyncLoadContext->GetRequestedPackage(i);
10624     Если (RequestedPackage && ThreadState.PackagesOnStack.Contains(RequestedPackage))
10627       Объявляет — bool bPreloadIsDone = RequestedPackage->AsyncPackageLoadingState >= EAsyncPackageLoadingState2::DeferredPostLoad;
10628       Вызывает UE_CLOGF(!bPreloadIsDone, LogStreaming, Warning, "Flushing package %ls while it's being preloaded in the same callstack is not possible. Releasing request %d to unblock.", *RequestedPackage->Desc.UPackageName.ToString(), RequestID)
10629       Вызывает RemovePendingRequests(ThreadState, { RequestID })
10630       Записывает в bMayHaveFulfilledRequest значение true
10634   Если (bAutoHandleSyncLoadContext && bMayHaveFulfilledRequest)
10636     Вызывает CleanupSyncLoadContext(ThreadState)
```

<a id="sym-1240505"></a>

## FAsyncLoadingThread2::ProcessAsyncLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10641 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessAsyncLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething)
```

AST · строки 10641–10728

```
10643 Вызывает SCOPED_LOADTIMER(AsyncLoadingTime)
10644 Вызывает CSV_SCOPED_TIMING_STAT(FileIO, AsyncLoadingTime)
10646 Вызывает check(IsInGameThread())
10649 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::AsyncLoadingPhase1);
10651 Объявляет — FAsyncLoadingTickScope2 InAsyncLoadingTick(*this);
10652 Объявляет — uint32 LoopIterations = 0;
10654 Цикл с условием — while (true)
10656   Тело цикла — do
10658     Если ((++LoopIterations) % 32 == 31)
10662       Вызывает FThreadHeartBeat::Get().HeartBeat()
10663       Вызывает FCoreDelegates::OnAsyncLoadingFlushUpdate.Broadcast()
10666     Если (ThreadState.IsTimeLimitExceeded(TEXT("ProcessAsyncLoadingFromGameThread")))
10668       Возвращает EAsyncPackageState::TimeOut
10671     Если (IsAsyncLoadingSuspended())
10673       Возвращает EAsyncPackageState::TimeOut
10676     Если (QueuedPackagesCounter || !PendingPackages.IsEmpty())
10678       Если (CreateAsyncPackagesFromQueue(ThreadState))
10680         Записывает в bDidSomething значение true
10681         Выходит из ближайшего цикла или switch — break;
10683       Иначе
10685         Возвращает EAsyncPackageState::TimeOut
10689     Если (!ThreadState.SyncLoadContextStack.IsEmpty() && ThreadState.SyncLoadContextStack.Top()->ContextId)
10691       Если (EventQueue.ExecuteSyncLoadEvents(ThreadState))
10693         Записывает в bDidSomething значение true
10694         Выходит из ближайшего цикла или switch — break;
10697     Иначе
10697       Если (EventQueue.PopAndExecute(ThreadState))
10699         Записывает в bDidSomething значение true
10700         Выходит из ближайшего цикла или switch — break;
10703     Если (!ExternalReadQueue.IsEmpty())
10705       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForExternalReads)
10707       Объявляет — FAsyncPackage2* Package = nullptr;
10708       Вызывает ExternalReadQueue.Dequeue(Package)
10710       Объявляет — EAsyncPackageState::Type Result = Package->ProcessExternalReads(ThreadState, FAsyncPackage2::ExternalReadAction_Wait);
10711       Вызывает check(Result == EAsyncPackageState::Complete)
10713       Записывает в bDidSomething значение true
10714       Выходит из ближайшего цикла или switch — break;
10717     Если (ProcessDeferredCleanupPackagesQueue(1))
10719       Записывает в bDidSomething значение true
10720       Выходит из ближайшего цикла или switch — break;
10723     Возвращает EAsyncPackageState::Complete
10656   Условие продолжения — (false)
10726 Вызывает check(false)
10727 Возвращает EAsyncPackageState::Complete
```

<a id="sym-1240506"></a>

## FAsyncLoadingThread2::ProcessLoadedPackagesFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10730 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadedPackagesFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething,TConstArrayView<int32> FlushRequestIDs)
```

AST · строки 10730–10987

```
10732 Объявляет — EAsyncPackageState::Type Result = EAsyncPackageState::Complete;
10734 Если (IsMultithreaded() && ENamedThreads::GetRenderThread() == ENamedThreads::GameThread && !FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread))
10740   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
10741   Если (ThreadState.IsTimeLimitExceeded(TEXT("ProcessLoadedPackagesFromGameThread")))
10743     Возвращает EAsyncPackageState::TimeOut
10747 Объявляет — TArray<FAsyncPackage2*, TInlineAllocator<4>> LocalCompletedAsyncPackages;
10748 Цикл — for (;;)
10750   Вызывает FPlatformMisc::PumpEssentialAppMessages()
10752   Если (ThreadState.IsTimeLimitExceeded(TEXT("ProcessAsyncLoadingFromGameThread")))
10754     Записывает в Result значение EAsyncPackageState::TimeOut
10755     Выходит из ближайшего цикла или switch — break;
10758   Объявляет — bool bLocalDidSomething = false;
10759   Объявляет — FAsyncPackage2* PackageToRepriortize;
10760   Цикл с условием — while (ThreadState.PackagesToReprioritize.Dequeue(PackageToRepriortize))
10762     Вызывает MainThreadEventQueue.UpdatePackagePriority(PackageToRepriortize)
10763     Вызывает PackageToRepriortize->Release()
10765   Объявляет — uint64 SyncLoadContextId = !ThreadState.SyncLoadContextStack.IsEmpty() ? ThreadState.SyncLoadContextStack.Top()->ContextId : 0;
10766   Если (SyncLoadContextId)
10768     Обновляет bLocalDidSomething операцией |= с MainThreadEventQueue.ExecuteSyncLoadEvents(ThreadState)
10770   Иначе
10772     Обновляет bLocalDidSomething операцией |= с MainThreadEventQueue.PopAndExecute(ThreadState)
10775   Цикл — for (int32 PackageIndex = 0; PackageIndex < LoadedPackagesToProcess.Num(); ++PackageIndex)
10777     Вызывает SCOPED_LOADTIMER(ProcessLoadedPackagesTime)
10778     Объявляет — FAsyncPackage2* Package = LoadedPackagesToProcess[PackageIndex];
10779     Если (Package->SyncLoadContextId < SyncLoadContextId)
10781       Переходит к следующей итерации — continue;
10783     Записывает в bLocalDidSomething значение true
10784     Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
10785     Вызывает check(Package->AsyncPackageLoadingState >= EAsyncPackageLoadingState2::Finalize && Package->AsyncPackageLoadingState <= EAsyncPackageLoadingState2::CreateClusters)
10788     Если (Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::Finalize)
10790       Объявляет — TArray<UObject*> CDODefaultSubobjects;
10792       Перебор — for (const FExportObject& Export : Package->Data.Exports)
10794         Если (Export.bFiltered || Export.bExportLoadFailed)
10796           Переходит к следующей итерации — continue;
10799         Объявляет — UObject* Object = Export.Object;
10802         Объявляет — UObject* CDOToHandle = ((Object != nullptr) && Object->HasAnyFlags(RF_ClassDefaultObject)) ? Object : nullptr;
10805         Если (CDOToHandle != nullptr)
10807           Вызывает CDOToHandle->GetDefaultSubobjects(CDODefaultSubobjects)
10808           Перебор — for (UObject* SubObject : CDODefaultSubobjects)
10810             Если (SubObject && SubObject->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
10812               Вызывает SubObject->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading)
10815           Вызывает CDODefaultSubobjects.Reset()
10819       Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::PostLoadInstances
10822     Если (Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::PostLoadInstances)
10824       Вызывает SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_PostLoadInstancesGameThread)
10825       Если (Package->PostLoadInstances(ThreadState) == EAsyncPackageState::Complete)
10827         Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::CreateClusters
10829       Иначе
10832         Записывает в Result значение EAsyncPackageState::TimeOut
10837     Если (Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::CreateClusters)
10839       Вызывает SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_CreateClustersGameThread)
10840       Если (Package->HasLoadFailed() || !CanCreateObjectClusters())
10842         Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::Complete
10844       Иначе
10844         Если (Package->CreateClusters(ThreadState) == EAsyncPackageState::Complete)
10847           Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::Complete
10849         Иначе
10852           Записывает в Result значение EAsyncPackageState::TimeOut
10857     Вызывает LLM_PUSH_STATS_FOR_ASSET_TAGS()
10859     Если (Result == EAsyncPackageState::TimeOut)
10861       Выходит из ближайшего цикла или switch — break;
10864     Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::Complete)
10866     Вызывает Package->FinishUPackage()
10869     Если (!Package->HasLoadFailed())
10871       Ветка препроцессора — #if WITH_EDITOR || UE_ENABLE_ASSET_READ_LOGGER
10873         Вызывает CompletedUPackagesForBroadcast.Add(Package->LinkerRoot)
10876       Вызывает UE_MT_SCOPED_READ_ACCESS(Package->ConstructedObjectsAccessDetector)
10877       Перебор — for (UObject* Object : Package->ConstructedObjects)
10879         Ветка препроцессора — #if WITH_EDITOR
10880           Если (Object->IsAsset())
10882             Вызывает EditorLoadedAssets.Add(Object)
10885         Если (FCoreUObjectDelegates::IsHotfixableAssetClass(Object->GetClass()))
10887           Вызывает HotfixableLoadedAssets.Add(Object)
10892     Вызывает Package->ClearConstructedObjects()
10894     Вызывает Package->DetachLinker()
10899     Вызывает AsyncPackageLookup.Remove(Package->Desc.UPackageId)
10904     Вызывает LoadedPackagesToProcess.RemoveAt(PackageIndex--)
10907     Операция — --LoadingPackagesCounter
10909     Вызывает TRACE_COUNTER_SET(AsyncLoadingLoadingPackages, LoadingPackagesCounter)
10911     Вызывает LocalCompletedAsyncPackages.Add(Package)
10915   Объявляет — FScopeLock _(&FailedPackageRequestsCritical);
10916   Вызывает CompletedPackageRequests.Append(MoveTemp(FailedPackageRequests))
10917   Вызывает FailedPackageRequests.Reset()
10919   Перебор — for (FAsyncPackage2* Package : LocalCompletedAsyncPackages)
10921     Вызывает UE_ASYNC_PACKAGE_DEBUG(Package->Desc)
10922     Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Package->Desc, TEXT("GameThread: LoadCompleted"), TEXT("All loading of package is done, and the async package and load request will be deleted."))
10925     Вызывает check(Package->AsyncPackageLoadingState == EAsyncPackageLoadingState2::Complete)
10926     Записывает в Package->AsyncPackageLoadingState значение EAsyncPackageLoadingState2::DeferredClearImportedPackages
10927     Вызывает DeferredCleanupPackages.Enqueue(Package)
10929     Если (Package->CompletionCallbacks.IsEmpty() && Package->ProgressCallbacksHead.load(std::memory_order_relaxed) == nullptr)
10931       Вызывает RemovePendingRequests(ThreadState, Package->RequestIDs)
10932       Вызывает Package->Release()
10934     Иначе
10937       Вызывает CompletedPackageRequests.Add(FCompletedPackageRequest::FromLoadedPackage(Package))
10941   Если (LocalCompletedAsyncPackages.Num())
10944     Вызывает AltZenaphore.NotifyOne()
10946     Вызывает LocalCompletedAsyncPackages.Reset()
10951   Объявляет — TArray<FCompletedPackageRequest> RequestsToProcess;
10952   Вызывает GatherCompletedPackagesToFlush(ThreadState, FlushRequestIDs, RequestsToProcess)
10953   Обновляет bLocalDidSomething операцией |= с !!RequestsToProcess.Num()
10957   Перебор — for (FCompletedPackageRequest& CompletedPackageRequest : RequestsToProcess)
10959     Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, PackagesWithRemainingWorkCounter)
10960     Вызывает CompletedPackageRequest.CallCompletionCallbacks()
10961     Если (CompletedPackageRequest.AsyncPackage)
10963       Вызывает CompletedPackageRequest.AsyncPackage->Release()
10965     Иначе
10968       Операция — --PackagesWithRemainingWorkCounter
10972   Если (!bLocalDidSomething)
10974     Выходит из ближайшего цикла или switch — break;
10977   Записывает в bDidSomething значение true
10979   Если (FlushRequestIDs.Num() != 0 && !ContainsAnyRequestID(FlushRequestIDs))
10982     Выходит из ближайшего цикла или switch — break;
10986 Возвращает Result
```

<a id="sym-1240507"></a>

## FAsyncLoadingThread2::GatherCompletedPackagesToFlush

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 10989 · function

```
void FAsyncLoadingThread2::GatherCompletedPackagesToFlush(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> FlushRequestIds,TArray<FCompletedPackageRequest> & OutRequestsToProcess)
```

AST · строки 10989–11103

```
10991 Если (CompletedPackageRequests.IsEmpty())
10993   Завершает вызов без значения
10996 Если (FlushRequestIds.Num())
10998   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherCompletedPackagesToFlush)
11006   Объявляет — TMap<int32, int32, TInlineSetAllocator<64>> RequestIdToCompletePackageIndex;
11007   Цикл — for (int32 CompletedPackageRequestIndex = 0; CompletedPackageRequestIndex < CompletedPackageRequests.Num(); ++CompletedPackageRequestIndex)
11009     Объявляет — FCompletedPackageRequest& CompletedPackageRequest = CompletedPackageRequests[CompletedPackageRequestIndex];
11010     Перебор — for (int32 RequestId : CompletedPackageRequest.RequestIDs)
11012       Вызывает RequestIdToCompletePackageIndex.Add(RequestId, CompletedPackageRequestIndex)
11017   Операция — typedef TSet<int32, DefaultKeyFuncs<int32>, TInlineSetAllocator<64>> FInlineIndexSet;
11018   Объявляет — TMap<int32, FInlineIndexSet, TInlineSetAllocator<64>> IndexToImportIndices;
11019   Цикл — for (int32 CompletedPackageRequestIndex = 0; CompletedPackageRequestIndex < CompletedPackageRequests.Num(); ++CompletedPackageRequestIndex)
11021     Объявляет — FCompletedPackageRequest& CompletedPackageRequest = CompletedPackageRequests[CompletedPackageRequestIndex];
11022     Перебор — for (int32 ImportRequestId : CompletedPackageRequest.ImportRequestIDs)
11024       Объявляет — int32* ImportCompletedPackageRequestIndex = RequestIdToCompletePackageIndex.Find(ImportRequestId);
11025       Если (ImportCompletedPackageRequestIndex && *ImportCompletedPackageRequestIndex != CompletedPackageRequestIndex)
11027         Объявляет — FInlineIndexSet& Imports = IndexToImportIndices.FindOrAdd(*ImportCompletedPackageRequestIndex);
11028         Вызывает Imports.Add(CompletedPackageRequestIndex)
11033   Объявляет — FInlineIndexSet Visited;
11034   Объявляет — TArray<int32, TInlineAllocator<64>> Stack;
11035   Объявляет — TArray<int32, TInlineAllocator<64>> DFS;
11036   Объявляет — TArray<int32, TInlineAllocator<64>> CompletedPackageIndicesToProcess;
11038   Перебор — for (int32 FlushRequestId : FlushRequestIds)
11040     Объявляет — int32* CompletedPackageIndexToFlush = RequestIdToCompletePackageIndex.Find(FlushRequestId);
11041     Если (!CompletedPackageIndexToFlush || Visited.Contains(*CompletedPackageIndexToFlush))
11043       Переходит к следующей итерации — continue;
11045     Вызывает Stack.Push(*CompletedPackageIndexToFlush)
11046     Вызывает DFS.Reset()
11047     Тело цикла — do
11049       Объявляет — int32 CompletedPackageIndex = Stack.Pop();
11050       Объявляет — bool bAlreadyInserted = false;
11051       Вызывает Visited.Add(CompletedPackageIndex, &bAlreadyInserted)
11054       Если (!bAlreadyInserted)
11056         Вызывает DFS.Add(CompletedPackageIndex)
11059       Объявляет — FInlineIndexSet* ImportIndices = IndexToImportIndices.Find(CompletedPackageIndex);
11060       Если (ImportIndices)
11062         Перебор — for (int32 ImportIndex : *ImportIndices)
11064           Если (!Visited.Contains(ImportIndex))
11066             Вызывает Stack.Push(ImportIndex)
11047     Условие продолжения — (!Stack.IsEmpty())
11072     Перебор — for (int32 Index : ReverseIterate(DFS))
11074       Вызывает CompletedPackageIndicesToProcess.Add(Index)
11078   Перебор — for (int32 ProcessIndex : CompletedPackageIndicesToProcess)
11080     Объявляет — FCompletedPackageRequest& CompletedPackageRequest = CompletedPackageRequests[ProcessIndex];
11081     Вызывает RemovePendingRequests(ThreadState, CompletedPackageRequest.RequestIDs)
11082     Вызывает OutRequestsToProcess.Push(MoveTemp(CompletedPackageRequest))
11087   Вызывает CompletedPackageIndicesToProcess.Sort([](int32 A, int32 B) { return A > B; })
11088   Перебор — for (int32 ProcessIndex : CompletedPackageIndicesToProcess)
11090     Вызывает CompletedPackageRequests.RemoveAt(ProcessIndex)
11093 Иначе
11095   Вызывает OutRequestsToProcess.Reserve(CompletedPackageRequests.Num())
11096   Перебор — for (FCompletedPackageRequest& CompletedPackageRequest : CompletedPackageRequests)
11098     Вызывает RemovePendingRequests(ThreadState, CompletedPackageRequest.RequestIDs)
11099     Вызывает OutRequestsToProcess.Emplace(MoveTemp(CompletedPackageRequest))
11101   Вызывает CompletedPackageRequests.Empty()
```

<a id="sym-1240508"></a>

## FAsyncLoadingThread2::GatherCompletedPackagesToFlush::__anonf11948723602

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11087 · function

```
FAsyncLoadingThread2::GatherCompletedPackagesToFlush::__anonf11948723602(int32 A, int32 B)
```

Лямбда AST · строки 11087–11087

```
11087 Захват лямбды — []
11087 Возвращает A > B
```

<a id="sym-1240509"></a>

## FAsyncLoadingThread2::TickAsyncLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11105 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::TickAsyncLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit,TConstArrayView<int32> FlushRequestIDs,bool & bDidSomething)
```

AST · строки 11105–11176

```
11107 Вызывает SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_TickAsyncLoadingGameThread)
11113 Вызывает check(IsInGameThread())
11114 Вызывает check(!IsGarbageCollecting())
11117 Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::AsyncLoadingPhase1);
11119 Ветка препроцессора — #if WITH_EDITOR
11121   Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
11122   Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, GIsEditor || UE::GetIsEditorLoadingPackage());
11125 Объявляет — const bool bLoadingSuspended = IsAsyncLoadingSuspended();
11126 Объявляет — EAsyncPackageState::Type Result = bLoadingSuspended ? EAsyncPackageState::PendingImports : EAsyncPackageState::Complete;
11128 Если (!bLoadingSuspended)
11132   Объявляет — FAsyncLoadingThreadState2::FTimeLimitScope TimeLimitScope(ThreadState, bUseTimeLimit, TimeLimit);
11134   Объявляет — const bool bIsMultithreaded = FAsyncLoadingThread2::IsMultithreaded();
11136   Если (!bIsMultithreaded)
11138     Вызывает RemoveUnreachableObjects(UnreachableObjects)
11139     Вызывает FlushDeferredLoadedObjectRenameQueue()
11141   Вызывает UpdateSyncLoadContext(ThreadState)
11143   Записывает в Result значение ProcessLoadedPackagesFromGameThread(ThreadState, bDidSomething, FlushRequestIDs)
11144   Если (bUseTimeLimit && !GIsEditor)
11146     Объявляет — double TimeLimitUsedForProcessLoaded = FPlatformTime::Seconds() - ThreadState.StartTime;
11147     Вызывает UE_CLOGF(TimeLimitUsedForProcessLoaded > 0.1, LogStreaming, Warning, "Took %6.2fms to ProcessLoadedPackages", float(TimeLimitUsedForProcessLoaded) * 1000.0f)
11150   Если (!bIsMultithreaded && Result != EAsyncPackageState::TimeOut)
11152     Записывает в Result значение TickAsyncThreadFromGameThread(ThreadState, bDidSomething)
11155   Если (Result != EAsyncPackageState::TimeOut)
11157     Если (!bDidSomething && PendingCDOs.Num() > 0)
11159       Записывает в bDidSomething значение ProcessPendingCDOs(ThreadState)
11163     Если (!IsAsyncLoadingPackages())
11165       Вызывает FDeferredMessageLog::Flush()
11170   Вызывает FCoreDelegates::OnAsyncLoadingFlushUpdate.Broadcast()
11173 Вызывает ConditionalProcessCallbacks()
11175 Возвращает Result
```

<a id="sym-1240510"></a>

## FAsyncLoadingThread2::FAsyncLoadingThread2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11178 · function

```
FAsyncLoadingThread2::FAsyncLoadingThread2(FIoDispatcher & InIoDispatcher)
```

AST · строки 11178–11283

```
11179 Инициализирует — : Thread(nullptr) , IoDispatcher(InIoDispatcher) , PackageStore(FPackageStore::Get()) , GlobalImportStore(*this)
11184 Вызывает AutoRTFM::UnreachableIfClosed()
11186 Вызывает EventQueue.SetZenaphore(&AltZenaphore)
11188 Вызывает PendingPackages.Reserve(DefaultAsyncPackagesReserveCount)
11189 Вызывает RequestIdToPackageMap.Reserve(DefaultAsyncPackagesReserveCount)
11191 Вызывает EventSpecs.AddDefaulted(EEventLoadNode2::Package_NumPhases)
11192 Записывает в EventSpecs[EEventLoadNode2::Package_ProcessSummary] значение { &FAsyncPackage2::Event_ProcessPackageSummary, &EventQueue, EExecutionType::Parallel, TEXT("ProcessSummary") }
11193 Записывает в EventSpecs[EEventLoadNode2::Package_ProcessDependencies] значение { &FAsyncPackage2::Event_ProcessDependencies, &EventQueue, EExecutionType::Normal, TEXT("ProcessDependencies") }
11194 Записывает в EventSpecs[EEventLoadNode2::Package_DependenciesReady] значение { &FAsyncPackage2::Event_DependenciesReady, &EventQueue, EExecutionType::Normal, TEXT("DependenciesReady") }
11195 Записывает в EventSpecs[EEventLoadNode2::Package_CreateExports] значение { &FAsyncPackage2::Event_CreateExports, &EventQueue, EExecutionType::Normal, TEXT("CreateExports") }
11196 Записывает в EventSpecs[EEventLoadNode2::Package_ResolveImports] значение { &FAsyncPackage2::Event_ResolveImports, &EventQueue, EExecutionType::Normal, TEXT("ResolveImports") }
11197 Записывает в EventSpecs[EEventLoadNode2::Package_PreloadExports] значение { &FAsyncPackage2::Event_PreloadExports, &EventQueue, EExecutionType::Parallel, TEXT("PreloadExports") }
11198 Записывает в EventSpecs[EEventLoadNode2::Package_ExportsSerialized] значение { &FAsyncPackage2::Event_ExportsDone, &EventQueue, EExecutionType::Normal, TEXT("ExportsSerialized") }
11199 Записывает в EventSpecs[EEventLoadNode2::Package_PostLoad] значение { &FAsyncPackage2::Event_PostLoad, &EventQueue, EExecutionType::Normal, TEXT("PostLoad") }
11200 Записывает в EventSpecs[EEventLoadNode2::Package_DeferredPostLoad] значение { &FAsyncPackage2::Event_DeferredPostLoad, &MainThreadEventQueue, EExecutionType::Normal, TEXT("DeferredPostLoad") }
11202 Записывает в CancelLoadingEvent значение FPlatformProcess::GetSynchEventFromPool()
11203 Записывает в ThreadSuspendedEvent значение FPlatformProcess::GetSynchEventFromPool()
11204 Записывает в ThreadResumedEvent значение FPlatformProcess::GetSynchEventFromPool()
11205 Записывает в AsyncLoadingTickCounter значение 0
11207 Вызывает FCoreUObjectDelegates::GetGarbageCollectStartedDelegate().AddRaw(this, &FAsyncLoadingThread2::OnGarbageCollectStarted)
11209 Ветка препроцессора — #if WITH_EDITOR
11210   Вызывает FCoreUObjectDelegates::OnLoadedObjectRenamed.AddRaw(this, &FAsyncLoadingThread2::OnLoadedObjectRenamed)
11213 Записывает в FAsyncLoadingThreadState2::TlsSlot значение FPlatformTLS::AllocTlsSlot()
11214 Записывает в GameThreadState значение MakeUnique<FAsyncLoadingThreadState2>()
11215 Записывает в GameThreadState->bCanAccessAsyncLoadingThreadData значение true
11216 Вызывает EventQueue.SetOwnerThread(GameThreadState.Get())
11217 Вызывает MainThreadEventQueue.SetOwnerThread(GameThreadState.Get())
11218 Вызывает FAsyncLoadingThreadState2::Set(GameThreadState.Get())
11220 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
11221   Вызывает Verse::FHeap::Initialize()
11222   Вызывает AsyncLoadingVerseRoot->SetAsyncLoadingThread(this)
11225 Вызывает NotifyCompiledVersePackageDelegate.BindRaw(this, &FAsyncLoadingThread2::NotifyCompiledVersePackage)
11228 Объявляет — const TCHAR* SectionName = FPlatformProperties::RequiresCookedData() ? TEXT("/Script/Engine.StreamingSettings") : TEXT("/Script/Engine.EditorStreamingSettings");
11230 Объявляет — bool bConfigValue = false;
11233 Если (GConfig->GetBool(SectionName, TEXT("s.AllowMultithreadedLoading"), bConfigValue, GEngineIni))
11235   Записывает в GAllowMultithreadedLoading значение bConfigValue
11239 Если (IsRunningCommandlet())
11241   Если (GConfig->GetBool(SectionName, TEXT("s.NoCommandletAsyncLoading"), bConfigValue, GEngineIni) && bConfigValue)
11243     Записывает в FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled значение false
11246   Если (GConfig->GetBool(SectionName, TEXT("s.NoCommandletMultithreadedLoading"), bConfigValue, GEngineIni) && bConfigValue)
11248     Записывает в GAllowMultithreadedLoading значение false
11253 Если (IsRunningCookCommandlet())
11255   Если (GConfig->GetBool(SectionName, TEXT("s.NoCookCommandletAsyncLoading"), bConfigValue, GEngineIni) && bConfigValue)
11257     Записывает в FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled значение false
11260   Если (GConfig->GetBool(SectionName, TEXT("s.NoCookCommandletMultithreadedLoading"), bConfigValue, GEngineIni) && bConfigValue)
11262     Записывает в GAllowMultithreadedLoading значение false
11266 Ветка препроцессора — #if WITH_EDITOR
11267   Если (FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled)
11269     Объявляет — const TCHAR* FlushStreamingOnGCStr = TEXT("gc.FlushStreamingOnGC");
11270     Объявляет — IConsoleVariable* FlushStreamingOnGCVar = IConsoleManager::Get().FindConsoleVariable(FlushStreamingOnGCStr);
11271     Вызывает check(FlushStreamingOnGCVar)
11272     Объявляет — const int CurrentFlushStreamingOnGCValue = FlushStreamingOnGCVar->GetInt();
11274     Вызывает UE_CLOGF(CurrentFlushStreamingOnGCValue == 0, LogStreaming, Display, "Using AsyncLoadingThread in Editor; forcing %ls=1", FlushStreamingOnGCStr)
11275     Вызывает FlushStreamingOnGCVar->Set(1)
11279 Вызывает UE_LOGF(LogStreaming, Display, "AsyncLoading2 - Created: Async Loading Thread: %ls, Async Post Load: %ls, Multithreaded: %ls", FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled ? TEXT("true") : TEXT("false"), FAsyncLoadingThreadSettings::Get().bAsyncPostLoadEnabled ? TEXT("true") : TEXT("false"), GAllowMultithreadedLoading ? TEXT("true") : TEXT("false"))
```

<a id="sym-1240511"></a>

## FAsyncLoadingThread2::~FAsyncLoadingThread2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11285 · function

```
FAsyncLoadingThread2::~FAsyncLoadingThread2()
```

AST · строки 11285–11299

```
11287 Вызывает NotifyCompiledVersePackageDelegate.Unbind()
11289 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
11290   Вызывает AsyncLoadingVerseRoot->SetAsyncLoadingThread(nullptr)
11293 Если (Thread)
11295   Вызывает ShutdownLoading()
11298 Вызывает LoaderStats.DumpToLog()
```

<a id="sym-1240512"></a>

## FAsyncLoadingThread2::ShutdownLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11301 · function

```
void FAsyncLoadingThread2::ShutdownLoading()
```

AST · строки 11301–11313

```
11303 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
11305 Операция — delete Thread
11306 Записывает в Thread значение nullptr
11307 Вызывает FPlatformProcess::ReturnSynchEventToPool(CancelLoadingEvent)
11308 Записывает в CancelLoadingEvent значение nullptr
11309 Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadSuspendedEvent)
11310 Записывает в ThreadSuspendedEvent значение nullptr
11311 Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadResumedEvent)
11312 Записывает в ThreadResumedEvent значение nullptr
```

<a id="sym-1240513"></a>

## FAsyncLoadingThread2::StartThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11315 · function

```
void FAsyncLoadingThread2::StartThread()
```

AST · строки 11315–11349

```
11318 Вызывает FGCCSyncObject::Create()
11321 Вызывает check(PendingCDOs.Num() == 0)
11322 Вызывает PendingCDOs.Empty()
11323 Вызывает check(PendingCDOsRecursiveStack.Num() == 0)
11324 Вызывает PendingCDOsRecursiveStack.Empty()
11326 Если (FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled && !Thread)
11328   Записывает в AsyncLoadingThreadState значение MakeUnique<FAsyncLoadingThreadState2>()
11329   Вызывает EventQueue.SetOwnerThread(AsyncLoadingThreadState.Get())
11332   Вызывает MainThreadEventQueue.SetWakeEvent(&MainThreadWakeEvent)
11333   Вызывает PackagesWithRemainingWorkCounter.SetWakeEvent(&MainThreadWakeEvent)
11335   Записывает в AsyncLoadingThreadState->bIsAsyncLoadingThread значение true
11336   Записывает в AsyncLoadingThreadState->bCanAccessAsyncLoadingThreadData значение true
11337   Записывает в GameThreadState->bCanAccessAsyncLoadingThreadData значение false
11338   Вызывает UE_LOGF(LogStreaming, Log, "Starting Async Loading Thread.")
11339   Вызывает bThreadStarted.store(true, std::memory_order_release)
11340   Вызывает FPlatformMisc::MemoryBarrier()
11341   Вызывает UE::Trace::ThreadGroupBegin(TEXT("AsyncLoading"))
11342   Записывает в Thread значение FRunnableThread::Create(this, TEXT("FAsyncLoadingThread"), 0, TPri_Normal)
11343   Вызывает UE::Trace::ThreadGroupEnd()
11346 Вызывает UE_LOGF(LogStreaming, Log, "AsyncLoading2 - Thread Started: %ls, IsInitialLoad: %ls", FAsyncLoadingThreadSettings::Get().bAsyncLoadingThreadEnabled ? TEXT("true") : TEXT("false"), GIsInitialLoad ? TEXT("true") : TEXT("false"))
```

<a id="sym-1240514"></a>

## FAsyncLoadingThread2::Init

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11351 · function

```
bool FAsyncLoadingThread2::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11351–11354

```
11353 Возвращает true
```

<a id="sym-1240515"></a>

## FAsyncLoadingThread2::Run

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11356 · function

```
uint32 FAsyncLoadingThread2::Run()
```

AST с фрагментами · строки 11356–11575

```
11358 Объявляет — const FTaskTagScope AsyncLoadingScope(ETaskTag::EAsyncLoadingThread);
11360 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
11362 Записывает в AsyncLoadingThreadID значение FPlatformTLS::GetCurrentThreadId()
11364 Вызывает FAsyncLoadingThreadState2::Set(AsyncLoadingThreadState.Get())
11366 Вызывает TRACE_LOADTIME_START_ASYNC_LOADING()
11368 Вызывает FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetAsyncLoadingThreadMask())
11369 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
11371 Объявляет — FAsyncLoadingThreadState2& ThreadState = *FAsyncLoadingThreadState2::Get();
11373 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
11374   Объявляет — Verse::FIOContext Context = Verse::FIOContext::CreateForManualStackScanning();
11377 Объявляет — FZenaphoreWaiter Waiter(AltZenaphore, TEXT("WaitForEvents"));
11378 Операция — enum class EMainState : uint8 { Suspended, Loading, Waiting, }
11384 Объявляет — EMainState PreviousState = EMainState::Loading;
11385 Объявляет — EMainState CurrentState = EMainState::Loading;
11386 Цикл с условием — while (!bStopRequested.load(std::memory_order_relaxed))
11388   Если (CurrentState == EMainState::Suspended)
11391     Цикл с условием — while (!bStopRequested.load(std::memory_order_relaxed))
11393       Если (SuspendRequestedCount.load(std::memory_order_relaxed) == 0 && !IsGarbageCollectionWaiting())
11395         Вызывает ThreadResumedEvent->Trigger()
11396         Записывает в CurrentState значение EMainState::Loading
11397         Выходит из ближайшего цикла или switch — break;
11400       Вызывает FPlatformProcess::Sleep(0.001f)
11403   Иначе
11403     Если (CurrentState == EMainState::Waiting)
11407       Вызывает Waiter.Wait()
11408       Записывает в CurrentState значение EMainState::Loading
11410     Иначе
11410       Если (CurrentState == EMainState::Loading)
11412         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AsyncLoadingTime)
11413         Вызывает CSV_SCOPED_TIMING_STAT(FileIO, AsyncLoadingTime)
11415         Ветка препроцессора — #if USING_INSTRUMENTATION
11416           Если (GDetectRaceDuringLoading)
11418             Вызывает UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads(true)
11420           Объявляет — UE::Sanitizer::RaceDetector::FRaceDetectorScope RaceDetectorScope(GDetectRaceDuringLoading, GDetectRaceGracePeriod);
11422         Объявляет — FAsyncLoadingCsvRegionScope CsvRegionScope;
11423         Объявляет — bool bShouldSuspend = false;
11424         Объявляет — bool bShouldWaitForExternalReads = false;
11425         Цикл с условием — while (!bStopRequested.load(std::memory_order_relaxed))
11427           Вызывает ThreadState.MarkAsActive()
11429           Если (bShouldSuspend || SuspendRequestedCount.load(std::memory_order_relaxed) > 0 || IsGarbageCollectionWaiting())
11431             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SuspendAsyncLoading)
11432             Вызывает ThreadSuspendedEvent->Trigger()
11433             Записывает в CurrentState значение EMainState::Suspended
11434             Выходит из ближайшего цикла или switch — break;
11438           Объявляет — FGCScopeGuard GCGuard;
11439           Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
11440             Вызывает Context.SetIsInManuallyEmptyStack(false)
11441             Объявляет — Verse::FRunningContext RunningContext = Context.AcquireAccessForManualStackScanning();
11442             Операция — ON_SCOPE_EXIT { RunningContext.RelinquishAccessForManualStackScanning()
11445             Вызывает Context.SetIsInManuallyEmptyStack(true)
11446             Фрагмент с неоднозначным синтаксисом — }
11446             Операция — ;
11452           Объявляет — FScopeLock UnreachableObjectsLock(&UnreachableObjectsCritical);
11453           Вызывает RemoveUnreachableObjects(UnreachableObjects)
11456           Вызывает FlushDeferredLoadedObjectRenameQueue()
11458           Если (bShouldWaitForExternalReads)
11460             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForExternalReads)
11461             Объявляет — FAsyncPackage2* Package = nullptr;
11462             Вызывает ExternalReadQueue.Dequeue(Package)
11463             Вызывает check(Package)
11464             Объявляет — EAsyncPackageState::Type Result = Package->ProcessExternalReads(ThreadState, FAsyncPackage2::ExternalReadAction_Wait);
11465             Вызывает check(Result == EAsyncPackageState::Complete)
11466             Записывает в bShouldWaitForExternalReads значение false
11467             Переходит к следующей итерации — continue;
11471           Если (QueuedPackagesCounter || !PendingPackages.IsEmpty())
11473             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(TimeLimitedCreateAsyncPackages, GAsyncCreatePackagesFromQueueMaxTimeLimitMs > .0f)
11477             Объявляет — FAsyncLoadingThreadState2::FTimeLimitScope TimeLimitScope( ThreadState, true, double(GAsyncCreatePackagesFromQueueMaxTimeLimitMs/1000.0f), GAsyncCreatePackagesFromQueueMaxTimeLimitMs > .0f);
11479             Если (CreateAsyncPackagesFromQueue(ThreadState, GAsyncLoading2_AllowPreemptingPackagesDuringGC))
11482               Если (SuspendRequestedCount.load(std::memory_order_relaxed) > 0 || IsGarbageCollectionWaiting())
11484                 Записывает в bShouldSuspend значение true
11485                 Переходит к следующей итерации — continue;
11492           Объявляет — bool bDidSomething = false;
11493           Объявляет — bool bPopped = false;
11494           Тело цикла — do
11496             Записывает в bPopped значение false
11497             Вызывает UpdateSyncLoadContext(ThreadState)
11498             Если (!ThreadState.SyncLoadContextStack.IsEmpty() && ThreadState.SyncLoadContextStack.Top()->ContextId)
11500               Если (EventQueue.ExecuteSyncLoadEvents(ThreadState))
11504                 Вызывает CleanupSyncLoadContext(ThreadState)
11505                 Записывает в bPopped значение true
11506                 Записывает в bDidSomething значение true
11509             Иначе
11509               Если (EventQueue.PopAndExecute(ThreadState))
11511                 Записывает в bPopped значение true
11512                 Записывает в bDidSomething значение true
11514             Если (SuspendRequestedCount.load(std::memory_order_relaxed) > 0 || IsGarbageCollectionWaiting())
11516               Записывает в bShouldSuspend значение true
11517               Записывает в bDidSomething значение true
11518               Записывает в bPopped значение false
11519               Выходит из ближайшего цикла или switch — break;
11494           Условие продолжения — (bPopped)
11523           Если (bDidSomething)
11525             Переходит к следующей итерации — continue;
11530           Объявляет — FAsyncPackage2** Package = ExternalReadQueue.Peek();
11531           Если (Package != nullptr)
11533             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PollExternalReads)
11534             Вызывает check(*Package)
11535             Объявляет — EAsyncPackageState::Type Result = (*Package)->ProcessExternalReads(ThreadState, FAsyncPackage2::ExternalReadAction_Poll);
11536             Если (Result == EAsyncPackageState::Complete)
11538               Вызывает ExternalReadQueue.Dequeue()
11539               Переходит к следующей итерации — continue;
11544           Если (ProcessDeferredCleanupPackagesQueue(100))
11546             Переходит к следующей итерации — continue;
11550           Если (PendingIoRequestsCounter.load() > 0)
11552             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForIo)
11553             Вызывает Waiter.Wait()
11554             Переходит к следующей итерации — continue;
11557           Если (!ExternalReadQueue.IsEmpty())
11559             Записывает в bShouldWaitForExternalReads значение true
11560             Переходит к следующей итерации — continue;
11564           Записывает в CurrentState значение EMainState::Waiting
11565           Выходит из ближайшего цикла или switch — break;
11570 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
11571   Вызывает Context.ReleaseForManualStackScanning()
11574 Возвращает 0
```

<a id="sym-1240516"></a>

## FAsyncLoadingThread2::TickAsyncThreadFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11577 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::TickAsyncThreadFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool & bDidSomething)
```

AST · строки 11577–11595

```
11579 Вызывает check(IsInGameThread())
11580 Объявляет — EAsyncPackageState::Type Result = EAsyncPackageState::Complete;
11582 Если (AsyncThreadReady)
11584   Если (ThreadState.IsTimeLimitExceeded(TEXT("TickAsyncThreadFromGameThread")))
11586     Записывает в Result значение EAsyncPackageState::TimeOut
11588   Иначе
11590     Записывает в Result значение ProcessAsyncLoadingFromGameThread(ThreadState, bDidSomething)
11594 Возвращает Result
```

<a id="sym-1240517"></a>

## FAsyncLoadingThread2::Stop

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11597 · function

```
void FAsyncLoadingThread2::Stop()
```

AST · строки 11597–11602

```
11599 Вызывает SuspendRequestedCount.fetch_add(1)
11600 Вызывает bStopRequested.store(true)
11601 Вызывает AltZenaphore.NotifyAll()
```

<a id="sym-1240518"></a>

## FAsyncLoadingThread2::CancelLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11604 · function

```
void FAsyncLoadingThread2::CancelLoading()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 11604–11608

```
11606 Вызывает check(false)
```

<a id="sym-1240519"></a>

## FAsyncLoadingThread2::SuspendLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11610 · function

```
void FAsyncLoadingThread2::SuspendLoading()
```

AST · строки 11610–11629

```
11612 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SuspendLoading)
11613 Вызывает UE_CLOGF(!IsInGameThread() || IsInSlateThread(), LogStreaming, Fatal, "Async loading can only be suspended from the main thread")
11614 Объявляет — int32 OldCount = SuspendRequestedCount.fetch_add(1);
11615 Если (OldCount == 0)
11617   Вызывает UE_LOGF(LogStreaming, Log, "Suspending async loading")
11618   Если (IsMultithreaded())
11620     Вызывает TRACE_LOADTIME_SUSPEND_ASYNC_LOADING()
11621     Вызывает AltZenaphore.NotifyAll()
11622     Вызывает ThreadSuspendedEvent->Wait()
11625 Иначе
11627   Вызывает UE_LOGF(LogStreaming, Verbose, "Async loading is already suspended (count: %d)", OldCount + 1)
```

<a id="sym-1240520"></a>

## FAsyncLoadingThread2::ResumeLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11631 · function

```
void FAsyncLoadingThread2::ResumeLoading()
```

AST · строки 11631–11650

```
11633 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResumeLoading)
11634 Вызывает UE_CLOGF(!IsInGameThread() || IsInSlateThread(), LogStreaming, Fatal, "Async loading can only be resumed from the main thread")
11635 Объявляет — int32 OldCount = SuspendRequestedCount.fetch_sub(1);
11636 Вызывает UE_CLOG(OldCount < 1, LogStreaming, Fatal, TEXT("Trying to resume async loading when it's not suspended"))
11637 Если (OldCount == 1)
11639   Вызывает UE_LOGF(LogStreaming, Log, "Resuming async loading")
11640   Если (IsMultithreaded())
11642     Вызывает ThreadResumedEvent->Wait()
11643     Вызывает TRACE_LOADTIME_RESUME_ASYNC_LOADING()
11646 Иначе
11648   Вызывает UE_LOGF(LogStreaming, Verbose, "Async loading is still suspended (count: %d)", OldCount - 1)
```

<a id="sym-1240521"></a>

## FAsyncLoadingThread2::GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11652 · function

```
float FAsyncLoadingThread2::GetAsyncLoadPercentage(const FName & PackageName)
```

AST · строки 11652–11655

```
11654 Возвращает -1.0f
```

<a id="sym-1240522"></a>

## VerifyObjectLoadFlagsWhenFinishedLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11657 · function

```
void VerifyObjectLoadFlagsWhenFinishedLoading()
```

AST с фрагментами · строки 11657–11717

```
11659 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyObjectLoadFlagsWhenFinishedLoading)
11661 Объявляет — const EInternalObjectFlags AsyncFlags = EInternalObjectFlags_AsyncLoading;
11664 Объявляет — const EObjectFlags LoadIntermediateFlags = EObjectFlags::RF_NeedLoad | EObjectFlags::RF_WillBeLoaded | EObjectFlags::RF_NeedPostLoad | RF_NeedPostLoadSubobjects;
11668 Вызывает ParallelFor(TEXT("VerifyObjectLoadFlagsDebugTask"), GUObjectArray.GetObjectArrayNum(), 512, [AsyncFlags, LoadIntermediateFlags](int32 ObjectIndex) { FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex]; if (UObject* Obj = static_cast<UObject*>(ObjectItem->GetObject())) { const EInternalObjectFlags InternalFlags = Obj->GetInternalFlags(); const EObjectFlags Flags = Obj->GetFlags(); const bool bHasAnyAsyncFlags = !!(InternalFlags & AsyncFlags); const bool bHasAnyLoadIntermediateFlags = !!(Flags & LoadIntermediateFlags); const bool bHasLoaderImportFlag = !!(InternalFlags & EInternalObjectFlags::LoaderImport); const bool bWasLoaded = !!(Flags & RF_WasLoaded); const bool bLoadCompleted = !!(Flags & RF_LoadCompleted); ensureMsgf(!bHasAnyLoadIntermediateFlags, TEXT("Object '%s' (ObjectFlags=%X, InternalObjectFlags=%x) should not have any load flags now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)}); ensureMsgf(!bHasLoaderImportFlag || GUObjectArray.IsDisregardForGC(Obj), TEXT("Object '%s' (ObjectFlags=%X, InternalObjectFlags=%x) should not have the LoaderImport flag now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)}); if (bWasLoaded) { const bool bIsPackage = Obj->IsA(UPackage::StaticClass()); ensureMsgf(bIsPackage || bLoadCompleted, TEXT("Object '%s' (ObjectFlags=%x, InternalObjectFlags=%x) is a serialized object and should be completely loaded now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)}); ensureMsgf(!bHasAnyAsyncFlags, TEXT("Object '%s' (ObjectFlags=%x, InternalObjectFlags=%x) is a serialized object and should not have any async flags now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)}); } } })
11716 Вызывает UE_LOGF(LogStreaming, Log, "Verified load flags when finished active loading.")
```

<a id="sym-1240523"></a>

## VerifyObjectLoadFlagsWhenFinishedLoading::__anonf11948723702

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11670 · function

```
VerifyObjectLoadFlagsWhenFinishedLoading::__anonf11948723702(int32 ObjectIndex)
```

Лямбда AST с фрагментами · строки 11670–11715

```
11669 Захват лямбды — [AsyncFlags, LoadIntermediateFlags]
11671 Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex];
11672 Если (UObject* Obj = static_cast<UObject*>(ObjectItem->GetObject()))
11674   Объявляет — const EInternalObjectFlags InternalFlags = Obj->GetInternalFlags();
11675   Объявляет — const EObjectFlags Flags = Obj->GetFlags();
11676   Объявляет — const bool bHasAnyAsyncFlags = !!(InternalFlags & AsyncFlags);
11677   Объявляет — const bool bHasAnyLoadIntermediateFlags = !!(Flags & LoadIntermediateFlags);
11678   Объявляет — const bool bHasLoaderImportFlag = !!(InternalFlags & EInternalObjectFlags::LoaderImport);
11679   Объявляет — const bool bWasLoaded = !!(Flags & RF_WasLoaded);
11680   Объявляет — const bool bLoadCompleted = !!(Flags & RF_LoadCompleted);
11682   Вызывает ensureMsgf(!bHasAnyLoadIntermediateFlags, TEXT("Object '%s' (ObjectFlags=%X, InternalObjectFlags=%x) should not have any load flags now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)})
11689   Вызывает ensureMsgf(!bHasLoaderImportFlag || GUObjectArray.IsDisregardForGC(Obj), TEXT("Object '%s' (ObjectFlags=%X, InternalObjectFlags=%x) should not have the LoaderImport flag now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)})
11696   Если (bWasLoaded)
11698     Объявляет — const bool bIsPackage = Obj->IsA(UPackage::StaticClass());
11700     Вызывает ensureMsgf(bIsPackage || bLoadCompleted, TEXT("Object '%s' (ObjectFlags=%x, InternalObjectFlags=%x) is a serialized object and should be completely loaded now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)})
11707     Вызывает ensureMsgf(!bHasAnyAsyncFlags, TEXT("Object '%s' (ObjectFlags=%x, InternalObjectFlags=%x) is a serialized object and should not have any async flags now") TEXT(", or this check is incorrectly reached during active loading."), *Obj->GetFullName(), uint32{EnumToUnderlyingType(Flags)}, uint32{EnumToUnderlyingType(InternalFlags)})
```

<a id="sym-1240524"></a>

## FAsyncLoadingThread2::CollectUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11719 · function

```
void FAsyncLoadingThread2::CollectUnreachableObjects(TArrayView<FUObjectItem * > UnreachableObjectItems,FUnreachableObjects & OutUnreachableObjects)
```

AST · строки 11719–11784

```
11723 Вызывает check(IsInGameThread())
11725 Вызывает OutUnreachableObjects.SetNum(UnreachableObjectItems.Num())
11728 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollectUnreachableObjects)
11729 Вызывает ParallelFor(TEXT("CollectUnreachableObjectsTask"), UnreachableObjectItems.Num(), 2048, [&UnreachableObjectItems, &OutUnreachableObjects, bUsingLinkerLoad = FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled](int32 Index) { UObject* Object = static_cast<UObject*>(UnreachableObjectItems[Index]->GetObject()); FUnreachableObject& Item = OutUnreachableObjects[Index]; Item.ObjectIndex = GUObjectArray.ObjectToIndex(Object); Item.ObjectName = Object->GetFName(); UObject* Outer = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object); if (!Outer) { UPackage* Package = static_cast<UPackage*>(Object); if (Package->bCanBeImported) { Item.PackageId = Package->GetPackageId(); } } if (bUsingLinkerLoad) { // Clear garbage objects from linker export tables // Normally done from UObject::BeginDestroy but we need to do it already here if (FLinkerLoad* ObjectLinker = Object->GetLinker()) { Object->SetLinker(nullptr, INDEX_NONE); } } })
11760 Если (GVerifyUnreachableObjects)
11762   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyUnreachableObjects)
11763   Вызывает ParallelFor(TEXT("VerifyUnreachableObjectsDebugTask"), UnreachableObjectItems.Num(), 512, [this, &UnreachableObjectItems](int32 Index) { UObject* Object = static_cast<UObject*>(UnreachableObjectItems[Index]->GetObject()); UObject* Outer = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object); if (!Outer) { UPackage* Package = static_cast<UPackage*>(Object); if (Package->bCanBeImported) { FPackageId PackageId = Package->GetPackageId(); FReadLockedPackageRef PackageRef = GlobalImportStore.FindPackageRef(PackageId); if (PackageRef) { GlobalImportStore.VerifyPackageForRemoval(*PackageRef); } } } GlobalImportStore.VerifyObjectForRemoval(Object); })
```

<a id="sym-1240525"></a>

## FAsyncLoadingThread2::CollectUnreachableObjects::__anonf11948723802

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11731 · function

```
FAsyncLoadingThread2::CollectUnreachableObjects::__anonf11948723802(int32 Index)
```

Лямбда AST · строки 11731–11757

```
11730 Захват лямбды — [&UnreachableObjectItems, &OutUnreachableObjects, bUsingLinkerLoad = FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled]
11732 Объявляет — UObject* Object = static_cast<UObject*>(UnreachableObjectItems[Index]->GetObject());
11734 Объявляет — FUnreachableObject& Item = OutUnreachableObjects[Index];
11735 Записывает в Item.ObjectIndex значение GUObjectArray.ObjectToIndex(Object)
11736 Записывает в Item.ObjectName значение Object->GetFName()
11738 Объявляет — UObject* Outer = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object);
11739 Если (!Outer)
11741   Объявляет — UPackage* Package = static_cast<UPackage*>(Object);
11742   Если (Package->bCanBeImported)
11744     Записывает в Item.PackageId значение Package->GetPackageId()
11748 Если (bUsingLinkerLoad)
11752   Если (FLinkerLoad* ObjectLinker = Object->GetLinker())
11754     Вызывает Object->SetLinker(nullptr, INDEX_NONE)
```

<a id="sym-1240526"></a>

## FAsyncLoadingThread2::CollectUnreachableObjects::__anonf11948723902

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11765 · function

```
FAsyncLoadingThread2::CollectUnreachableObjects::__anonf11948723902(int32 Index)
```

Лямбда AST · строки 11765–11782

```
11764 Захват лямбды — [this, &UnreachableObjectItems]
11766 Объявляет — UObject* Object = static_cast<UObject*>(UnreachableObjectItems[Index]->GetObject());
11767 Объявляет — UObject* Outer = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object);
11768 Если (!Outer)
11770   Объявляет — UPackage* Package = static_cast<UPackage*>(Object);
11771   Если (Package->bCanBeImported)
11773     Объявляет — FPackageId PackageId = Package->GetPackageId();
11774     Объявляет — FReadLockedPackageRef PackageRef = GlobalImportStore.FindPackageRef(PackageId);
11775     Если (PackageRef)
11777       Вызывает GlobalImportStore.VerifyPackageForRemoval(*PackageRef)
11781 Вызывает GlobalImportStore.VerifyObjectForRemoval(Object)
```

<a id="sym-1240527"></a>

## FAsyncLoadingThread2::OnGarbageCollectStarted

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11786 · function

```
void FAsyncLoadingThread2::OnGarbageCollectStarted()
```

AST · строки 11786–11791

```
11788 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingThread2::OnGarbageCollectStarted)
11790 Вызывает ProcessDeferredCleanupPackagesQueue()
```

<a id="sym-1240528"></a>

## FAsyncLoadingThread2::RemoveUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11793 · function

```
void FAsyncLoadingThread2::RemoveUnreachableObjects(FUnreachableObjects & ObjectsToRemove)
```

AST · строки 11793–11828

```
11795 Если (ObjectsToRemove.Num() == 0)
11797   Завершает вызов без значения
11800 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveUnreachableObjects)
11802 Объявляет — const int32 ObjectCount = ObjectsToRemove.Num();
11804 Объявляет — const int32 OldLoadedPackageCount = GlobalImportStore.GetStoredPackagesCount();
11805 Объявляет — const int32 OldPublicExportCount = GlobalImportStore.GetStoredPublicExportsCount();
11807 Объявляет — const double StartTime = FPlatformTime::Seconds();
11809 Вызывает GlobalImportStore.RemovePackages(ObjectsToRemove)
11810 Вызывает GlobalImportStore.RemovePublicExports(ObjectsToRemove)
11813 Вызывает ObjectsToRemove.Empty()
11815 Объявляет — const int32 NewLoadedPackageCount = GlobalImportStore.GetStoredPackagesCount();
11816 Объявляет — const int32 NewPublicExportCount = GlobalImportStore.GetStoredPublicExportsCount();
11817 Объявляет — const int32 RemovedLoadedPackageCount = OldLoadedPackageCount - NewLoadedPackageCount;
11818 Объявляет — const int32 RemovedPublicExportCount = OldPublicExportCount - NewPublicExportCount;
11820 Объявляет — const double StopTime = FPlatformTime::Seconds();
11821 Вызывает UE_LOGF(LogStreaming, Log, "%.3f ms for processing %d objects in RemoveUnreachableObjects(Queued=%d, Async=%d). " "Removed %d (%d->%d) packages and %d (%d->%d) public exports.", (StopTime - StartTime) * 1000, ObjectCount, GetNumQueuedPackages(), GetNumAsyncPackages(), RemovedLoadedPackageCount, OldLoadedPackageCount, NewLoadedPackageCount, RemovedPublicExportCount, OldPublicExportCount, NewPublicExportCount)
```

<a id="sym-1240529"></a>

## FAsyncLoadingThread2::NotifyUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11830 · function

```
void FAsyncLoadingThread2::NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjectItems)
```

AST · строки 11830–11874

```
11832 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NotifyUnreachableObjects)
11834 Если (GExitPurge)
11836   Завершает вызов без значения
11839 Объявляет — FScopeLock UnreachableObjectsLock(&UnreachableObjectsCritical);
11843 Вызывает RemoveUnreachableObjects(UnreachableObjects)
11845 Объявляет — UE::Tasks::FTask RemoveUnreachableScriptObjectsTask = UE::Tasks::Launch( TEXT("RemoveUnreachableScriptObject"), [this]() { GlobalImportStore.RemoveUnreachableScriptObjects(); });
11852 Вызывает CollectUnreachableObjects(UnreachableObjectItems, UnreachableObjects)
11854 Вызывает RemoveUnreachableScriptObjectsTask.Wait()
11856 Если (GVerifyObjectLoadFlags && !IsAsyncLoading())
11858   Вызывает GlobalImportStore.VerifyLoadedPackages()
11859   Вызывает VerifyObjectLoadFlagsWhenFinishedLoading()
11862 Если (GRemoveUnreachableObjectsOnGT)
11864   Вызывает RemoveUnreachableObjects(UnreachableObjects)
11867 Если (GShrinkGlobalImportStoreOnGT)
11869   Вызывает GlobalImportStore.Shrink()
11873 Вызывает AltZenaphore.NotifyAll()
```

<a id="sym-1240530"></a>

## FAsyncLoadingThread2::NotifyUnreachableObjects::__anonf11948723a02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11848 · function

```
FAsyncLoadingThread2::NotifyUnreachableObjects::__anonf11948723a02()
```

Лямбда AST · строки 11848–11850

```
11847 Захват лямбды — [this]
11849 Вызывает GlobalImportStore.RemoveUnreachableScriptObjects()
```

<a id="sym-1240531"></a>

## FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11881 · function

```
void FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading(UObject * Object,bool bSubObjectThatAlreadyExists)
```

AST · строки 11881–11977

```
11883 Вызывает check(Object)
11884 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
11885 Объявляет — FAsyncPackage2* ContextAsyncPackage = (FAsyncPackage2*)ThreadContext.AsyncPackage;
11886 Объявляет — UPackage* ObjectPackage = Object->GetPackage();
11888 Если (!ContextAsyncPackage || !ObjectPackage)
11893   Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading)
11894   Вызывает UE_LOGF(LogStreaming, VeryVerbose, "Constructed object '%ls' during loading will not be post-loaded due to its package '%ls' (null and transient package sub-objects are ignored).", *Object->GetFullName(), (ObjectPackage ? *ObjectPackage->GetFullName() : TEXT("null")))
11895   Завершает вызов без значения
11898 Объявляет — auto IsTargetPackageSafeForAdd = [this](FAsyncPackage2* TargetPackage) { // if the loader isn't multithreaded, it's fine to add constructed packages as long as the package // is not done with its deferred postload phase. if (!IsMultithreaded()) { return TargetPackage->AsyncPackageLoadingState <= EAsyncPackageLoadingState2::DeferredPostLoad; } // To avoid race conditions, ALT packages should only be added to by ALT threads. if (TargetPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredPostLoad) { return !IsInGameThread(); } // To avoid race conditions, GT packages should only be added to by GT threads. if (TargetPackage->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoad) { return IsInGameThread(); } return false; };
11923 Ветка препроцессора — #if WITH_EDITOR
11926   Если (FLinkerLoad* LinkerLoad = ObjectPackage->GetLinker())
11928     Если (FAsyncPackage2* AsyncPackage = (FAsyncPackage2*)LinkerLoad->AsyncRoot)
11930       Если (IsTargetPackageSafeForAdd(AsyncPackage))
11932         Вызывает check(AsyncPackage->Desc.UPackageId == ObjectPackage->GetPackageId())
11933         Вызывает AsyncPackage->AddConstructedObject(Object, bSubObjectThatAlreadyExists)
11934         Завершает вызов без значения
11939   Объявляет — const FPackageId ObjectPackageId = ObjectPackage->GetPackageId();
11940   Если (ObjectPackageId.IsValid())
11942     Объявляет — bool bReturn = false;
11943     Вызывает AsyncPackageLookup.FindAndApply(ObjectPackageId, [&](FAsyncPackage2* AsyncPackage) { if (IsTargetPackageSafeForAdd(AsyncPackage)) { AsyncPackage->AddConstructedObject(Object, bSubObjectThatAlreadyExists); bReturn = true; } } )
11954     Если (bReturn)
11956       Завершает вызов без значения
11961 Если (IsTargetPackageSafeForAdd(ContextAsyncPackage))
11963   Вызывает UE_CLOGF(ObjectPackage->GetPackageId().IsValid() && ContextAsyncPackage->Desc.UPackageId != ObjectPackage->GetPackageId(), LogStreaming, VeryVerbose, "Constructed object '%ls' is part of package '%ls' which is no longer postloading objects. This object will be postloaded with the FUObjectThreadContext AsyncPackage '%ls'(%ls) instead.", *Object->GetFullName(), *ObjectPackage->GetFullName(), *ContextAsyncPackage->Desc.UPackageName.ToString(), LexToString(ContextAsyncPackage->AsyncPackageLoadingState))
11970   Вызывает ContextAsyncPackage->AddConstructedObject(Object, bSubObjectThatAlreadyExists)
11971   Завершает вызов без значения
11974 Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading)
11975 Вызывает UE_LOGF(LogStreaming, Error, "Object '%ls' was created while the FUObjectThreadContext's async package '%ls(0x%ls)' is done post-loading objects. This should not happening (perhaps a FAsyncPackageScope2 is missing?) This object may be left in a partially loaded state and may leak.", *Object->GetFullName(), *ContextAsyncPackage->Desc.UPackageName.ToString(), *LexToString(ContextAsyncPackage->Desc.UPackageId))
```

<a id="sym-1240532"></a>

## FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading::__anonf11948723b02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11900 · function

```
FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading::__anonf11948723b02(FAsyncPackage2* TargetPackage)
```

Лямбда AST · строки 11900–11921

```
11899 Захват лямбды — [this]
11903 Если (!IsMultithreaded())
11905   Возвращает TargetPackage->AsyncPackageLoadingState <= EAsyncPackageLoadingState2::DeferredPostLoad
11909 Если (TargetPackage->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredPostLoad)
11911   Возвращает !IsInGameThread()
11915 Если (TargetPackage->AsyncPackageLoadingState == EAsyncPackageLoadingState2::DeferredPostLoad)
11917   Возвращает IsInGameThread()
11920 Возвращает false
```

<a id="sym-1240533"></a>

## FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading::__anonf11948723c02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11945 · function

```
FAsyncLoadingThread2::NotifyConstructedDuringAsyncLoading::__anonf11948723c02(FAsyncPackage2* AsyncPackage)
```

Лямбда AST · строки 11945–11951

```
11944 Захват лямбды — [&]
11946 Если (IsTargetPackageSafeForAdd(AsyncPackage))
11948   Вызывает AsyncPackage->AddConstructedObject(Object, bSubObjectThatAlreadyExists)
11949   Записывает в bReturn значение true
```

<a id="sym-1240534"></a>

## FAsyncLoadingThread2::NotifyRegistrationEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11979 · function

```
void FAsyncLoadingThread2::NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * InRegister,bool InbDynamic,UObject * FinishedObject)
```

AST · строки 11979–11995

```
11988 Если (NotifyRegistrationPhase == ENotifyRegistrationPhase::NRP_Finished)
11990   Вызывает ensureMsgf(FinishedObject, TEXT("FinishedObject was not provided by NotifyRegistrationEvent when called with ENotifyRegistrationPhase::NRP_Finished, see call stack for offending code."))
11991   Объявляет — FNameBuilder PackageNameBuilder(PackageName);
11992   Объявляет — FNameBuilder NameBuilder(Name);
11993   Вызывает GlobalImportStore.AddScriptObject(PackageNameBuilder.ToView(), NameBuilder.ToView(), FinishedObject)
```

<a id="sym-1240535"></a>

## FAsyncLoadingThread2::NotifyScriptVersePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 11997 · function

```
void FAsyncLoadingThread2::NotifyScriptVersePackage(Verse::VPackage * Package)
```

AST · строки 11997–12002

```
11999 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
12000   Вызывает GlobalImportStore.AddScriptCellPackage(Package)
```

<a id="sym-1240536"></a>

## FAsyncLoadingThread2::NotifyCompiledVersePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12004 · function

```
void FAsyncLoadingThread2::NotifyCompiledVersePackage(Verse::VPackage * VersePackage,UPackage * Package,TArrayView<UObject * > Exports)
```

AST · строки 12004–12073

```
12006 Объявляет — FName PackageName = Package->GetFName();
12007 Объявляет — FPackageId PackageId = FPackageId::FromName(PackageName);
12011 Объявляет — TArray<FExportMapEntry> ExportMap;
12012 Вызывает ExportMap.Reserve(Exports.Num())
12013 Перебор — for (UObject* Object : Exports)
12015   Вызывает ensure(Object->HasAllFlags(RF_Public))
12016   Вызывает Object->SetInternalFlags(EInternalObjectFlags::LoaderImport)
12017   Вызывает Object->SetFlags(RF_WasLoaded | RF_LoadCompleted)
12019   Объявляет — TArray<FName, TInlineAllocator<64>> FullPath;
12020   Вызывает FullPath.Add(Object->GetFName())
12021   Объявляет — UObject* Outer = Object->GetOuter();
12022   Цикл с условием — while (Outer)
12024     Вызывает FullPath.Add(Outer->GetFName())
12025     Записывает в Outer значение Outer->GetOuter()
12027   Объявляет — TStringBuilder<256> PackageRelativeExportPath;
12028   Цикл — for (int32 PathIndex = FullPath.Num() - 2; PathIndex >= 0; --PathIndex)
12030     Объявляет — TCHAR NameStr[FName::StringBufferSize];
12031     Объявляет — uint32 NameLen = FullPath[PathIndex].ToString(NameStr);
12032     Цикл — for (uint32 I = 0; I < NameLen; ++I)
12034       Записывает в NameStr[I] значение TChar<TCHAR>::ToLower(NameStr[I])
12036     Вызывает PackageRelativeExportPath.AppendChar('/')
12037     Вызывает PackageRelativeExportPath.Append(FStringView(NameStr, NameLen))
12039   Объявляет — uint64 ExportHash = CityHash64(reinterpret_cast<const char*>(PackageRelativeExportPath.GetData() + 1), (PackageRelativeExportPath.Len() - 1) * sizeof(TCHAR));
12041   Вызывает ExportMap.Add({ .PublicExportHash = ExportHash })
12045 Объявляет — FWriteLockedPackageRef PackageRef = GlobalImportStore.AddPackageRef(PackageId, PackageName, EPackageLoader::Unknown, EPackageExtension::Unspecified);
12046 Вызывает PackageRef->PreInsertPublicExports({ ExportMap })
12048 Ветка препроцессора — #if !WITH_EDITOR
12049   Вызывает ensureMsgf(!PackageRef->HasPackage(), TEXT("Compiled Verse package %s has already been added to the loader."), *PackageName.ToString())
12050   Вызывает PackageRef->SetPackage(Package)
12051   Вызывает Package->SetCanBeImportedFlag(true)
12052   Вызывает Package->SetPackageId(PackageId)
12054 Вызывает PackageRef->SetAllPublicExportsLoaded(true)
12055 Вызывает Package->SetInternalFlags(EInternalObjectFlags::LoaderImport)
12057 Цикл — for (int32 Index = 0; Index < Exports.Num(); ++Index)
12059   Вызывает GlobalImportStore.StoreGlobalObject(PackageId, ExportMap[Index].PublicExportHash, Exports[Index])
12061 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
12062   Цикл — for (int32 Index = 0; Index < VersePackage->NumDefinitions(); Index++)
12064     Если (Verse::VCell* Cell = VersePackage->GetDefinition(Index).DynamicCast<Verse::VCell>())
12066       Объявляет — FUtf8StringView VersePath = VersePackage->GetDefinitionName(Index).AsStringView();
12067       Объявляет — uint64 ExportHash = CityHash64(reinterpret_cast<const char*>(VersePath.GetData()), VersePath.Len());
12068       Вызывает GlobalImportStore.StoreGlobalCell(PackageId, ExportHash, Cell)
12072 Вызывает GlobalImportStore.ReleasePackageRef(PackageId)
```

<a id="sym-1240537"></a>

## FAsyncLoadingThread2::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12075 · function

```
void FAsyncLoadingThread2::NotifyRegistrationComplete()
```

AST · строки 12075–12083

```
12077 Вызывает GlobalImportStore.RegistrationComplete()
12078 Записывает в bHasRegisteredAllScriptObjects значение true
12080 Вызывает UE_LOGF(LogStreaming, Log, "AsyncLoading2 - NotifyRegistrationComplete: Registered %d public script object entries (%.2f KB)", GlobalImportStore.GetStoredScriptObjectsCount(), (float)GlobalImportStore.GetStoredScriptObjectsAllocatedSize() / 1024.f)
```

<a id="sym-1240538"></a>

## FAsyncLoadingThread2::OnLoadedObjectRenamed

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12086 · function

```
void FAsyncLoadingThread2::OnLoadedObjectRenamed(UObject * Obj,UObject * OldOuter,FName OldName)
```

AST · строки 12086–12090

```
12088 Объявляет — const int32 Index = GUObjectArray.ObjectToIndex(Obj);
12089 Вызывает DeferredLoadedObjectRenameQueue.Enqueue(Index, Obj)
```

<a id="sym-1240539"></a>

## FAsyncLoadingThread2::FlushDeferredLoadedObjectRenameQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12093 · function

```
void FAsyncLoadingThread2::FlushDeferredLoadedObjectRenameQueue()
```

AST · строки 12093–12112

```
12095 Ветка препроцессора — #if WITH_EDITOR
12096   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingThread2::FlushDeferredLoadedObjectRenameQueue)
12097   Объявляет — FLoadedObjectRenamed RenamedObject;
12098   Цикл с условием — while (DeferredLoadedObjectRenameQueue.Dequeue(RenamedObject))
12109     Вызывает GlobalImportStore.RemoveDeferredPublicExport(RenamedObject.ObjectIndex, RenamedObject.Object)
```

<a id="sym-1240540"></a>

## FAsyncPackage2::FAsyncPackage2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12121 · function

```
FAsyncPackage2::FAsyncPackage2(FAsyncLoadingThreadState2 & ThreadState,const FAsyncPackageDesc2 & InDesc,FAsyncLoadingThread2 & InAsyncLoadingThread,FAsyncLoadEventGraphAllocator & InGraphAllocator,const FAsyncLoadEventSpec * EventSpecs)
```

AST · строки 12121–12138

```
12127 Инициализирует — : Desc(InDesc) , AsyncLoadingThread(InAsyncLoadingThread) , GraphAllocator(InGraphAllocator) , ImportStore(AsyncLoadingThread.GlobalImportStore)
12132 Вызывает TRACE_LOADTIME_NEW_ASYNC_PACKAGE(this)
12133 Вызывает AddRequestID(ThreadState, Desc.RequestID)
12135 Вызывает CreatePackageNodes(EventSpecs)
12137 Вызывает ImportStore.AddPackageReference(Desc)
```

<a id="sym-1240541"></a>

## FAsyncPackage2::CreatePackageNodes

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12140 · function

```
void FAsyncPackage2::CreatePackageNodes(const FAsyncLoadEventSpec * EventSpecs)
```

AST · строки 12140–12150

```
12142 Объявляет — const int32 BarrierCount = 1;
12144 Объявляет — FEventLoadNode2* Node = reinterpret_cast<FEventLoadNode2*>(PackageNodesMemory);
12145 Цикл — for (int32 Phase = 0; Phase < EEventLoadNode2::Package_NumPhases; ++Phase)
12147   Операция — new (Node + Phase) FEventLoadNode2(EventSpecs + Phase, this, BarrierCount)
12149 Записывает в PackageNodes значение MakeArrayView(Node, EEventLoadNode2::Package_NumPhases)
```

<a id="sym-1240542"></a>

## FAsyncPackage2::~FAsyncPackage2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12152 · function

```
FAsyncPackage2::~FAsyncPackage2()
```

AST · строки 12152–12182

```
12154 Вызывает TRACE_LOADTIME_DESTROY_ASYNC_PACKAGE(this)
12155 Вызывает UE_ASYNC_PACKAGE_LOG(Verbose, Desc, TEXT("AsyncThread: Deleted"), TEXT("Package deleted."))
12157 Объявляет — FProgressCallbackEntry* Head = ProgressCallbacksHead.exchange(nullptr, std::memory_order_relaxed);
12158 Цикл с условием — while (Head)
12160   Объявляет — FProgressCallbackEntry* Next = Head->Next.load(std::memory_order_relaxed);
12161   Операция — delete Head
12162   Записывает в Head значение Next
12165 Вызывает ImportStore.ReleaseImportedPackageReferences(Desc, HeaderData.ImportedPackageIds)
12166 Ветка препроцессора — #if WITH_EDITOR
12167   Если (OptionalSegmentHeaderData.IsSet())
12169     Вызывает ImportStore.ReleaseImportedPackageReferences(Desc, OptionalSegmentHeaderData->ImportedPackageIds)
12172 Вызывает ImportStore.ReleasePackageReference(Desc)
12174 Вызывает checkf(RefCount.load(std::memory_order_relaxed) == 0, TEXT("RefCount is not 0 when deleting package %s"), *Desc.PackagePathToLoad.GetPackageFName().ToString())
12177 Вызывает checkf(ConstructedObjects.Num() == 0, TEXT("ClearConstructedObjects() has not been called for package %s"), *Desc.PackagePathToLoad.GetPackageFName().ToString())
12180 Вызывает FMemory::Free(Data.MemoryBuffer0)
12181 Вызывает FMemory::Free(Data.MemoryBuffer1)
```

<a id="sym-1240543"></a>

## FAsyncPackage2::Release

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12184 · function

```
void FAsyncPackage2::Release()
```

AST · строки 12184–12194

```
12186 Объявляет — int32 OldRefCount = RefCount.fetch_sub(1);
12187 Вызывает check(OldRefCount > 0)
12188 Если (OldRefCount == 1)
12190   Объявляет — FAsyncLoadingThread2& AsyncLoadingThreadLocal = AsyncLoadingThread;
12191   Вызывает AsyncLoadingThreadLocal.DeferredCleanupPackages.Enqueue(this)
12192   Вызывает AsyncLoadingThreadLocal.AltZenaphore.NotifyOne()
```

<a id="sym-1240544"></a>

## FAsyncPackage2::ClearImportedPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12196 · function

```
void FAsyncPackage2::ClearImportedPackages()
```

AST · строки 12196–12217

```
12198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearImportedPackages)
12202 Объявляет — TArrayView<FAsyncPackage2*> LocalImportedAsyncPackages = Data.ImportedAsyncPackages;
12203 Записывает в Data.ImportedAsyncPackages значение MakeArrayView(Data.ImportedAsyncPackages.GetData(), 0)
12204 Перебор — for (FAsyncPackage2* ImportedAsyncPackage : LocalImportedAsyncPackages)
12206   Если (ImportedAsyncPackage)
12208     Вызывает ImportedAsyncPackage->Release()
12212 Объявляет — TSet<FAsyncPackage2*> LocalAdditionalImportedAsyncPackages = MoveTemp(AdditionalImportedAsyncPackages);
12213 Перебор — for (FAsyncPackage2* ImportedAsyncPackage : LocalAdditionalImportedAsyncPackages)
12215   Вызывает ImportedAsyncPackage->Release()
```

<a id="sym-1240545"></a>

## FAsyncPackage2::MoveConstructedObjectsToPhase2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12219 · function

```
void FAsyncPackage2::MoveConstructedObjectsToPhase2()
```

AST · строки 12219–12274

```
12221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoveConstructedObjectsToPhase2)
12223 Вызывает UE_MT_SCOPED_READ_ACCESS(ConstructedObjectsAccessDetector)
12224 Перебор — for (UObject* Object : ConstructedObjects)
12226   Вызывает checkObject(Object, !Object->HasAnyFlags(RF_NeedLoad | RF_NeedInitialization))
12227   Вызывает Object->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase2)
12228   Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)
12232 Объявляет — TArray<UObject*> CDODefaultSubobjects;
12233 Перебор — for (FExportObject& Export : Data.Exports)
12235   Объявляет — UObject* Object = Export.Object;
12238   Объявляет — UObject* CDOToHandle = ((Object != nullptr) && Object->HasAnyFlags(RF_ClassDefaultObject)) ? Object : nullptr;
12240   Если (CDOToHandle != nullptr)
12242     Вызывает CDOToHandle->GetDefaultSubobjects(CDODefaultSubobjects)
12243     Перебор — for (UObject* SubObject : CDODefaultSubobjects)
12245       Если (SubObject && SubObject->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1))
12247         Вызывает checkObject(SubObject, !SubObject->HasAnyFlags(RF_NeedLoad | RF_NeedInitialization))
12248         Вызывает SubObject->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase2)
12249         Вызывает SubObject->AtomicallyClearInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)
12252     Вызывает CDODefaultSubobjects.Reset()
12255   Если (Object)
12257     Вызывает checkObject(Object, !Object->HasAnyFlags(RF_NeedLoad | RF_NeedInitialization))
12258     Если (Object->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1))
12260       Вызывает Object->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase2)
12261       Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)
12266 Если (LinkerRoot && LinkerRoot->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1))
12268   Вызывает checkObject(LinkerRoot, !LinkerRoot->HasAnyFlags(RF_NeedLoad | RF_NeedInitialization))
12269   Вызывает LinkerRoot->SetInternalFlags(EInternalObjectFlags::AsyncLoadingPhase2)
12270   Вызывает LinkerRoot->AtomicallyClearInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)
12273 Записывает в ObjectsNowInPhase2 значение true
```

<a id="sym-1240546"></a>

## FAsyncPackage2::ClearConstructedObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12276 · function

```
void FAsyncPackage2::ClearConstructedObjects()
```

AST · строки 12276–12315

```
12278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearConstructedObjects)
12279 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ConstructedObjectsAccessDetector)
12281 Перебор — for (UObject* Object : ConstructedObjects)
12283   Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading | EInternalObjectFlags::Async)
12285 Вызывает ConstructedObjects.Empty()
12287 Объявляет — const int32 ExportCount = Data.Exports.Num();
12288 Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportCount; ++ExportIndex)
12290   Объявляет — FExportObject& Export = Data.Exports[ExportIndex];
12291   Если (Export.bWasFoundInMemory)
12293     Вызывает checkf(Export.Object, TEXT("Export %d in package '%s' found in memory is missing:\n\t\tSuper: '%s', Template: '%s', LoadFailed: %s, Filtered: %s (%s), FoundInMemory: %s"), ExportIndex, // The header is cleared by this point so we only have the export index we can provide for backtracking purposes *Desc.PackagePathToLoad.GetPackageFName().ToString(), (Export.SuperObject ? *Export.SuperObject->GetPathName() : TEXT("null")), (Export.TemplateObject ? *Export.TemplateObject->GetPathName() : TEXT("null")), (Export.bExportLoadFailed ? TEXT("true") : TEXT("false")), (Export.bFiltered ? TEXT("true") : TEXT("false")), LexToString(HeaderData.ExportMap[ExportIndex].FilterFlags), (Export.bWasFoundInMemory ? TEXT("true") : TEXT("false")))
12303     Вызывает Export.Object->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading | EInternalObjectFlags::Async)
12305   Иначе
12307     Вызывает checkObject(Export.Object, !Export.Object || !Export.Object->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading | EInternalObjectFlags::Async))
12311 Если (LinkerRoot)
12313   Вызывает LinkerRoot->AtomicallyClearInternalFlags(EInternalObjectFlags_AsyncLoading | EInternalObjectFlags::Async)
```

<a id="sym-1240547"></a>

## FAsyncPackage2::AddRequestID

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12317 · function

```
void FAsyncPackage2::AddRequestID(FAsyncLoadingThreadState2 & ThreadState,int32 Id)
```

AST · строки 12317–12335

```
12319 Если (Id > 0)
12321   Если (Desc.RequestID == INDEX_NONE)
12324     Записывает в Desc.RequestID значение Id
12328   Вызывает RequestIDs.AddUnique(Id)
12331   Вызывает AsyncLoadingThread.AddPendingRequest(Id)
12333   Вызывает TRACE_LOADTIME_ASYNC_PACKAGE_REQUEST_ASSOCIATION(this, Id)
```

<a id="sym-1240548"></a>

## FAsyncPackage2::GetLoadStartTime

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12340 · function

```
double FAsyncPackage2::GetLoadStartTime() const
```

AST · строки 12340–12343

```
12342 Возвращает LoadStartTime
```

<a id="sym-1240549"></a>

## FAsyncPackage2::BeginAsyncLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12350 · function

```
void FAsyncPackage2::BeginAsyncLoad()
```

AST · строки 12350–12360

```
12352 Если (IsInGameThread())
12354   Вызывает AsyncLoadingThread.EnterAsyncLoadingTick()
12358 Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
12359 Вызывает BeginLoad(LoadContext)
```

<a id="sym-1240550"></a>

## FAsyncPackage2::EndAsyncLoad

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12365 · function

```
void FAsyncPackage2::EndAsyncLoad()
```

AST · строки 12365–12377

```
12367 Вызывает check(AsyncLoadingThread.IsAsyncLoadingPackages())
12370 Объявляет — FUObjectSerializeContext* LoadContext = GetSerializeContext();
12371 Вызывает EndLoad(LoadContext)
12373 Если (IsInGameThread())
12375   Вызывает AsyncLoadingThread.LeaveAsyncLoadingTick()
```

<a id="sym-1240551"></a>

## FAsyncPackage2::CreateUPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12379 · function

```
void FAsyncPackage2::CreateUPackage()
```

AST · строки 12379–12456

```
12381 Вызывает check(!LinkerRoot)
12384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageFind)
12385 Записывает в LinkerRoot значение FindObjectFast<UPackage>(/*Outer*/nullptr, Desc.UPackageName)
12387 Если (!LinkerRoot)
12389   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageCreate)
12390   Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(Desc.PackageReferencer.ReferencerPackageName, Desc.PackageReferencer.ReferencerPackageOp)
12392   Ветка препроцессора — #if WITH_EDITOR
12393     Объявляет — FCookLoadScope CookLoadScope(Desc.PackageReferencer.CookLoadType);
12396   Объявляет — FAsyncPackageScope2 Scope(this);
12397   Записывает в LinkerRoot значение NewObject<UPackage>(/*Outer*/nullptr, Desc.UPackageName)
12398   Записывает в bCreatedLinkerRoot значение true
12401 Ветка препроцессора — #if WITH_EDITOR
12404   Если (!LinkerRoot->bHasBeenFullyLoaded && LinkerRoot->GetLoadedPath().IsEmpty())
12406     Вызывает LinkerRoot->SetPIEInstanceID(Desc.PIEInstanceID)
12410 Вызывает LinkerRoot->SetFlags(RF_Public | RF_WillBeLoaded)
12411 Вызывает LinkerRoot->SetLoadedPath(Desc.PackagePathToLoad)
12412 Вызывает LinkerRoot->SetCanBeImportedFlag(Desc.bCanBeImported)
12413 Вызывает LinkerRoot->SetPackageId(Desc.UPackageId)
12414 Вызывает LinkerRoot->SetPackageFlags(Desc.PackageFlags)
12416 Объявляет — EInternalObjectFlags FlagsToSet = EInternalObjectFlags::Async;
12417 Если (Desc.bCanBeImported)
12419   Обновляет FlagsToSet операцией |= с EInternalObjectFlags::LoaderImport
12421 Вызывает LinkerRoot->SetInternalFlags(FlagsToSet)
12425 Если (Desc.bCanBeImported)
12427   Объявляет — FWriteLockedPackageRef PackageRef = AsyncLoadingThread.GlobalImportStore.FindPackageRefCheckedForWrite(Desc.UPackageId, Desc.UPackageName);
12428   Объявляет — UPackage* ExistingPackage = PackageRef->GetPackage();
12429   Если (!ExistingPackage)
12431     Вызывает PackageRef->SetPackage(LinkerRoot)
12433   Иначе
12433     Если (ExistingPackage != LinkerRoot)
12435       Вызывает UE_ASYNC_PACKAGE_LOG(Warning, Desc, TEXT("CreateUPackage: ReplacePackage"), TEXT("Replacing renamed package %s (0x%s) while being referenced by the loader, RefCount=%d"), *ExistingPackage->GetName(), *LexToString(ExistingPackage->GetPackageId()), PackageRef->GetPackageRefCount())
12440       Вызывает AsyncLoadingThread.GlobalImportStore.ReplaceReferencedRenamedPackageNoLock(*PackageRef, LinkerRoot)
12444 Если (bCreatedLinkerRoot)
12446   Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("CreateUPackage: AddPackage"), TEXT("New UPackage created."))
12449 Иначе
12451   Вызывает UE_ASYNC_PACKAGE_LOG_VERBOSE(VeryVerbose, Desc, TEXT("CreateUPackage: UpdatePackage"), TEXT("Existing UPackage updated."))
12455 Вызывает UE_TRACE_PACKAGE_NAME(Desc.UPackageId, Desc.UPackageName)
```

<a id="sym-1240552"></a>

## FAsyncPackage2::ProcessExternalReads

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12458 · function

```
EAsyncPackageState::Type FAsyncPackage2::ProcessExternalReads(FAsyncLoadingThreadState2 & ThreadState,EExternalReadAction Action)
```

AST · строки 12458–12484

```
12460 Вызывает check(AsyncPackageLoadingState == EAsyncPackageLoadingState2::WaitingForExternalReads)
12461 Объявляет — double WaitTime;
12462 Если (Action == ExternalReadAction_Poll)
12464   Записывает в WaitTime значение -1.f
12466 Иначе
12468   Записывает в WaitTime значение 0.f
12471 Цикл с условием — while (ExternalReadIndex < ExternalReadDependencies.Num())
12473   Объявляет — FExternalReadCallback& ReadCallback = ExternalReadDependencies[ExternalReadIndex];
12474   Если (!ReadCallback(WaitTime))
12476     Возвращает EAsyncPackageState::TimeOut
12478   Операция — ++ExternalReadIndex
12481 Вызывает ExternalReadDependencies.Empty()
12482 Вызывает GetPackageNode(Package_ExportsSerialized).ReleaseBarrier(&ThreadState)
12483 Возвращает EAsyncPackageState::Complete
```

<a id="sym-1240553"></a>

## FAsyncPackage2::PostLoadInstances

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12486 · function

```
EAsyncPackageState::Type FAsyncPackage2::PostLoadInstances(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 12486–12504

```
12488 Если (HasLoadFailed())
12490   Возвращает EAsyncPackageState::Complete
12492 Объявляет — const int32 ExportCount = Data.Exports.Num();
12493 Цикл с условием — while (PostLoadInstanceIndex < ExportCount && !ThreadState.IsTimeLimitExceeded(TEXT("PostLoadInstances")))
12495   Объявляет — const FExportObject& Export = Data.Exports[PostLoadInstanceIndex++];
12497   Если (Export.Object && !(Export.bFiltered || Export.bExportLoadFailed))
12499     Объявляет — UClass* ObjClass = Export.Object->GetClass();
12500     Вызывает ObjClass->PostLoadInstance(Export.Object)
12503 Возвращает PostLoadInstanceIndex == ExportCount ? EAsyncPackageState::Complete : EAsyncPackageState::TimeOut
```

<a id="sym-1240554"></a>

## FAsyncPackage2::CreateClusters

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12506 · function

```
EAsyncPackageState::Type FAsyncPackage2::CreateClusters(FAsyncLoadingThreadState2 & ThreadState)
```

AST · строки 12506–12524

```
12508 Объявляет — const int32 ExportCount = Data.Exports.Num();
12509 Цикл с условием — while (DeferredClusterIndex < ExportCount)
12511   Объявляет — const FExportObject& Export = Data.Exports[DeferredClusterIndex++];
12513   Если (!(Export.bFiltered || Export.bExportLoadFailed) && Export.Object->CanBeClusterRoot())
12515     Вызывает Export.Object->CreateCluster()
12516     Если (DeferredClusterIndex < ExportCount && ThreadState.IsTimeLimitExceeded(TEXT("CreateClusters")))
12518       Выходит из ближайшего цикла или switch — break;
12523 Возвращает DeferredClusterIndex == ExportCount ? EAsyncPackageState::Complete : EAsyncPackageState::TimeOut
```

<a id="sym-1240555"></a>

## FAsyncPackage2::FinishUPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12526 · function

```
void FAsyncPackage2::FinishUPackage()
```

AST · строки 12526–12536

```
12528 Если (LinkerRoot && !HasLoadFailed())
12531   Вызывает LinkerRoot->MarkAsFullyLoaded()
12532   Вызывает LinkerRoot->SetFlags(RF_WasLoaded)
12533   Вызывает LinkerRoot->ClearFlags(RF_WillBeLoaded)
12534   Вызывает LinkerRoot->SetLoadTime((float)(FPlatformTime::Seconds() - LoadStartTime))
```

<a id="sym-1240556"></a>

## FAsyncLoadingThread2::ConditionalProcessCallbacks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12538 · function

```
void FAsyncLoadingThread2::ConditionalProcessCallbacks()
```

AST с фрагментами · строки 12538–12609

```
12540 Вызывает check(IsInGameThread())
12542 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
12543 Если (ThreadContext.IsRoutingPostLoad || !GameThreadState->SyncLoadContextStack.IsEmpty())
12545   Завершает вызов без значения
12548 Ветка препроцессора — #if WITH_EDITOR
12550   Объявляет — TGuardValue GuardVisibilityFilter(ThreadContext.AsyncVisibilityFilter, EInternalObjectFlags::AsyncLoadingPhase1);
12552   Вызывает FBlueprintSupport::FlushReinstancingQueue()
12556 Ветка препроцессора — #if WITH_EDITOR || UE_ENABLE_ASSET_READ_LOGGER
12557   Цикл с условием — while (!CompletedUPackagesForBroadcast.IsEmpty() #if WITH_EDITOR || !EditorLoadedAssets.IsEmpty() #endif )
12563     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingThread2::ConditionalProcessEditorCallbacks)
12565     Объявляет — TArray<UPackage*> LocalCompletedUPackages;
12566     Вызывает Swap(LocalCompletedUPackages, CompletedUPackagesForBroadcast)
12570     Перебор — for (UPackage* CompletedUPackage : LocalCompletedUPackages)
12572       Вызывает CompletedUPackage->SetHasBeenEndLoaded(true)
12575     Вызывает FCoreUObjectDelegates::OnEndLoadPackage.Broadcast( FEndLoadPackageContext{ LocalCompletedUPackages, 0, false /* bSynchronous */ })
12578     Ветка препроцессора — #if WITH_EDITOR
12580       Объявляет — TArray<UObject*> LocalEditorLoadedAssets;
12581       Вызывает Swap(LocalEditorLoadedAssets, EditorLoadedAssets)
12582       Перебор — for (UObject* LoadedObject : LocalEditorLoadedAssets)
12584         Если (LoadedObject)
12586           Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(LoadedObject->GetPackage()->GetFName(), PackageAccessTrackingOps::NAME_Load)
12587           Вызывает FCoreUObjectDelegates::OnAssetLoaded.Broadcast(LoadedObject)
12594 Цикл с условием — while (!HotfixableLoadedAssets.IsEmpty())
12596   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingThread2::ConditionalProcessHotfixCallbacks)
12598   Объявляет — TArray<UObject*> LocalHotfixableLoadedAssets;
12599   Вызывает Swap(LocalHotfixableLoadedAssets, HotfixableLoadedAssets)
12601   Перебор — for (UObject* LoadedObject : LocalHotfixableLoadedAssets)
12603     Если (LoadedObject)
12605       Вызывает FCoreUObjectDelegates::OnHotfixableAssetLoaded.Broadcast(LoadedObject)
```

<a id="sym-1240557"></a>

## FAsyncPackage2::AddCompletionCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12611 · function

```
void FAsyncPackage2::AddCompletionCallback(TUniquePtr<FLoadPackageAsyncDelegate> && Callback)
```

AST · строки 12611–12616

```
12615 Вызывает CompletionCallbacks.Emplace(MoveTemp(Callback))
```

<a id="sym-1240558"></a>

## FAsyncPackage2::AddProgressCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12618 · function

```
void FAsyncPackage2::AddProgressCallback(TSharedPtr<FLoadPackageAsyncProgressDelegate> Callback)
```

AST · строки 12618–12639

```
12620 Объявляет — FProgressCallbackEntry* Entry = new FProgressCallbackEntry();
12621 Записывает в Entry->Delegate значение MoveTemp(Callback)
12624 Объявляет — FProgressCallbackEntry* OldHead = ProgressCallbacksHead.load(std::memory_order_relaxed);
12625 Цикл с условием — while (true)
12627   Вызывает Entry->Next.store(OldHead, std::memory_order_relaxed)
12628   Если (ProgressCallbacksHead.compare_exchange_weak(OldHead, Entry, std::memory_order_release, std::memory_order_relaxed))
12630     Выходит из ближайшего цикла или switch — break;
12634 Объявляет — EAsyncLoadingProgress CurrentProgress = GetLoadingProgressFromState(AsyncPackageLoadingState);
12635 Если (CurrentProgress > EAsyncLoadingProgress::Failed)
12637   Вызывает CallProgressCallback(*Entry, Desc.UPackageName, GetLinkerRoot(), CurrentProgress)
```

<a id="sym-1240559"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12641 · function

```
UE_TRACE_EVENT_BEGIN(CUSTOM_LOADTIMER_LOG,LoadAsyncPackageInternal,NoSync)
```

Границы Ctags с фрагментами · строки 12641–12691

```
12647 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadPackage)
12649 Объявляет — const FName PackageNameToLoad = InPackagePath.GetPackageFName();
12650 Если (InCustomName == PackageNameToLoad)
12652   Записывает в InCustomName значение NAME_None
12654 Вызывает SCOPED_CUSTOM_LOADTIMER(LoadAsyncPackageInternal)
12655 Вызывает ADD_CUSTOM_LOADTIMER_META(LoadAsyncPackageInternal, PackageName, *WriteToString<256>(PackageNameToLoad))
12657 Если (FCoreDelegates::GetOnAsyncLoadPackage().IsBound())
12659   Объявляет — const FName PackageName = InCustomName.IsNone() ? PackageNameToLoad : InCustomName;
12660   Вызывает FCoreDelegates::GetOnAsyncLoadPackage().Broadcast(PackageName.ToString())
12665 Объявляет — const int32 RequestId = IAsyncPackageLoader::GetNextRequestId();
12666 Вызывает TRACE_LOADTIME_BEGIN_REQUEST(RequestId)
12667 Вызывает AddPendingRequest(RequestId)
12669 Объявляет — FPackageReferencer PackageReferencer;
12670 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
12671   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
12672   Если (AccumulatedScopeData)
12674     Записывает в PackageReferencer.ReferencerPackageName значение AccumulatedScopeData->PackageName
12675     Записывает в PackageReferencer.ReferencerPackageOp значение AccumulatedScopeData->OpName
12678 Ветка препроцессора — #if WITH_EDITOR
12679   Записывает в PackageReferencer.CookLoadType значение FCookLoadScope::GetCurrentValue()
12681 Вызывает PackageRequestQueue.Enqueue(FPackageRequest::Create(RequestId, InPackageFlags, InLoadFlags, InPIEInstanceID, InPackagePriority, InInstancingContext, InPackagePath, InCustomName, MoveTemp(InCompletionDelegate), MoveTemp(InProgressDelegate), PackageReferencer))
12682 Операция — ++QueuedPackagesCounter
12683 Операция — ++PackagesWithRemainingWorkCounter
12685 Вызывает TRACE_COUNTER_SET(AsyncLoadingQueuedPackages, QueuedPackagesCounter)
12686 Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, PackagesWithRemainingWorkCounter)
12688 Вызывает AltZenaphore.NotifyOne()
12690 Возвращает RequestId
```

<a id="sym-1240560"></a>

## FAsyncLoadingThread2::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12693 · function

```
int32 FAsyncLoadingThread2::LoadPackage(const FPackagePath & InPackagePath,FLoadPackageAsyncOptionalParams InParams)
```

AST · строки 12693–12696

```
12695 Возвращает LoadPackageInternal(InPackagePath, InParams.CustomPackageName, MoveTemp(InParams.CompletionDelegate), InParams.ProgressDelegate, InParams.PackageFlags, InParams.PIEInstanceID, InParams.PackagePriority, InParams.InstancingContext, InParams.LoadFlags)
```

<a id="sym-1240561"></a>

## FAsyncLoadingThread2::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12698 · function

```
int32 FAsyncLoadingThread2::LoadPackage(const FPackagePath & InPackagePath,FName InCustomName,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InInstancingContext,uint32 InLoadFlags)
```

AST · строки 12698–12706

```
12701 Объявляет — TUniquePtr<FLoadPackageAsyncDelegate> CompletionDelegate = InCompletionDelegate.IsBound() ? MakeUnique<FLoadPackageAsyncDelegate>(MoveTemp(InCompletionDelegate)) : TUniquePtr<FLoadPackageAsyncDelegate>();
12705 Возвращает LoadPackageInternal(InPackagePath, InCustomName, MoveTemp(CompletionDelegate), nullptr, InPackageFlags, InPIEInstanceID, InPackagePriority, InInstancingContext, InLoadFlags)
```

<a id="sym-1240562"></a>

## FAsyncLoadingThread2::QueueUnresolvedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12708 · function

```
void FAsyncLoadingThread2::QueueUnresolvedPackage(FAsyncLoadingThreadState2 & ThreadState,EPackageStoreEntryStatus PackageStatus,FAsyncPackageDesc2 & PackageDesc,TUniquePtr<FLoadPackageAsyncDelegate> && PackageLoadedDelegate,TSharedPtr<FLoadPackageAsyncProgressDelegate> PackageProgressDelegate)
```

AST · строки 12708–12772

```
12710 Объявляет — const FName FailedPackageName = PackageDesc.UPackageName;
12712 Объявляет — static TSet<FName> SkippedPackages;
12713 Объявляет — bool bIsAlreadySkipped = false;
12715 Вызывает SkippedPackages.Add(FailedPackageName, &bIsAlreadySkipped)
12717 Объявляет — bool bIssueWarning = !bIsAlreadySkipped;
12718 Ветка препроцессора — #if WITH_EDITOR
12719   Обновляет bIssueWarning операцией &= с ((PackageDesc.LoadFlags & (LOAD_NoWarn | LOAD_Quiet)) == 0)
12721 Если (bIssueWarning)
12723   Объявляет — bool bIsScriptPackage = FPackageName::IsScriptPackage(WriteToString<FName::StringBufferSize>(FailedPackageName));
12724   Обновляет bIssueWarning операцией &= с !bIsScriptPackage
12727 Если (PackageStatus == EPackageStoreEntryStatus::NotInstalled)
12729   Вызывает UE_CLOGF(bIssueWarning, LogStreaming, Warning, "LoadPackage: SkipPackage: %ls (0x%ls) - The package to load, or one of its dependencies (see logs above), does not exist on disk or in the loader but may be installed on demand later.", *FailedPackageName.ToString(), *LexToString(PackageDesc.PackageIdToLoad))
12733 Иначе
12735   Вызывает UE_CLOGF(bIssueWarning, LogStreaming, Warning, "LoadPackage: SkipPackage: %ls (0x%ls) - The package to load does not exist on disk or in the loader", *FailedPackageName.ToString(), *LexToString(PackageDesc.PackageIdToLoad))
12740 Если (PackageProgressDelegate.IsValid())
12742   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PackageProgressCallback_Failed)
12744   Объявляет — FLoadPackageAsyncProgressParams Params { .PackageName = FailedPackageName, .LoadedPackage = nullptr, .ProgressType = EAsyncLoadingProgress::Failed };
12751   Вызывает PackageProgressDelegate->Invoke(Params)
12754 Если (PackageLoadedDelegate.IsValid())
12756   Объявляет — EAsyncLoadingResult::Type Result = EAsyncLoadingResult::FailedMissing;
12757   Если (PackageStatus == EPackageStoreEntryStatus::NotInstalled)
12759     Записывает в Result значение EAsyncLoadingResult::FailedNotInstalled
12762   Объявляет — FScopeLock _(&FailedPackageRequestsCritical);
12763   Вызывает FailedPackageRequests.Add( FCompletedPackageRequest::FromUnreslovedPackage(PackageDesc, Result, MoveTemp(PackageLoadedDelegate)))
12766 Иначе
12768   Вызывает RemovePendingRequests(ThreadState, { PackageDesc.RequestID })
12769   Операция — --PackagesWithRemainingWorkCounter
12770   Вызывает TRACE_COUNTER_SET(AsyncLoadingPackagesWithRemainingWork, PackagesWithRemainingWorkCounter)
```

<a id="sym-1240563"></a>

## FAsyncLoadingThread2::ProcessLoadingFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12774 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadingFromGameThread(FAsyncLoadingThreadState2 & ThreadState,bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

AST · строки 12774–12786

```
12776 Вызывает SCOPE_CYCLE_COUNTER(STAT_AsyncLoadingTime)
12777 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(AsyncLoading)
12780 Вызывает CSV_CUSTOM_STAT(FileIO, QueuedPackagesQueueDepth, GetNumQueuedPackages(), ECsvCustomStatOp::Set)
12781 Вызывает CSV_CUSTOM_STAT_MINIMAL(FileIO, ExistingQueuedPackagesQueueDepth, GetNumAsyncPackages(), ECsvCustomStatOp::Set)
12783 Объявляет — bool bDidSomething = false;
12784 Вызывает TickAsyncLoadingFromGameThread(ThreadState, bUseTimeLimit, bUseFullTimeLimit, TimeLimit, {}, bDidSomething)
12785 Возвращает IsAsyncLoadingPackages() ? EAsyncPackageState::TimeOut : EAsyncPackageState::Complete
```

<a id="sym-1240564"></a>

## FAsyncLoadingThread2::WarnAboutPotentialSyncLoadStall

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12788 · function

```
void FAsyncLoadingThread2::WarnAboutPotentialSyncLoadStall(FAsyncLoadingSyncLoadContext * SyncLoadContext)
```

AST · строки 12788–12803

```
12790 Цикл — for (int32 Index = 0; Index < SyncLoadContext->RequestIDs.Num(); ++Index)
12792   Объявляет — int32 RequestId = SyncLoadContext->RequestIDs[Index];
12793   Если (ContainsRequestID(RequestId))
12795     Объявляет — FAsyncPackage2* Package = SyncLoadContext->GetRequestedPackage(Index);
12796     Вызывает UE_LOGF(LogStreaming, Warning, "A flush request appear to be stuck waiting on package %ls at state %ls to reach state > %ls", *Package->Desc.UPackageName.ToString(), LexToString(Package->AsyncPackageLoadingState), LexToString(SyncLoadContext->GetRequestingPackage()->AsyncPackageLoadingState) )
```

<a id="sym-1240565"></a>

## FAsyncLoadingThread2::FlushLoadingFromParallelLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12805 · function

```
void FAsyncLoadingThread2::FlushLoadingFromParallelLoadingThread(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> RequestIDs)
```

AST с фрагментами · строки 12805–12832

```
12807 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushLoadingFromParallelLoadingThread)
12809 Если (RequestIDs.IsEmpty())
12811   Завершает вызов без значения
12814 Объявляет — FAsyncLoadingSyncLoadContext* SyncLoadContext = new FAsyncLoadingSyncLoadContext(RequestIDs, FAsyncPackage2::GetCurrentlyExecutingPackage(ThreadState));
12816 Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Pushing ALT Worker SyncLoadContext %" UINT64_FMT), SyncLoadContext->ContextId)
12817 Вызывает ThreadState.SyncLoadContextStack.Push(SyncLoadContext)
12819 Вызывает SyncLoadContext->AddRef()
12820 Вызывает AsyncLoadingThreadState->SyncLoadContextsCreatedOnOtherThreads.Enqueue(SyncLoadContext)
12821 Вызывает AltZenaphore.NotifyOne()
12823 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
12824 Вызывает SyncLoadContext->DoneEvent.Wait()
12825 Вызывает check(!ContainsAnyRequestID(SyncLoadContext->RequestIDs))
12827 Вызывает check(ThreadState.SyncLoadContextStack.Top() == SyncLoadContext)
12828 Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Popping ALT Worker SyncLoadContext %" UINT64_FMT), ThreadState.SyncLoadContextStack.Top()->ContextId)
12829 Вызывает ThreadState.SyncLoadContextStack.Pop()
12830 Вызывает SyncLoadContext->ReleaseRef()
12831 Вызывает AltZenaphore.NotifyOne()
```

<a id="sym-1240566"></a>

## FAsyncLoadingThread2::FlushLoadingFromLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12834 · function

```
void FAsyncLoadingThread2::FlushLoadingFromLoadingThread(FAsyncLoadingThreadState2 & ThreadState,TConstArrayView<int32> RequestIDs)
```

AST с фрагментами · строки 12834–12870

```
12836 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushLoadingFromLoadingThread)
12838 Если (RequestIDs.IsEmpty())
12840   Завершает вызов без значения
12843 Объявляет — FAsyncLoadingSyncLoadContext* SyncLoadContext = new FAsyncLoadingSyncLoadContext(RequestIDs, FAsyncPackage2::GetCurrentlyExecutingPackage(ThreadState));
12845 Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Pushing ALT SyncLoadContext %" UINT64_FMT), SyncLoadContext->ContextId)
12846 Вызывает AsyncLoadingThreadState->SyncLoadContextStack.Push(SyncLoadContext)
12849 Объявляет — static constexpr bool bAutoHandleSyncLoadContext = false;
12850 Вызывает UpdateSyncLoadContext(ThreadState, bAutoHandleSyncLoadContext)
12852 Объявляет — int64 DidNothingCount = 0;
12853 Цикл с условием — while (ContainsAnyRequestID(SyncLoadContext->RequestIDs))
12855   Объявляет — const bool bDidSomething = EventQueue.ExecuteSyncLoadEvents(ThreadState);
12856   Если (bDidSomething)
12858     Записывает в DidNothingCount значение 0
12860   Иначе
12860     Если (DidNothingCount++ == 100)
12862       Вызывает WarnAboutPotentialSyncLoadStall(SyncLoadContext)
12866 Вызывает check(AsyncLoadingThreadState->SyncLoadContextStack.Top() == SyncLoadContext)
12867 Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Popping ALT SyncLoadContext %" UINT64_FMT), AsyncLoadingThreadState->SyncLoadContextStack.Top()->ContextId)
12868 Вызывает AsyncLoadingThreadState->SyncLoadContextStack.Pop()
12869 Операция — delete SyncLoadContext
```

<a id="sym-1240567"></a>

## FAsyncLoadingThread2::FlushLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 12872 · function

```
void FAsyncLoadingThread2::FlushLoading(TConstArrayView<int32> RequestIDs)
```

AST с фрагментами · строки 12872–13141

```
12874 Если (IsAsyncLoadingPackages())
12876   Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
12877   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
12878   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
12879   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
12881   Объявляет — TGuardValue GuardVisibilityFilter(FUObjectThreadContext::Get().AsyncVisibilityFilter, EInternalObjectFlags::AsyncLoadingPhase1);
12883   Объявляет — const bool bIsFlushSupportedOnCurrentThread = IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread();
12885   Объявляет — ELoaderType LoaderType = GetLoaderType();
12887   Если (!bIsFlushSupportedOnCurrentThread)
12892     Ветка препроцессора — #if !UE_BUILD_SHIPPING
12893       Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId());
12894       Объявляет — const FString Heading = FString::Printf( TEXT("The current loader '%s' is unable to FlushAsyncLoading from the current thread '%s'. Flush will be ignored."), LexToString(LoaderType), *ThreadName );
12900       Вызывает FDebug::DumpStackTraceToLog(*Heading, ELogVerbosity::Error)
12902     Завершает вызов без значения
12906   Вызывает UE_CLOGF(SuspendRequestedCount.load(std::memory_order_relaxed) > 0, LogStreaming, Fatal, "Cannot Flush Async Loading while async loading is suspended")
12908   Если (RequestIDs.Num() != 0 && !ContainsAnyRequestID(RequestIDs))
12910     Завершает вызов без значения
12913   Объявляет — FAsyncLoadingThreadState2* ThreadState = FAsyncLoadingThreadState2::Get();
12914   Если (ThreadState && ThreadState->bIsAsyncLoadingThread)
12916     Вызывает FlushLoadingFromLoadingThread(*ThreadState, RequestIDs)
12917     Завершает вызов без значения
12920   Если (ThreadState && IsInParallelLoadingThread())
12922     Вызывает FlushLoadingFromParallelLoadingThread(*ThreadState, RequestIDs)
12923     Завершает вызов без значения
12926   Ветка препроцессора — #if WITH_EDITOR
12928     Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
12929     Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, GIsEditor || UE::GetIsEditorLoadingPackage());
12932   Объявляет — const bool bIsFullFlush = RequestIDs.IsEmpty();
12933   Если (bIsFullFlush)
12935     Вызывает FullFlushCount.fetch_add(1, std::memory_order_relaxed)
12938   Операция — ON_SCOPE_EXIT { if (bIsFullFlush) { FullFlushCount.fetch_sub(1, std::memory_order_relaxed); } }
12946   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_FlushAsyncLoadingGameThread, !bIsFullFlush)
12947   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_FlushAllAsyncLoadingGameThread, bIsFullFlush)
12950   Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
12951   Если (ThreadContext.SyncLoadUsingAsyncLoaderCount == 0)
12953     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCoreDelegates::OnAsyncLoadingFlush)
12954     Вызывает FCoreDelegates::OnAsyncLoadingFlush.Broadcast()
12957   Объявляет — double StartTime = FPlatformTime::Seconds();
12958   Объявляет — double LogFlushTime = StartTime;
12960   Объявляет — FAsyncPackage2* CurrentlyExecutingPackage = nullptr;
12961   Если (GameThreadState->CurrentlyExecutingEventNodeStack.Num() > 0)
12963     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HandleCurrentlyExecutingEventNode)
12965     Вызывает UE_CLOGF(RequestIDs.Num() == 0, LogStreaming, Fatal, "Flushing async loading while creating, serializing or postloading an object is not permitted")
12966     Записывает в CurrentlyExecutingPackage значение GameThreadState->CurrentlyExecutingEventNodeStack.Top()->GetPackage()
12967     Вызывает GameThreadState->PackagesOnStack.Push(CurrentlyExecutingPackage)
12969     Цикл с условием — while (FAsyncPackage2* WaitingPackage = CurrentlyExecutingPackage->AllDependenciesFullyLoadedState.PackagesWaitingForThisHead)
12971       Вызывает FAsyncPackage2::FAllDependenciesState::RemoveFromWaitList(&FAsyncPackage2::AllDependenciesFullyLoadedState, CurrentlyExecutingPackage, WaitingPackage)
12972       Вызывает WaitingPackage->ConditionalFinishLoading(*GameThreadState)
12976   Объявляет — FAsyncLoadingSyncLoadContext* SyncLoadContext = nullptr;
12977   Если (RequestIDs.Num() != 0 && GOnlyProcessRequiredPackagesWhenSyncLoading)
12979     Записывает в SyncLoadContext значение new FAsyncLoadingSyncLoadContext(RequestIDs, CurrentlyExecutingPackage)
12981     Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Pushing GT SyncLoadContext %" UINT64_FMT), SyncLoadContext->ContextId)
12983     Вызывает GameThreadState->SyncLoadContextStack.Push(SyncLoadContext)
12984     Если (AsyncLoadingThreadState)
12986       Вызывает SyncLoadContext->AddRef()
12987       Вызывает AsyncLoadingThreadState->SyncLoadContextsCreatedOnOtherThreads.Enqueue(SyncLoadContext)
12988       Вызывает AltZenaphore.NotifyOne()
12994   Объявляет — double LastActivity = 0.0;
12995   Объявляет — int32 IdleLoopCount = 0;
12996   Цикл с условием — while (IsAsyncLoadingPackages())
12998     Объявляет — bool bDidSomething = false;
12999     Объявляет — EAsyncPackageState::Type Result = TickAsyncLoadingFromGameThread(*GameThreadState, false, false, 0.0, RequestIDs, bDidSomething);
13000     Если (RequestIDs.Num() != 0 && !ContainsAnyRequestID(RequestIDs))
13002       Выходит из ближайшего цикла или switch — break;
13005     Если (!bDidSomething)
13009       Если (RequestIDs.Num() == 0 && !ContainsAnyPendingRequests())
13011         Выходит из ближайшего цикла или switch — break;
13014       Если (LastActivity == 0.0)
13016         Записывает в LastActivity значение FPlatformTime::Seconds()
13019         Записывает в IdleLoopCount значение 0
13022         Если (AsyncLoadingThreadState)
13024           Вызывает AsyncLoadingThreadState->ResetActivity()
13027       Иначе
13027         Если (GStallDetectorTimeout != 0.0f && PendingIoRequestsCounter.load() == 0 && FPlatformTime::Seconds() - LastActivity > GStallDetectorTimeout && ++IdleLoopCount > GStallDetectorIdleLoops)
13029           Ветка препроцессора — #if ALT2_DUMP_STATE_ON_HANG
13031             Если (GameThreadState->CurrentlyExecutingEventNodeStack.Num() > 0)
13033               Вызывает UE_LOGF(LogStreaming, Warning, "============ Currently executing nodes on stack =============")
13035               Объявляет — int32 Index = 0;
13036               Перебор — for (FEventLoadNode2* Node : GameThreadState->CurrentlyExecutingEventNodeStack)
13038                 Вызывает UE_LOGF(LogStreaming, Warning, "#%d: Package %ls executing node %ls", Index++, *Node->GetPackage()->Desc.UPackageName.ToString(), Node->GetSpec()->Name)
13041               Вызывает UE_LOGF(LogStreaming, Warning, "============")
13044             Если (SyncLoadContext)
13046               Перебор — for (FAsyncPackage2* Package : SyncLoadContext->GetRequestedPackages())
13048                 Если (Package)
13050                   Вызывает Package->DumpState()
13054             Иначе
13057               Вызывает std::as_const(AsyncPackageLookup).ForEach( [](auto& Pair) { if (FAsyncPackage2* Package = Pair.Value) { Package->DumpState(); } } )
13069           Вызывает UE_LOGF(LogStreaming, Fatal, "Loading is stuck, flush will never finish")
13072     Иначе
13074       Записывает в LastActivity значение 0.0
13077     Если (IsMultithreaded())
13081       Вызывает FThreadHeartBeat::Get().HeartBeat()
13084       Если (!bDidSomething)
13086         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MainThreadWaitingOnAsyncLoadingThread)
13088         Вызывает MainThreadWakeEvent.WaitFor(UE::FMonotonicTimeSpan::FromMilliseconds(16))
13091         Вызывает MainThreadWakeEvent.Reset()
13094         Если (AsyncLoadingThreadState && AsyncLoadingThreadState->IsActive())
13096           Записывает в LastActivity значение 0.0
13101       Если (IsRunningCookOnTheFly() && FPlatformTime::Seconds() - LogFlushTime > 1.0)
13103         Вызывает GLog->FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions::Async)
13104         Записывает в LogFlushTime значение FPlatformTime::Seconds()
13107     Иначе
13107       Если (!bDidSomething)
13111         Вызывает FPlatformProcess::YieldThread()
13115     Вызывает LLM_PUSH_STATS_FOR_ASSET_TAGS()
13119   Если (SyncLoadContext)
13121     Вызывает check(GameThreadState->SyncLoadContextStack.Top() == SyncLoadContext)
13123     Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Popping GT SyncLoadContext %" UINT64_FMT), SyncLoadContext->ContextId)
13125     Вызывает SyncLoadContext->ReleaseRef()
13126     Вызывает GameThreadState->SyncLoadContextStack.Pop()
13127     Вызывает AltZenaphore.NotifyOne()
13130   Если (CurrentlyExecutingPackage)
13132     Вызывает check(GameThreadState->PackagesOnStack.Top() == CurrentlyExecutingPackage)
13133     Вызывает GameThreadState->PackagesOnStack.Pop()
13136   Вызывает ConditionalProcessCallbacks()
13139   Вызывает check(RequestIDs.Num() != 0 || !IsAsyncLoadingPackages() || !ContainsAnyPendingRequests())
```

<a id="sym-1240568"></a>

## FAsyncLoadingThread2::FlushLoading::__anonf11948723d02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13059 · function

```
FAsyncLoadingThread2::FlushLoading::__anonf11948723d02(auto& Pair)
```

Лямбда AST · строки 13059–13064

```
13058 Захват лямбды — []
13060 Если (FAsyncPackage2* Package = Pair.Value)
13062   Вызывает Package->DumpState()
```

<a id="sym-1240569"></a>

## FAsyncLoadingThread2::ProcessLoadingUntilCompleteFromGameThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13143 · function

```
EAsyncPackageState::Type FAsyncLoadingThread2::ProcessLoadingUntilCompleteFromGameThread(FAsyncLoadingThreadState2 & ThreadState,TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

AST · строки 13143–13192

```
13145 Если (!IsAsyncLoadingPackages())
13147   Возвращает EAsyncPackageState::Complete
13150 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessLoadingUntilComplete)
13151 Вызывает SCOPE_CYCLE_COUNTER(STAT_FAsyncPackage_FlushAsyncLoadingGameThread)
13154 Вызывает UE_CLOGF(SuspendRequestedCount.load(std::memory_order_relaxed) > 0, LogStreaming, Fatal, "Cannot Flush Async Loading while async loading is suspended")
13156 Объявляет — bool bUseTimeLimit = TimeLimit > 0.0f;
13157 Объявляет — double TimeLoadingPackage = 0.0f;
13160 Объявляет — uint64 NoSyncLoadContextId = 0;
13161 Объявляет — uint64& SyncLoadContextId = ThreadState.SyncLoadContextStack.IsEmpty() ? NoSyncLoadContextId : ThreadState.SyncLoadContextStack.Top()->ContextId;
13162 Объявляет — TGuardValue<uint64> GuardSyncLoadContextId(SyncLoadContextId, 0);
13164 Объявляет — bool bLoadingComplete = !IsAsyncLoadingPackages() || CompletionPredicate();
13165 Цикл с условием — while (!bLoadingComplete && (!bUseTimeLimit || TimeLimit > 0.0f))
13167   Объявляет — double TickStartTime = FPlatformTime::Seconds();
13168   Если (ProcessLoadingFromGameThread(ThreadState, bUseTimeLimit, bUseTimeLimit, TimeLimit) == EAsyncPackageState::Complete)
13170     Возвращает EAsyncPackageState::Complete
13173   Если (IsMultithreaded())
13177     Если (TimeLoadingPackage < FThreadHeartBeat::Get().GetHangDuration())
13179       Вызывает FThreadHeartBeat::Get().HeartBeat()
13181     Вызывает FPlatformProcess::SleepNoStats(0.0001f)
13184   Объявляет — double TimeDelta = (FPlatformTime::Seconds() - TickStartTime);
13185   Обновляет TimeLimit операцией -= с TimeDelta
13186   Обновляет TimeLoadingPackage операцией += с TimeDelta
13188   Записывает в bLoadingComplete значение !IsAsyncLoadingPackages() || CompletionPredicate()
13191 Возвращает bLoadingComplete ? EAsyncPackageState::Complete : EAsyncPackageState::TimeOut
```

<a id="sym-1240570"></a>

## FGlobalImportStore::FlushDeferredCleanupPackagesQueue

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13194 · function

```
void FGlobalImportStore::FlushDeferredCleanupPackagesQueue()
```

Передаёт управление AsyncLoadingThread.ProcessDeferredCleanupPackagesQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13194–13197

```
13196 Вызывает AsyncLoadingThread.ProcessDeferredCleanupPackagesQueue()
```

<a id="sym-1240571"></a>

## FAsyncLoadingThread2::FLoaderStats::Clear

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13199 · function

```
void FAsyncLoadingThread2::FLoaderStats::Clear()
```

Границы Ctags · строки 13199–13204

```
13201 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13202   Вызывает PartialFlushes.Empty()
```

<a id="sym-1240572"></a>

## FAsyncLoadingThread2::FLoaderStats::DumpToLog

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13206 · function

```
void FAsyncLoadingThread2::FLoaderStats::DumpToLog()
```

Границы Ctags · строки 13206–13227

```
13209 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13210   Если ((LogMode != ELogMode::Dump) && (LogMode != ELogMode::DumpWithCallstack))
13212     Завершает вызов без значения
13215   Вызывает UE_LOGF(LogStreaming, Display, "============ Loader Stats ============")
13217   Вызывает UE_LOGF(LogStreaming, Display, "Unique Partial Flushes: %d", PartialFlushes.Num())
13218   Объявляет — TStringBuilder<1024> Builder;
13219   Перебор — for (const FPartialFlushInfo& PartialFlush : PartialFlushes)
13221     Вызывает Log(Builder, PartialFlush)
13224   Вызывает UE_LOGF(LogStreaming, Display, "============ Loader Stats End ============")
```

<a id="sym-1240573"></a>

## FAsyncLoadingThread2::FLoaderStats::RecordPartialFlush

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13229 · function

```
void FAsyncLoadingThread2::FLoaderStats::RecordPartialFlush(const FAsyncPackage2 * RequestedPackage,const FAsyncPackage2 * RequestingPackage)
```

Границы Ctags · строки 13229–13269

```
13231 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13232   Объявляет — FPartialFlushInfo PartialFlush { .RequestedPackage = RequestedPackage->Desc.UPackageName, .RequestingPackage = RequestingPackage->Desc.UPackageName, .RequestedPackageState = RequestedPackage->AsyncPackageLoadingState, .RequestingPackageState = RequestingPackage->AsyncPackageLoadingState, };
13240   Если (LogMode == ELogMode::DumpWithCallstack)
13242     Объявляет — TArray<uint64> Callstack;
13243     Вызывает Callstack.SetNumUninitialized(FPartialFlushInfo::MaxCallstackDepth)
13245     Объявляет — const int32 NumStackFramesToIgnore = 3;
13246     Объявляет — uint32 NumFrames = FPlatformStackWalk::CaptureStackBackTrace(Callstack.GetData(), Callstack.Num());
13247     Вызывает Callstack.SetNum(NumFrames)
13249     Объявляет — int32& ExistingIndex = UniqueCallstackMap.FindOrAdd(Callstack, -1);
13250     Если (ExistingIndex == -1)
13252       Записывает в ExistingIndex значение UniqueCallstacks.Num()
13253       Объявляет — FUniqueCallstack& UniqueCallstack = UniqueCallstacks.Emplace_GetRef();
13254       Записывает в UniqueCallstack.Callstack значение MoveTemp(Callstack)
13256     Записывает в PartialFlush.UniqueCallstackIndex значение ExistingIndex
13259   Если (LogMode == ELogMode::Inline)
13261     Объявляет — TStringBuilder<1024> Builder;
13262     Вызывает Log(Builder, PartialFlush)
13264   Иначе
13266     Вызывает PartialFlushes.Add(MoveTemp(PartialFlush))
```

<a id="sym-1240574"></a>

## FAsyncLoadingThread2::FLoaderStats::Log

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13271 · function

```
void FAsyncLoadingThread2::FLoaderStats::Log(FStringBuilderBase & Builder,const FPartialFlushInfo & PartialFlush)
```

Границы Ctags · строки 13271–13311

```
13273 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13274   Объявляет — FUniqueCallstack* Callstack = PartialFlush.UniqueCallstackIndex < 0 ? nullptr : &UniqueCallstacks[PartialFlush.UniqueCallstackIndex];
13280   Вызывает Builder.Reset()
13281   Вызывает Builder.Appendf( TEXT("Partially loaded package %s (state: %s) to avoid deadlock when it was recursively flushed by package %s (state: %s). UniqueCallstack(%d)%s"), *PartialFlush.RequestedPackage.ToString(), LexToString(PartialFlush.RequestedPackageState), *PartialFlush.RequestingPackage.ToString(), LexToString(PartialFlush.RequestingPackageState), PartialFlush.UniqueCallstackIndex, (!Callstack || Callstack->bHasLogged) ? TEXT(".") : TEXT(" - first occurrence - Callstack:\n") )
13291   Если (Callstack && !Callstack->bHasLogged)
13293     Записывает в Callstack->bHasLogged значение true
13294     Объявляет — FString HumanReadableString;
13295     Перебор — for (const uint64 ProgramCounter : Callstack->Callstack)
13297       Объявляет — FProgramCounterSymbolInfoEx SymbolInfo;
13298       Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfoEx(ProgramCounter, SymbolInfo)
13299       Вызывает FPlatformStackWalk::SymbolInfoToHumanReadableStringEx(SymbolInfo, HumanReadableString)
13301       Вызывает Builder.Append(TEXT("\t"))
13302       Вызывает Builder.Append(HumanReadableString)
13303       Вызывает Builder.Append(TEXT("\n"))
13305       Вызывает HumanReadableString.Reset()
13309   Вызывает UE_LOGF(LogStreaming, Display, "%ls", Builder.ToString())
```

<a id="sym-1240575"></a>

## FAsyncPackage2::DumpState

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13315 · function

```
void FAsyncPackage2::DumpState()
```

AST · строки 13315–13325

```
13317 Вызывает UE_LOGF(LogStreaming, Warning, "============ Dumping State of Package %ls ============", *Desc.UPackageName.ToString())
13319 Объявляет — TSet<FAsyncPackage2*> Set;
13320 Вызывает DumpStateImpl(Set)
13322 Вызывает UE_LOGF(LogStreaming, Warning, "============")
13324 Вызывает AsyncLoadingThread.LoaderStats.DumpToLog()
```

<a id="sym-1240576"></a>

## FAsyncPackage2::DumpStateImpl

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13327 · function

```
void FAsyncPackage2::DumpStateImpl(TSet<FAsyncPackage2 * > & Set,int32 Indent,TMultiMap<FEventLoadNode2 *,FEventLoadNode2 * > * MappedNodes)
```

AST · строки 13327–13495

```
13329 Вызывает Set.Add(this)
13331 Объявляет — auto GetPackageType = [](FAsyncPackage2* Package) { return LexToString(Package->Desc.Loader); };
13336 Объявляет — auto FormatPackage = [&GetPackageType](FAsyncPackage2* Package) { return FString::Printf(TEXT("%s package %s state %s"), GetPackageType(Package), *Package->Desc.UPackageName.ToString(), LexToString(Package->AsyncPackageLoadingState)); };
13341 Вызывает UE_LOGF(LogStreaming, Warning, "%ls%ls:", FCString::Spc(Indent), *FormatPackage(this))
13343 Объявляет — auto VisitNodes = [](FEventLoadNode2& Node, TFunction<void(FEventLoadNode2*)> Visitor) { if (Node.DependenciesCount == 1) { Visitor(Node.SingleDependent); } else if (Node.DependenciesCount != 0) { FEventLoadNode2** Current = Node.MultipleDependents; FEventLoadNode2** End = Node.MultipleDependents + Node.DependenciesCount; for (; Current < End; ++Current) { Visitor(*Current); } } };
13360 Объявляет — auto DumpNode = [&FormatPackage, &VisitNodes](TMultiMap<FEventLoadNode2*, FEventLoadNode2*>& MappedNodes, const TCHAR* Header, FEventLoadNode2& Node, int32 Indent) { bool bIsEmpty = Node.Spec->EventQueue->IsEmptyForDebug(); if (Node.DependenciesCount == 0 && Node.BarrierCount == 0 && bIsEmpty) { return false; } if (Header) { UE_LOGF(LogStreaming, Warning, "%ls %ls", FCString::Spc(Indent), Header); } Indent++; UE_LOGF(LogStreaming, Warning, "%ls Node %ls (BarrierCount %d, EventQueue: %ls)", FCString::Spc(Indent), Node.GetSpec()->Name, Node.BarrierCount.load(), bIsEmpty ? TEXT("Empty") : TEXT("NonEmpty")); TArray<FEventLoadNode2*> WaitingOn; MappedNodes.MultiFind(&Node, WaitingOn); for (FEventLoadNode2* WaitingNode : WaitingOn) { UE_LOGF(LogStreaming, Warning, "%ls Waiting on node %ls from %ls", FCString::Spc(Indent + 1), WaitingNode->GetSpec()->Name, *FormatPackage(WaitingNode->GetPackage())); } VisitNodes(Node, [Indent, &FormatPackage](FEventLoadNode2* Node) { UE_LOGF(LogStreaming, Warning, "%ls Will trigger node %ls for %ls", FCString::Spc(Indent + 1), Node->GetSpec()->Name, *FormatPackage(Node->GetPackage())); } ); return true; };
13395 Объявляет — TMultiMap<FEventLoadNode2*, FEventLoadNode2*> LocalMappedNode;
13396 Если (MappedNodes == nullptr)
13398   Записывает в MappedNodes значение &LocalMappedNode
13401   Вызывает std::as_const(AsyncLoadingThread).AsyncPackageLookup.ForEach( [&](auto& Pair) { if (FAsyncPackage2* Package = Pair.Value) { for (uint8 PhaseIndex = 0; PhaseIndex < Package_NumPhases; ++PhaseIndex) { FEventLoadNode2& Node = Package->GetPackageNode((EEventLoadNode2)PhaseIndex); VisitNodes(Node, [&](FEventLoadNode2* Dependent) { LocalMappedNode.AddUnique(Dependent, &Node); }); } } } )
13418 Вызывает std::as_const(AsyncLoadingThread).AsyncPackageLookup.ForEach( [&](auto& Pair) { if (FAsyncPackage2* Package = Pair.Value) { if (Package->HeaderData.ImportedPackageIds.Contains(this->Desc.UPackageId)) { UE_LOGF(LogStreaming, Warning, " %ls referenced by package %ls", FCString::Spc(Indent), *FormatPackage(Package)); } } } )
13432 Цикл — for (uint8 PhaseIndex = 0; PhaseIndex < Package_NumPhases; ++PhaseIndex)
13434   Объявляет — EEventLoadNode2 EventNode = (EEventLoadNode2)PhaseIndex;
13435   Вызывает DumpNode(*MappedNodes, nullptr, GetPackageNode(EventNode), Indent + 1)
13438 Перебор — for (FAsyncPackage2* Import : Data.ImportedAsyncPackages)
13440   Если (Import && Import->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredDelete)
13442     Вызывает UE_LOGF(LogStreaming, Warning, " %ls imports %ls package %ls state %ls", FCString::Spc(Indent), GetPackageType(Import), *Import->Desc.UPackageName.ToString(), LexToString(Import->AsyncPackageLoadingState))
13446 Перебор — for (FAsyncPackage2* Import : AdditionalImportedAsyncPackages)
13448   Если (Import->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredDelete)
13450     Вызывает UE_LOGF(LogStreaming, Warning, " %ls dynamically imports %ls package %ls state %ls", FCString::Spc(Indent), GetPackageType(Import), *Import->Desc.UPackageName.ToString(), LexToString(Import->AsyncPackageLoadingState))
13454 Если (AllDependenciesSetupState.WaitingForPackage)
13456   Вызывает UE_LOGF(LogStreaming, Warning, " %ls AllDependenciesSetupState is waiting on %ls", FCString::Spc(Indent), *FormatPackage(AllDependenciesSetupState.WaitingForPackage))
13458 Если (AllDependenciesImportState.WaitingForPackage)
13460   Вызывает UE_LOGF(LogStreaming, Warning, " %ls AllDependenciesImportState is waiting on %ls", FCString::Spc(Indent), *FormatPackage(AllDependenciesImportState.WaitingForPackage))
13462 Если (AllDependenciesPostLoadReadyState.WaitingForPackage)
13464   Вызывает UE_LOGF(LogStreaming, Warning, " %ls AllDependenciesPostLoadReadyState is waiting on %ls", FCString::Spc(Indent), *FormatPackage(AllDependenciesPostLoadReadyState.WaitingForPackage))
13467 Если (AllDependenciesFullyLoadedState.WaitingForPackage)
13469   Вызывает UE_LOGF(LogStreaming, Warning, " %ls AllDependenciesFullyLoadedState is waiting on %ls", FCString::Spc(Indent), *FormatPackage(AllDependenciesFullyLoadedState.WaitingForPackage))
13472 Перебор — for (FAsyncPackage2* Import : Data.ImportedAsyncPackages)
13474   Если (Import && Import->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredDelete)
13476     Если (!Set.Contains(Import))
13478       Вызывает UE_LOGF(LogStreaming, Warning, "")
13479       Вызывает Import->DumpStateImpl(Set, 0, MappedNodes)
13484 Перебор — for (FAsyncPackage2* Import : AdditionalImportedAsyncPackages)
13486   Если (Import && Import->AsyncPackageLoadingState < EAsyncPackageLoadingState2::DeferredDelete)
13488     Если (!Set.Contains(Import))
13490       Вызывает UE_LOGF(LogStreaming, Warning, "")
13491       Вызывает Import->DumpStateImpl(Set, 0, MappedNodes)
```

<a id="sym-1240577"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948723e02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13332 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948723e02(FAsyncPackage2* Package)
```

Лямбда AST · строки 13332–13334

```
13331 Захват лямбды — []
13333 Возвращает LexToString(Package->Desc.Loader)
```

<a id="sym-1240578"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948723f02

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13337 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948723f02(FAsyncPackage2* Package)
```

Лямбда AST · строки 13337–13339

```
13336 Захват лямбды — [&GetPackageType]
13338 Возвращает FString::Printf(TEXT("%s package %s state %s"), GetPackageType(Package), *Package->Desc.UPackageName.ToString(), LexToString(Package->AsyncPackageLoadingState))
```

<a id="sym-1240579"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724002

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13344 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724002(FEventLoadNode2& Node, TFunction<void(FEventLoadNode2*)> Visitor)
```

Лямбда AST · строки 13344–13358

```
13343 Захват лямбды — []
13345 Если (Node.DependenciesCount == 1)
13347   Вызывает Visitor(Node.SingleDependent)
13349 Иначе
13349   Если (Node.DependenciesCount != 0)
13351     Объявляет — FEventLoadNode2** Current = Node.MultipleDependents;
13352     Объявляет — FEventLoadNode2** End = Node.MultipleDependents + Node.DependenciesCount;
13353     Цикл — for (; Current < End; ++Current)
13355       Вызывает Visitor(*Current)
```

<a id="sym-1240580"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13361 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724102(TMultiMap<FEventLoadNode2*, FEventLoadNode2*>& MappedNodes, const TCHAR* Header, FEventLoadNode2& Node, int32 Indent)
```

Лямбда AST · строки 13361–13393

```
13360 Захват лямбды — [&FormatPackage, &VisitNodes]
13362 Объявляет — bool bIsEmpty = Node.Spec->EventQueue->IsEmptyForDebug();
13364 Если (Node.DependenciesCount == 0 && Node.BarrierCount == 0 && bIsEmpty)
13366   Возвращает false
13369 Если (Header)
13371   Вызывает UE_LOGF(LogStreaming, Warning, "%ls %ls", FCString::Spc(Indent), Header)
13373 Операция — Indent++
13375 Вызывает UE_LOGF(LogStreaming, Warning, "%ls Node %ls (BarrierCount %d, EventQueue: %ls)", FCString::Spc(Indent), Node.GetSpec()->Name, Node.BarrierCount.load(), bIsEmpty ? TEXT("Empty") : TEXT("NonEmpty"))
13377 Объявляет — TArray<FEventLoadNode2*> WaitingOn;
13378 Вызывает MappedNodes.MultiFind(&Node, WaitingOn)
13380 Перебор — for (FEventLoadNode2* WaitingNode : WaitingOn)
13382   Вызывает UE_LOGF(LogStreaming, Warning, "%ls Waiting on node %ls from %ls", FCString::Spc(Indent + 1), WaitingNode->GetSpec()->Name, *FormatPackage(WaitingNode->GetPackage()))
13385 Вызывает VisitNodes(Node, [Indent, &FormatPackage](FEventLoadNode2* Node) { UE_LOGF(LogStreaming, Warning, "%ls Will trigger node %ls for %ls", FCString::Spc(Indent + 1), Node->GetSpec()->Name, *FormatPackage(Node->GetPackage())); } )
13392 Возвращает true
```

<a id="sym-1240581"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724102::__anonf11948724202

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13387 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724102::__anonf11948724202(FEventLoadNode2* Node)
```

Лямбда AST · строки 13387–13389

```
13386 Захват лямбды — [Indent, &FormatPackage]
13388 Вызывает UE_LOGF(LogStreaming, Warning, "%ls Will trigger node %ls for %ls", FCString::Spc(Indent + 1), Node->GetSpec()->Name, *FormatPackage(Node->GetPackage()))
```

<a id="sym-1240582"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724302

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13403 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724302(auto& Pair)
```

Лямбда AST · строки 13403–13412

```
13402 Захват лямбды — [&]
13404 Если (FAsyncPackage2* Package = Pair.Value)
13406   Цикл — for (uint8 PhaseIndex = 0; PhaseIndex < Package_NumPhases; ++PhaseIndex)
13408     Объявляет — FEventLoadNode2& Node = Package->GetPackageNode((EEventLoadNode2)PhaseIndex);
13409     Вызывает VisitNodes(Node, [&](FEventLoadNode2* Dependent) { LocalMappedNode.AddUnique(Dependent, &Node); })
```

<a id="sym-1240583"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724302::__anonf11948724402

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13409 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724302::__anonf11948724402(FEventLoadNode2* Dependent)
```

Лямбда AST · строки 13409–13409

```
13409 Захват лямбды — [&]
13409 Вызывает LocalMappedNode.AddUnique(Dependent, &Node)
```

<a id="sym-1240584"></a>

## FAsyncPackage2::DumpStateImpl::__anonf11948724502

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13420 · function

```
FAsyncPackage2::DumpStateImpl::__anonf11948724502(auto& Pair)
```

Лямбда AST · строки 13420–13428

```
13419 Захват лямбды — [&]
13421 Если (FAsyncPackage2* Package = Pair.Value)
13423   Если (Package->HeaderData.ImportedPackageIds.Contains(this->Desc.UPackageId))
13425     Вызывает UE_LOGF(LogStreaming, Warning, " %ls referenced by package %ls", FCString::Spc(Indent), *FormatPackage(Package))
```

<a id="sym-1240585"></a>

## MakeAsyncPackageLoader2

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13499 · function

```
IAsyncPackageLoader * MakeAsyncPackageLoader2(FIoDispatcher & InIoDispatcher)
```

AST · строки 13499–13502

```
13501 Возвращает new FAsyncLoadingThread2(InIoDispatcher)
```

<a id="sym-1240586"></a>

## FPublicExportMapBasicTest::RunTest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13508 · function

```
bool FPublicExportMapBasicTest::RunTest(const FString & Parameters)
```

AST · строки 13508–13553

```
13510 Операция — typedef FLoadedPackageRef::FPublicExportMap FPublicExportMap;
13512 Объявляет — FPublicExportMap Map;
13513 Объявляет — int32 HashIndex = INDEX_NONE;
13514 Вызывает TestEqual(TEXT("Empty map has no count"), Map.Num(), 0)
13515 Вызывает TestEqual(TEXT("Empty map has no keys"), Map.GetKeys().Num(), 0)
13516 Вызывает TestEqual(TEXT("Empty map has no values"), Map.GetValues().Num(), 0)
13518 Вызывает Map.Store(1, 2)
13519 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(1, &HashIndex), 2)
13520 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13521 Вызывает TestEqual(TEXT("Store increased size"), Map.Num(), 1)
13524 Вызывает Map.Store(2, 3)
13525 Записывает в HashIndex значение INDEX_NONE
13526 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(2, &HashIndex), 3)
13527 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13528 Вызывает TestEqual(TEXT("Store increased size"), Map.Num(), 2)
13530 Записывает в HashIndex значение INDEX_NONE
13531 Вызывает TestEqual(TEXT("Find removed key fails"), Map.Find(3, &HashIndex), FPublicExportMap::InvalidValue)
13532 Вызывает Map.Store(3,4,HashIndex)
13533 Объявляет — int32 NewHashIndex = INDEX_NONE;
13534 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(3, &NewHashIndex), 4)
13535 Вызывает TestEqual(TEXT("Same hash index"), NewHashIndex, HashIndex)
13536 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), NewHashIndex, 0, Map.GetValues().Num())
13537 Вызывает TestEqual(TEXT("Store increased size"), Map.Num(), 3)
13538 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(3), true)
13539 Вызывает TestEqual(TEXT("Removed decreased count"), Map.Num(), 2)
13541 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(1), true)
13542 Вызывает TestEqual(TEXT("Removed decreased count"), Map.Num(), 1)
13543 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(1), false)
13544 Вызывает TestEqual(TEXT("Failed remove does not change count"), Map.Num(), 1)
13545 Вызывает TestEqual(TEXT("Find removed key fails"), Map.Find(1), FPublicExportMap::InvalidValue)
13547 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(2), true)
13548 Вызывает TestEqual(TEXT("Removed decreased count"), Map.Num(), 0)
13549 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(2), false)
13550 Вызывает TestEqual(TEXT("Failed remove does not change count"), Map.Num(), 0)
13551 Вызывает TestEqual(TEXT("Find removed key fails"), Map.Find(2), FPublicExportMap::InvalidValue)
13552 Возвращает true
```

<a id="sym-1240587"></a>

## FPublicExportMapIterationTest::RunTest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13556 · function

```
bool FPublicExportMapIterationTest::RunTest(const FString & Parameters)
```

AST · строки 13556–13601

```
13558 Операция — typedef FLoadedPackageRef::FPublicExportMap FPublicExportMap;
13560 Объявляет — FPublicExportMap Map;
13561 Объявляет — int32 HashIndex = INDEX_NONE;
13562 Объявляет — TArray<uint64> Keys = { 1, 2, 3, 4, 5, 6, 7, 8 };
13563 Объявляет — TArray<int32> Values = { 1, 2, 3, 4, 5, 6, 7, 8 };
13564 Вызывает check(Keys.Num() == Values.Num())
13566 Вызывает TestEqual(TEXT("Empty map has no elements"), Map.Num(), 0)
13567 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
13569   Вызывает Map.Store(Keys[i], Values[i])
13572 Объявляет — TSet<uint64> FoundKeys;
13573 Перебор — for (uint64 Key : Map.GetKeys())
13575   Вызывает FoundKeys.Add(Key)
13577 Объявляет — TSet<int32> FoundValues;
13578 Перебор — for (int32 Value : Map.GetValues())
13580   Вызывает FoundValues.Add(Value)
13583 Вызывает TestEqual(TEXT("Stored keys matches expected count"), Map.GetKeys().Num(), FoundKeys.Num())
13584 Перебор — for (uint64 Key : Keys)
13586   Вызывает TestTrue(TEXT("All stored keys can be found"), FoundKeys.Contains(Key))
13589 Вызывает TestEqual(TEXT("Stored values matches expected count"), Map.GetValues().Num(), FoundValues.Num())
13590 Перебор — for (uint64 Key : Keys)
13592   Вызывает TestTrue(TEXT("All stored values can be found"), FoundKeys.Contains(Key))
13595 Перебор — for (uint64 Key : Keys)
13597   Вызывает TestEqual(TEXT("Lookup works"), Map.Find(Key, &HashIndex), Values[(int32)(Key - 1)])
13598   Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13600 Возвращает true
```

<a id="sym-1240588"></a>

## FPublicExportMapPreInsertPublicExportsTest::RunTest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 13604 · function

```
bool FPublicExportMapPreInsertPublicExportsTest::RunTest(const FString & Parameters)
```

AST · строки 13604–13974

```
13606 Операция — typedef FLoadedPackageRef::FPublicExportMap FPublicExportMap;
13610 Объявляет — FPublicExportMap Map;
13611 Объявляет — int32 HashIndex = INDEX_NONE;
13612 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 }, {.PublicExportHash = 2 }, {.PublicExportHash = 3 }, {.PublicExportHash = 4 } };
13613 Объявляет — int32 OriginaMapCount = Map.Num();
13615 Вызывает TestEqual(TEXT("Empty map has no count"), OriginaMapCount, 0)
13616 Вызывает TestEqual(TEXT("Empty map has no keys"), Map.GetKeys().Num(), OriginaMapCount)
13617 Вызывает TestEqual(TEXT("Empty map has no values"), Map.GetValues().Num(), OriginaMapCount)
13618 Вызывает Map.PreInsertPublicExports({ Exports })
13619 Вызывает TestEqual(TEXT("Empty map has no count"), Map.Num(), OriginaMapCount)
13620 Вызывает TestEqual(TEXT("PreInsert has populated our keys"), Map.GetKeys().Num(), Exports.Num())
13621 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num())
13623 Перебор — for (uint64 Key : Map.GetKeys())
13625   Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13627 Вызывает TestEqual(TEXT("PreInsertPublicExports does not store new values"), Map.Num(), 0)
13630 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13631 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13632 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13633 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13634 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 1)
13637 Вызывает TestEqual(TEXT("Find missing key"), Map.Find(111), FPublicExportMap::InvalidValue)
13638 Вызывает Map.Store(111, 111)
13639 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(111, &HashIndex), 111)
13640 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13641 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 2)
13643 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(111), true)
13644 Вызывает TestEqual(TEXT("Remove decreased count"), Map.Num(), OriginaMapCount + 1)
13645 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(111), false)
13646 Вызывает TestEqual(TEXT("Failed remove did not increase count"), Map.Num(), OriginaMapCount + 1)
13647 Вызывает TestEqual(TEXT("Find removed key returns no value set"), Map.Find(111), FPublicExportMap::InvalidValue)
13652 Объявляет — FPublicExportMap Map;
13653 Объявляет — int32 HashIndex = INDEX_NONE;
13654 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 } };
13655 Объявляет — int32 OriginaMapCount = Map.Num();
13657 Вызывает TestEqual(TEXT("Empty map has no count"), OriginaMapCount, 0)
13658 Вызывает TestEqual(TEXT("Empty map has no keys"), Map.GetKeys().Num(), OriginaMapCount)
13659 Вызывает TestEqual(TEXT("Empty map has no values"), Map.GetValues().Num(), OriginaMapCount)
13660 Вызывает Map.PreInsertPublicExports({ Exports })
13661 Вызывает TestEqual(TEXT("Empty map has no count"), Map.Num(), OriginaMapCount)
13662 Вызывает TestEqual(TEXT("PreInsert has populated our keys"), Map.GetKeys().Num(), Exports.Num())
13663 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num())
13665 Перебор — for (uint64 Key : Map.GetKeys())
13667   Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13669 Вызывает TestEqual(TEXT("PreInsertPublicExports does not store new values"), Map.Num(), 0)
13672 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13673 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13674 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13675 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13676 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 1)
13679 Вызывает TestEqual(TEXT("Find missing key"), Map.Find(111), FPublicExportMap::InvalidValue)
13680 Вызывает Map.Store(111, 111)
13681 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(111, &HashIndex), 111)
13682 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13683 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 2)
13685 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(111), true)
13686 Вызывает TestEqual(TEXT("Remove decreased count"), Map.Num(), OriginaMapCount + 1)
13687 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(111), false)
13688 Вызывает TestEqual(TEXT("Failed remove did not increase count"), Map.Num(), OriginaMapCount + 1)
13689 Вызывает TestEqual(TEXT("Find removed key returns no value set"), Map.Find(111), FPublicExportMap::InvalidValue)
13694 Объявляет — FPublicExportMap Map;
13695 Объявляет — int32 HashIndex = INDEX_NONE;
13696 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 }, {.PublicExportHash = 2 }, {.PublicExportHash = 3 }, {.PublicExportHash = 4 } };
13698 Объявляет — uint64 PreExistingKey = 2;
13699 Объявляет — int32 PreExistingValue = 2;
13700 Вызывает Map.Store(PreExistingKey, PreExistingValue)
13701 Объявляет — int32 OriginaMapCount = Map.Num();
13703 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(PreExistingKey, &HashIndex), PreExistingValue)
13704 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13705 Вызывает TestEqual(TEXT("Store increased count"), OriginaMapCount, 1)
13706 Вызывает TestEqual(TEXT("Store increased keys"), Map.GetKeys().Num(), OriginaMapCount)
13707 Вызывает TestEqual(TEXT("Store increased values"), Map.GetValues().Num(), OriginaMapCount)
13709 Вызывает Map.PreInsertPublicExports({ Exports })
13710 Вызывает TestEqual(TEXT("PreInsert doesn't add new values"), Map.Num(), OriginaMapCount)
13711 Вызывает TestEqual(TEXT("PreInsert has populated our keys"), Map.GetKeys().Num(), Exports.Num())
13712 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num())
13714 Объявляет — bool bFoundPreExistingKey = false;
13715 Перебор — for (uint64 Key : Map.GetKeys())
13717   Если (Key == PreExistingKey)
13719     Записывает в bFoundPreExistingKey значение true
13720     Вызывает TestEqual(TEXT("Pre-existing keys remain intact after PreInsertPublicExports"), Map.Find(Key, &HashIndex), PreExistingValue)
13722   Иначе
13724     Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13727 Вызывает TestEqual(TEXT("GetKeys has preexisting key"), bFoundPreExistingKey, true)
13728 Вызывает TestEqual(TEXT("PreInsertPublicExports does not add new values"), Map.Num(), OriginaMapCount)
13731 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13732 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13733 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13734 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13735 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 1)
13738 Вызывает TestEqual(TEXT("Find missing key"), Map.Find(111), FPublicExportMap::InvalidValue)
13739 Вызывает Map.Store(111, 111)
13740 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(111, &HashIndex), 111)
13741 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13742 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 2)
13744 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(111), true)
13745 Вызывает TestEqual(TEXT("Remove decreased count"), Map.Num(), OriginaMapCount + 1)
13746 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(111), false)
13747 Вызывает TestEqual(TEXT("Failed remove did not increase count"), Map.Num(), OriginaMapCount + 1)
13748 Вызывает TestEqual(TEXT("Find removed key returns no value set"), Map.Find(111), FPublicExportMap::InvalidValue)
13753 Объявляет — FPublicExportMap Map;
13754 Объявляет — int32 HashIndex = INDEX_NONE;
13755 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 } };
13757 Объявляет — uint64 PreExistingKey = 1;
13758 Объявляет — int32 PreExistingValue = 1;
13759 Вызывает Map.Store(PreExistingKey, PreExistingValue)
13760 Объявляет — int32 OriginaMapCount = Map.Num();
13762 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(PreExistingKey, &HashIndex), PreExistingValue)
13763 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13764 Вызывает TestEqual(TEXT("Store increased count"), OriginaMapCount, 1)
13765 Вызывает TestEqual(TEXT("Store increased keys"), Map.GetKeys().Num(), OriginaMapCount)
13766 Вызывает TestEqual(TEXT("Store increased values"), Map.GetValues().Num(), OriginaMapCount)
13768 Вызывает Map.PreInsertPublicExports({ Exports })
13769 Вызывает TestEqual(TEXT("PreInsert doesn't add new values"), Map.Num(), OriginaMapCount)
13770 Вызывает TestEqual(TEXT("PreInsert has populated our keys"), Map.GetKeys().Num(), Exports.Num())
13771 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num())
13773 Объявляет — bool bFoundPreExistingKey = false;
13774 Перебор — for (uint64 Key : Map.GetKeys())
13776   Если (Key == PreExistingKey)
13778     Записывает в bFoundPreExistingKey значение true
13779     Вызывает TestEqual(TEXT("Pre-existing keys remain intact after PreInsertPublicExports"), Map.Find(Key, &HashIndex), PreExistingValue)
13780     Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13782   Иначе
13784     Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13787 Вызывает TestEqual(TEXT("GetKeys has preexisting key"), bFoundPreExistingKey, true)
13788 Вызывает TestEqual(TEXT("PreInsertPublicExports does not add new values"), Map.Num(), OriginaMapCount)
13793 Объявляет — FPublicExportMap Map;
13794 Объявляет — int32 HashIndex = INDEX_NONE;
13795 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 } };
13797 Объявляет — uint64 PreExistingKey = 2;
13798 Объявляет — int32 PreExistingValue = 2;
13799 Вызывает Map.Store(PreExistingKey, PreExistingValue)
13800 Объявляет — int32 OriginaMapCount = Map.Num();
13802 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(PreExistingKey, &HashIndex), PreExistingValue)
13803 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13804 Вызывает TestEqual(TEXT("Store increased count"), OriginaMapCount, 1)
13805 Вызывает TestEqual(TEXT("Store increased keys"), Map.GetKeys().Num(), OriginaMapCount)
13806 Вызывает TestEqual(TEXT("Store increased values"), Map.GetValues().Num(), OriginaMapCount)
13808 Вызывает Map.PreInsertPublicExports({ Exports })
13809 Вызывает TestEqual(TEXT("PreInsert doesn't add new values"), Map.Num(), OriginaMapCount)
13810 Вызывает TestEqual(TEXT("PreInsert has populated our keys"), Map.GetKeys().Num(), Exports.Num() + OriginaMapCount)
13811 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num() + OriginaMapCount)
13813 Объявляет — bool bFoundPreExistingKey = false;
13814 Перебор — for (uint64 Key : Map.GetKeys())
13816   Если (Key == PreExistingKey)
13818     Записывает в bFoundPreExistingKey значение true
13819     Вызывает TestEqual(TEXT("Pre-existing keys remain intact after PreInsertPublicExports"), Map.Find(Key, &HashIndex), PreExistingValue)
13820     Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13822   Иначе
13824     Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13827 Вызывает TestEqual(TEXT("GetKeys has preexisting key"), bFoundPreExistingKey, true)
13828 Вызывает TestEqual(TEXT("PreInsertPublicExports does not add new values"), Map.Num(), OriginaMapCount)
13831 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13832 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13833 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13834 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13835 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 1)
13840 Объявляет — FPublicExportMap Map;
13841 Объявляет — int32 HashIndex = INDEX_NONE;
13842 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 1 }, {.PublicExportHash = 2 }, {.PublicExportHash = 3 }, {.PublicExportHash = 4 } };
13844 Объявляет — uint64 PreExistingKey = 7;
13845 Объявляет — int32 PreExistingValue = 8;
13846 Вызывает Map.Store(PreExistingKey, PreExistingValue)
13847 Объявляет — int32 OriginaMapCount = Map.Num();
13849 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(PreExistingKey, &HashIndex), PreExistingValue)
13850 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13851 Вызывает TestEqual(TEXT("Store increased count"), OriginaMapCount, 1)
13852 Вызывает TestEqual(TEXT("Store increased keys"), Map.GetKeys().Num(), OriginaMapCount)
13853 Вызывает TestEqual(TEXT("Store increased values"), Map.GetValues().Num(), OriginaMapCount)
13855 Вызывает Map.PreInsertPublicExports({ Exports })
13856 Вызывает TestEqual(TEXT("PreInsertPublicExports has populated our keys"), Map.GetKeys().Num(), Exports.Num() + OriginaMapCount)
13857 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), Exports.Num() + OriginaMapCount)
13859 Объявляет — bool bFoundPreExistingKey = false;
13860 Перебор — for (uint64 Key : Map.GetKeys())
13862   Если (Key == PreExistingKey)
13864     Записывает в bFoundPreExistingKey значение true
13865     Вызывает TestEqual(TEXT("Pre-existing keys remain intact after PreInsertPublicExports"), Map.Find(Key, &HashIndex), PreExistingValue)
13866     Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13868   Иначе
13870     Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13873 Вызывает TestEqual(TEXT("GetKeys has preexisting key"), bFoundPreExistingKey, true)
13874 Вызывает TestEqual(TEXT("PreInsertPublicExports does not add new values"), Map.Num(), OriginaMapCount)
13877 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13878 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13879 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13880 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13881 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 1)
13884 Вызывает TestEqual(TEXT("Find missing key"), Map.Find(111), FPublicExportMap::InvalidValue)
13885 Вызывает Map.Store(111, 111)
13886 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(111, &HashIndex), 111)
13887 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13888 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), OriginaMapCount + 2)
13890 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(111), true)
13891 Вызывает TestEqual(TEXT("Remove decreased count"), Map.Num(), OriginaMapCount + 1)
13892 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(111), false)
13893 Вызывает TestEqual(TEXT("Failed remove did not increase count"), Map.Num(), OriginaMapCount + 1)
13894 Вызывает TestEqual(TEXT("Find removed key returns no value set"), Map.Find(111), FPublicExportMap::InvalidValue)
13899 Объявляет — FPublicExportMap Map;
13900 Объявляет — int32 HashIndex = INDEX_NONE;
13903 Объявляет — uint64 OverlappingKey = 1;
13904 Объявляет — TArray<uint64> PreExistingKeys = { 11, 2, 13, 4, 15, 6, 17, 8, OverlappingKey };
13905 Объявляет — TArray<int32> PreExistingValues = { 11, 2, 13, 4, 15, 6, 17, 8, (int32)OverlappingKey };
13906 Вызывает check(PreExistingKeys.Num() == PreExistingValues.Num())
13908 Объявляет — TArray<FExportMapEntry> Exports = { {.PublicExportHash = 12}, {.PublicExportHash = OverlappingKey }, {.PublicExportHash = 3 }, {.PublicExportHash = 14 } };
13909 Цикл — for (int32 i = 0; i < PreExistingKeys.Num(); ++i)
13911   Вызывает Map.Store(PreExistingKeys[i], PreExistingValues[i])
13913 Объявляет — int32 OriginaMapCount = Map.Num();
13915 Объявляет — TSet<uint64> AllKeys;
13916 Вызывает AllKeys.Append(PreExistingKeys)
13917 Перебор — for (FExportMapEntry& Export : Exports)
13919   Вызывает AllKeys.Add(Export.PublicExportHash)
13922 Вызывает TestEqual(TEXT("Store increased count"), OriginaMapCount, PreExistingValues.Num())
13923 Вызывает TestEqual(TEXT("Store increased keys"), Map.GetKeys().Num(), OriginaMapCount)
13924 Вызывает TestEqual(TEXT("Store increased values"), Map.GetValues().Num(), OriginaMapCount)
13926 Вызывает Map.PreInsertPublicExports({ Exports })
13927 Вызывает TestEqual(TEXT("PreInsertPublicExports has populated our keys"), Map.GetKeys().Num(), AllKeys.Num())
13928 Вызывает TestEqual(TEXT("PreInsert has populated our values (should mostly be InvalidValue)"), Map.GetValues().Num(), AllKeys.Num())
13930 Объявляет — TSet<uint64> FoundPreExistingKeys;
13931 Вызывает FoundPreExistingKeys.Reserve(PreExistingKeys.Num())
13932 Перебор — for (uint64 Key : Map.GetKeys())
13934   Если (PreExistingKeys.Contains(Key))
13936     Вызывает FoundPreExistingKeys.Add(Key)
13937     Вызывает TestEqual(TEXT("Pre-existing keys remain intact after PreInsertPublicExports"), Map.Find(Key, &HashIndex), PreExistingValues[PreExistingKeys.IndexOfByKey(Key)])
13938     Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13940   Иначе
13940     Если (Key == OverlappingKey)
13942       Вызывает TestEqual(TEXT("Ensure preinsert didn't overwrite the existing value"), Map.Find(Key, &HashIndex), (int32)OverlappingKey)
13943       Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13945     Иначе
13947       Вызывает TestEqual(TEXT("All preinserted keys are initialized to InvalidValue"), Map.Find(Key), FPublicExportMap::InvalidValue)
13950 Вызывает TestEqual(TEXT("All preexisting keys are still in the map"), FoundPreExistingKeys.Difference(TSet<uint64>(PreExistingKeys)).Num(), 0)
13951 Вызывает TestEqual(TEXT("PreInsertPublicExports does not add new values"), Map.Num(), OriginaMapCount)
13954 Вызывает TestEqual(TEXT("Find stored key with no value set"), Map.Find(Exports[0].PublicExportHash), FPublicExportMap::InvalidValue)
13955 Вызывает Map.Store(Exports[0].PublicExportHash, (int32)Exports[0].PublicExportHash)
13956 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(Exports[0].PublicExportHash, &HashIndex), (int32)Exports[0].PublicExportHash)
13957 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13958 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), PreExistingValues.Num() + 1)
13961 Вызывает TestEqual(TEXT("Find missing key"), Map.Find(111), FPublicExportMap::InvalidValue)
13962 Вызывает Map.Store(111, 111)
13963 Вызывает TestEqual(TEXT("Find stored key"), Map.Find(111, &HashIndex), 111)
13964 Вызывает TestBetweenInclusive(TEXT("Find stored key hash index"), HashIndex, 0, Map.GetValues().Num())
13965 Вызывает TestEqual(TEXT("Store increased count"), Map.Num(), PreExistingValues.Num() + 2)
13967 Вызывает TestEqual(TEXT("Remove existing key"), Map.Remove(111), true)
13968 Вызывает TestEqual(TEXT("Remove decreased count"), Map.Num(), PreExistingValues.Num() + 1)
13969 Вызывает TestEqual(TEXT("Remove removed key fails"), Map.Remove(111), false)
13970 Вызывает TestEqual(TEXT("Failed remove did not increase count"), Map.Num(), PreExistingValues.Num() + 1)
13971 Вызывает TestEqual(TEXT("Find removed key returns no value set"), Map.Find(111), FPublicExportMap::InvalidValue)
13973 Возвращает true
```

<a id="sym-1240589"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(AsyncLoadingFlush)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1240590"></a>

## IsAsyncLoadingCoreUObjectInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 10 · prototype

```
bool IsAsyncLoadingCoreUObjectInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1240591"></a>

## FAsyncLoadingFlushContext::FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 14 · function

```
FAsyncLoadingFlushContext::FAsyncLoadingFlushContext(const FString & Context)
```

AST · строки 14–18

```
15 Инициализирует — : Context(Context) , Id(NextId++)
17 Пустое тело функции.
```

<a id="sym-1240592"></a>

## FAsyncLoadingFlushContext::FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 20 · function

```
FAsyncLoadingFlushContext::FAsyncLoadingFlushContext(FString && Context)
```

AST · строки 20–24

```
21 Инициализирует — : Context(MoveTemp(Context)) , Id(NextId++)
23 Пустое тело функции.
```

<a id="sym-1240593"></a>

## FAsyncLoadingFlushContext::~FAsyncLoadingFlushContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 26 · function

```
FAsyncLoadingFlushContext::~FAsyncLoadingFlushContext()
```

Передаёт управление CleanupTickers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает CleanupTickers()
```

<a id="sym-1240594"></a>

## FAsyncLoadingFlushContext::Flush

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 31 · function

```
void FAsyncLoadingFlushContext::Flush(const FOnAsyncLoadingFlushComplete & OnFlushComplete)
```

AST · строки 31–51

```
33 Вызывает check(IsInGameThread() && !IsInSlateThread())
36 Вызывает check(!OnFlushCompleteDelegate.IsBound())
39 Вызывает check(OnFlushComplete.IsBound())
41 Записывает в OnFlushCompleteDelegate значение OnFlushComplete
44 Записывает в LoadingCompleteCheckDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FAsyncLoadingFlushContext::OnAsyncLoadingCheck))
47 Записывает в WaitingWarnDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FAsyncLoadingFlushContext::OnAsyncLoadingWarn), LoadingFlushWarnIntervalSeconds)
49 Записывает в StartTime значение FPlatformTime::Seconds()
50 Вызывает UE_LOGF(AsyncLoadingFlush, Verbose, "Context[%ls:%d] Flushing async loading.", *Context, Id)
```

<a id="sym-1240595"></a>

## FAsyncLoadingFlushContext::CleanupTickers

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 53 · function

```
void FAsyncLoadingFlushContext::CleanupTickers()
```

AST · строки 53–66

```
55 Если (LoadingCompleteCheckDelegateHandle.IsValid())
57   Вызывает FTSTicker::RemoveTicker(LoadingCompleteCheckDelegateHandle)
58   Вызывает LoadingCompleteCheckDelegateHandle.Reset()
61 Если (WaitingWarnDelegateHandle.IsValid())
63   Вызывает FTSTicker::RemoveTicker(WaitingWarnDelegateHandle)
64   Вызывает WaitingWarnDelegateHandle.Reset()
```

<a id="sym-1240596"></a>

## FAsyncLoadingFlushContext::OnAsyncLoadingCheck

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 68 · function

```
bool FAsyncLoadingFlushContext::OnAsyncLoadingCheck(float DeltaTime)
```

AST · строки 68–89

```
70 Если (IsAsyncLoadingCoreUObjectInternal())
73   Возвращает true
77 Вызывает CleanupTickers()
79 Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
80 Вызывает UE_LOGF(AsyncLoadingFlush, Verbose, "Context[%ls:%d] Flushed in %f seconds.", *Context, Id, CurrentTimeSeconds - StartTime)
83 Объявляет — FOnAsyncLoadingFlushComplete OnFlushComplete = MoveTemp(OnFlushCompleteDelegate);
84 Вызывает OnFlushComplete.ExecuteIfBound()
88 Возвращает false
```

<a id="sym-1240597"></a>

## FAsyncLoadingFlushContext::OnAsyncLoadingWarn

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingFlushContext.cpp, строка 91 · function

```
bool FAsyncLoadingFlushContext::OnAsyncLoadingWarn(float DeltaTime)
```

AST · строки 91–95

```
93 Вызывает UE_LOGF(AsyncLoadingFlush, Warning, "Context[%ls:%d] Waiting on async loading to complete. Total wait time: %f seconds.", *Context, Id, FPlatformTime::Seconds() - StartTime)
94 Возвращает true
```

<a id="sym-1240598"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLoadingDev,Fatal,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1240599"></a>

## FAsyncArchive::FAsyncArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 32 · prototype

```
FAsyncArchive::FAsyncArchive(const FPackagePath & InPackagePath,FLinkerLoad * InOwner,TFunction<void ()> && InSummaryReadyCallback)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239857)

<a id="sym-1240600"></a>

## FAsyncArchive::~FAsyncArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 33 · prototype

```
FAsyncArchive::~FAsyncArchive()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239859)

<a id="sym-1240601"></a>

## FAsyncArchive::Close

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 36 · prototype

```
bool FAsyncArchive::Close()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239863)

Комментарий исходника

```
Archive overrides
```

<a id="sym-1240602"></a>

## FAsyncArchive::SetCompressionMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 37 · prototype

```
bool FAsyncArchive::SetCompressionMap(TArray<FCompressedChunk> * CompressedChunks,ECompressionFlags CompressionFlags)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239864)

<a id="sym-1240603"></a>

## FAsyncArchive::Precache

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 38 · prototype

```
bool FAsyncArchive::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239877)

<a id="sym-1240604"></a>

## FAsyncArchive::Serialize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 39 · prototype

```
void FAsyncArchive::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239883)

<a id="sym-1240605"></a>

## FAsyncArchive::Tell

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 40 · function

```
int64 FAsyncArchive::Tell()
```

AST · строки 40–47

```
42 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
43   Возвращает CurrentPos + (ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer)
44   Ветка препроцессора — #else
45     Возвращает CurrentPos
```

<a id="sym-1240606"></a>

## FAsyncArchive::TotalSize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 48 · prototype

```
int64 FAsyncArchive::TotalSize()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239865)

<a id="sym-1240607"></a>

## FAsyncArchive::Seek

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 49 · prototype

```
void FAsyncArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239867)

<a id="sym-1240608"></a>

## FAsyncArchive::FlushCache

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 50 · prototype

```
void FAsyncArchive::FlushCache()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239862)

<a id="sym-1240609"></a>

## FAsyncArchive::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 51 · function

```
FString FAsyncArchive::GetArchiveName() const
```

Возвращает результат PackagePath.GetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает PackagePath.GetDebugName()
```

<a id="sym-1240610"></a>

## FAsyncArchive::PrecacheWithTimeLimit

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 57 · prototype

```
bool FAsyncArchive::PrecacheWithTimeLimit(int64 PrecacheOffset,int64 PrecacheSize,bool bUseTimeLimit,bool bUseFullTimeLimit,double TickStartTime,double TimeLimit)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239876)

Комментарий исходника

```
AsyncArchive interface
```

<a id="sym-1240611"></a>

## FAsyncArchive::PrecacheForEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 58 · prototype

```
bool FAsyncArchive::PrecacheForEvent(IAsyncReadRequest * Read,int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239878)

<a id="sym-1240612"></a>

## FAsyncArchive::FlushPrecacheBlock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 59 · prototype

```
void FAsyncArchive::FlushPrecacheBlock()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239861)

<a id="sym-1240613"></a>

## FAsyncArchive::ReadyToStartReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 60 · prototype

```
bool FAsyncArchive::ReadyToStartReadingHeader(bool bUseTimeLimit,bool bUseFullTimeLimit,double TickStartTime,double TimeLimit)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239881)

<a id="sym-1240614"></a>

## FAsyncArchive::StartReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 61 · prototype

```
void FAsyncArchive::StartReadingHeader()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239879)

<a id="sym-1240615"></a>

## FAsyncArchive::EndReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 62 · prototype

```
void FAsyncArchive::EndReadingHeader()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239880)

<a id="sym-1240616"></a>

## FAsyncArchive::MakeEventDrivenPrecacheRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 63 · prototype

```
IAsyncReadRequest * FAsyncArchive::MakeEventDrivenPrecacheRequest(int64 Offset,int64 BytesToRead,FAsyncFileCallBack * CompleteCallback)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239875)

<a id="sym-1240617"></a>

## FAsyncArchive::LogItem

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 64 · prototype

```
void FAsyncArchive::LogItem(const TCHAR * Item,int64 Offset=0,int64 Size=0,double StartTime=0.0)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239851)

<a id="sym-1240618"></a>

## FAsyncArchive::IsCookedForEDLInEditor

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 66 · function

```
bool FAsyncArchive::IsCookedForEDLInEditor() const
```

AST · строки 66–69

```
68 Возвращает bCookedForEDLInEditor
```

<a id="sym-1240619"></a>

## FAsyncArchive::GetLoadError

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 71 · function

```
ELoadError FAsyncArchive::GetLoadError() const
```

AST · строки 71–74

```
73 Возвращает LoadError
```

<a id="sym-1240620"></a>

## FAsyncArchive::NeedsEngineVersionChecks

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 75 · function

```
bool FAsyncArchive::NeedsEngineVersionChecks() const
```

AST · строки 75–78

```
77 Возвращает bNeedsEngineVersionChecks
```

<a id="sym-1240621"></a>

## FAsyncArchive::DiscardInlineBufferAndUpdateCurrentPos

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 86 · prototype

```
void FAsyncArchive::DiscardInlineBufferAndUpdateCurrentPos()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239884)

Комментарий исходника

```
Updates CurrentPos based on StartFastPathLoadBuffer and sets both StartFastPathLoadBuffer and EndFastPathLoadBuffer to null
```

<a id="sym-1240622"></a>

## FAsyncArchive::SetPosAndUpdatePrecacheBuffer

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 88 · prototype

```
void FAsyncArchive::SetPosAndUpdatePrecacheBuffer(int64 Pos)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239866)

<a id="sym-1240623"></a>

## FAsyncArchive::FirstExportStarting

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 91 · prototype

```
void FAsyncArchive::FirstExportStarting()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239874)

<a id="sym-1240624"></a>

## FAsyncArchive::WaitRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 92 · prototype

```
bool FAsyncArchive::WaitRead(double TimeLimit=0.0)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239868)

<a id="sym-1240625"></a>

## FAsyncArchive::CompleteRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 93 · prototype

```
void FAsyncArchive::CompleteRead()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239869)

<a id="sym-1240626"></a>

## FAsyncArchive::CancelRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 94 · prototype

```
void FAsyncArchive::CancelRead()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239871)

<a id="sym-1240627"></a>

## FAsyncArchive::CompleteCancel

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 95 · prototype

```
void FAsyncArchive::CompleteCancel()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239870)

<a id="sym-1240628"></a>

## FAsyncArchive::WaitForIntialPhases

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 96 · prototype

```
bool FAsyncArchive::WaitForIntialPhases(double TimeLimit=0.0)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239872)

<a id="sym-1240629"></a>

## FAsyncArchive::ReadCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 97 · prototype

```
void FAsyncArchive::ReadCallback(bool bWasCancelled,IAsyncReadRequest *)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239860)

<a id="sym-1240630"></a>

## FAsyncArchive::PrecacheInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 98 · prototype

```
bool FAsyncArchive::PrecacheInternal(int64 PrecacheOffset,int64 PrecacheSize,bool bApplyMinReadSize=true,IAsyncReadRequest * Read=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239873)

<a id="sym-1240631"></a>

## FAsyncArchive::TotalSizeOrMaxInt64IfNotReady

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingPrivate.h, строка 100 · function

```
int64 FAsyncArchive::TotalSizeOrMaxInt64IfNotReady()
```

AST · строки 100–104

```
103 Возвращает SizeRequestPtr ? MAX_int64 : (FileSize + HeaderSizeWhenReadingExportsFromSplitFile)
```

<a id="sym-1240632"></a>

## FMaxPackageSummarySize::Init

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoadingThread.h, строка 32 · prototype

```
void FMaxPackageSummarySize::Init()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239852)

<a id="sym-1240633"></a>

## FAsyncPackageDesc::GetInstancingContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 43 · function

```
const FLinkerInstancingContext * FAsyncPackageDesc::GetInstancingContext() const
```

Применяет унарный оператор & к InstancingContext и возвращает результат.

AST · строки 43–43

```
43 Возвращает &InstancingContext
```

<a id="sym-1240634"></a>

## FAsyncPackageDesc::SetInstancingContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 44 · function

```
void FAsyncPackageDesc::SetInstancingContext(FLinkerInstancingContext InInstancingContext)
```

AST · строки 44–44

```
44 Записывает в InstancingContext значение MoveTemp(InInstancingContext)
```

<a id="sym-1240635"></a>

## FAsyncPackageDesc::FAsyncPackageDesc

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 46 · function

```
FAsyncPackageDesc::FAsyncPackageDesc(int32 InRequestID,const FName & InName,const FPackagePath & InPackagePath,TUniquePtr<FLoadPackageAsyncDelegate> && InCompletionDelegate=TUniquePtr<FLoadPackageAsyncDelegate> (),EPackageFlags InPackageFlags=PKG_None,int32 InPIEInstanceID=INDEX_NONE,TAsyncLoadPriority InPriority=0)
```

AST · строки 46–59

```
47 Инициализирует — : RequestID(InRequestID) , Name(InName) , PackagePath(InPackagePath) , PackageLoadedDelegate(MoveTemp(InCompletionDelegate)) , PackageFlags(InPackageFlags) , Priority(InPriority) , PIEInstanceID(InPIEInstanceID) #if WITH_EDITOR , CookLoadType(ECookLoadType::Unspecified)
58 Вызывает check(!PackagePath.IsEmpty())
```

<a id="sym-1240636"></a>

## FAsyncPackageDesc::FAsyncPackageDesc

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 62 · function

```
FAsyncPackageDesc::FAsyncPackageDesc(const FAsyncPackageDesc & OldPackage)
```

AST · строки 62–78

```
63 Инициализирует — : RequestID(OldPackage.RequestID) , Name(OldPackage.Name) , PackagePath(OldPackage.PackagePath) , PackageFlags(OldPackage.PackageFlags) , Priority(OldPackage.Priority) , PIEInstanceID(OldPackage.PIEInstanceID) , InstancingContext(OldPackage.InstancingContext, FLinkerInstancingContext::EContextSharingMode::Link) #if UE_WITH_PACKAGE_ACCESS_TRACKING , ReferencerPackageName(OldPackage.ReferencerPackageName) , ReferencerPackageOp(OldPackage.ReferencerPackageOp) #endif #if WITH_EDITOR , CookLoadType(OldPackage.CookLoadType)
77 Пустое тело функции.
```

<a id="sym-1240637"></a>

## FAsyncPackageDesc::FAsyncPackageDesc

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 81 · function

```
FAsyncPackageDesc::FAsyncPackageDesc(const FAsyncPackageDesc & OldPackage,TUniquePtr<FLoadPackageAsyncDelegate> && InPackageLoadedDelegate)
```

AST · строки 81–85

```
82 Инициализирует — : FAsyncPackageDesc(OldPackage)
84 Записывает в PackageLoadedDelegate значение MoveTemp(InPackageLoadedDelegate)
```

<a id="sym-1240638"></a>

## FAsyncPackageDesc::~FAsyncPackageDesc

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackage.h, строка 88 · function

```
FAsyncPackageDesc::~FAsyncPackageDesc()
```

AST · строки 88–91

```
90 Вызывает checkSlow(!PackageLoadedDelegate.IsValid() || IsInGameThread())
```

<a id="sym-1240639"></a>

## IAsyncPackageLoader::GetNextRequestId

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 42 · function

```
int32 IAsyncPackageLoader::GetNextRequestId()
```

Возвращает результат NextPackageRequestId.Increment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает NextPackageRequestId.Increment()
```

<a id="sym-1240640"></a>

## FEarlyRegistrationEventsRecorder::FEarlyRegistrationEventsRecorder

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 50 · function

```
FEarlyRegistrationEventsRecorder::FEarlyRegistrationEventsRecorder()
```

Передаёт управление RecordedEvents.Reserve с аргументами 16388. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RecordedEvents.Reserve(16388)
```

<a id="sym-1240641"></a>

## FEarlyRegistrationEventsRecorder::NotifyRegistrationEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 55 · function

```
void FEarlyRegistrationEventsRecorder::NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * RegisterFunc,bool bDynamic,UObject * FinishedObject)
```

Передаёт управление RecordedEvents.Add с аргументами { PackageName, Name, NotifyRegistrationType, NotifyRegistrationPhase, RegisterFunc, FinishedObject, bDynamic }. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает RecordedEvents.Add({ PackageName, Name, NotifyRegistrationType, NotifyRegistrationPhase, RegisterFunc, FinishedObject, bDynamic })
```

<a id="sym-1240642"></a>

## FEarlyRegistrationEventsRecorder::Replay

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 60 · function

```
void FEarlyRegistrationEventsRecorder::Replay(IAsyncPackageLoader & PackageLoader)
```

AST · строки 60–68

```
62 Вызывает UE_LOGF(LogStreaming, Log, "NotifyRegistrationEvent: Replay %d entries", RecordedEvents.Num())
63 Перебор — for (const FRecordedEvent& Event : RecordedEvents)
65   Вызывает PackageLoader.NotifyRegistrationEvent(Event.PackageName, Event.Name, Event.NotifyRegistrationType, Event.NotifyRegistrationPhase, Event.RegisterFunc, Event.bDynamic, Event.FinishedObject)
67 Вызывает RecordedEvents.Empty()
```

<a id="sym-1240643"></a>

## GetEarlyRegistrationEventsRecorder

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 85 · function

```
FEarlyRegistrationEventsRecorder & GetEarlyRegistrationEventsRecorder()
```

Границы Ctags · строки 85–89

```
87 Объявляет — static FEarlyRegistrationEventsRecorder Singleton;
88 Возвращает Singleton
```

<a id="sym-1240644"></a>

## LoadPackageCommand

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 92 · function

```
void LoadPackageCommand(const TArray<FString> & Args)
```

AST · строки 92–101

```
94 Перебор — for (const FString& PackageName : Args)
96   Вызывает UE_LOGF(LogStreaming, Display, "LoadPackageCommand: %ls - Requested", *PackageName)
97   Объявляет — UPackage* Package = LoadPackage(nullptr, *PackageName, LOAD_None);
98   Вызывает UE_LOGF(LogStreaming, Display, "LoadPackageCommand: %ls - %ls", *PackageName, (Package != nullptr) ? TEXT("Loaded") : TEXT("Failed"))
```

<a id="sym-1240645"></a>

## LoadPackageAsyncCommand

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 103 · function

```
void LoadPackageAsyncCommand(const TArray<FString> & Args)
```

AST · строки 103–116

```
105 Перебор — for (const FString& PackageName : Args)
107   Вызывает UE_LOGF(LogStreaming, Display, "LoadPackageAsyncCommand: %ls - Requested", *PackageName)
108   Вызывает LoadPackageAsync(PackageName, FLoadPackageAsyncDelegate::CreateLambda( [](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { UE_LOGF(LogStreaming, Display, "LoadPackageAsyncCommand: %ls - %ls", *PackageName.ToString(), (Package != nullptr) ? TEXT("Loaded") : TEXT("Failed")); } ))
```

<a id="sym-1240646"></a>

## LoadPackageAsyncCommand::__anona67703e50102

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 110 · function

```
LoadPackageAsyncCommand::__anona67703e50102(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — []
111 Вызывает UE_LOGF(LogStreaming, Display, "LoadPackageAsyncCommand: %ls - %ls", *PackageName.ToString(), (Package != nullptr) ? TEXT("Loaded") : TEXT("Failed"))
```

<a id="sym-1240647"></a>

## FAsyncLoadingThreadSettings::FAsyncLoadingThreadSettings

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 131 · function

```
FAsyncLoadingThreadSettings::FAsyncLoadingThreadSettings()
```

AST · строки 131–163

```
132 Инициализирует — : bAsyncLoadingThreadEnabled(false) , bAsyncPostLoadEnabled(false) , bLooseFileLoadingEnabled(!!WITH_EDITOR)
136 Ветка препроцессора — #if THREADSAFE_UOBJECTS
137   Вызывает check(GConfig)
139   Объявляет — const TCHAR* SectionName = FPlatformProperties::RequiresCookedData() ? TEXT("/Script/Engine.StreamingSettings") : TEXT("/Script/Engine.EditorStreamingSettings");
142   Объявляет — bool bConfigValue = FPlatformProperties::RequiresCookedData() ? true : false;
144   Вызывает GConfig->GetBool(SectionName, TEXT("s.AsyncLoadingThreadEnabled"), bConfigValue, GEngineIni)
145   Объявляет — bool bCommandLineDisable = FParse::Param(FCommandLine::Get(), TEXT("NoAsyncLoadingThread"));
146   Объявляет — bool bCommandLineEnable = FParse::Param(FCommandLine::Get(), TEXT("AsyncLoadingThread"));
147   Записывает в bAsyncLoadingThreadEnabled значение bCommandLineEnable || (bConfigValue && FApp::ShouldUseThreadingForPerformance() && !bCommandLineDisable)
150   Записывает в bConfigValue значение FPlatformProperties::RequiresCookedData() ? true : false
152   Вызывает GConfig->GetBool(SectionName, TEXT("s.AsyncPostLoadEnabled"), bConfigValue, GEngineIni)
153   Записывает в bCommandLineDisable значение FParse::Param(FCommandLine::Get(), TEXT("NoAsyncPostLoad"))
154   Записывает в bCommandLineEnable значение FParse::Param(FCommandLine::Get(), TEXT("AsyncPostLoad"))
155   Записывает в bAsyncPostLoadEnabled значение bCommandLineEnable || (bConfigValue && FApp::ShouldUseThreadingForPerformance() && !bCommandLineDisable)
158   Записывает в bConfigValue значение !!WITH_EDITOR
159   Вызывает GConfig->GetBool(SectionName, TEXT("s.LooseFileLoadingEnabled"), bConfigValue, GEngineIni)
160   Записывает в bCommandLineEnable значение FParse::Param(FCommandLine::Get(), TEXT("loosefileloading"))
161   Записывает в bLooseFileLoadingEnabled значение bConfigValue || bCommandLineEnable
```

<a id="sym-1240648"></a>

## FAsyncLoadingThreadSettings::Get

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 165 · function

```
FAsyncLoadingThreadSettings & FAsyncLoadingThreadSettings::Get()
```

Границы Ctags · строки 165–169

```
167 Объявляет — static FAsyncLoadingThreadSettings Settings;
168 Возвращает Settings
```

<a id="sym-1240649"></a>

## IsNativeCodePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 171 · function

```
bool IsNativeCodePackage(UPackage * Package)
```

AST · строки 171–174

```
173 Возвращает (Package && Package->HasAnyPackageFlags(PKG_CompiledIn))
```

<a id="sym-1240650"></a>

## CanPostLoadOnAsyncLoadingThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 177 · function

```
bool CanPostLoadOnAsyncLoadingThread(UObject * Object)
```

AST · строки 177–190

```
179 Если (Object->IsPostLoadThreadSafe())
181   Объявляет — bool bCanPostLoad = true;
183   Цикл — for (UObject* Outer = Object->GetOuter(); Outer && bCanPostLoad; Outer = Outer->GetOuter())
185     Записывает в bCanPostLoad значение !Outer->HasAnyFlags(RF_NeedPostLoad) || Outer->IsPostLoadThreadSafe()
187   Возвращает bCanPostLoad
189 Возвращает false
```

<a id="sym-1240651"></a>

## GetAsyncPackageLoader

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 192 · function

```
IAsyncPackageLoader & GetAsyncPackageLoader()
```

Границы Ctags · строки 192–196

```
194 Вызывает check(GPackageLoader.Get())
195 Возвращает *GPackageLoader
```

<a id="sym-1240652"></a>

## SetAsyncLoadingAllowed

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 198 · function

```
void SetAsyncLoadingAllowed(bool bAllowAsyncLoading)
```

Выполняет присваивание GAsyncLoadingAllowed из bAllowAsyncLoading. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в GAsyncLoadingAllowed значение bAllowAsyncLoading
```

<a id="sym-1240653"></a>

## InitAsyncThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 203 · function

```
void InitAsyncThread()
```

AST · строки 203–234

```
205 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
207 Если (!FIoDispatcher::IsInitialized())
209   Вызывает FIoDispatcher::Initialize()
210   Записывает в GIoDispatcherInitializedByLoader значение true
215 Если (!FIoDispatcherInternal::HasPackageData())
217   Записывает в FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled значение true
220 Вызывает GPackageLoader.Reset(MakeAsyncPackageLoader2(FIoDispatcher::Get()))
222 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
225   Вызывает GPackageLoader.Reset(MakeTransactionallySafeAsyncPackageLoader(GPackageLoader.Release()))
228 Вызывает FPlatformAtomics::InterlockedIncrement(&GIsLoaderCreated)
230 Вызывает FCoreDelegates::OnSyncLoadPackage.AddStatic([](const FString&) { GSyncLoadCount++; })
232 Вызывает GetEarlyRegistrationEventsRecorder().Replay(*GPackageLoader)
233 Вызывает GPackageLoader->InitializeLoading()
```

<a id="sym-1240654"></a>

## InitAsyncThread::__anona67703e50202

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 230 · function

```
InitAsyncThread::__anona67703e50202(const FString&)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Операция — GSyncLoadCount++
```

<a id="sym-1240655"></a>

## ShutdownAsyncThread

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 236 · function

```
void ShutdownAsyncThread()
```

AST · строки 236–249

```
238 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
239 Если (GPackageLoader)
241   Вызывает GPackageLoader->ShutdownLoading()
242   Вызывает GPackageLoader.Reset(nullptr)
245 Если (GIoDispatcherInitializedByLoader)
247   Вызывает FIoDispatcher::Shutdown()
```

<a id="sym-1240656"></a>

## IsInAsyncLoadingThreadCoreUObjectInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 251 · function

```
bool IsInAsyncLoadingThreadCoreUObjectInternal()
```

AST · строки 251–261

```
253 Если (GPackageLoader)
255   Возвращает GPackageLoader->IsInAsyncLoadThread()
257 Иначе
259   Возвращает false
```

<a id="sym-1240657"></a>

## FlushAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 263 · function

```
void FlushAsyncLoading(int32 RequestId)
```

AST · строки 263–273

```
265 Если (RequestId == INDEX_NONE)
267   Вызывает FlushAsyncLoading(TConstArrayView<int32>())
269 Иначе
271   Вызывает FlushAsyncLoading(MakeArrayView({RequestId}))
```

<a id="sym-1240658"></a>

## FlushAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 275 · function

```
void FlushAsyncLoading(TConstArrayView<int32> RequestIds)
```

AST · строки 275–308

```
277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushAsyncLoading)
278 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(FlushAsyncLoading)
279 Вызывает CSV_EVENT_GLOBAL_NOLOG(TEXT("FlushAsyncLoading"))
281 Ветка препроцессора — #if defined(WITH_CODE_GUARD_HANDLER) && WITH_CODE_GUARD_HANDLER
282   Объявляет — void CheckImageIntegrityAtRuntime();
283   Вызывает CheckImageIntegrityAtRuntime()
285 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
287 Если (GPackageLoader)
289   Ветка препроцессора — #if NO_LOGGING == 0
290     Если (IsAsyncLoading() && IsInGameThread())
293       Объявляет — static uint64 LastFrameNumber = -1;
294       Объявляет — TStringBuilder<1024> Buffer;
295       Если (LastFrameNumber != GFrameNumber)
297         Вызывает UE_LOGF(LogStreaming, Display, "FlushAsyncLoading(%ls): %d QueuedPackages, %d AsyncPackages", *Buffer.Join(RequestIds, TEXT(",")), GPackageLoader->GetNumQueuedPackages(), GPackageLoader->GetNumAsyncPackages())
299       Иначе
301         Вызывает UE_LOGF(LogStreaming, Log, "FlushAsyncLoading(%ls): %d QueuedPackages, %d AsyncPackages", *Buffer.Join(RequestIds, TEXT(",")), GPackageLoader->GetNumQueuedPackages(), GPackageLoader->GetNumAsyncPackages())
303       Записывает в LastFrameNumber значение GFrameNumber
306   Вызывает GPackageLoader->FlushLoading(RequestIds)
```

<a id="sym-1240659"></a>

## ProcessAsyncLoadingUntilComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 310 · function

```
EAsyncPackageState::Type ProcessAsyncLoadingUntilComplete(TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

AST · строки 310–314

```
312 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
313 Возвращает GetAsyncPackageLoader().ProcessLoadingUntilComplete(CompletionPredicate, TimeLimit)
```

<a id="sym-1240660"></a>

## GetNumAsyncPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 316 · function

```
int32 GetNumAsyncPackages()
```

AST · строки 316–319

```
318 Возвращает GetAsyncPackageLoader().GetNumAsyncPackages()
```

<a id="sym-1240661"></a>

## ProcessAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 321 · function

```
EAsyncPackageState::Type ProcessAsyncLoading(bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

AST · строки 321–326

```
323 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
324 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessAsyncLoading)
325 Возвращает GetAsyncPackageLoader().ProcessLoading(bUseTimeLimit, bUseFullTimeLimit, TimeLimit)
```

<a id="sym-1240662"></a>

## IsAsyncLoadingCoreUObjectInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 328 · function

```
bool IsAsyncLoadingCoreUObjectInternal()
```

AST · строки 328–332

```
331 Возвращает GetAsyncPackageLoader().IsAsyncLoadingPackages()
```

<a id="sym-1240663"></a>

## IsAsyncLoadingMultithreadedCoreUObjectInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 334 · function

```
bool IsAsyncLoadingMultithreadedCoreUObjectInternal()
```

AST · строки 334–338

```
337 Возвращает GetAsyncPackageLoader().IsMultithreaded()
```

<a id="sym-1240664"></a>

## GetLoaderTypeInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 340 · function

```
ELoaderType GetLoaderTypeInternal()
```

AST · строки 340–343

```
342 Возвращает GetAsyncPackageLoader().GetLoaderType()
```

<a id="sym-1240665"></a>

## SuspendAsyncLoadingInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 345 · function

```
void SuspendAsyncLoadingInternal()
```

AST · строки 345–350

```
347 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
348 Вызывает check(IsInGameThread() && !IsInSlateThread())
349 Вызывает GetAsyncPackageLoader().SuspendLoading()
```

<a id="sym-1240666"></a>

## ResumeAsyncLoadingInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 352 · function

```
void ResumeAsyncLoadingInternal()
```

AST · строки 352–357

```
354 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
355 Вызывает check(IsInGameThread() && !IsInSlateThread())
356 Вызывает GetAsyncPackageLoader().ResumeLoading()
```

<a id="sym-1240667"></a>

## IsAsyncLoadingSuspendedInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 359 · function

```
bool IsAsyncLoadingSuspendedInternal()
```

AST · строки 359–362

```
361 Возвращает GetAsyncPackageLoader().IsAsyncLoadingSuspended()
```

<a id="sym-1240668"></a>

## FTrackAsyncLoadRequests::FUserData::FLoadRequest::FLoadRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 416 · function

```
FTrackAsyncLoadRequests::FUserData::FLoadRequest::FLoadRequest(FString InName,int32 InPriority)
```

AST · строки 416–420

```
417 Инициализирует — : RequestName(MoveTemp(InName)) , Priority(InPriority)
419 Пустое тело функции.
```

<a id="sym-1240669"></a>

## FTrackAsyncLoadRequests::Get

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 425 · function

```
FTrackAsyncLoadRequests & FTrackAsyncLoadRequests::Get()
```

Границы Ctags · строки 425–429

```
427 Объявляет — static FTrackAsyncLoadRequests Instance;
428 Возвращает Instance
```

<a id="sym-1240670"></a>

## FTrackAsyncLoadRequests::FTrackAsyncLoadRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 431 · function

```
FTrackAsyncLoadRequests::FTrackAsyncLoadRequests()
```

AST · строки 431–437

```
432 Инициализирует — : StackTracker(&UpdateStack, &ReportStack, &DeleteUserData, true)
434 Ветка препроцессора — #if CSV_PROFILER
435   Вызывает FCsvProfiler::Get()->OnCSVProfileEnd().AddRaw(this, &FTrackAsyncLoadRequests::DumpRequestsAfterCsvProfiling)
```

<a id="sym-1240671"></a>

## FTrackAsyncLoadRequests::UpdateStack

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 439 · function

```
void FTrackAsyncLoadRequests::UpdateStack(const FStackTracker::FCallStack & CallStack,void * InUserData)
```

AST · строки 439–445

```
441 Объявляет — FUserData* NewUserData = (FUserData*)InUserData;
442 Объявляет — FUserData* OldUserData = (FUserData*)CallStack.UserData;
444 Вызывает OldUserData->Requests.Append(NewUserData->Requests)
```

<a id="sym-1240672"></a>

## FTrackAsyncLoadRequests::ReportStack

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 447 · function

```
void FTrackAsyncLoadRequests::ReportStack(const FStackTracker::FCallStack & CallStack,uint64 TotalStackCount,FOutputDevice & Ar)
```

AST · строки 447–478

```
449 Объявляет — FUserData* UserData = (FUserData*)CallStack.UserData;
450 Объявляет — bool bOldSuppress = Ar.GetSuppressEventTag();
451 Вызывает Ar.SetSuppressEventTag(true)
453 Если (CVarTrackAsyncLoadRequests_Dedupe->GetInt() > 0)
455   Вызывает Ar.Logf(TEXT("Requested package names (Deduped):"))
456   Вызывает Ar.Logf(TEXT("===================="))
457   Объявляет — TSet<FString> Seen;
458   Перебор — for (auto& Request : UserData->Requests)
460     Если (!Seen.Contains(Request.RequestName))
462       Вызывает Ar.Logf(TEXT("%d %s"), Request.Priority, *Request.RequestName)
463       Вызывает Seen.Add(Request.RequestName)
467 Иначе
469   Вызывает Ar.Logf(TEXT("Requested package names:"))
470   Вызывает Ar.Logf(TEXT("===================="))
471   Перебор — for (const auto& Request : UserData->Requests)
473     Вызывает Ar.Logf(TEXT("%d %s"), Request.Priority, *Request.RequestName)
476 Вызывает Ar.Logf(TEXT("===================="))
477 Вызывает Ar.SetSuppressEventTag(bOldSuppress)
```

<a id="sym-1240673"></a>

## FTrackAsyncLoadRequests::DeleteUserData

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 480 · function

```
void FTrackAsyncLoadRequests::DeleteUserData(void * InUserData)
```

AST · строки 480–484

```
482 Объявляет — FUserData* UserData = (FUserData*)InUserData;
483 Операция — delete UserData
```

<a id="sym-1240674"></a>

## FTrackAsyncLoadRequests::TrackRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 486 · function

```
void FTrackAsyncLoadRequests::TrackRequest(const FString & InName,const TCHAR * InPackageToLoadFrom,int32 InPriority)
```

AST · строки 486–498

```
488 Если (CVarTrackAsyncLoadRequests_Enable->GetInt() == 0)
490   Завершает вызов без значения
493 Объявляет — FUserData* UserData = new FUserData;
494 Вызывает UserData->Requests.Emplace(InPackageToLoadFrom ? FString(InPackageToLoadFrom) : InName, InPriority)
496 Объявляет — FScopeLock Lock(&CritSec);
497 Вызывает StackTracker.CaptureStackTrace(CVarTrackAsyncLoadRequests_StackIgnore->GetInt(), (void*)UserData, CVarTrackAsyncLoadRequests_StackLen->GetInt(), CVarTrackAsyncLoadRequests_Dedupe->GetBool())
```

<a id="sym-1240675"></a>

## FTrackAsyncLoadRequests::Reset

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 500 · function

```
void FTrackAsyncLoadRequests::Reset()
```

AST · строки 500–504

```
502 Объявляет — FScopeLock Lock(&CritSec);
503 Вызывает StackTracker.ResetTracking()
```

<a id="sym-1240676"></a>

## FTrackAsyncLoadRequests::DumpRequests

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 506 · function

```
void FTrackAsyncLoadRequests::DumpRequests(bool bReset)
```

AST · строки 506–514

```
508 Объявляет — FScopeLock Lock(&CritSec);
509 Вызывает StackTracker.DumpStackTraces(CVarTrackAsyncLoadRequests_Threshhold->GetInt(), *GLog)
510 Если (bReset)
512   Вызывает StackTracker.ResetTracking()
```

<a id="sym-1240677"></a>

## FTrackAsyncLoadRequests::DumpRequestsToFile

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 516 · function

```
void FTrackAsyncLoadRequests::DumpRequestsToFile(bool bReset)
```

AST · строки 516–530

```
518 Объявляет — FString Filename = FPaths::ProfilingDir() / FString::Printf(TEXT("AsyncLoadRequests_%s.log"), *FDateTime::Now().ToString());
519 Объявляет — FOutputDeviceFile Out(*Filename, true);
520 Вызывает Out.SetSuppressEventTag(true)
522 Вызывает UE_LOGF(LogStreaming, Display, "Dumping async load requests & callstacks to %ls", *Filename)
524 Объявляет — FScopeLock Lock(&CritSec);
525 Вызывает StackTracker.DumpStackTraces(CVarTrackAsyncLoadRequests_Threshhold->GetInt(), Out)
526 Если (bReset)
528   Вызывает StackTracker.ResetTracking()
```

<a id="sym-1240678"></a>

## FTrackAsyncLoadRequests::DumpRequestsAfterCsvProfiling

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 533 · function

```
void FTrackAsyncLoadRequests::DumpRequestsAfterCsvProfiling()
```

AST · строки 533–539

```
535 Если (CVarTrackAsyncLoadRequests_DumpAfterCsvProfiling->GetInt() > 0)
537   Вызывает DumpRequestsToFile(false)
```

<a id="sym-1240679"></a>

## __anona67703e50302

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 547 · function

```
__anona67703e50302()
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — []
547 Вызывает FTrackAsyncLoadRequests::Get().Reset()
```

<a id="sym-1240680"></a>

## __anona67703e50402

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 554 · function

```
__anona67703e50402()
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Вызывает FTrackAsyncLoadRequests::Get().DumpRequests(true)
```

<a id="sym-1240681"></a>

## __anona67703e50502

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 561 · function

```
__anona67703e50502()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Вызывает FTrackAsyncLoadRequests::Get().DumpRequestsToFile(true)
```

<a id="sym-1240682"></a>

## GetLoadPackageAsyncPackagePath

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 565 · function

```
FPackagePath GetLoadPackageAsyncPackagePath(FStringView InPackageNameOrFilePath)
```

AST · строки 565–592

```
567 Объявляет — FPackagePath PackagePath;
568 Если (!FPackagePath::TryFromMountedName(InPackageNameOrFilePath, PackagePath))
571   Объявляет — FStringView ExportTextPackagePath;
572   Если (FPackageName::ParseExportTextPath(InPackageNameOrFilePath, nullptr /* OutClassName */, &ExportTextPackagePath))
574     Если (FPackagePath::TryFromMountedName(ExportTextPackagePath, PackagePath))
576       Вызывает UE_LOGF(LogStreaming, Warning, "Deprecation warning: calling LoadPackage with the export text format of a package name (ClassName'PackageName') is deprecated and will be removed in a future release.")
583 Если (PackagePath.IsEmpty())
585   Если (!FPackagePath::TryFromPackageName(InPackageNameOrFilePath, PackagePath))
587     Записывает в PackagePath значение FPackagePath::FromLocalPath(InPackageNameOrFilePath)
591 Возвращает PackagePath
```

<a id="sym-1240683"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 594 · function

```
int32 LoadPackageAsync(const FPackagePath & InPackagePath,FLoadPackageAsyncOptionalParams InOptionalParams)
```

AST · строки 594–602

```
596 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
597 Вызывает UE_CLOGF(!GAsyncLoadingAllowed && !IsInAsyncLoadingThread(), LogStreaming, Fatal, "Requesting async load of \"%ls\" when async loading is not allowed (after shutdown). Please fix higher level code.", *InPackagePath.GetDebugName())
598 Ветка препроцессора — #if DO_TRACK_ASYNC_LOAD_REQUESTS
599   Вызывает FTrackAsyncLoadRequests::Get().TrackRequest(InPackagePath.GetDebugName(), nullptr, InOptionalParams.PackagePriority)
601 Возвращает GetAsyncPackageLoader().LoadPackage(InPackagePath, MoveTemp(InOptionalParams))
```

<a id="sym-1240684"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 604 · function

```
int32 LoadPackageAsync(const FPackagePath & InPackagePath,FName InPackageNameToCreate,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InstancingContext,uint32 LoadFlags)
```

AST · строки 604–619

```
613 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
614 Вызывает UE_CLOGF(!GAsyncLoadingAllowed && !IsInAsyncLoadingThread(), LogStreaming, Fatal, "Requesting async load of \"%ls\" when async loading is not allowed (after shutdown). Please fix higher level code.", *InPackagePath.GetDebugName())
615 Ветка препроцессора — #if DO_TRACK_ASYNC_LOAD_REQUESTS
616   Вызывает FTrackAsyncLoadRequests::Get().TrackRequest(InPackagePath.GetDebugName(), nullptr, InPackagePriority)
618 Возвращает GetAsyncPackageLoader().LoadPackage(InPackagePath, InPackageNameToCreate, InCompletionDelegate, InPackageFlags, InPIEInstanceID, InPackagePriority, InstancingContext, LoadFlags)
```

<a id="sym-1240685"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 621 · function

```
int32 LoadPackageAsync(const FString & InName,const FGuid * InGuid)
```

AST · строки 621–626

```
623 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
624 Объявляет — FPackagePath PackagePath = GetLoadPackageAsyncPackagePath(InName);
625 Возвращает LoadPackageAsync(PackagePath, NAME_None /* InPackageNameToCreate */, FLoadPackageAsyncDelegate(), PKG_None, INDEX_NONE, 0, nullptr)
```

<a id="sym-1240686"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 628 · function

```
int32 LoadPackageAsync(const FString & InName,FLoadPackageAsyncDelegate CompletionDelegate,int32 InPackagePriority,EPackageFlags InPackageFlags,int32 InPIEInstanceID)
```

AST · строки 628–633

```
630 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
631 Объявляет — FPackagePath PackagePath = GetLoadPackageAsyncPackagePath(InName);
632 Возвращает LoadPackageAsync(PackagePath, NAME_None /* InPackageNameToCreate */, CompletionDelegate, InPackageFlags, InPIEInstanceID, InPackagePriority, nullptr)
```

<a id="sym-1240687"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 635 · function

```
int32 LoadPackageAsync(const FString & InName,FLoadPackageAsyncOptionalParams InOptionalParams)
```

AST · строки 635–640

```
637 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
638 Объявляет — FPackagePath PackagePath = GetLoadPackageAsyncPackagePath(InName);
639 Возвращает LoadPackageAsync(PackagePath, MoveTemp(InOptionalParams))
```

<a id="sym-1240688"></a>

## LoadPackageAsync

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 642 · function

```
int32 LoadPackageAsync(const FString & InName,const FGuid * InGuid,const TCHAR * InPackageToLoadFrom,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 642–657

```
644 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
645 Объявляет — FPackagePath PackagePath = GetLoadPackageAsyncPackagePath(InPackageToLoadFrom ? FStringView(InPackageToLoadFrom) : FStringView(InName));
646 Объявляет — FName InPackageNameToCreate;
647 Если (InPackageToLoadFrom)
650   Объявляет — FPackagePath PackagePathToCreate;
651   Если (FPackagePath::TryFromMountedName(InName, PackagePathToCreate))
653     Записывает в InPackageNameToCreate значение PackagePathToCreate.GetPackageFName()
656 Возвращает LoadPackageAsync(PackagePath, InPackageNameToCreate, MoveTemp(InCompletionDelegate), InPackageFlags, InPIEInstanceID, InPackagePriority, InstancingContext)
```

<a id="sym-1240689"></a>

## CancelAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 659 · function

```
void CancelAsyncLoading()
```

AST · строки 659–680

```
661 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
663 Вызывает UE_CLOGF(GetAsyncPackageLoader().IsAsyncLoadingSuspended(), LogStreaming, Fatal, "Cannot Cancel Async Loading while async loading is suspended.")
664 Вызывает GetAsyncPackageLoader().CancelLoading()
666 Если (!IsEngineExitRequested())
668   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
671 Объявляет — const EInternalObjectFlags AsyncFlags = EInternalObjectFlags::Async | EInternalObjectFlags_AsyncLoading;
672 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < GUObjectArray.GetObjectArrayNum(); ++ObjectIndex)
674   Объявляет — FUObjectItem* ObjectItem = &GUObjectArray.GetObjectItemArrayUnsafe()[ObjectIndex];
675   Если (UObject* Obj = static_cast<UObject*>(ObjectItem->GetObject()))
677     Вызывает check(!Obj->HasAnyInternalFlags(AsyncFlags))
```

<a id="sym-1240690"></a>

## GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 682 · function

```
float GetAsyncLoadPercentage(const FName & PackageName)
```

AST · строки 682–686

```
684 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
685 Возвращает GetAsyncPackageLoader().GetAsyncLoadPercentage(PackageName)
```

<a id="sym-1240691"></a>

## NotifyRegistrationEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 688 · function

```
void NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * InRegister,bool InbDynamic,UObject * FinishedObject)
```

AST · строки 688–700

```
690 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
692 Если (GPackageLoader)
694   Вызывает GPackageLoader->NotifyRegistrationEvent(PackageName, Name, NotifyRegistrationType, NotifyRegistrationPhase, InRegister, InbDynamic, FinishedObject)
696 Иначе
698   Вызывает GetEarlyRegistrationEventsRecorder().NotifyRegistrationEvent(PackageName, Name, NotifyRegistrationType, NotifyRegistrationPhase, InRegister, InbDynamic, FinishedObject)
```

<a id="sym-1240692"></a>

## NotifyScriptVersePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 702 · function

```
void NotifyScriptVersePackage(Verse::VPackage * Package)
```

AST · строки 702–706

```
704 Вызывает check(GPackageLoader)
705 Вызывает GPackageLoader->NotifyScriptVersePackage(Package)
```

<a id="sym-1240693"></a>

## NotifyRegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 708 · function

```
void NotifyRegistrationComplete()
```

AST · строки 708–715

```
710 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NotifyRegistrationComplete)
711 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
712 Вызывает GPackageLoader->NotifyRegistrationComplete()
713 Вызывает FlushAsyncLoading()
714 Вызывает GPackageLoader->StartThread()
```

<a id="sym-1240694"></a>

## NotifyUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 717 · function

```
void NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

AST · строки 717–721

```
719 Вызывает LLM_SCOPE(ELLMTag::AsyncLoading)
720 Вызывает GetAsyncPackageLoader().NotifyUnreachableObjects(UnreachableObjects)
```

<a id="sym-1240695"></a>

## ResetAsyncLoadingStats

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 727 · function

```
void ResetAsyncLoadingStats()
```

AST · строки 727–733

```
729 Вызывает check(IsInGameThread())
730 Записывает в GFlushAsyncLoadingTime значение 0.0
731 Записывает в GFlushAsyncLoadingCount значение 0
732 Записывает в GSyncLoadCount значение 0
```

<a id="sym-1240696"></a>

## IsTimeLimitExceededPrint

Source/Runtime/CoreUObject/Private/Serialization/AsyncPackageLoader.cpp, строка 759 · function

```
void IsTimeLimitExceededPrint(double InTickStartTime,double CurrentTime,double LastTestTime,double InTimeLimit,const TCHAR * InLastTypeOfWorkPerformed,UObject * InLastObjectWorkWasPerformedOn)
```

AST · строки 759–785

```
767 Объявляет — static double LastPrintStartTime = -1.0;
769 Если (LastPrintStartTime != InTickStartTime && (CurrentTime - InTickStartTime) > GTimeLimitExceededMinTime && (CurrentTime - InTickStartTime) > (GTimeLimitExceededMultiplier * InTimeLimit))
773   Объявляет — double EstimatedTimeForThisStep = (CurrentTime - InTickStartTime) * 1000.0;
774   Если (LastTestTime > InTickStartTime)
776     Записывает в EstimatedTimeForThisStep значение (CurrentTime - LastTestTime) * 1000.0
778   Записывает в LastPrintStartTime значение InTickStartTime
779   Вызывает UE_LOGF(LogStreaming, Warning, "IsTimeLimitExceeded: %ls %ls Load Time %5.2fms   Last Step Time %5.2fms", InLastTypeOfWorkPerformed ? InLastTypeOfWorkPerformed : TEXT("unknown"), InLastObjectWorkWasPerformedOn ? *InLastObjectWorkWasPerformedOn->GetFullName() : TEXT("nullptr"), (CurrentTime - InTickStartTime) * 1000, EstimatedTimeForThisStep)
```

<a id="sym-1240697"></a>

## UE::PackageWriter::Private::BaseCreateLinkerArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 19 · function

```
TUniquePtr<FLargeMemoryWriter> UE::PackageWriter::Private::BaseCreateLinkerArchive(FName PackageName,UObject * Asset,uint16)
```

AST · строки 19–25

```
23 Объявляет — bool bIsPersistent = false;
24 Возвращает TUniquePtr<FLargeMemoryWriter>(new FLargeMemoryWriter(0, bIsPersistent, *PackageName.ToString()))
```

<a id="sym-1240698"></a>

## UE::PackageWriter::Private::BaseCreateLinkerExportsArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 27 · function

```
TUniquePtr<FLargeMemoryWriter> UE::PackageWriter::Private::BaseCreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16)
```

AST · строки 27–32

```
30 Объявляет — const bool bPersistent = true;
31 Возвращает MakeUnique<FLargeMemoryWriter>(0, bPersistent, *PackageName.ToString())
```

<a id="sym-1240699"></a>

## UE::PackageWriter::Private::WriteToFile

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 36 · function

```
void UE::PackageWriter::Private::WriteToFile(const FString & Filename,const FCompositeBuffer & Buffer)
```

AST с фрагментами · строки 36–103

```
38 Объявляет — IFileManager& FileManager = IFileManager::Get();
40 Операция — struct FFailureReason { uint32 LastErrorCode = 0; bool bSizeMatchFailed = false; int64 ExpectedSize = 0; int64 ActualSize = 0; bool bArchiveError = false; }
48 Объявляет — TOptional<FFailureReason> FailureReason;
50 Цикл — for (int32 Tries = 0; Tries < 3; ++Tries)
52   Объявляет — FArchive* Ar = FileManager.CreateFileWriter(*Filename);
53   Если (!Ar)
55     Если (!FailureReason)
57       Записывает в FailureReason значение FFailureReason{ FPlatformMisc::GetLastError(), false }
59     Переходит к следующей итерации — continue;
62   Объявляет — int64 DataSize = 0;
63   Перебор — for (const FSharedBuffer& Segment : Buffer.GetSegments())
65     Объявляет — int64 SegmentSize = static_cast<int64>(Segment.GetSize());
66     Вызывает Ar->Serialize(const_cast<void*>(Segment.GetData()), SegmentSize)
67     Обновляет DataSize операцией += с SegmentSize
69   Объявляет — bool bArchiveError = Ar->IsError();
70   Операция — delete Ar
72   Объявляет — int64 ActualSize = FileManager.FileSize(*Filename);
73   Если (ActualSize != DataSize)
75     Если (!FailureReason)
77       Записывает в FailureReason значение FFailureReason{ 0, true, DataSize, ActualSize, bArchiveError }
79     Вызывает FileManager.Delete(*Filename)
80     Переходит к следующей итерации — continue;
82   Завершает вызов без значения
85 Объявляет — FString ReasonText;
86 Если (FailureReason && FailureReason->bSizeMatchFailed)
88   Записывает в ReasonText значение FString::Printf(TEXT("Unexpected file size. Tried to write %" INT64_FMT " but resultant size was %" INT64_FMT ".%s") TEXT(" Another operation is modifying the file, or the write operation failed to write completely."), FailureReason->ExpectedSize, FailureReason->ActualSize, FailureReason->bArchiveError ? TEXT(" Ar->Serialize failed.") : TEXT(""))
92 Иначе
92   Если (FailureReason && FailureReason->LastErrorCode != 0)
94     Объявляет — TCHAR LastErrorText[1024];
95     Вызывает FPlatformMisc::GetSystemErrorMessage(LastErrorText, UE_ARRAY_COUNT(LastErrorText), FailureReason->LastErrorCode)
96     Записывает в ReasonText значение LastErrorText
98   Иначе
100     Записывает в ReasonText значение TEXT("Unknown failure reason.")
102 Вызывает UE_LOGF(LogSavePackage, Fatal, "SavePackage Async write %ls failed: %ls", *Filename, *ReasonText)
```

<a id="sym-1240700"></a>

## UE::PackageWriter::Private::HashAndWrite

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 105 · function

```
void UE::PackageWriter::Private::HashAndWrite(const UE::PackageWriter::Private::FWriteFileData & FileData,FMD5 & AccumulatedHash,const TRefCountPtr<FPackageHashes> & PackageHashes,IPackageWriter::EWriteOptions WriteOptions)
```

AST · строки 105–152

```
109 Если (EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::ComputeHash) && FileData.bContributeToHash)
111   Перебор — for (const FSharedBuffer& Segment : FileData.Buffer.GetSegments())
113     Вызывает AccumulatedHash.Update(static_cast<const uint8*>(Segment.GetData()), Segment.GetSize())
116   Если (FileData.ChunkId.IsValid())
118     Объявляет — FBlake3 ChunkHash;
119     Перебор — for (const FSharedBuffer& Segment : FileData.Buffer.GetSegments())
121       Вызывает ChunkHash.Update(static_cast<const uint8*>(Segment.GetData()), Segment.GetSize())
123     Объявляет — FIoHash FinalHash(ChunkHash.Finalize());
124     Вызывает PackageHashes->ChunkHashes.Add(FileData.ChunkId, FinalHash)
128 Если ((FileData.bIsSidecar && EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::WriteSidecars)) || (!FileData.bIsSidecar && EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::WritePackage)))
131   Объявляет — const FString* WriteFilename = &FileData.Filename;
132   Объявляет — FString FilenameBuffer;
133   Если (EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::SaveForDiff))
135     Записывает в FilenameBuffer значение FPaths::Combine(FPaths::GetPath(FileData.Filename), FPaths::GetBaseFilename(FileData.Filename) + TEXT("_ForDiff") + FPaths::GetExtension(FileData.Filename, true))
138     Записывает в WriteFilename значение &FilenameBuffer
140   Вызывает WriteToFile(*WriteFilename, FileData.Buffer)
142   Если (FileData.Regions.Num() > 0)
144     Объявляет — TArray<uint8> Memory;
145     Объявляет — FMemoryWriter Ar(Memory);
146     Вызывает FFileRegion::SerializeFileRegions(Ar, const_cast<TArray<FFileRegion>&>(FileData.Regions))
148     Вызывает WriteToFile(*WriteFilename + FFileRegion::RegionsFileExtension, FCompositeBuffer(FSharedBuffer::MakeView(Memory.GetData(), Memory.Num())))
```

<a id="sym-1240701"></a>

## FBasePackageWriter::CreateLinkerArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 158 · function

```
TUniquePtr<FLargeMemoryWriter> FBasePackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Возвращает результат UE::PackageWriter::Private::BaseCreateLinkerArchive с аргументами PackageName, Asset, MultiOutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–162

```
161 Возвращает UE::PackageWriter::Private::BaseCreateLinkerArchive(PackageName, Asset, MultiOutputIndex)
```

<a id="sym-1240702"></a>

## FBasePackageWriter::CreateLinkerExportsArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 164 · function

```
TUniquePtr<FLargeMemoryWriter> FBasePackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Возвращает результат UE::PackageWriter::Private::BaseCreateLinkerExportsArchive с аргументами PackageName, Asset, MultiOutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–168

```
167 Возвращает UE::PackageWriter::Private::BaseCreateLinkerExportsArchive(PackageName, Asset, MultiOutputIndex)
```

<a id="sym-1240703"></a>

## FBaseCookedPackageWriter::CreateLinkerArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 170 · function

```
TUniquePtr<FLargeMemoryWriter> FBaseCookedPackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Возвращает результат UE::PackageWriter::Private::BaseCreateLinkerArchive с аргументами PackageName, Asset, MultiOutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–174

```
173 Возвращает UE::PackageWriter::Private::BaseCreateLinkerArchive(PackageName, Asset, MultiOutputIndex)
```

<a id="sym-1240704"></a>

## FBaseCookedPackageWriter::CreateLinkerExportsArchive

Source/Runtime/CoreUObject/Private/Serialization/BasePackageWriter.cpp, строка 176 · function

```
TUniquePtr<FLargeMemoryWriter> FBaseCookedPackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Возвращает результат UE::PackageWriter::Private::BaseCreateLinkerExportsArchive с аргументами PackageName, Asset, MultiOutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–180

```
179 Возвращает UE::PackageWriter::Private::BaseCreateLinkerExportsArchive(PackageName, Asset, MultiOutputIndex)
```

<a id="sym-1240705"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 38 · function

```
FStringBuilderBase & LexToString(EBulkDataFlags Flags,FStringBuilderBase & Sb)
```

Границы Ctags с фрагментами · строки 38–87

```
40 Операция — #define TEST_AND_ADD_FLAG(Sb, Flags, Contains)\ {\ if ((uint32(Flags) & uint32(Contains)) == uint32(Contains))\ {\ if (Sb.Len())\ {\ Sb.Append(TEXT("|"));\ }\ Sb.Append(TEXT(#Contains));\ }\ }
52 Если (uint32(Flags) == BULKDATA_None)
54   Вызывает Sb.Append("BULKDATA_None")
55   Возвращает Sb
58 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_PayloadAtEndOfFile)
59 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_SerializeCompressedZLIB)
60 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_ForceSingleElementSerialization)
61 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_SingleUse)
62 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_ForceInlinePayload)
63 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_SerializeCompressed)
64 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_PayloadInSeparateFile)
65 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_Force_NOT_InlinePayload)
66 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_OptionalPayload)
67 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_MemoryMappedPayload)
68 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_Size64Bit)
69 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_DuplicateNonOptionalPayload)
70 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_NoOffsetFixUp)
71 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_WorkspaceDomainPayload)
72 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_LazyLoadable)
73 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_UsesIoDispatcher)
74 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_DataIsMemoryMapped)
75 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_HasAsyncReadPending);
77 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_AlwaysAllowDiscard);
79 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_BadDataVersion);
81 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_ForceStreamPayload)
82 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_SerializeCompressedBitWindow)
83 Вызывает TEST_AND_ADD_FLAG(Sb, Flags, BULKDATA_Unused)
84 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Sb;
```

<a id="sym-1240706"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 89 · function

```
FString LexToString(EBulkDataFlags Flags)
```

AST · строки 89–93

```
91 Объявляет — TStringBuilder<256> Sb;
92 Возвращает LexToString(Flags, Sb).ToString()
```

<a id="sym-1240707"></a>

## GetIoChunkTypeFromFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 95 · function

```
EIoChunkType GetIoChunkTypeFromFlags(EBulkDataFlags Flags)
```

AST · строки 95–113

```
97 Если (!FBulkData::HasFlags(Flags, BULKDATA_PayloadAtEndOfFile))
99   Возвращает EIoChunkType::ExportBundleData
102 Если (FBulkData::HasFlags(Flags, BULKDATA_OptionalPayload))
104   Возвращает EIoChunkType::OptionalBulkData
107 Если (FBulkData::HasFlags(Flags, BULKDATA_MemoryMappedPayload))
109   Возвращает EIoChunkType::MemoryMappedBulkData
112 Возвращает EIoChunkType::BulkData
```

<a id="sym-1240708"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 117 · function

```
FIoFilenameHash MakeIoFilenameHash(const FPackagePath & PackagePath)
```

AST · строки 117–129

```
119 Если (!PackagePath.IsEmpty())
121   Объявляет — FString BaseFileName = PackagePath.GetLocalBaseFilenameWithPath().ToLower();
122   Объявляет — const FIoFilenameHash Hash = FCrc::StrCrc32<TCHAR>(*BaseFileName);
123   Возвращает Hash != INVALID_IO_FILENAME_HASH ? Hash : FALLBACK_IO_FILENAME_HASH
125 Иначе
127   Возвращает INVALID_IO_FILENAME_HASH
```

<a id="sym-1240709"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 131 · function

```
FIoFilenameHash MakeIoFilenameHash(const FString & Filename)
```

AST · строки 131–143

```
133 Если (!Filename.IsEmpty())
135   Объявляет — FString BaseFileName = FPaths::GetBaseFilename(Filename).ToLower();
136   Объявляет — const FIoFilenameHash Hash = FCrc::StrCrc32<TCHAR>(*BaseFileName);
137   Возвращает Hash != INVALID_IO_FILENAME_HASH ? Hash : FALLBACK_IO_FILENAME_HASH
139 Иначе
141   Возвращает INVALID_IO_FILENAME_HASH
```

<a id="sym-1240710"></a>

## MakeIoFilenameHash

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 145 · function

```
FIoFilenameHash MakeIoFilenameHash(const FIoChunkId & ChunkID)
```

AST · строки 145–156

```
147 Если (ChunkID.IsValid())
149   Объявляет — const FIoFilenameHash Hash = GetTypeHash(ChunkID);
150   Возвращает Hash != INVALID_IO_FILENAME_HASH ? Hash : FALLBACK_IO_FILENAME_HASH
152 Иначе
154   Возвращает INVALID_IO_FILENAME_HASH
```

<a id="sym-1240711"></a>

## UE::BulkData::Private::OpenReadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 164 · prototype

```
bool UE::BulkData::Private::OpenReadBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,EAsyncIOPriorityAndFlags Priority,TFunction<void (FArchive & Ar)> && Read)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240873)

Комментарий исходника

```
Open the bulk data chunk fo reading.
```

<a id="sym-1240712"></a>

## UE::BulkData::Private::OpenAsyncReadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 173 · prototype

```
TUniquePtr<IAsyncReadFileHandle> UE::BulkData::Private::OpenAsyncReadBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,uint64 ChunkSize,uint64 AvailableChunkSize)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240874)

Комментарий исходника

```
Open async read file handle for the specified bulk data chunk ID.
```

<a id="sym-1240713"></a>

## UE::BulkData::Private::CreateStreamingRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 180 · prototype

```
TUniquePtr<IBulkDataIORequest> UE::BulkData::Private::CreateStreamingRequest(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * CompleteCallback,uint8 * UserSuppliedMemory)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240876)

Комментарий исходника

```
Create bulk data streaming request.
```

<a id="sym-1240714"></a>

## UE::BulkData::Private::TryMemoryMapBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 190 · prototype

```
bool UE::BulkData::Private::TryMemoryMapBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,FIoMappedRegion & OutRegion)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240877)

Комментарий исходника

```
Try memory map the chunk specified by the bulk data ID.
```

<a id="sym-1240715"></a>

## UE::BulkData::Private::SerializeAsInt32

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 199 · function

```
FArchive & UE::BulkData::Private::SerializeAsInt32(FArchive & Ar,int64 & Value)
```

Границы Ctags · строки 199–207

```
201 Вызывает check(!Ar.IsSaving() || (MIN_int32 <= Value && Value <= MAX_int32))
202 Объявляет — int32 ValueAsInt32 = static_cast<int32>(Value);
203 Операция — Ar << ValueAsInt32
204 Записывает в Value значение ValueAsInt32
206 Возвращает Ar
```

<a id="sym-1240716"></a>

## UE::BulkData::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 211 · function

```
FArchive & UE::BulkData::Private::operator <<(FArchive & Ar,FBulkMetaResource & BulkMeta)
```

Границы Ctags с фрагментами · строки 211–276

```
213 Если (Ar.IsSaving() && BulkMeta.SizeOnDisk >= (1LL << 31))
215   Вызывает FBulkData::SetBulkDataFlagsOn(BulkMeta.Flags, BULKDATA_Size64Bit)
218 Операция — Ar << BulkMeta.Flags
220 Если (UNLIKELY(BulkMeta.Flags & BULKDATA_Size64Bit))
222   Операция — Ar << BulkMeta.ElementCount
223   Операция — Ar << BulkMeta.SizeOnDisk
224   Операция — Ar << BulkMeta.Offset
225   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
240   Если (BulkMeta.Flags & BULKDATA_DuplicateNonOptionalPayload)
242     Операция — Ar << BulkMeta.DuplicateFlags
243     Операция — Ar << BulkMeta.DuplicateSizeOnDisk
244     Операция — Ar << BulkMeta.DuplicateOffset
247 Иначе
249   Вызывает SerializeAsInt32(Ar, BulkMeta.ElementCount)
250   Вызывает SerializeAsInt32(Ar, BulkMeta.SizeOnDisk)
251   Операция — Ar << BulkMeta.Offset
253   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
267   Если (BulkMeta.Flags & BULKDATA_DuplicateNonOptionalPayload)
269     Операция — Ar << BulkMeta.DuplicateFlags
270     Вызывает SerializeAsInt32(Ar, BulkMeta.DuplicateSizeOnDisk)
271     Операция — Ar << BulkMeta.DuplicateOffset
275 Возвращает Ar
```

<a id="sym-1240717"></a>

## UE::BulkData::Private::GetDebugNameFromArchive

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 285 · function

```
FString UE::BulkData::Private::GetDebugNameFromArchive(FArchive & Ar)
```

AST · строки 285–295

```
287 Если (FLinkerLoad* LinkerLoad = Cast<FLinkerLoad>(Ar.GetLinker()))
289   Возвращает LinkerLoad->GetDebugName()
291 Иначе
293   Возвращает TEXT("Unknown")
```

<a id="sym-1240718"></a>

## UE::BulkData::Private::FBulkMetaData::FromSerialized

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 297 · function

```
bool UE::BulkData::Private::FBulkMetaData::FromSerialized(FArchive & Ar,int64 ElementSize,FBulkMetaData & OutMetaData,int64 & OutDuplicateOffset)
```

AST с фрагментами · строки 297–362

```
299 Вызывает check(Ar.IsLoading())
305 Записывает в OutMetaData значение FBulkMetaData()
307 Если (Ar.IsError())
309   Возвращает false
312 Объявляет — FBulkMetaResource Resource;
313 Операция — Ar << Resource
315 Если (Ar.IsError())
319   Вызывает UE_LOGF(LogSerialization, Fatal, "Bulkdata error when serializing '%ls', could not serialize FBulkMetaResource correctly", *GetDebugNameFromArchive(Ar))
320   Возвращает false
323 Если (Resource.ElementCount > 0)
325   Объявляет — const FGuardedInt64 MetadataSize = FGuardedInt64(Resource.ElementCount) * ElementSize;
326   Если (MetadataSize.IsValid())
328     Вызывает OutMetaData.SetSize(MetadataSize.Get(0))
330   Иначе
335     Вызывает Ar.SetError()
337     Вызывает UE_LOG(LogSerialization, Fatal, TEXT("Bulkdata error when serializing '%s', ElementCount (%" INT64_FMT ") and ElementSize (%" INT64_FMT ") would cause an int64 overflow"), *GetDebugNameFromArchive(Ar), Resource.ElementCount, ElementSize)
343     Возвращает false
347 Вызывает OutMetaData.SetSizeOnDisk(Resource.SizeOnDisk)
348 Вызывает OutMetaData.SetOffset(Resource.Offset)
349 Вызывает OutMetaData.SetFlags(Resource.Flags)
351 Вызывает check(Resource.ElementCount < 0 || OutMetaData.GetSize() == Resource.ElementCount * ElementSize)
352 Вызывает check(OutMetaData.GetOffset() == Resource.Offset)
353 Вызывает check(OutMetaData.GetFlags() == Resource.Flags)
355 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
356   Вызывает check(Resource.ElementCount < 0 || OutMetaData.GetSizeOnDisk() == Resource.SizeOnDisk)
359 Записывает в OutDuplicateOffset значение Resource.DuplicateOffset
361 Возвращает true
```

<a id="sym-1240719"></a>

## UE::BulkData::Private::FBulkMetaData::GetOffsetAndLength

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 364 · function

```
FIoOffsetAndLength UE::BulkData::Private::FBulkMetaData::GetOffsetAndLength() const
```

AST · строки 364–372

```
366 Объявляет — const uint64 Offset = GetOffset();
367 Объявляет — const uint64 Size = GetSize();
369 Возвращает Offset >= 0 && Size > 0 ? FIoOffsetAndLength(static_cast<int64>(Offset), static_cast<int64>(Size)) : FIoOffsetAndLength()
```

<a id="sym-1240720"></a>

## FBulkData::FAllocatedPtr::Free

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 380 · function

```
void FBulkData::FAllocatedPtr::Free(FBulkData * Owner)
```

Границы Ctags · строки 380–392

```
382 Если (!Owner->IsDataMemoryMapped())
384   Вызывает FMemory::Free(Allocation.RawData)
385   Записывает в Allocation.RawData значение nullptr
387 Иначе
389   Операция — delete Allocation.MemoryMappedData
390   Записывает в Allocation.MemoryMappedData значение nullptr
```

<a id="sym-1240721"></a>

## FBulkData::FAllocatedPtr::ReallocateData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 394 · function

```
void * FBulkData::FAllocatedPtr::ReallocateData(FBulkData * Owner,int64 SizeInBytes)
```

Границы Ctags · строки 394–401

```
396 Вызывает checkf(!Owner->IsDataMemoryMapped(), TEXT("Trying to reallocate a memory mapped BulkData object without freeing it first!"))
398 Записывает в Allocation.RawData значение FMemory::Realloc(Allocation.RawData, SizeInBytes, DEFAULT_ALIGNMENT)
400 Возвращает Allocation.RawData
```

<a id="sym-1240722"></a>

## FBulkData::FAllocatedPtr::SetData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 403 · function

```
void FBulkData::FAllocatedPtr::SetData(FBulkData * Owner,void * Buffer)
```

Границы Ctags · строки 403–408

```
405 Вызывает checkf(Allocation.RawData == nullptr, TEXT("Trying to assign a BulkData object without freeing it first!"))
407 Записывает в Allocation.RawData значение Buffer
```

<a id="sym-1240723"></a>

## FBulkData::FAllocatedPtr::SetMemoryMappedData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 410 · function

```
void FBulkData::FAllocatedPtr::SetMemoryMappedData(FBulkData * Owner,IMappedFileHandle * MappedHandle,IMappedFileRegion * MappedRegion)
```

Границы Ctags · строки 410–416

```
412 Вызывает checkf(Allocation.MemoryMappedData == nullptr, TEXT("Trying to assign a BulkData object without freeing it first!"))
413 Записывает в Allocation.MemoryMappedData значение new FOwnedBulkDataPtr(MappedHandle, MappedRegion)
415 Вызывает Owner->SetBulkDataFlags(BULKDATA_DataIsMemoryMapped)
```

<a id="sym-1240724"></a>

## FBulkData::FAllocatedPtr::GetAllocationForWrite

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 418 · function

```
void * FBulkData::FAllocatedPtr::GetAllocationForWrite(const FBulkData * Owner) const
```

Границы Ctags · строки 418–428

```
420 Если (!Owner->IsDataMemoryMapped())
422   Возвращает Allocation.RawData
424 Иначе
426   Возвращает nullptr
```

<a id="sym-1240725"></a>

## FBulkData::FAllocatedPtr::GetAllocationReadOnly

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 430 · function

```
const void * FBulkData::FAllocatedPtr::GetAllocationReadOnly(const FBulkData * Owner) const
```

Границы Ctags · строки 430–444

```
432 Если (!Owner->IsDataMemoryMapped())
434   Возвращает Allocation.RawData
436 Иначе
436   Если (Allocation.MemoryMappedData != nullptr)
438     Возвращает Allocation.MemoryMappedData->GetPointer()
440   Иначе
442     Возвращает nullptr
```

<a id="sym-1240726"></a>

## FBulkData::FAllocatedPtr::StealFileMapping

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 446 · function

```
FOwnedBulkDataPtr * FBulkData::FAllocatedPtr::StealFileMapping(FBulkData * Owner)
```

Границы Ctags · строки 446–462

```
448 Объявляет — FOwnedBulkDataPtr* Ptr;
449 Если (!Owner->IsDataMemoryMapped())
451   Записывает в Ptr значение new FOwnedBulkDataPtr(Allocation.RawData)
453 Иначе
455   Записывает в Ptr значение Allocation.MemoryMappedData
456   Вызывает Owner->ClearBulkDataFlags(BULKDATA_DataIsMemoryMapped)
459 Записывает в Allocation.RawData значение nullptr
461 Возвращает Ptr
```

<a id="sym-1240727"></a>

## FBulkData::FAllocatedPtr::Swap

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 464 · function

```
void FBulkData::FAllocatedPtr::Swap(FBulkData * Owner,void ** DstBuffer)
```

Границы Ctags · строки 464–482

```
466 Если (!Owner->IsDataMemoryMapped())
468   Вызывает ::Swap(*DstBuffer, Allocation.RawData)
470 Иначе
472   Объявляет — const int64 DataSize = Owner->GetBulkDataSize();
474   Записывает в *DstBuffer значение FMemory::Malloc(DataSize, DEFAULT_ALIGNMENT)
475   Вызывает FMemory::Memcpy(*DstBuffer, Allocation.MemoryMappedData->GetPointer(), DataSize)
477   Операция — delete Allocation.MemoryMappedData
478   Записывает в Allocation.MemoryMappedData значение nullptr
480   Вызывает Owner->ClearBulkDataFlags(BULKDATA_DataIsMemoryMapped)
```

<a id="sym-1240728"></a>

## FThreadSafeBulkDataToObjectMap::Get

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 495 · function

```
FThreadSafeBulkDataToObjectMap & FThreadSafeBulkDataToObjectMap::Get()
```

Границы Ctags · строки 495–499

```
497 Объявляет — static FThreadSafeBulkDataToObjectMap Instance;
498 Возвращает Instance
```

<a id="sym-1240729"></a>

## FThreadSafeBulkDataToObjectMap::Add

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 501 · function

```
void FThreadSafeBulkDataToObjectMap::Add(FBulkData * Key,UObject * Value)
```

AST · строки 501–505

```
503 Объявляет — FScopeLock ScopeLock(&CriticalSection);
504 Вызывает BulkDataToObjectMap.Add(Key,Value)
```

<a id="sym-1240730"></a>

## FThreadSafeBulkDataToObjectMap::Remove

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 507 · function

```
void FThreadSafeBulkDataToObjectMap::Remove(FBulkData * Key)
```

AST · строки 507–511

```
509 Объявляет — FScopeLock ScopeLock(&CriticalSection);
510 Вызывает BulkDataToObjectMap.Remove(Key)
```

<a id="sym-1240731"></a>

## FThreadSafeBulkDataToObjectMap::GetLock

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 513 · function

```
FCriticalSection & FThreadSafeBulkDataToObjectMap::GetLock()
```

Границы Ctags · строки 513–516

```
515 Возвращает CriticalSection
```

<a id="sym-1240732"></a>

## FThreadSafeBulkDataToObjectMap::GetIterator

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 518 · function

```
const TMap<FBulkData *,UObject * >::TConstIterator FThreadSafeBulkDataToObjectMap::GetIterator() const
```

Возвращает результат BulkDataToObjectMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает BulkDataToObjectMap.CreateConstIterator()
```

<a id="sym-1240733"></a>

## FObjectAndSize::FObjectAndSize

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 536 · function

```
FObjectAndSize::FObjectAndSize(const UObject * InObject,int64 InSize)
```

AST · строки 536–539

```
537 Инициализирует — : Object( InObject ) , Size( InSize )
539 Пустое тело функции.
```

<a id="sym-1240734"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 548 · function

```
uint32 GetTypeHash(const FBulkData * BulkData)
```

Возвращает результат PointerHash с аргументами BulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает PointerHash(BulkData)
```

<a id="sym-1240735"></a>

## FOwnedBulkDataPtr::~FOwnedBulkDataPtr

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 555 · function

```
FOwnedBulkDataPtr::~FOwnedBulkDataPtr()
```

AST · строки 555–569

```
557 Если (AllocatedData)
559   Вызывает FMemory::Free(AllocatedData)
561 Иначе
563   Если (MappedRegion || MappedHandle)
565     Операция — delete MappedRegion
566     Операция — delete MappedHandle
```

<a id="sym-1240736"></a>

## FOwnedBulkDataPtr::GetPointer

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 571 · function

```
const void * FOwnedBulkDataPtr::GetPointer()
```

AST · строки 571–575

```
574 Возвращает AllocatedData ? AllocatedData : (MappedRegion ? MappedRegion->GetMappedPtr() : nullptr)
```

<a id="sym-1240737"></a>

## FBulkData::FBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 582 · function

```
FBulkData::FBulkData(const FBulkData & Other)
```

AST · строки 582–589

```
584 Записывает в *this значение Other
586 Ветка препроцессора — #if TRACK_BULKDATA_USE
587   Вызывает FThreadSafeBulkDataToObjectMap::Get().Add( this, NULL )
```

<a id="sym-1240738"></a>

## FBulkData::~FBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 594 · function

```
FBulkData::~FBulkData()
```

AST · строки 594–613

```
596 Вызывает check(IsUnlocked())
599 Вызывает FreeData()
601 Ветка препроцессора — #if WITH_EDITOR
603   Если ( AttachedAr )
605     Вызывает AttachedAr->DetachBulkData( this, false )
606     Вызывает check( AttachedAr == nullptr )
610 Ветка препроцессора — #if TRACK_BULKDATA_USE
611   Вызывает FThreadSafeBulkDataToObjectMap::Get().Remove( this )
```

<a id="sym-1240739"></a>

## FBulkData::operator =

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 620 · function

```
FBulkData & FBulkData::operator =(const FBulkData & Other)
```

Границы Ctags · строки 620–648

```
622 Вызывает checkf(IsUnlocked(), TEXT("Attempting to modify a BulkData object that is locked"))
623 Вызывает checkf(Other.BulkMeta.GetLockStatus() != LOCKSTATUS_ReadWriteLock, TEXT("Attempting to read from a BulkData object that is locked for write"))
625 Вызывает RemoveBulkData()
627 Записывает в BulkMeta значение Other.BulkMeta
628 Записывает в BulkChunkId значение Other.BulkChunkId
630 Если (!Other.IsDataMemoryMapped() || !Other.IsInSeparateFile())
632   Если (const void* Src = Other.GetDataBufferReadOnly())
634     Объявляет — void* Dst = ReallocateData(GetBulkDataSize());
635     Вызывает FMemory::Memcpy(Dst, Src, GetBulkDataSize())
638 Иначе
640   Объявляет — FIoMappedRegion MappedRegion;
641   Если (UE::BulkData::Private::TryMemoryMapBulkData(BulkMeta, BulkChunkId, BulkMeta.GetOffset(), BulkMeta.GetSize(), MappedRegion))
643     Вызывает DataAllocation.SetMemoryMappedData(this, MappedRegion.MappedFileHandle, MappedRegion.MappedFileRegion)
647 Возвращает *this
```

<a id="sym-1240740"></a>

## FBulkData::DumpBulkDataUsage

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 659 · function

```
void FBulkData::DumpBulkDataUsage(FOutputDevice & Log)
```

AST с фрагментами · строки 659–735

```
661 Ветка препроцессора — #if TRACK_BULKDATA_USE
663   Объявляет — TArray<FObjectAndSize> PerObjectSizeArray;
664   Объявляет — TArray<FObjectAndSize> PerClassSizeArray;
667   Объявляет — FScopeLock Lock(&FThreadSafeBulkDataToObjectMap::Get().GetLock());
670   Цикл — for( auto It(FThreadSafeBulkDataToObjectMap::Get().GetIterator()); It; ++It )
672     Объявляет — const FBulkData* BulkData = It.Key();
673     Объявляет — const UObject* Owner = It.Value();
675     Если ( Owner && BulkData->IsBulkDataLoaded() && BulkData->GetBulkDataSize() > 0 )
678       Вызывает PerObjectSizeArray.Add( FObjectAndSize( Owner, BulkData->GetBulkDataSize() ) )
681       Объявляет — bool bFoundExistingPerClassSize = false;
683       Цикл — for( int32 PerClassIndex=0; PerClassIndex<PerClassSizeArray.Num(); PerClassIndex++ )
685         Объявляет — FObjectAndSize& PerClassSize = PerClassSizeArray[ PerClassIndex ];
687         Если ( PerClassSize.Object == Owner->GetClass() )
689           Обновляет PerClassSize.Size операцией += с BulkData->GetBulkDataSize()
690           Записывает в bFoundExistingPerClassSize значение true
691           Выходит из ближайшего цикла или switch — break;
695       Если ( !bFoundExistingPerClassSize )
697         Вызывает PerClassSizeArray.Add( FObjectAndSize( Owner->GetClass(), BulkData->GetBulkDataSize() ) )
704   Операция — struct FCompareFObjectAndSize { FORCEINLINE bool operator()( const FObjectAndSize& A, const FObjectAndSize& B ) const { return B.Size < A.Size; } }
713   Вызывает PerObjectSizeArray.Sort( FCompareFObjectAndSize() )
714   Вызывает PerClassSizeArray.Sort( FCompareFObjectAndSize() )
717   Вызывает UE_LOGF(LogSerialization, Log, "")
718   Вызывает UE_LOGF(LogSerialization, Log, "Per class summary of bulk data use:")
719   Цикл — for( int32 PerClassIndex=0; PerClassIndex<PerClassSizeArray.Num(); PerClassIndex++ )
721     Объявляет — const FObjectAndSize& PerClassSize = PerClassSizeArray[ PerClassIndex ];
722     Вызывает Log.Logf( TEXT("  %5lld KByte of bulk data for Class %s"), PerClassSize.Size / 1024, *PerClassSize.Object->GetPathName() )
724   Вызывает UE_LOGF(LogSerialization, Log, "")
725   Вызывает UE_LOGF(LogSerialization, Log, "Detailed per object stats of bulk data use:")
726   Цикл — for( int32 PerObjectIndex=0; PerObjectIndex<PerObjectSizeArray.Num(); PerObjectIndex++ )
728     Объявляет — const FObjectAndSize& PerObjectSize = PerObjectSizeArray[ PerObjectIndex ];
729     Вызывает Log.Logf( TEXT("  %5lld KByte of bulk data for %s"), PerObjectSize.Size / 1024, *PerObjectSize.Object->GetFullName() )
731   Вызывает UE_LOGF(LogSerialization, Log, "")
732   Ветка препроцессора — #else
733     Вызывает UE_LOGF(LogSerialization, Log, "Please recompiled with TRACK_BULKDATA_USE set to 1 in UnBulkData.cpp.")
```

<a id="sym-1240741"></a>

## FBulkData::DumpBulkDataUsage::FCompareFObjectAndSize::operator ()

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 706 · function

```
bool FBulkData::DumpBulkDataUsage::FCompareFObjectAndSize::operator ()(const FObjectAndSize & A,const FObjectAndSize & B) const
```

Результат определяет оператор < для левого операнда B.Size и правого операнда A.Size.

AST · строки 706–709

```
708 Возвращает B.Size < A.Size
```

<a id="sym-1240742"></a>

## FBulkData::GetBulkDataSize

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 747 · function

```
int64 FBulkData::GetBulkDataSize() const
```

Возвращает результат BulkMeta.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает BulkMeta.GetSize()
```

<a id="sym-1240743"></a>

## FBulkData::GetBulkDataSizeOnDisk

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 758 · function

```
int64 FBulkData::GetBulkDataSizeOnDisk() const
```

Возвращает результат BulkMeta.GetSizeOnDisk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает BulkMeta.GetSizeOnDisk()
```

<a id="sym-1240744"></a>

## FBulkData::GetBulkDataOffsetInFile

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 767 · function

```
int64 FBulkData::GetBulkDataOffsetInFile() const
```

Возвращает результат BulkMeta.GetOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает BulkMeta.GetOffset()
```

<a id="sym-1240745"></a>

## FBulkData::IsStoredCompressedOnDisk

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 776 · function

```
bool FBulkData::IsStoredCompressedOnDisk() const
```

Возвращает результат BulkMeta.HasAnyFlags с аргументами BULKDATA_SerializeCompressed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает BulkMeta.HasAnyFlags(BULKDATA_SerializeCompressed)
```

<a id="sym-1240746"></a>

## FBulkData::CanLoadFromDisk

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 781 · function

```
bool FBulkData::CanLoadFromDisk() const
```

AST · строки 781–788

```
783 Ветка препроцессора — #if WITH_EDITOR
784   Возвращает AttachedAr != nullptr || BulkChunkId.IsValid()
785   Ветка препроцессора — #else
786     Возвращает BulkChunkId.IsValid()
```

<a id="sym-1240747"></a>

## FBulkData::DoesExist

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 790 · function

```
bool FBulkData::DoesExist() const
```

AST · строки 790–799

```
792 Ветка препроцессора — #if !ALLOW_OPTIONAL_DATA
793   Если (IsOptional())
795     Возвращает false
798 Возвращает FIoDispatcher::Get().DoesChunkExist(BulkChunkId, BulkMeta.GetOffsetAndLength())
```

<a id="sym-1240748"></a>

## FBulkData::GetDecompressionFormat

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 806 · function

```
FName FBulkData::GetDecompressionFormat() const
```

AST · строки 806–809

```
808 Возвращает GetDecompressionFormat(BulkMeta.GetFlags())
```

<a id="sym-1240749"></a>

## FBulkData::GetDecompressionFormat

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 811 · function

```
FName FBulkData::GetDecompressionFormat(EBulkDataFlags InFlags)
```

AST · строки 811–814

```
813 Возвращает (InFlags & BULKDATA_SerializeCompressedZLIB) ? NAME_Zlib : NAME_None
```

<a id="sym-1240750"></a>

## FBulkData::IsBulkDataLoaded

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 821 · function

```
bool FBulkData::IsBulkDataLoaded() const
```

Возвращает результат DataAllocation.IsLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает DataAllocation.IsLoaded()
```

<a id="sym-1240751"></a>

## FBulkData::GetCopy

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 836 · function

```
void FBulkData::GetCopy(void ** Dest,bool bDiscardInternalCopy)
```

AST · строки 836–915

```
838 Вызывает check( IsUnlocked() )
839 Вызывает check( Dest )
841 Объявляет — const int64 BulkDataSize = GetBulkDataSize();
844 Если ( *Dest )
847   Если ( IsBulkDataLoaded() )
850     Вызывает FMemory::Memcpy( *Dest, GetDataBufferReadOnly(), BulkDataSize )
853     Если ( bDiscardInternalCopy && CanDiscardInternalData() )
855       Ветка препроцессора — #if USE_RUNTIME_BULKDATA && !WITH_LOW_LEVEL_TESTS
856         Вызывает UE_LOGF(LogSerialization, Warning, "FBulkData::GetCopy both copied and discarded it's data, passing in an empty pointer would avoid an extra allocate and memcpy!")
858       Вызывает FreeData()
862   Иначе
864     Объявляет — FIoBuffer Buffer(FIoBuffer::Wrap, *Dest, BulkDataSize);
865     Вызывает TryLoadDataIntoMemory(Buffer)
869 Иначе
872   Если (IsBulkDataLoaded())
877     Если (bDiscardInternalCopy && CanDiscardInternalData())
879       Вызывает DataAllocation.Swap(this, Dest)
882     Иначе
884       Если (BulkDataSize != 0)
887         Записывает в *Dest значение FMemory::Malloc(BulkDataSize, GetBulkDataAlignment())
890         Вызывает FMemory::Memcpy( *Dest, GetDataBufferReadOnly(), BulkDataSize )
892       Иначе
894         Записывает в *Dest значение nullptr
899   Иначе
901     Если (BulkDataSize != 0)
903       Объявляет — FIoBuffer Buffer(BulkDataSize);
904       Если (TryLoadDataIntoMemory(Buffer))
906         Записывает в *Dest значение Buffer.Release().ConsumeValueOrDie()
909     Иначе
911       Записывает в *Dest значение nullptr
```

<a id="sym-1240752"></a>

## FBulkData::Lock

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 922 · function

```
void * FBulkData::Lock(uint32 LockFlags,UE::FSourceLocation Location)
```

AST · строки 922–961

```
924 Вызывает check(IsUnlocked())
927 Вызывает MakeSureBulkDataIsLoaded()
929 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
930   Вызывает LockSourceLocation.Emplace(Location)
934 Если ( LockFlags & LOCK_READ_WRITE )
936   Ветка препроцессора — #if WITH_EDITOR
939     Если ( AttachedAr )
942       Вызывает AttachedAr->DetachBulkData( this, false )
943       Вызывает check( AttachedAr == nullptr )
947   Вызывает BulkMeta.SetLockStatus(LOCKSTATUS_ReadWriteLock)
948   Вызывает ClearBulkDataFlags(BULKDATA_LazyLoadable)
949   Возвращает GetDataBufferForWrite()
951 Иначе
951   Если ( LockFlags & LOCK_READ_ONLY )
953     Вызывает BulkMeta.SetLockStatus(LOCKSTATUS_ReadOnlyLock)
954     Возвращает (void*)GetDataBufferReadOnly()
956   Иначе
958     Вызывает UE_LOGF(LogSerialization, Fatal, "Unknown lock flag '%u'", LockFlags)
959     Возвращает nullptr
```

<a id="sym-1240753"></a>

## FBulkData::LockReadOnly

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 963 · function

```
const void * FBulkData::LockReadOnly(UE::FSourceLocation Location) const
```

AST · строки 963–979

```
965 Вызывает check(IsUnlocked())
967 Объявляет — FBulkData* mutable_this = const_cast<FBulkData*>(this);
970 Вызывает mutable_this->MakeSureBulkDataIsLoaded()
973 Вызывает mutable_this->BulkMeta.SetLockStatus(LOCKSTATUS_ReadOnlyLock)
974 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
975   Вызывает mutable_this->LockSourceLocation.Emplace(Location)
978 Возвращает GetDataBufferReadOnly()
```

<a id="sym-1240754"></a>

## FBulkData::Realloc

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 981 · function

```
void * FBulkData::Realloc(int64 ElementCount,int64 ElementSize)
```

AST · строки 981–997

```
983 Вызывает checkf(IsLocked(), TEXT("BulkData must be locked for 'write' before reallocating!"))
984 Ветка препроцессора — #if !WITH_EDITOR
985   Вызывает checkf(!CanLoadFromDisk(), TEXT("Cannot re-allocate a FBulkDataBase object that represents a file on disk!"))
989 Вызывает checkf(!IsUsingIODispatcher(), TEXT("Attempting to re-allocate data loaded from the IoDispatcher"))
991 Объявляет — const int64 BulkDataSize = ElementCount * ElementSize;
992 Вызывает check(BulkDataSize <= MaxBulkDataSize)
993 Вызывает BulkMeta.SetSize(BulkDataSize)
994 Вызывает ReallocateData(BulkDataSize)
996 Возвращает GetDataBufferForWrite()
```

<a id="sym-1240755"></a>

## FBulkData::Unlock

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1002 · function

```
void FBulkData::Unlock() const
```

AST · строки 1002–1018

```
1004 Вызывает check(IsUnlocked() == false)
1006 Объявляет — FBulkData* mutable_this = const_cast<FBulkData*>(this);
1008 Вызывает mutable_this->BulkMeta.SetLockStatus(LOCKSTATUS_Unlocked)
1009 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
1010   Вызывает mutable_this->LockSourceLocation.Reset()
1014 Если (BulkMeta.HasAnyFlags(BULKDATA_SingleUse))
1016   Вызывает mutable_this->FreeData()
```

<a id="sym-1240756"></a>

## FBulkData::RemoveBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1023 · function

```
void FBulkData::RemoveBulkData()
```

AST · строки 1023–1040

```
1025 Вызывает check(IsUnlocked())
1027 Ветка препроцессора — #if WITH_EDITOR
1029   Если ( AttachedAr )
1031     Вызывает AttachedAr->DetachBulkData( this, false )
1032     Вызывает check( AttachedAr == nullptr )
1037 Вызывает BulkMeta.SetSize(0)
1038 Вызывает FreeData()
1039 Вызывает ClearBulkDataFlags(BULKDATA_LazyLoadable)
```

<a id="sym-1240757"></a>

## FBulkData::UnloadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1045 · function

```
bool FBulkData::UnloadBulkData()
```

AST · строки 1045–1055

```
1047 Ветка препроцессора — #if WITH_EDITOR
1048   Если (IsUnlocked())
1050     Вызывает FreeData()
1051     Возвращает true
1054 Возвращает false
```

<a id="sym-1240758"></a>

## FBulkData::LoadBulkDataWithFileReader

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1062 · function

```
bool FBulkData::LoadBulkDataWithFileReader()
```

AST · строки 1062–1087

```
1064 Ветка препроцессора — #if WITH_EDITOR
1065   Если (IsBulkDataLoaded() == false && CanLoadBulkDataWithFileReader())
1067     Объявляет — const int64 BulkDataOffset = GetBulkDataOffsetInFile();
1068     Объявляет — const int64 BulkDataSizeOnDisk = GetBulkDataSizeOnDisk();
1070     Объявляет — const bool bOk = UE::BulkData::Private::OpenReadBulkData( BulkMeta, BulkChunkId, BulkDataOffset, BulkDataSizeOnDisk, AIOP_High, [this](FArchive& Ar) { const int64 BulkDataSize = GetBulkDataSize(); void* DataBuffer = ReallocateData(BulkDataSize); SerializeBulkData(Ar, DataBuffer, BulkDataSize, BulkMeta.GetFlags()); });
1083     Возвращает bOk
1086 Возвращает false
```

<a id="sym-1240759"></a>

## FBulkData::LoadBulkDataWithFileReader::__anona9e8d4ac0102

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1077 · function

```
FBulkData::LoadBulkDataWithFileReader::__anona9e8d4ac0102(FArchive& Ar)
```

Лямбда AST · строки 1077–1081

```
1076 Захват лямбды — [this]
1078 Объявляет — const int64 BulkDataSize = GetBulkDataSize();
1079 Объявляет — void* DataBuffer = ReallocateData(BulkDataSize);
1080 Вызывает SerializeBulkData(Ar, DataBuffer, BulkDataSize, BulkMeta.GetFlags())
```

<a id="sym-1240760"></a>

## FBulkData::CanLoadBulkDataWithFileReader

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1089 · function

```
bool FBulkData::CanLoadBulkDataWithFileReader() const
```

AST · строки 1089–1096

```
1091 Ветка препроцессора — #if WITH_EDITOR
1092   Возвращает BulkChunkId.IsValid()
1093   Ветка препроцессора — #else
1094     Возвращает false
```

<a id="sym-1240761"></a>

## FBulkData::ForceBulkDataResident

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1102 · function

```
void FBulkData::ForceBulkDataResident()
```

AST · строки 1102–1116

```
1105 Вызывает MakeSureBulkDataIsLoaded()
1107 Ветка препроцессора — #if WITH_EDITOR
1109   Если ( AttachedAr )
1112     Вызывает AttachedAr->DetachBulkData( this, false )
1113     Вызывает check( AttachedAr == nullptr )
```

<a id="sym-1240762"></a>

## FBulkData::SetBulkDataFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1123 · function

```
void FBulkData::SetBulkDataFlags(uint32 BulkDataFlagsToSet)
```

AST · строки 1123–1126

```
1125 Вызывает BulkMeta.SetFlags(static_cast<EBulkDataFlags>(BulkMeta.GetFlags() | BulkDataFlagsToSet))
```

<a id="sym-1240763"></a>

## FBulkData::ResetBulkDataFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1128 · function

```
void FBulkData::ResetBulkDataFlags(uint32 BulkDataFlagsToSet)
```

AST · строки 1128–1131

```
1130 Вызывает BulkMeta.SetFlags(static_cast<EBulkDataFlags>(BulkDataFlagsToSet))
```

<a id="sym-1240764"></a>

## FBulkData::GetBulkDataFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1138 · function

```
uint32 FBulkData::GetBulkDataFlags() const
```

Возвращает результат BulkMeta.GetFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1141

```
1140 Возвращает BulkMeta.GetFlags()
```

<a id="sym-1240765"></a>

## FBulkData::SetCookedIndex

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1145 · function

```
void FBulkData::SetCookedIndex(FBulkDataCookedIndex Index)
```

Выполняет присваивание CookedIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1145–1148

```
1147 Записывает в CookedIndex значение Index
```

<a id="sym-1240766"></a>

## FBulkData::GetBulkDataAlignment

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1157 · function

```
uint32 FBulkData::GetBulkDataAlignment() const
```

AST · строки 1157–1160

```
1159 Возвращает DEFAULT_ALIGNMENT
```

<a id="sym-1240767"></a>

## FBulkData::ClearBulkDataFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1167 · function

```
void FBulkData::ClearBulkDataFlags(uint32 BulkDataFlagsToClear)
```

AST · строки 1167–1170

```
1169 Вызывает BulkMeta.SetFlags(static_cast<EBulkDataFlags>(BulkMeta.GetFlags() & ~BulkDataFlagsToClear))
```

<a id="sym-1240768"></a>

## FBulkData::CreateChunkId

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1172 · function

```
FIoChunkId FBulkData::CreateChunkId() const
```

AST · строки 1172–1175

```
1174 Возвращает BulkChunkId
```

<a id="sym-1240769"></a>

## FBulkData::GetDebugName

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1177 · function

```
FString FBulkData::GetDebugName() const
```

Возвращает результат LexToString с аргументами BulkChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1180

```
1179 Возвращает LexToString(BulkChunkId)
```

<a id="sym-1240770"></a>

## FBulkData::NeedsOffsetFixup

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1194 · function

```
bool FBulkData::NeedsOffsetFixup() const
```

AST · строки 1194–1197

```
1196 Возвращает BulkMeta.HasAnyFlags(BULKDATA_NoOffsetFixUp) == false
```

<a id="sym-1240771"></a>

## FBulkData::SetBulkDataFlagsOn

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1199 · function

```
void FBulkData::SetBulkDataFlagsOn(EBulkDataFlags & InOutAccumulator,EBulkDataFlags FlagsToSet)
```

AST · строки 1199–1202

```
1201 Записывает в InOutAccumulator значение static_cast<EBulkDataFlags>(InOutAccumulator | FlagsToSet)
```

<a id="sym-1240772"></a>

## FBulkData::ClearBulkDataFlagsOn

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1204 · function

```
void FBulkData::ClearBulkDataFlagsOn(EBulkDataFlags & InOutAccumulator,EBulkDataFlags FlagsToClear)
```

AST · строки 1204–1207

```
1206 Записывает в InOutAccumulator значение static_cast<EBulkDataFlags>(InOutAccumulator & ~FlagsToClear)
```

<a id="sym-1240773"></a>

## FBulkData::HasFlags

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1209 · function

```
bool FBulkData::HasFlags(EBulkDataFlags Flags,EBulkDataFlags Contains)
```

AST · строки 1209–1212

```
1211 Возвращает (uint32(Flags) & uint32(Contains)) == Contains
```

<a id="sym-1240774"></a>

## FBulkData::Serialize

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1214 · function

```
void FBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bAttemptFileMapping,int32 ElementSize,EFileRegionType FileRegionType)
```

AST с фрагментами · строки 1214–1359

```
1216 Вызывает DECLARE_CYCLE_STAT_WITH_FLAGS(TEXT("FBulkData::Serialize"), STAT_UBD_Serialize, STATGROUP_Memory, EStatFlags::Verbose)
1217 Вызывает SCOPE_CYCLE_COUNTER(STAT_UBD_Serialize)
1219 Вызывает SCOPED_LOADTIMER(BulkData_Serialize)
1221 Вызывает check(IsUnlocked())
1223 Вызывает check(!bAttemptFileMapping || Ar.IsLoading())
1225 Ветка препроцессора — #if !WITH_EDITOR
1226   Объявляет — FBulkDataCookedIndex CookedIndex;
1230 Если (Ar.SerializeBulkData(*this, FBulkDataSerializationParams {Owner, ElementSize, FileRegionType, bAttemptFileMapping, CookedIndex }))
1233   Завершает вызов без значения
1236 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
1237   Если (Ar.IsTransacting())
1243     Объявляет — bool bActuallySave = Ar.IsSaving() && (!Owner || !Owner->HasAnyFlags(RF_NeedLoad));
1245     Операция — Ar << bActuallySave
1247     Если (bActuallySave)
1249       Если (Ar.IsLoading())
1252         Объявляет — EBulkDataFlags BulkDataFlags;
1253         Операция — Ar << BulkDataFlags
1254         Вызывает BulkMeta.SetFlags(BulkDataFlags)
1257         Объявляет — int64 ElementCount;
1258         Операция — Ar << ElementCount
1260         Вызывает BulkMeta.SetSize(ElementCount * ElementSize)
1263         Объявляет — void* DataBuffer = ReallocateData(GetBulkDataSize());
1266         Вызывает SerializeBulkData(Ar, DataBuffer, GetBulkDataSize(), BulkMeta.GetFlags())
1268       Иначе
1268         Если (Ar.IsSaving())
1271           Объявляет — const int64 BulkDataSize = BulkMeta.GetSize();
1273           Объявляет — EBulkDataFlags BulkDataFlags = BulkMeta.GetFlags();
1274           Операция — Ar << BulkDataFlags
1276           Объявляет — int64 ElementCount = BulkDataSize / ElementSize;
1277           Операция — Ar << ElementCount
1282           Если (BulkDataSize > 0)
1285             Вызывает MakeSureBulkDataIsLoaded()
1288             Вызывает SerializeBulkData(Ar, GetDataBufferForWrite(), BulkDataSize, BulkDataFlags)
1293   Фрагмент с неоднозначным синтаксисом — else
1295 Если (Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
1297   Объявляет — using namespace UE::BulkData::Private;
1298   Ветка препроцессора — #if TRACK_BULKDATA_USE
1299     Вызывает FThreadSafeBulkDataToObjectMap::Get().Add( this, Owner )
1301   Если (Ar.IsLoading())
1303     Вызывает checkf(IsUnlocked(), TEXT("Serialize bulk data FAILED, bulk data is locked"))
1305     Вызывает FBulkMetaData::FromSerialized(Ar, ElementSize, BulkMeta)
1306     Записывает в BulkChunkId значение FIoChunkId::InvalidChunkId
1308     Объявляет — const int64 BulkDataSize = GetBulkDataSize();
1309     Вызывает SerializeBulkData(Ar, ReallocateData(BulkDataSize), BulkDataSize, BulkMeta.GetFlags())
1310     Ветка препроцессора — #if WITH_EDITOR
1311       Если (GIsEditor)
1313         Вызывает ClearBulkDataFlags(BULKDATA_SingleUse)
1317   Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
1318     Объявляет — else if (Ar.IsSaving())
1320     Вызывает MakeSureBulkDataIsLoaded()
1322     Объявляет — FBulkMetaResource SerializedMeta;
1323     Записывает в SerializedMeta.Flags значение BulkMeta.GetFlags()
1324     Записывает в SerializedMeta.ElementCount значение GetBulkDataSize() / ElementSize
1325     Записывает в SerializedMeta.SizeOnDisk значение GetBulkDataSize()
1327     Если (SerializeBulkDataElements != nullptr)
1330       Вызывает SetBulkDataFlagsOn(SerializedMeta.Flags, static_cast<EBulkDataFlags>(BULKDATA_Size64Bit))
1333     Объявляет — const EBulkDataFlags FlagsToClear = static_cast<EBulkDataFlags>(BULKDATA_PayloadAtEndOfFile | BULKDATA_PayloadInSeparateFile | BULKDATA_WorkspaceDomainPayload | BULKDATA_ForceSingleElementSerialization);
1334     Вызывает FBulkData::ClearBulkDataFlagsOn(SerializedMeta.Flags, FlagsToClear)
1336     Объявляет — const int64 MetaOffset = Ar.Tell();
1337     Операция — Ar << SerializedMeta
1339     Объявляет — TOptional<EFileRegionType> FileRegionTypeOptional;
1340     Если (FileRegionType != EFileRegionType::None)
1342       Записывает в FileRegionTypeOptional значение FileRegionType
1344     Записывает в SerializedMeta.Offset значение Ar.Tell()
1345     Записывает в SerializedMeta.SizeOnDisk значение SerializePayload(Ar, SerializedMeta.Flags, FileRegionTypeOptional)
1347     Если (SerializeBulkDataElements != nullptr)
1349       Записывает в SerializedMeta.ElementCount значение SerializedMeta.SizeOnDisk / ElementSize
1353     Объявляет — FArchive::FScopeSeekTo _(Ar, MetaOffset);
1354     Операция — Ar << SerializedMeta
```

<a id="sym-1240775"></a>

## FBulkData::SetFlagsFromDiskWrittenValues

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1363 · function

```
void FBulkData::SetFlagsFromDiskWrittenValues(EBulkDataFlags InBulkDataFlags,int64 InBulkDataOffsetInFile,int64 InBulkDataSizeOnDisk,int64 LinkerSummaryBulkDataStartOffset)
```

AST · строки 1363–1393

```
1369 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(!(InBulkDataFlags & BULKDATA_BadDataVersion));
1371 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1379 Записывает в InBulkDataFlags значение static_cast<EBulkDataFlags>(InBulkDataFlags & ~BULKDATA_UsesIoDispatcher)
1381 Объявляет — const bool bPayloadInline = !(InBulkDataFlags & BULKDATA_PayloadAtEndOfFile);
1382 Объявляет — const bool bPayloadInSeparateFile = !bPayloadInline && (InBulkDataFlags & BULKDATA_PayloadInSeparateFile);
1384 Если (!bPayloadInline && NeedsOffsetFixup())
1386   Вызывает check(LinkerSummaryBulkDataStartOffset >= 0)
1387   Обновляет InBulkDataOffsetInFile операцией += с LinkerSummaryBulkDataStartOffset
1390 Вызывает BulkMeta.SetFlags(InBulkDataFlags)
1391 Вызывает BulkMeta.SetOffset(InBulkDataOffsetInFile)
1392 Вызывает BulkMeta.SetSizeOnDisk(InBulkDataSizeOnDisk)
```

<a id="sym-1240776"></a>

## FBulkData::GetBulkDataVersions

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1396 · function

```
void FBulkData::GetBulkDataVersions(FArchive & InlineArchive,FPackageFileVersion & OutUEVersion,int32 & OutLicenseeUEVersion,FCustomVersionContainer & OutCustomVersions) const
```

AST · строки 1396–1425

```
1399 Объявляет — FName PackageName;
1400 Объявляет — EPackageSegment Segment;
1401 Объявляет — bool bExternal;
1403 Если (UE::TryGetPackageNameFromChunkId(BulkChunkId, PackageName, Segment, bExternal))
1405   Объявляет — IPackageResourceManager& ResourceMgr = IPackageResourceManager::Get();
1407   Если (TUniquePtr<FArchive> Ar = ResourceMgr.OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackageName.ToString()))
1409     Объявляет — FPackageFileSummary Summary;
1410     Операция — *Ar << Summary
1412     Если (Ar->IsError() == false && Summary.Tag == PACKAGE_FILE_TAG)
1414       Записывает в OutUEVersion значение Summary.GetFileVersionUE()
1415       Записывает в OutLicenseeUEVersion значение Summary.GetFileVersionLicenseeUE()
1416       Записывает в OutCustomVersions значение Summary.GetCustomVersionContainer()
1417       Завершает вызов без значения
1422 Записывает в OutUEVersion значение InlineArchive.UEVer()
1423 Записывает в OutLicenseeUEVersion значение InlineArchive.LicenseeUEVer()
1424 Записывает в OutCustomVersions значение InlineArchive.GetCustomVersions()
```

<a id="sym-1240777"></a>

## FBulkData::DetachFromArchive

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1439 · function

```
void FBulkData::DetachFromArchive(FArchive * Ar,bool bEnsureBulkDataIsLoaded)
```

AST · строки 1439–1471

```
1441 Вызывает check( Ar )
1442 Вызывает check( Ar == AttachedAr || AttachedAr == nullptr || AttachedAr->IsProxyOf(Ar) )
1443 Ветка препроцессора — #if DO_CHECK
1444   Если (!IsUnlocked())
1446     Объявляет — FLinker* FromLinker = Ar->GetLinker();
1447     Ветка препроцессора — #if WITH_EDITOR
1448       Объявляет — UE::FSourceLocation* Location = LockSourceLocation.GetPtrOrNull();
1449       Ветка препроцессора — #else
1450         Объявляет — UE::FSourceLocation* Location = nullptr;
1452     Вызывает checkf(false, TEXT("Bulk data cannot be detached while still locked. BulkData: %s, Linker: %s, Archive: %s. LockLocation: %s %s(%d)"), *GetDebugName(), FromLinker ? *FromLinker->GetDebugName() : TEXT("nullptr"), *Ar->GetArchiveName(), Location ? StringCast<TCHAR>(Location->GetFunctionName()).Get() : TEXT("null"), Location ? StringCast<TCHAR>(Location->GetFileName()).Get() : TEXT("null"), Location ? Location->GetLine() : 0 )
1462 Если ( bEnsureBulkDataIsLoaded )
1464   Вызывает MakeSureBulkDataIsLoaded()
1468 Записывает в AttachedAr значение nullptr
1469 Записывает в Linker значение nullptr
1470 Записывает в BulkChunkId значение FIoChunkId::InvalidChunkId
```

<a id="sym-1240778"></a>

## FBulkData::StoreCompressedOnDisk

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1474 · function

```
void FBulkData::StoreCompressedOnDisk(FName CompressionFormat)
```

AST · строки 1474–1497

```
1476 Если ( CompressionFormat != GetDecompressionFormat() )
1479   Вызывает ForceBulkDataResident()
1481   Если ( CompressionFormat == NAME_None )
1484     Вызывает ClearBulkDataFlags(BULKDATA_SerializeCompressed)
1486   Иначе
1489     Вызывает check(CompressionFormat == NAME_Zlib)
1490     Объявляет — const uint32 FlagToSet = CompressionFormat == NAME_Zlib ? BULKDATA_SerializeCompressedZLIB : BULKDATA_None;
1491     Вызывает SetBulkDataFlags(FlagToSet)
1494     Вызывает ClearBulkDataFlags(BULKDATA_ForceInlinePayload)
```

<a id="sym-1240779"></a>

## FBulkData::SerializeBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1499 · function

```
void FBulkData::SerializeBulkData(FArchive & Ar,void * Data,int64 DataSize,EBulkDataFlags InBulkDataFlags)
```

AST с фрагментами · строки 1499–1532

```
1501 Вызывает SCOPED_LOADTIMER(BulkData_SerializeBulkData)
1503 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
1504   Если (SerializeBulkDataElements != nullptr)
1506     Вызывает (*SerializeBulkDataElements)(Ar, Data, DataSize, InBulkDataFlags)
1507     Завершает вызов без значения
1512 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1519 Если (DataSize == 0)
1521   Завершает вызов без значения
1524 Если (InBulkDataFlags & BULKDATA_SerializeCompressed)
1526   Вызывает Ar.SerializeCompressed(Data, DataSize, GetDecompressionFormat(InBulkDataFlags), COMPRESS_NoFlags, false)
1528 Иначе
1530   Вызывает Ar.Serialize(Data, DataSize)
```

<a id="sym-1240780"></a>

## FBulkData::SerializePayload

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1534 · function

```
int64 FBulkData::SerializePayload(FArchive & Ar,EBulkDataFlags SerializationFlags,const TOptional<EFileRegionType> & RegionType)
```

AST с фрагментами · строки 1534–1562

```
1536 Вызывает check(Ar.IsSaving())
1538 Вызывает MakeSureBulkDataIsLoaded()
1540 Объявляет — const int64 PayloadStart = Ar.Tell();
1542 Если (int64 PayloadSize = GetBulkDataSize(); PayloadSize > 0 #if !USE_RUNTIME_BULKDATA || (SerializeBulkDataElements != nullptr) #endif )
1548   Если (RegionType)
1550     Вызывает Ar.PushFileRegionType(*RegionType)
1553   Вызывает SerializeBulkData(Ar, GetDataBufferForWrite(), PayloadSize, SerializationFlags)
1555   Если (RegionType)
1557     Вызывает Ar.PopFileRegionType()
1561 Возвращает Ar.Tell() - PayloadStart
```

<a id="sym-1240781"></a>

## FBulkData::OpenAsyncReadHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1564 · function

```
IAsyncReadFileHandle * FBulkData::OpenAsyncReadHandle() const
```

AST · строки 1564–1574

```
1566 Объявляет — uint64 AvailableChunkSize = 0;
1567 Объявляет — TIoStatusOr<uint64> ChunkSize = FIoDispatcher::Get().GetSizeForChunk(BulkChunkId, BulkMeta.GetOffsetAndLength(), AvailableChunkSize);
1569 Возвращает UE::BulkData::Private::OpenAsyncReadBulkData( BulkMeta, BulkChunkId, ChunkSize.IsOk() ? ChunkSize.ValueOrDie() : 0, AvailableChunkSize).Release()
```

<a id="sym-1240782"></a>

## FBulkData::CreateStreamingRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1576 · function

```
IBulkDataIORequest * FBulkData::CreateStreamingRequest(EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * CompleteCallback,uint8 * UserSuppliedMemory) const
```

AST · строки 1576–1581

```
1578 Объявляет — const int64 DataSize = GetBulkDataSize();
1580 Возвращает CreateStreamingRequest(0, DataSize, Priority, CompleteCallback, UserSuppliedMemory)
```

<a id="sym-1240783"></a>

## FBulkData::CreateStreamingRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1583 · function

```
IBulkDataIORequest * FBulkData::CreateStreamingRequest(int64 OffsetInBulkData,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * CompleteCallback,uint8 * UserSuppliedMemory) const
```

AST · строки 1583–1593

```
1585 Возвращает UE::BulkData::Private::CreateStreamingRequest( BulkMeta, BulkChunkId, BulkMeta.GetOffset() + OffsetInBulkData, BytesToRead, Priority, CompleteCallback, UserSuppliedMemory).Release()
```

<a id="sym-1240784"></a>

## FBulkData::MakeSureBulkDataIsLoaded

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1598 · function

```
void FBulkData::MakeSureBulkDataIsLoaded()
```

AST · строки 1598–1618

```
1600 Если (IsBulkDataLoaded())
1602   Завершает вызов без значения
1605 Объявляет — const int64 BulkDataSize = GetBulkDataSize();
1607 Если (BulkDataSize == 0)
1609   Завершает вызов без значения
1612 Объявляет — void* Dest = ReallocateData(BulkDataSize);
1614 Если (TryLoadDataIntoMemory(FIoBuffer(FIoBuffer::Wrap, Dest, BulkDataSize)) == false)
1616   Вызывает DataAllocation.Free(this)
```

<a id="sym-1240785"></a>

## FBulkData::TryLoadDataIntoMemory

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1626 · function

```
bool FBulkData::TryLoadDataIntoMemory(FIoBuffer Dest)
```

AST · строки 1626–1683

```
1628 Объявляет — const int64 BulkDataOffset = GetBulkDataOffsetInFile();
1629 Объявляет — const int64 BulkDataSize = GetBulkDataSize();
1630 Объявляет — const int64 BulkDataSizeOnDisk = GetBulkDataSizeOnDisk();
1633 Если (BulkDataSize == 0)
1635   Возвращает false
1638 Вызывает check(Dest.GetSize() == BulkDataSize)
1640 Ветка препроцессора — #if WITH_EDITOR
1645   Если (IsInGameThread() && !IsInSeparateFile() && !IsInExternalResource())
1647     Если (FArchive* Ar = AttachedAr)
1650       Объявляет — FArchive::FScopeSeekTo _(*Ar, BulkDataOffset);
1652       Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
1653         Объявляет — FArchiveBoundsScope Bounds(Ar->SetBounds(Dest.GetSize()));
1656       Вызывает SerializeBulkData(*Ar, Dest.GetData(), Dest.GetSize(), BulkMeta.GetFlags())
1658       Вызывает Ar->FlushCache()
1660       Возвращает true
1665 Если (CanLoadFromDisk() == false)
1667   Вызывает UE_LOGF(LogSerialization, Error, "Attempting to load a BulkData object that cannot be loaded from disk")
1668   Возвращает false
1671 Объявляет — const bool bOk = UE::BulkData::Private::OpenReadBulkData( BulkMeta, BulkChunkId, BulkDataOffset, BulkDataSizeOnDisk, AIOP_High, [this, BulkDataSize, &Dest](FArchive& Ar) { SerializeBulkData(Ar, Dest.GetData(), BulkDataSize, BulkMeta.GetFlags()); });
1682 Возвращает bOk
```

<a id="sym-1240786"></a>

## FBulkData::TryLoadDataIntoMemory::__anona9e8d4ac0202

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1678 · function

```
FBulkData::TryLoadDataIntoMemory::__anona9e8d4ac0202(FArchive& Ar)
```

Лямбда AST · строки 1678–1680

```
1677 Захват лямбды — [this, BulkDataSize, &Dest]
1679 Вызывает SerializeBulkData(Ar, Dest.GetData(), BulkDataSize, BulkMeta.GetFlags())
```

<a id="sym-1240787"></a>

## FBulkData::CanDiscardInternalData

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1685 · function

```
bool FBulkData::CanDiscardInternalData() const
```

AST · строки 1685–1688

```
1687 Возвращает BulkMeta.HasAnyFlags(static_cast<EBulkDataFlags>(BULKDATA_AlwaysAllowDiscard | BULKDATA_SingleUse)) || CanLoadFromDisk()
```

<a id="sym-1240788"></a>

## FFormatContainer::Serialize

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1690 · function

```
void FFormatContainer::Serialize(FArchive & Ar,UObject * Owner,const TArray<FName> * FormatsToSave,bool bSingleUse,uint16 InAlignment,bool bInline,bool bMapped)
```

AST · строки 1690–1756

```
1692 Если (Ar.IsLoading())
1694   Объявляет — int32 NumFormats = 0;
1695   Операция — Ar << NumFormats
1696   Цикл — for (int32 Index = 0; Index < NumFormats; Index++)
1698     Объявляет — FName Name;
1699     Операция — Ar << Name
1700     Объявляет — FByteBulkData& Bulk = GetFormat(Name);
1701     Вызывает Bulk.Serialize(Ar, Owner, INDEX_NONE, false)
1704 Иначе
1706   Вызывает check(Ar.IsCooking() && FormatsToSave)
1708   Объявляет — int32 NumFormats = 0;
1709   Перебор — for (const TPair<FName, FByteBulkData*>& Format : Formats)
1711     Объявляет — const FName Name = Format.Key;
1712     Объявляет — FByteBulkData* Bulk = Format.Value;
1713     Вызывает check(Bulk)
1714     Если (FormatsToSave->Contains(Name) && Bulk->GetBulkDataSize() > 0)
1716       Операция — NumFormats++
1719   Операция — Ar << NumFormats
1720   Перебор — for (const TPair<FName, FByteBulkData*>& Format : Formats)
1722     Объявляет — FName Name = Format.Key;
1723     Объявляет — FByteBulkData* Bulk = Format.Value;
1724     Если (FormatsToSave->Contains(Name) && Bulk->GetBulkDataSize() > 0)
1726       Операция — NumFormats--
1727       Операция — Ar << Name
1729       Объявляет — const uint32 OldBulkDataFlags = Bulk->GetBulkDataFlags();
1730       Если (bInline)
1732         Вызывает Bulk->SetBulkDataFlags(BULKDATA_ForceInlinePayload)
1733         Вызывает Bulk->ClearBulkDataFlags(BULKDATA_Force_NOT_InlinePayload | BULKDATA_MemoryMappedPayload)
1735       Иначе
1737         Вызывает Bulk->SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
1738         Если (bMapped)
1740           Вызывает Bulk->SetBulkDataFlags(BULKDATA_MemoryMappedPayload)
1742         Вызывает Bulk->ClearBulkDataFlags(BULKDATA_ForceInlinePayload)
1745       Если (bSingleUse)
1747         Вызывает Bulk->SetBulkDataFlags(BULKDATA_SingleUse)
1749       Вызывает Bulk->Serialize(Ar, Owner, INDEX_NONE, false)
1750       Вызывает Bulk->ClearBulkDataFlags(0xFFFFFFFF)
1751       Вызывает Bulk->SetBulkDataFlags(OldBulkDataFlags)
1754   Вызывает check(NumFormats == 0)
```

<a id="sym-1240789"></a>

## FFormatContainer::SerializeAttemptMappedLoad

Source/Runtime/CoreUObject/Private/Serialization/BulkData.cpp, строка 1758 · function

```
void FFormatContainer::SerializeAttemptMappedLoad(FArchive & Ar,UObject * Owner)
```

AST · строки 1758–1770

```
1760 Вызывает check(Ar.IsLoading())
1761 Объявляет — int32 NumFormats = 0;
1762 Операция — Ar << NumFormats
1763 Цикл — for (int32 Index = 0; Index < NumFormats; Index++)
1765   Объявляет — FName Name;
1766   Операция — Ar << Name
1767   Объявляет — FByteBulkData& Bulk = GetFormat(Name);
1768   Вызывает Bulk.Serialize(Ar, Owner, -1, true)
```

<a id="sym-1240790"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogBulkDataRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1240791"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 23 · function

```
const TCHAR * LexToString(UE::BulkDataRegistry::ERegisterResult Value)
```

AST · строки 23–35

```
25 Объявляет — using namespace UE::BulkDataRegistry;
26 Выбор ветви — switch (Value)
28   Ветка ERegisterResult::Success
29     Возвращает TEXT("Success")
30   Ветка ERegisterResult::AlreadyExists
31     Возвращает TEXT("AlreadyExists")
32   Ветка default
33     Возвращает TEXT("InvalidResultCode")
```

<a id="sym-1240792"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::FBulkDataRegistryNull

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 47 · prototype

```
UE::BulkDataRegistry::Private::FBulkDataRegistryNull::FBulkDataRegistryNull()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240793"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::~FBulkDataRegistryNull

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 48 · function

```
UE::BulkDataRegistry::Private::FBulkDataRegistryNull::~FBulkDataRegistryNull()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1240794"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::TryRegister

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 51 · function

```
UE::BulkDataRegistry::ERegisterResult UE::BulkDataRegistry::Private::FBulkDataRegistryNull::TryRegister(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 51–54

```
53 Возвращает UE::BulkDataRegistry::ERegisterResult::Success
```

<a id="sym-1240795"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::UpdateRegistrationData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 55 · function

```
void UE::BulkDataRegistry::Private::FBulkDataRegistryNull::UpdateRegistrationData(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1240796"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::Unregister

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 56 · function

```
void UE::BulkDataRegistry::Private::FBulkDataRegistryNull::Unregister(const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1240797"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::OnExitMemory

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 57 · function

```
void UE::BulkDataRegistry::Private::FBulkDataRegistryNull::OnExitMemory(const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1240798"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::UpdatePlaceholderPayloadId

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 58 · function

```
void UE::BulkDataRegistry::Private::FBulkDataRegistryNull::UpdatePlaceholderPayloadId(const UE::Serialization::FEditorBulkData & BulkData)
```

Границы Ctags · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1240799"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetMeta

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 59 · function

```
TFuture<UE::BulkDataRegistry::FMetaData> UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetMeta(const FGuid & BulkDataId)
```

AST · строки 59–64

```
61 Объявляет — TPromise<UE::BulkDataRegistry::FMetaData> Promise;
62 Вызывает Promise.SetValue(UE::BulkDataRegistry::FMetaData{ FIoHash(), 0 })
63 Возвращает Promise.GetFuture()
```

<a id="sym-1240800"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 65 · function

```
TFuture<UE::BulkDataRegistry::FData> UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetData(const FGuid & BulkDataId)
```

AST · строки 65–70

```
67 Объявляет — TPromise<UE::BulkDataRegistry::FData> Promise;
68 Вызывает Promise.SetValue(UE::BulkDataRegistry::FData{ FCompressedBuffer() })
69 Возвращает Promise.GetFuture()
```

<a id="sym-1240801"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::TryGetBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 71 · function

```
bool UE::BulkDataRegistry::Private::FBulkDataRegistryNull::TryGetBulkData(const FGuid & BulkDataId,UE::Serialization::FEditorBulkData * OutBulk=nullptr,FName * OutOwner=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–75

```
74 Возвращает false
```

<a id="sym-1240802"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetBulkDataResaveSize

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 76 · function

```
uint64 UE::BulkDataRegistry::Private::FBulkDataRegistryNull::GetBulkDataResaveSize(FName PackageName)
```

AST · строки 76–79

```
78 Возвращает 0
```

<a id="sym-1240803"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::FBulkDataRegistryTrackBulkDataToResave

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 85 · prototype

```
UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::FBulkDataRegistryTrackBulkDataToResave()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240804"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::~FBulkDataRegistryTrackBulkDataToResave

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 86 · function

```
UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::~FBulkDataRegistryTrackBulkDataToResave()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1240805"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::TryRegister

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 89 · function

```
UE::BulkDataRegistry::ERegisterResult UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::TryRegister(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 89–93

```
91 Вызывает ResaveSizeTracker.Register(Owner, BulkData)
92 Возвращает UE::BulkDataRegistry::ERegisterResult::Success
```

<a id="sym-1240806"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::UpdateRegistrationData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 94 · function

```
void UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::UpdateRegistrationData(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

Передаёт управление ResaveSizeTracker.UpdateRegistrationData с аргументами Owner, BulkData. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ResaveSizeTracker.UpdateRegistrationData(Owner, BulkData)
```

<a id="sym-1240807"></a>

## UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::GetBulkDataResaveSize

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 98 · function

```
uint64 UE::BulkDataRegistry::Private::FBulkDataRegistryTrackBulkDataToResave::GetBulkDataResaveSize(FName PackageName)
```

Возвращает результат ResaveSizeTracker.GetBulkDataResaveSize с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ResaveSizeTracker.GetBulkDataResaveSize(PackageName)
```

<a id="sym-1240808"></a>

## UE::BulkDataRegistry::Private::IsAllowedForCurrentCommandlet

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 108 · function

```
bool UE::BulkDataRegistry::Private::IsAllowedForCurrentCommandlet()
```

AST · строки 108–146

```
111 Объявляет — struct FConfigEnabled { FConfigEnabled() { FStringView CommandletToken(TEXTVIEW("commandlet")); FString CommandletName = GetCommandletNameFromCmdline(); if (CommandletName.EndsWith(CommandletToken)) { CommandletName.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No); } TArray<FString> CommandletsUsingRegistry; GConfig->GetArray(TEXT("BulkDataRegistry"), TEXT("CommandletsUsingBulkDataRegistry"), CommandletsUsingRegistry, GEditorIni); for (FString& CommandletUsingRegistry : CommandletsUsingRegistry) { if (CommandletUsingRegistry.EndsWith(CommandletToken)) { CommandletUsingRegistry.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No); } if (CommandletUsingRegistry == CommandletName) { bEnabled = true; break; } } } bool bEnabled = false; } static ConfigEnabled;
145 Возвращает ConfigEnabled.bEnabled
```

<a id="sym-1240809"></a>

## UE::BulkDataRegistry::Private::IsAllowedForCurrentCommandlet::FConfigEnabled::FConfigEnabled

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 113 · function

```
UE::BulkDataRegistry::Private::IsAllowedForCurrentCommandlet::FConfigEnabled::FConfigEnabled()
```

AST · строки 113–139

```
115 Объявляет — FStringView CommandletToken(TEXTVIEW("commandlet"));
117 Объявляет — FString CommandletName = GetCommandletNameFromCmdline();
118 Если (CommandletName.EndsWith(CommandletToken))
120   Вызывает CommandletName.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No)
123 Объявляет — TArray<FString> CommandletsUsingRegistry;
124 Вызывает GConfig->GetArray(TEXT("BulkDataRegistry"), TEXT("CommandletsUsingBulkDataRegistry"), CommandletsUsingRegistry, GEditorIni)
126 Перебор — for (FString& CommandletUsingRegistry : CommandletsUsingRegistry)
128   Если (CommandletUsingRegistry.EndsWith(CommandletToken))
130     Вызывает CommandletUsingRegistry.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No)
133   Если (CommandletUsingRegistry == CommandletName)
135     Записывает в bEnabled значение true
136     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1240810"></a>

## IBulkDataRegistry::IsEnabled

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 150 · function

```
bool IBulkDataRegistry::IsEnabled()
```

AST · строки 150–163

```
152 Если (IsRunningCommandlet() && !IsRunningCookCommandlet() && !UE::BulkDataRegistry::Private::IsAllowedForCurrentCommandlet())
157   Возвращает false
160 Объявляет — bool bEnabled = true;
161 Вызывает GConfig->GetBool(TEXT("CookSettings"), TEXT("BulkDataRegistryEnabled"), bEnabled, GEditorIni)
162 Возвращает bEnabled
```

<a id="sym-1240811"></a>

## IBulkDataRegistry::Get

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 165 · function

```
IBulkDataRegistry & IBulkDataRegistry::Get()
```

Границы Ctags · строки 165–169

```
167 Вызывает check(UE::BulkDataRegistry::Private::GBulkDataRegistry)
168 Возвращает *UE::BulkDataRegistry::Private::GBulkDataRegistry
```

<a id="sym-1240812"></a>

## IBulkDataRegistry::Initialize

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 171 · function

```
void IBulkDataRegistry::Initialize()
```

AST · строки 171–194

```
173 Объявляет — using namespace UE::BulkDataRegistry::Private;
175 Если (IsEnabled())
177   Объявляет — FSetBulkDataRegistry& SetRegistryDelegate = GetSetBulkDataRegistryDelegate();
178   Если (SetRegistryDelegate.IsBound())
181     Записывает в GBulkDataRegistry значение SetRegistryDelegate.Execute()
184 Иначе
184   Если (IsEditorDomainEnabled() >= EEditorDomainEnabled::PackageResourceManager)
186     Записывает в GBulkDataRegistry значение new FBulkDataRegistryTrackBulkDataToResave()
190 Если (!GBulkDataRegistry)
192   Записывает в GBulkDataRegistry значение new FBulkDataRegistryNull()
```

<a id="sym-1240813"></a>

## IBulkDataRegistry::Shutdown

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 196 · function

```
void IBulkDataRegistry::Shutdown()
```

AST · строки 196–200

```
198 Операция — delete UE::BulkDataRegistry::Private::GBulkDataRegistry
199 Записывает в UE::BulkDataRegistry::Private::GBulkDataRegistry значение nullptr
```

<a id="sym-1240814"></a>

## IBulkDataRegistry::GetSetBulkDataRegistryDelegate

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 202 · function

```
FSetBulkDataRegistry & IBulkDataRegistry::GetSetBulkDataRegistryDelegate()
```

Границы Ctags · строки 202–205

```
204 Возвращает UE::BulkDataRegistry::Private::GSetBulkDataRegistry
```

<a id="sym-1240815"></a>

## GetGlobalBuildInputResolver

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 212 · function

```
UE::DerivedData::IBuildInputResolver * GetGlobalBuildInputResolver()
```

AST · строки 212–215

```
214 Возвращает UE::GlobalBuildInputResolver::Private::GGlobalBuildInputResolver
```

<a id="sym-1240816"></a>

## SetGlobalBuildInputResolver

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 217 · function

```
void SetGlobalBuildInputResolver(UE::DerivedData::IBuildInputResolver * InResolver)
```

Выполняет присваивание UE::GlobalBuildInputResolver::Private::GGlobalBuildInputResolver из InResolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в UE::GlobalBuildInputResolver::Private::GGlobalBuildInputResolver значение InResolver
```

<a id="sym-1240817"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::FResaveSizeTracker

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 225 · function

```
UE::BulkDataRegistry::Private::FResaveSizeTracker::FResaveSizeTracker()
```

AST · строки 225–241

```
227 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.AddRaw(this, &FResaveSizeTracker::OnEndLoadPackage)
228 Объявляет — ELoadingPhase::Type CurrentPhase = IPluginManager::Get().GetLastCompletedLoadingPhase();
229 Если (CurrentPhase == ELoadingPhase::None || CurrentPhase < ELoadingPhase::PostEngineInit)
234   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FResaveSizeTracker::OnAllModuleLoadingPhasesComplete)
236 Иначе
238   Вызывает OnAllModuleLoadingPhasesComplete()
240 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.AddRaw(this, &FResaveSizeTracker::OnEndLoadPackage)
```

<a id="sym-1240818"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::~FResaveSizeTracker

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 243 · function

```
UE::BulkDataRegistry::Private::FResaveSizeTracker::~FResaveSizeTracker()
```

AST · строки 243–247

```
245 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.RemoveAll(this)
246 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
```

<a id="sym-1240819"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::OnAllModuleLoadingPhasesComplete

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 249 · function

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::OnAllModuleLoadingPhasesComplete()
```

AST · строки 249–259

```
251 Записывает в bPostEngineInitComplete значение true
253 Объявляет — FReadScopeLock ScopeLock(Lock);
254 Вызывает DeferredRemove.Reserve(PackageBulkResaveSize.Num())
255 Перебор — for (const TPair<FName, uint64>& Pair : PackageBulkResaveSize)
257   Вызывает DeferredRemove.Add(Pair.Key)
```

<a id="sym-1240820"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::Register

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 261 · function

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::Register(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 261–278

```
263 Если (!BulkData.GetIdentifier().IsValid() || !BulkData.IsMemoryOnlyPayload())
265   Завершает вызов без значения
268 Если (!Owner || !Owner->GetFileSize() // We only track disk packages || (bPostEngineInitComplete && Owner->GetHasBeenEndLoaded()) // We only record BulkDatas that are loaded before the package finishes loading )
273   Завершает вызов без значения
276 Объявляет — FWriteScopeLock ScopeLock(Lock);
277 Обновляет PackageBulkResaveSize.FindOrAdd(Owner->GetFName()) операцией += с BulkData.GetPayloadSize()
```

<a id="sym-1240821"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::UpdateRegistrationData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 280 · function

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::UpdateRegistrationData(UPackage * Owner,const UE::Serialization::FEditorBulkData & BulkData)
```

AST · строки 280–284

```
281 Пустое тело функции.
```

<a id="sym-1240822"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::GetBulkDataResaveSize

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 286 · function

```
uint64 UE::BulkDataRegistry::Private::FResaveSizeTracker::GetBulkDataResaveSize(FName PackageName)
```

AST · строки 286–290

```
288 Объявляет — FReadScopeLock ScopeLock(Lock);
289 Возвращает PackageBulkResaveSize.FindRef(PackageName)
```

<a id="sym-1240823"></a>

## UE::BulkDataRegistry::Private::FResaveSizeTracker::OnEndLoadPackage

Source/Runtime/CoreUObject/Private/Serialization/BulkDataRegistry.cpp, строка 292 · function

```
void UE::BulkDataRegistry::Private::FResaveSizeTracker::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

AST · строки 292–320

```
294 Если (!bPostEngineInitComplete)
296   Завершает вызов без значения
299 Объявляет — TArray<FName> PackageNames;
300 Вызывает PackageNames.Reserve(Context.LoadedPackages.Num())
301 Перебор — for (UPackage* LoadedPackage : Context.LoadedPackages)
303   Вызывает PackageNames.Add(LoadedPackage->GetFName())
306 Объявляет — FWriteScopeLock ScopeLock(Lock);
311 Если (Context.RecursiveDepth == 0)
313   Перебор — for (FName PackageName : DeferredRemove)
315     Вызывает PackageBulkResaveSize.Remove(PackageName)
317   Вызывает DeferredRemove.Reset()
319 Вызывает DeferredRemove.Append(MoveTemp(PackageNames))
```

<a id="sym-1240824"></a>

## UE::BulkData::Private::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 43 · prototype

```
UE::BulkData::Private::ENUM_CLASS_FLAGS(EChunkRequestStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1240825"></a>

## UE::BulkData::Private::FChunkRequest::~FChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 48 · prototype

```
UE::BulkData::Private::FChunkRequest::~FChunkRequest()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240835)

<a id="sym-1240826"></a>

## UE::BulkData::Private::FChunkRequest::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 50 · prototype

```
void UE::BulkData::Private::FChunkRequest::Issue(FIoChunkId ChunkId,FIoReadOptions Options,int32 Priority)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240836)

<a id="sym-1240827"></a>

## UE::BulkData::Private::FChunkRequest::FChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 53 · prototype

```
UE::BulkData::Private::FChunkRequest::FChunkRequest(FIoBuffer && InBuffer)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240834)

<a id="sym-1240828"></a>

## UE::BulkData::Private::FChunkRequest::GetStatus

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 55 · function

```
EChunkRequestStatus UE::BulkData::Private::FChunkRequest::GetStatus() const
```

AST · строки 55–58

```
57 Возвращает static_cast<EChunkRequestStatus>(Status.load(std::memory_order_consume))
```

<a id="sym-1240829"></a>

## UE::BulkData::Private::FChunkRequest::HandleChunkResult

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 60 · prototype

```
void UE::BulkData::Private::FChunkRequest::HandleChunkResult(TIoStatusOr<FIoBuffer> && Result)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1240830"></a>

## UE::BulkData::Private::FChunkRequest::WaitForChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 61 · prototype

```
bool UE::BulkData::Private::FChunkRequest::WaitForChunkRequest(float TimeLimitSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240838)

<a id="sym-1240831"></a>

## UE::BulkData::Private::FChunkRequest::CancelChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 62 · prototype

```
void UE::BulkData::Private::FChunkRequest::CancelChunkRequest()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240839)

<a id="sym-1240832"></a>

## UE::BulkData::Private::FChunkRequest::GetSizeResult

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 63 · function

```
int64 UE::BulkData::Private::FChunkRequest::GetSizeResult() const
```

AST · строки 63–63

```
63 Возвращает SizeResult
```

<a id="sym-1240833"></a>

## UE::BulkData::Private::FChunkRequest::UpdatePriority

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 64 · function

```
void UE::BulkData::Private::FChunkRequest::UpdatePriority(const uint32 Pri)
```

Передаёт управление Request.UpdatePriority с аргументами Pri. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Request.UpdatePriority(Pri)
```

<a id="sym-1240834"></a>

## UE::BulkData::Private::FChunkRequest::FChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 76 · function

```
UE::BulkData::Private::FChunkRequest::FChunkRequest(FIoBuffer && InBuffer)
```

AST · строки 76–81

```
77 Инициализирует — : Buffer(MoveTemp(InBuffer)) , SizeResult(-1) , Status{uint32(EChunkRequestStatus::None)}
80 Пустое тело функции.
```

<a id="sym-1240835"></a>

## UE::BulkData::Private::FChunkRequest::~FChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 83 · function

```
UE::BulkData::Private::FChunkRequest::~FChunkRequest()
```

Передаёт управление DoneEvent.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает DoneEvent.Wait()
```

<a id="sym-1240836"></a>

## UE::BulkData::Private::FChunkRequest::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 88 · function

```
void UE::BulkData::Private::FChunkRequest::Issue(FIoChunkId ChunkId,FIoReadOptions Options,int32 Priority)
```

AST · строки 88–114

```
90 Вызывает Status.store(uint32(EChunkRequestStatus::Pending), std::memory_order_release)
92 Вызывает check(Options.GetSize() == Buffer.GetSize())
93 Вызывает Options.SetTargetVa(Buffer.GetData())
95 Объявляет — FIoBatch IoBatch = FIoDispatcher::Get().NewBatch();
96 Записывает в Request значение IoBatch.ReadWithCallback(ChunkId, Options, Priority, [this](TIoStatusOr<FIoBuffer> Result) { EChunkRequestStatus ReadyOrCanceled = EChunkRequestStatus::Canceled; if (Result.IsOk()) { SizeResult = Result.ValueOrDie().GetSize(); ReadyOrCanceled = EChunkRequestStatus::DataReady; } Status.store(uint32(ReadyOrCanceled), std::memory_order_release); HandleChunkResult(MoveTemp(Result)); Status.store(uint32(ReadyOrCanceled | EChunkRequestStatus::CallbackTriggered), std::memory_order_release); DoneEvent.Notify(); })
113 Вызывает IoBatch.Issue()
```

<a id="sym-1240837"></a>

## UE::BulkData::Private::FChunkRequest::Issue::__anonb32736360102

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 97 · function

```
UE::BulkData::Private::FChunkRequest::Issue::__anonb32736360102(TIoStatusOr<FIoBuffer> Result)
```

Лямбда AST · строки 97–111

```
96 Захват лямбды — [this]
98 Объявляет — EChunkRequestStatus ReadyOrCanceled = EChunkRequestStatus::Canceled;
100 Если (Result.IsOk())
102   Записывает в SizeResult значение Result.ValueOrDie().GetSize()
103   Записывает в ReadyOrCanceled значение EChunkRequestStatus::DataReady
106 Вызывает Status.store(uint32(ReadyOrCanceled), std::memory_order_release)
107 Вызывает HandleChunkResult(MoveTemp(Result))
108 Вызывает Status.store(uint32(ReadyOrCanceled | EChunkRequestStatus::CallbackTriggered), std::memory_order_release)
110 Вызывает DoneEvent.Notify()
```

<a id="sym-1240838"></a>

## UE::BulkData::Private::FChunkRequest::WaitForChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 116 · function

```
bool UE::BulkData::Private::FChunkRequest::WaitForChunkRequest(float TimeLimitSeconds)
```

AST · строки 116–121

```
118 Вызывает checkf(GetStatus() != EChunkRequestStatus::None, TEXT("The request must be issued before waiting for completion"))
120 Возвращает DoneEvent.WaitFor(TimeLimitSeconds <= 0.0f ? FMonotonicTimeSpan::Infinity() : FMonotonicTimeSpan::FromSeconds(TimeLimitSeconds))
```

<a id="sym-1240839"></a>

## UE::BulkData::Private::FChunkRequest::CancelChunkRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 123 · function

```
void UE::BulkData::Private::FChunkRequest::CancelChunkRequest()
```

AST · строки 123–132

```
125 Вызывает checkf(GetStatus() != EChunkRequestStatus::None, TEXT("The request must be issued before it can be canceled"))
127 Объявляет — uint32 Expected = uint32(EChunkRequestStatus::Pending);
128 Если (Status.compare_exchange_strong(Expected, uint32(EChunkRequestStatus::Canceled)))
130   Вызывает Request.Cancel()
```

<a id="sym-1240840"></a>

## UE::BulkData::Private::FChunkReadFileRequest::FChunkReadFileRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 139 · prototype

```
UE::BulkData::Private::FChunkReadFileRequest::FChunkReadFileRequest(FAsyncFileCallBack * Callback,FIoBuffer && InBuffer)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240846)

<a id="sym-1240841"></a>

## UE::BulkData::Private::FChunkReadFileRequest::~FChunkReadFileRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 140 · prototype

```
UE::BulkData::Private::FChunkReadFileRequest::~FChunkReadFileRequest()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240847)

<a id="sym-1240842"></a>

## UE::BulkData::Private::FChunkReadFileRequest::WaitCompletionImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 142 · prototype

```
void UE::BulkData::Private::FChunkReadFileRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240848)

<a id="sym-1240843"></a>

## UE::BulkData::Private::FChunkReadFileRequest::CancelImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 144 · prototype

```
void UE::BulkData::Private::FChunkReadFileRequest::CancelImpl()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240849)

<a id="sym-1240844"></a>

## UE::BulkData::Private::FChunkReadFileRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 145 · prototype

```
void UE::BulkData::Private::FChunkReadFileRequest::ReleaseMemoryOwnershipImpl()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240850)

<a id="sym-1240845"></a>

## UE::BulkData::Private::FChunkReadFileRequest::HandleChunkResult

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 146 · prototype

```
void UE::BulkData::Private::FChunkReadFileRequest::HandleChunkResult(TIoStatusOr<FIoBuffer> && Result)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240851)

<a id="sym-1240846"></a>

## UE::BulkData::Private::FChunkReadFileRequest::FChunkReadFileRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 149 · function

```
UE::BulkData::Private::FChunkReadFileRequest::FChunkReadFileRequest(FAsyncFileCallBack * Callback,FIoBuffer && InBuffer)
```

AST · строки 149–154

```
150 Инициализирует — : FChunkRequest(MoveTemp(InBuffer)) , IAsyncReadRequest(Callback, false, nullptr)
153 Записывает в Memory значение Buffer.GetData()
```

<a id="sym-1240847"></a>

## UE::BulkData::Private::FChunkReadFileRequest::~FChunkReadFileRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 156 · function

```
UE::BulkData::Private::FChunkReadFileRequest::~FChunkReadFileRequest()
```

AST · строки 156–168

```
158 Вызывает WaitForChunkRequest()
161 Если (Memory == nullptr && Buffer.IsMemoryOwned())
163   Объявляет — const bool bReleased = Buffer.Release().IsOk();
164   Вызывает check(bReleased)
167 Записывает в Memory значение nullptr
```

<a id="sym-1240848"></a>

## UE::BulkData::Private::FChunkReadFileRequest::WaitCompletionImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 170 · function

```
void UE::BulkData::Private::FChunkReadFileRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

Передаёт управление WaitForChunkRequest с аргументами TimeLimitSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает WaitForChunkRequest(TimeLimitSeconds)
```

<a id="sym-1240849"></a>

## UE::BulkData::Private::FChunkReadFileRequest::CancelImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 175 · function

```
void UE::BulkData::Private::FChunkReadFileRequest::CancelImpl()
```

AST · строки 175–179

```
177 Записывает в bCanceled значение true
178 Вызывает CancelChunkRequest()
```

<a id="sym-1240850"></a>

## UE::BulkData::Private::FChunkReadFileRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 181 · function

```
void UE::BulkData::Private::FChunkReadFileRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 181–183

```
182 Пустое тело функции.
```

<a id="sym-1240851"></a>

## UE::BulkData::Private::FChunkReadFileRequest::HandleChunkResult

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 185 · function

```
void UE::BulkData::Private::FChunkReadFileRequest::HandleChunkResult(TIoStatusOr<FIoBuffer> && Result)
```

AST · строки 185–190

```
187 Записывает в bCanceled значение Result.Status().IsOk() == false
188 Вызывает SetDataComplete()
189 Вызывает SetAllComplete()
```

<a id="sym-1240852"></a>

## UE::BulkData::Private::FChunkFileSizeRequest::FChunkFileSizeRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 197 · function

```
UE::BulkData::Private::FChunkFileSizeRequest::FChunkFileSizeRequest(const FIoChunkId & ChunkId,uint64 ChunkSize,FAsyncFileCallBack * Callback)
```

AST · строки 197–205

```
198 Инициализирует — : IAsyncReadRequest(Callback, true, nullptr)
200 Если (ChunkSize > 0)
202   Записывает в Size значение static_cast<int64>(ChunkSize)
204 Вызывает SetComplete()
```

<a id="sym-1240853"></a>

## UE::BulkData::Private::FChunkFileSizeRequest::~FChunkFileSizeRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 207 · prototype

```
UE::BulkData::Private::FChunkFileSizeRequest::~FChunkFileSizeRequest()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240854"></a>

## UE::BulkData::Private::FChunkFileSizeRequest::WaitCompletionImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 211 · function

```
void UE::BulkData::Private::FChunkFileSizeRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 211–216

```
215 Цикл с условием — while (!*(volatile bool*)&bCompleteAndCallbackCalled)
215   Операция — ;
```

<a id="sym-1240855"></a>

## UE::BulkData::Private::FChunkFileSizeRequest::CancelImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 218 · function

```
void UE::BulkData::Private::FChunkFileSizeRequest::CancelImpl()
```

AST · строки 218–220

```
219 Пустое тело функции.
```

<a id="sym-1240856"></a>

## UE::BulkData::Private::FChunkFileSizeRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 222 · function

```
void UE::BulkData::Private::FChunkFileSizeRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-1240857"></a>

## UE::BulkData::Private::FChunkReadFileHandle::FChunkReadFileHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 232 · function

```
UE::BulkData::Private::FChunkReadFileHandle::FChunkReadFileHandle(const FIoChunkId & InChunkId,const FIoOffsetAndLength & InChunkRange,uint64 InChunkSize,uint64 InAvailableChunkSize)
```

AST · строки 232–238

```
233 Инициализирует — : ChunkId(InChunkId) , ChunkRange(InChunkRange) , ChunkSize(InChunkSize) , AvailableChunkSize(InAvailableChunkSize)
237 Пустое тело функции.
```

<a id="sym-1240858"></a>

## UE::BulkData::Private::FChunkReadFileHandle::~FChunkReadFileHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 240 · prototype

```
UE::BulkData::Private::FChunkReadFileHandle::~FChunkReadFileHandle()
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240859"></a>

## UE::BulkData::Private::FChunkReadFileHandle::SizeRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 242 · prototype

```
IAsyncReadRequest * UE::BulkData::Private::FChunkReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240861)

<a id="sym-1240860"></a>

## UE::BulkData::Private::FChunkReadFileHandle::ReadRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 244 · prototype

```
IAsyncReadRequest * UE::BulkData::Private::FChunkReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240862)

<a id="sym-1240861"></a>

## UE::BulkData::Private::FChunkReadFileHandle::SizeRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 258 · function

```
IAsyncReadRequest * UE::BulkData::Private::FChunkReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback)
```

AST · строки 258–261

```
260 Возвращает new FChunkFileSizeRequest(ChunkId, ChunkSize, CompleteCallback)
```

<a id="sym-1240862"></a>

## UE::BulkData::Private::FChunkReadFileHandle::ReadRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 263 · function

```
IAsyncReadRequest * UE::BulkData::Private::FChunkReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags,FAsyncFileCallBack * CompleteCallback,uint8 * UserSuppliedMemory)
```

AST · строки 263–287

```
270 Ветка препроцессора — #if UE_ENABLE_BULKDATA_RANGE_TEST
271   Объявляет — const bool bIsOutsideBulkDataRange = (Offset < static_cast<int64>(ChunkRange.GetOffset())) || ((Offset + BytesToRead) > static_cast<int64>(ChunkRange.GetOffset() + AvailableChunkSize));
276   Вызывает UE_CLOGF(bIsOutsideBulkDataRange, LogSerialization, Warning, "Reading outside of bulk data range, RequestRange='%lld, %lld', BulkDataRange='%llu, %llu', ChunkId='%ls'", Offset, BytesToRead, ChunkRange.GetOffset(), ChunkRange.GetLength(), *LexToString(ChunkId))
281 Объявляет — FIoBuffer Buffer = UserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, UserSuppliedMemory, BytesToRead) : FIoBuffer(BytesToRead);
282 Объявляет — FChunkReadFileRequest* Request = new FChunkReadFileRequest(CompleteCallback, MoveTemp(Buffer));
284 Вызывает Request->Issue(ChunkId, FIoReadOptions(Offset, BytesToRead), ConvertToIoDispatcherPriority(PriorityAndFlags))
286 Возвращает Request
```

<a id="sym-1240863"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::FChunkBulkDataRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 294 · prototype

```
UE::BulkData::Private::FChunkBulkDataRequest::FChunkBulkDataRequest(FBulkDataIORequestCallBack * InCallback,FIoBuffer && InBuffer)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240871)

<a id="sym-1240864"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::~FChunkBulkDataRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 296 · prototype

```
UE::BulkData::Private::FChunkBulkDataRequest::~FChunkBulkDataRequest()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240865"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::PollCompletion

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 298 · function

```
bool UE::BulkData::Private::FChunkBulkDataRequest::PollCompletion() const
```

AST · строки 298–302

```
300 Вызывает checkf(GetStatus() != EChunkRequestStatus::None, TEXT("The request must be issued before polling for completion"))
301 Возвращает EnumHasAnyFlags(GetStatus(), EChunkRequestStatus::CallbackTriggered)
```

<a id="sym-1240866"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::WaitCompletion

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 304 · function

```
bool UE::BulkData::Private::FChunkBulkDataRequest::WaitCompletion(float TimeLimitSeconds=0.0f)
```

AST · строки 304–308

```
306 Вызывает checkf(GetStatus() != EChunkRequestStatus::None, TEXT("The request must be issued before waiting for completion"))
307 Возвращает WaitForChunkRequest(TimeLimitSeconds)
```

<a id="sym-1240867"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::GetReadResults

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 310 · prototype

```
uint8 * UE::BulkData::Private::FChunkBulkDataRequest::GetReadResults()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240872)

<a id="sym-1240868"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::GetSize

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 312 · function

```
int64 UE::BulkData::Private::FChunkBulkDataRequest::GetSize() const
```

AST · строки 312–316

```
314 Вызывает checkf(GetStatus() != EChunkRequestStatus::None, TEXT("The request must be issued before polling for size"))
315 Возвращает EnumHasAnyFlags(GetStatus(), EChunkRequestStatus::DataReady) ? GetSizeResult() : -1
```

<a id="sym-1240869"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::Cancel

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 318 · function

```
void UE::BulkData::Private::FChunkBulkDataRequest::Cancel()
```

Передаёт управление CancelChunkRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает CancelChunkRequest()
```

<a id="sym-1240870"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::HandleChunkResult

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 325 · function

```
void UE::BulkData::Private::FChunkBulkDataRequest::HandleChunkResult(TIoStatusOr<FIoBuffer> && Result)
```

AST · строки 325–332

```
327 Если (Callback)
329   Объявляет — const bool bCanceled = Result.IsOk() == false;
330   Вызывает Callback(bCanceled, this)
```

<a id="sym-1240871"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::FChunkBulkDataRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 337 · function

```
UE::BulkData::Private::FChunkBulkDataRequest::FChunkBulkDataRequest(FBulkDataIORequestCallBack * InCallback,FIoBuffer && InBuffer)
```

AST · строки 337–344

```
338 Инициализирует — : FChunkRequest(MoveTemp(InBuffer))
340 Если (InCallback)
342   Записывает в Callback значение *InCallback
```

<a id="sym-1240872"></a>

## UE::BulkData::Private::FChunkBulkDataRequest::GetReadResults

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 346 · function

```
uint8 * UE::BulkData::Private::FChunkBulkDataRequest::GetReadResults()
```

AST · строки 346–363

```
348 Объявляет — uint8* ReadResult = nullptr;
350 Если (EnumHasAnyFlags(GetStatus(), EChunkRequestStatus::DataReady))
352   Если (Buffer.IsMemoryOwned())
354     Записывает в ReadResult значение Buffer.Release().ConsumeValueOrDie()
356   Иначе
358     Записывает в ReadResult значение Buffer.GetData()
362 Возвращает ReadResult
```

<a id="sym-1240873"></a>

## UE::BulkData::Private::OpenReadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 367 · function

```
bool UE::BulkData::Private::OpenReadBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,EAsyncIOPriorityAndFlags Priority,TFunction<void (FArchive & Ar)> && Read)
```

AST · строки 367–395

```
375 Если (BulkChunkId.IsValid() == false)
377   Возвращает false
380 Объявляет — FIoBatch Batch = FIoDispatcher::Get().NewBatch();
381 Объявляет — FIoRequest Request = Batch.Read(BulkChunkId, FIoReadOptions(Offset, Size), ConvertToIoDispatcherPriority(Priority));
382 Объявляет — FEventRef Event;
383 Вызывает Batch.IssueAndTriggerEvent(Event.Get())
384 Вызывает Event->Wait()
386 Если (const FIoBuffer* Buffer = Request.GetResult())
388   Объявляет — FMemoryReaderView Ar(Buffer->GetView());
389   Вызывает Read(Ar)
391   Возвращает true
394 Возвращает false
```

<a id="sym-1240874"></a>

## UE::BulkData::Private::OpenAsyncReadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 399 · function

```
TUniquePtr<IAsyncReadFileHandle> UE::BulkData::Private::OpenAsyncReadBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,uint64 ChunkSize,uint64 AvailableChunkSize)
```

AST · строки 399–411

```
405 Если (BulkChunkId.IsValid() == false)
407   Возвращает TUniquePtr<IAsyncReadFileHandle>()
410 Возвращает MakeUnique<FChunkReadFileHandle>(BulkChunkId, BulkMeta.GetOffsetAndLength(), ChunkSize, AvailableChunkSize)
```

<a id="sym-1240875"></a>

## UE::BulkData::Private::OpenAsyncReadBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 413 · function

```
TUniquePtr<IAsyncReadFileHandle> UE::BulkData::Private::OpenAsyncReadBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId)
```

AST · строки 413–423

```
415 Если (BulkChunkId.IsValid() == false)
417   Возвращает TUniquePtr<IAsyncReadFileHandle>()
420 Объявляет — TIoStatusOr<uint64> Status = FIoDispatcher::Get().GetSizeForChunk(BulkChunkId);
421 Объявляет — const uint64 ChunkSize = Status.IsOk() ? Status.ValueOrDie() : 0;
422 Возвращает MakeUnique<FChunkReadFileHandle>(BulkChunkId, BulkMeta.GetOffsetAndLength(), ChunkSize, ChunkSize)
```

<a id="sym-1240876"></a>

## UE::BulkData::Private::CreateStreamingRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 427 · function

```
TUniquePtr<IBulkDataIORequest> UE::BulkData::Private::CreateStreamingRequest(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,EAsyncIOPriorityAndFlags Priority,FBulkDataIORequestCallBack * Callback,uint8 * UserSuppliedMemory)
```

AST · строки 427–446

```
436 Если (BulkChunkId.IsValid() == false)
438   Возвращает TUniquePtr<IBulkDataIORequest>()
441 Объявляет — FIoBuffer Buffer = UserSuppliedMemory ? FIoBuffer(FIoBuffer::Wrap, UserSuppliedMemory, Size) : FIoBuffer(Size);
442 Объявляет — FChunkBulkDataRequest* Request = new FChunkBulkDataRequest(Callback, MoveTemp(Buffer));
443 Вызывает Request->Issue(BulkChunkId, FIoReadOptions(Offset, Size), ConvertToIoDispatcherPriority(Priority))
445 Возвращает TUniquePtr<IBulkDataIORequest>(Request)
```

<a id="sym-1240877"></a>

## UE::BulkData::Private::TryMemoryMapBulkData

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 450 · function

```
bool UE::BulkData::Private::TryMemoryMapBulkData(const FBulkMetaData & BulkMeta,const FIoChunkId & BulkChunkId,int64 Offset,int64 Size,FIoMappedRegion & OutRegion)
```

AST · строки 450–466

```
457 Объявляет — TIoStatusOr<FIoMappedRegion> Status = FIoDispatcher::Get().OpenMapped(BulkChunkId, FIoReadOptions(Offset, Size));
459 Если (Status.IsOk())
461   Записывает в OutRegion значение Status.ConsumeValueOrDie()
462   Возвращает true
465 Возвращает false
```

<a id="sym-1240878"></a>

## FBulkDataRequest::IHandle::~IHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 472 · function

```
FBulkDataRequest::IHandle::~IHandle()
```

Границы Ctags · строки 472–474

```
473 Пустое тело функции.
```

<a id="sym-1240879"></a>

## FHandleBase::FHandleBase

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 481 · prototype

```
FHandleBase::FHandleBase()
```

Явное объявление · строки 481–481

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240880"></a>

## FHandleBase::FHandleBase

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 482 · function

```
FHandleBase::FHandleBase(FBulkDataRequest::EStatus InStatus)
```

AST · строки 482–484

```
483 Инициализирует — : Status(uint32(InStatus))
484 Пустое тело функции.
```

<a id="sym-1240881"></a>

## FHandleBase::AddRef

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 486 · function

```
void FHandleBase::AddRef()
```

Передаёт управление RefCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1240882"></a>

## FHandleBase::Release

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 491 · function

```
void FHandleBase::Release()
```

AST · строки 491–497

```
493 Если (RefCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
495   Операция — delete this
```

<a id="sym-1240883"></a>

## FHandleBase::GetRefCount

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 499 · function

```
uint32 FHandleBase::GetRefCount() const
```

AST · строки 499–502

```
501 Возвращает uint32(RefCount.load(std::memory_order_relaxed))
```

<a id="sym-1240884"></a>

## FHandleBase::GetStatus

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 504 · function

```
FBulkDataBatchRequest::EStatus FHandleBase::GetStatus() const
```

AST · строки 504–507

```
506 Возвращает FBulkDataBatchRequest::EStatus(Status.load(std::memory_order_consume))
```

<a id="sym-1240885"></a>

## FHandleBase::SetStatus

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 509 · function

```
void FHandleBase::SetStatus(FBulkDataBatchRequest::EStatus InStatus)
```

AST · строки 509–512

```
511 Вызывает Status.store(uint32(InStatus), std::memory_order_release)
```

<a id="sym-1240886"></a>

## FHandleBase::Cancel

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 514 · function

```
bool FHandleBase::Cancel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 514–517

```
516 Возвращает false
```

<a id="sym-1240887"></a>

## FHandleBase::Wait

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 519 · function

```
bool FHandleBase::Wait(uint32 Milliseconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 519–522

```
521 Возвращает false
```

<a id="sym-1240888"></a>

## FHandleBase::UpdatePriority

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 524 · function

```
void FHandleBase::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

AST · строки 524–526

```
525 Пустое тело функции.
```

<a id="sym-1240889"></a>

## GetStatusFromIoErrorCode

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 535 · function

```
FBulkDataRequest::EStatus GetStatusFromIoErrorCode(const EIoErrorCode ErrorCode)
```

AST · строки 535–553

```
537 Если (ErrorCode == EIoErrorCode::Unknown)
539   Возвращает FBulkDataRequest::EStatus::Pending
541 Иначе
541   Если (ErrorCode == EIoErrorCode::Ok)
543     Возвращает FBulkDataRequest::EStatus::Ok
545   Иначе
545     Если (ErrorCode == EIoErrorCode::Cancelled)
547       Возвращает FBulkDataRequest::EStatus::Cancelled
549     Иначе
551       Возвращает FBulkDataRequest::EStatus::Error
```

<a id="sym-1240890"></a>

## FChunkBatchReadRequest::FChunkBatchReadRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 558 · prototype

```
FChunkBatchReadRequest::FChunkBatchReadRequest()
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240891"></a>

## FChunkBatchReadRequest::FChunkBatchReadRequest

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 559 · function

```
FChunkBatchReadRequest::FChunkBatchReadRequest(FBulkDataRequest::IHandle * InBatch)
```

AST · строки 559–561

```
560 Инициализирует — : Batch(InBatch)
561 Пустое тело функции.
```

<a id="sym-1240892"></a>

## FChunkBatchReadRequest::AddRef

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 563 · function

```
void FChunkBatchReadRequest::AddRef()
```

Передаёт управление Batch->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает Batch->AddRef()
```

<a id="sym-1240893"></a>

## FChunkBatchReadRequest::Release

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 568 · function

```
void FChunkBatchReadRequest::Release()
```

Передаёт управление Batch->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает Batch->Release()
```

<a id="sym-1240894"></a>

## FChunkBatchReadRequest::GetRefCount

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 573 · function

```
uint32 FChunkBatchReadRequest::GetRefCount() const
```

Возвращает результат Batch->GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает Batch->GetRefCount()
```

<a id="sym-1240895"></a>

## FChunkBatchReadRequest::GetStatus

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 578 · function

```
FBulkDataRequest::EStatus FChunkBatchReadRequest::GetStatus() const
```

AST · строки 578–581

```
580 Возвращает GetStatusFromIoErrorCode(IoHandle.Status().GetErrorCode())
```

<a id="sym-1240896"></a>

## FChunkBatchReadRequest::Cancel

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 583 · function

```
bool FChunkBatchReadRequest::Cancel()
```

AST · строки 583–591

```
585 Если (IoHandle.Status().GetErrorCode() == EIoErrorCode::Unknown)
587   Вызывает IoHandle.Cancel()
588   Возвращает true
590 Возвращает false
```

<a id="sym-1240897"></a>

## FChunkBatchReadRequest::Wait

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 593 · function

```
bool FChunkBatchReadRequest::Wait(uint32 Milliseconds)
```

AST · строки 593–597

```
595 Вызывает checkNoEntry()
596 Возвращает true
```

<a id="sym-1240898"></a>

## FChunkBatchReadRequest::UpdatePriority

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 599 · function

```
void FChunkBatchReadRequest::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

AST · строки 599–606

```
601 Если (IoHandle.Status().GetErrorCode() <= EIoErrorCode::Unknown )
603   Объявляет — const int32 IoPriority = ConvertToIoDispatcherPriority(Priority);
604   Вызывает IoHandle.UpdatePriority(IoPriority)
```

<a id="sym-1240899"></a>

## FBulkDataBatchRequest::FBatchHandle::FBatchHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 616 · function

```
FBulkDataBatchRequest::FBatchHandle::FBatchHandle(int32 BatchMaxCount)
```

AST · строки 616–624

```
618 Если (BatchMaxCount > 0)
620   Вызывает Requests.Reserve(BatchMaxCount)
623 Вызывает TRACE_COUNTER_INCREMENT(BulkDataBatchRequest_Count)
```

<a id="sym-1240900"></a>

## FBulkDataBatchRequest::FBatchHandle::~FBatchHandle

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 626 · function

```
FBulkDataBatchRequest::FBatchHandle::~FBatchHandle()
```

AST · строки 626–632

```
628 Вызывает Cancel()
629 Вызывает Wait(MAX_uint32)
631 Вызывает TRACE_COUNTER_DECREMENT(BulkDataBatchRequest_Count)
```

<a id="sym-1240901"></a>

## FBulkDataBatchRequest::FBatchHandle::Cancel

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 634 · function

```
bool FBulkDataBatchRequest::FBatchHandle::Cancel()
```

AST · строки 634–652

```
636 Если (FBulkDataRequest::EStatus::None == GetStatus())
638   Вызывает CompleteBatch(FBulkDataRequest::EStatus::Cancelled)
639   Возвращает true
641 Иначе
641   Если (FBulkDataRequest::EStatus::Pending == GetStatus())
643     Перебор — for (FChunkBatchReadRequest& Request : Requests)
645       Вызывает Request.Cancel()
648     Возвращает true
651 Возвращает false
```

<a id="sym-1240902"></a>

## FBulkDataBatchRequest::FBatchHandle::Wait

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 654 · function

```
bool FBulkDataBatchRequest::FBatchHandle::Wait(uint32 Milliseconds)
```

AST · строки 654–658

```
656 Вызывает check(GetStatus() != FBulkDataRequest::EStatus::None)
657 Возвращает DoneEvent.WaitFor(UE::FMonotonicTimeSpan::FromMilliseconds(Milliseconds))
```

<a id="sym-1240903"></a>

## FBulkDataBatchRequest::FBatchHandle::UpdatePriority

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 660 · function

```
void FBulkDataBatchRequest::FBatchHandle::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

AST · строки 660–666

```
662 Перебор — for (FChunkBatchReadRequest& ReadRequest : Requests)
664   Вызывает ReadRequest.UpdatePriority(Priority)
```

<a id="sym-1240904"></a>

## FBulkDataBatchRequest::FBatchHandle::Read

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 668 · function

```
void FBulkDataBatchRequest::FBatchHandle::Read(const FIoChunkId & BulkChunkId,const FIoReadOptions & Options,EAsyncIOPriorityAndFlags Priority,FIoReadCallback && Callback,FBulkDataBatchReadRequest * OutRequest)
```

AST · строки 668–684

```
675 Объявляет — const int32 IoPriority = ConvertToIoDispatcherPriority(Priority);
677 Объявляет — FChunkBatchReadRequest* Request = new (Requests) FChunkBatchReadRequest(this);
678 Записывает в Request->IoHandle значение IoBatch.ReadWithCallback(BulkChunkId, Options, IoPriority, MoveTemp(Callback))
680 Если (OutRequest)
682   Записывает в *OutRequest значение FBulkDataBatchReadRequest(Request)
```

<a id="sym-1240905"></a>

## FBulkDataBatchRequest::FBatchHandle::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 686 · function

```
void FBulkDataBatchRequest::FBatchHandle::Issue(FBulkDataRequest::FCompletionCallback && Callback)
```

AST · строки 686–717

```
688 Записывает в CompletionCallback значение MoveTemp(Callback)
690 Если (Requests.IsEmpty())
692   Вызывает CompleteBatch(FBulkDataRequest::EStatus::Ok)
693   Завершает вызов без значения
696 Вызывает TRACE_COUNTER_INCREMENT(BulkDataBatchRequest_PendingCount)
698 Вызывает SetStatus(FBulkDataRequest::EStatus::Pending)
700 Вызывает IoBatch.IssueWithCallback([this]() { FBulkDataRequest::EStatus BatchStatus = FBulkDataRequest::EStatus::Ok; for (FChunkBatchReadRequest& Request : Requests) { if (EIoErrorCode ErrorCode = Request.IoHandle.Status().GetErrorCode(); ErrorCode != EIoErrorCode::Ok) { BatchStatus = ErrorCode == EIoErrorCode::Cancelled ? FBulkDataRequest::EStatus::Cancelled : FBulkDataRequest::EStatus::Error; break; } } CompleteBatch(BatchStatus); TRACE_COUNTER_DECREMENT(BulkDataBatchRequest_PendingCount); })
```

<a id="sym-1240906"></a>

## FBulkDataBatchRequest::FBatchHandle::Issue::__anonb32736360202

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 701 · function

```
FBulkDataBatchRequest::FBatchHandle::Issue::__anonb32736360202()
```

Лямбда AST · строки 701–716

```
700 Захват лямбды — [this]
702 Объявляет — FBulkDataRequest::EStatus BatchStatus = FBulkDataRequest::EStatus::Ok;
704 Перебор — for (FChunkBatchReadRequest& Request : Requests)
706   Если (EIoErrorCode ErrorCode = Request.IoHandle.Status().GetErrorCode(); ErrorCode != EIoErrorCode::Ok)
708     Записывает в BatchStatus значение ErrorCode == EIoErrorCode::Cancelled ? FBulkDataRequest::EStatus::Cancelled : FBulkDataRequest::EStatus::Error
709     Выходит из ближайшего цикла или switch — break;
713 Вызывает CompleteBatch(BatchStatus)
715 Вызывает TRACE_COUNTER_DECREMENT(BulkDataBatchRequest_PendingCount)
```

<a id="sym-1240907"></a>

## FBulkDataBatchRequest::FBatchHandle::CompleteBatch

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 720 · function

```
void FBulkDataBatchRequest::FBatchHandle::CompleteBatch(FBulkDataRequest::EStatus CompletionStatus)
```

AST · строки 720–729

```
722 Если (CompletionCallback)
724   Вызывает CompletionCallback(CompletionStatus)
727 Вызывает SetStatus(CompletionStatus)
728 Вызывает DoneEvent.Notify()
```

<a id="sym-1240908"></a>

## FBulkDataBatchRequest::Wait

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 742 · function

```
void FBulkDataBatchRequest::Wait()
```

AST · строки 742–748

```
744 Если (Handle.IsValid())
746   Вызывает Handle->Wait(MAX_uint32)
```

<a id="sym-1240909"></a>

## FBulkDataBatchRequest::WaitFor

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 750 · function

```
bool FBulkDataBatchRequest::WaitFor(uint32 Milliseconds)
```

AST · строки 750–758

```
752 Если (Handle.IsValid())
754   Возвращает Handle->Wait(Milliseconds)
757 Возвращает false
```

<a id="sym-1240910"></a>

## FBulkDataBatchRequest::WaitFor

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 760 · function

```
bool FBulkDataBatchRequest::WaitFor(const FTimespan & WaitTime)
```

AST · строки 760–763

```
762 Возвращает WaitFor((uint32)FMath::Clamp<int64>(WaitTime.GetTicks() / ETimespan::TicksPerMillisecond, 0, MAX_uint32))
```

<a id="sym-1240911"></a>

## FBulkDataBatchRequest::UpdatePriority

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 765 · function

```
void FBulkDataBatchRequest::UpdatePriority(const EAsyncIOPriorityAndFlags Priority)
```

AST · строки 765–771

```
767 Если (Handle.IsValid() && Handle->GetStatus() <= EStatus::Pending)
769   Вызывает Handle->UpdatePriority(Priority)
```

<a id="sym-1240912"></a>

## FBulkDataBatchRequest::FBuilder::FBuilder

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 775 · function

```
FBulkDataBatchRequest::FBuilder::FBuilder(int32 MaxCount)
```

Границы Ctags · строки 775–778

```
777 Пустое тело функции.
```

<a id="sym-1240913"></a>

## FBulkDataBatchRequest::FBuilder::~FBuilder

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 780 · function

```
FBulkDataBatchRequest::FBuilder::~FBuilder()
```

Границы Ctags · строки 780–782

```
781 Пустое тело функции.
```

<a id="sym-1240914"></a>

## FBulkDataBatchRequest::FBuilder::GetBatch

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 784 · function

```
FBulkDataBatchRequest::FBatchHandle & FBulkDataBatchRequest::FBuilder::GetBatch()
```

Границы Ctags · строки 784–792

```
786 Если (Batch.IsValid() == false)
788   Записывает в Batch значение new FBulkDataBatchRequest::FBatchHandle(BatchMax)
791 Возвращает *Batch
```

<a id="sym-1240915"></a>

## FBulkDataBatchRequest::FBuilder::IssueBatch

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 794 · function

```
void FBulkDataBatchRequest::FBuilder::IssueBatch(FBulkDataBatchRequest * OutRequest,FCompletionCallback && Callback)
```

Границы Ctags · строки 794–806

```
796 Вызывает check(Batch.IsValid())
797 Вызывает checkf(OutRequest != nullptr || Batch->GetRefCount() > 1, TEXT("At least one request handle needs to be used when creating a batch request"))
799 Объявляет — TRefCountPtr<FBulkDataBatchRequest::FBatchHandle> NewBatch = MoveTemp(Batch);
800 Вызывает NewBatch->Issue(MoveTemp(Callback))
802 Если (OutRequest)
804   Записывает в *OutRequest значение FBulkDataBatchRequest(NewBatch.GetReference())
```

<a id="sym-1240916"></a>

## FBulkDataBatchRequest::FBatchBuilder::FBatchBuilder

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 808 · function

```
FBulkDataBatchRequest::FBatchBuilder::FBatchBuilder(int32 MaxCount)
```

Границы Ctags · строки 808–811

```
810 Пустое тело функции.
```

<a id="sym-1240917"></a>

## FBulkDataBatchRequest::FBatchBuilder::IsEmpty

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 813 · function

```
bool FBulkDataBatchRequest::FBatchBuilder::IsEmpty() const
```

Результат определяет оператор == для левого операнда BatchCount и правого операнда 0.

Границы Ctags · строки 813–816

```
815 Возвращает BatchCount == 0
```

<a id="sym-1240918"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 818 · function

```
FBulkDataBatchRequest::FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(FBulkData & BulkData,EAsyncIOPriorityAndFlags Priority)
```

Границы Ctags · строки 818–846

```
820 Если (BulkData.IsBulkDataLoaded())
822   Операция — ++NumLoaded
823   Возвращает *this
826 Вызывает GetBatch().Read( BulkData.BulkChunkId, FIoReadOptions(BulkData.GetBulkDataOffsetInFile(), BulkData.GetBulkDataSize()), Priority, [BulkData = &BulkData](TIoStatusOr<FIoBuffer> Status) { if (Status.IsOk()) { FIoBuffer Buffer = Status.ConsumeValueOrDie(); void* Data = BulkData->ReallocateData(Buffer.GetSize()); FMemoryReaderView Ar(Buffer.GetView(), true); BulkData->SerializeBulkData(Ar, Data, Buffer.GetSize(), EBulkDataFlags(BulkData->GetBulkDataFlags())); } }, nullptr)
843 Операция — ++BatchCount
845 Возвращает *this
```

<a id="sym-1240919"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read::__anonb32736360302

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 831 · function

```
FBulkDataBatchRequest::FBatchBuilder::Read::__anonb32736360302(TIoStatusOr<FIoBuffer> Status)
```

Лямбда AST · строки 831–840

```
830 Захват лямбды — [BulkData = &BulkData]
832 Если (Status.IsOk())
834   Объявляет — FIoBuffer Buffer = Status.ConsumeValueOrDie();
835   Объявляет — void* Data = BulkData->ReallocateData(Buffer.GetSize());
837   Объявляет — FMemoryReaderView Ar(Buffer.GetView(), true);
838   Вызывает BulkData->SerializeBulkData(Ar, Data, Buffer.GetSize(), EBulkDataFlags(BulkData->GetBulkDataFlags()))
```

<a id="sym-1240920"></a>

## FBulkDataBatchRequest::FBatchBuilder::Read

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 848 · function

```
FBulkDataBatchRequest::FBatchBuilder & FBulkDataBatchRequest::FBatchBuilder::Read(const FBulkData & BulkData,uint64 Offset,uint64 Size,EAsyncIOPriorityAndFlags Priority,FIoBuffer & Dst,FBulkDataBatchReadRequest * OutRequest)
```

Границы Ctags · строки 848–883

```
856 Вызывает ensureMsgf(Size == MAX_uint64 || (Offset + Size) <= uint64(BulkData.GetBulkDataSize()), TEXT("%s: Trying to read past the end of the payload, Offset: %llu, ReadSize: %llu, Payload Size: %lld"), *BulkData.GetDebugName(), Size, Offset, BulkData.GetBulkDataSize())
863 Объявляет — const uint64 ReadOffset = BulkData.GetBulkDataOffsetInFile() + Offset;
864 Объявляет — const uint64 ReadSize = FMath::Min(uint64(BulkData.GetBulkDataSize()), Size);
866 Вызывает checkf(Dst.GetSize() == 0 || Dst.GetSize() == ReadSize, TEXT("Buffer size (%llu) does not match the read size (%llu)"), Dst.GetSize(), Size)
868 Если (Dst.GetSize() == 0)
870   Записывает в Dst значение FIoBuffer(ReadSize)
873 Вызывает GetBatch().Read( BulkData.BulkChunkId, FIoReadOptions(ReadOffset, ReadSize, Dst.GetData(), (Priority & AIOP_FLAG_HW_TARGET_MEMORY) ? EIoReadOptionsFlags::HardwareTargetBuffer : EIoReadOptionsFlags::None), Priority, FIoReadCallback(), OutRequest)
880 Операция — ++BatchCount
882 Возвращает *this
```

<a id="sym-1240921"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 885 · function

```
void FBulkDataBatchRequest::FBatchBuilder::Issue(FCompletionCallback && Callback,FBulkDataBatchRequest & OutRequest)
```

Границы Ctags · строки 885–894

```
887 Если (NumLoaded > 0 && BatchCount == 0)
889   Записывает в OutRequest значение FBulkDataBatchRequest(new FHandleBase(EStatus::Ok))
890   Завершает вызов без значения
893 Вызывает IssueBatch(&OutRequest, MoveTemp(Callback))
```

<a id="sym-1240922"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 896 · function

```
void FBulkDataBatchRequest::FBatchBuilder::Issue(FBulkDataBatchRequest & OutRequest)
```

Границы Ctags · строки 896–899

```
898 Вызывает Issue(FCompletionCallback(), OutRequest)
```

<a id="sym-1240923"></a>

## FBulkDataBatchRequest::FBatchBuilder::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 901 · function

```
void FBulkDataBatchRequest::FBatchBuilder::Issue()
```

Границы Ctags · строки 901–911

```
903 Вызывает check(NumLoaded > 0 || BatchCount > 0)
905 Если (NumLoaded > 0 && BatchCount == 0)
907   Завершает вызов без значения
910 Вызывает IssueBatch(nullptr, FCompletionCallback())
```

<a id="sym-1240924"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::FScatterGatherBuilder

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 913 · function

```
FBulkDataBatchRequest::FScatterGatherBuilder::FScatterGatherBuilder(int32 MaxCount)
```

Границы Ctags · строки 913–920

```
916 Если (MaxCount > 0)
918   Вызывает Requests.Reserve(MaxCount)
```

<a id="sym-1240925"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::Read

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 922 · function

```
FBulkDataBatchRequest::FScatterGatherBuilder & FBulkDataBatchRequest::FScatterGatherBuilder::Read(const FBulkData & BulkData,uint64 Offset,uint64 Size)
```

Границы Ctags · строки 922–948

```
924 Вызывает check(Size == MAX_uint64 || Size <= uint64(BulkData.GetBulkDataSize()))
926 Объявляет — const uint64 ReadOffset = BulkData.GetBulkDataOffsetInFile() + Offset;
927 Объявляет — const uint64 ReadSize = FMath::Min(uint64(BulkData.GetBulkDataSize()), Size);
929 Если (Requests.Num() > 0)
931   Объявляет — FRequest& Last = Requests.Last();
933   Объявляет — const bool bContiguous = Last.Offset + Last.Size == ReadOffset && Last.BulkData->GetBulkDataFlags() == BulkData.GetBulkDataFlags() && Last.BulkData->BulkChunkId == BulkData.BulkChunkId;
938   Если (bContiguous)
940     Обновляет Last.Size операцией += с ReadSize
941     Возвращает *this
945 Вызывает Requests.Add(FRequest {&BulkData, ReadOffset, ReadSize})
947 Возвращает *this
```

<a id="sym-1240926"></a>

## FBulkDataBatchRequest::FScatterGatherBuilder::Issue

Source/Runtime/CoreUObject/Private/Serialization/BulkDataStreaming.cpp, строка 950 · function

```
void FBulkDataBatchRequest::FScatterGatherBuilder::Issue(FIoBuffer & Dst,EAsyncIOPriorityAndFlags Priority,FCompletionCallback && Callback,FBulkDataBatchRequest & OutRequest)
```

Границы Ctags · строки 950–981

```
952 Вызывает check(Requests.IsEmpty() == false)
954 Объявляет — uint64 TotalSize = 0;
955 Перебор — for (const FRequest& Request : Requests)
957   Обновляет TotalSize операцией += с Request.Size
960 Вызывает check(Dst.GetSize() == 0 || Dst.GetSize() == TotalSize)
962 Если (Dst.GetSize() != TotalSize)
964   Записывает в Dst значение FIoBuffer(TotalSize)
967 Объявляет — FMutableMemoryView DstView = Dst.GetMutableView();
968 Перебор — for (const FRequest& Request : Requests)
970   Вызывает GetBatch().Read( Request.BulkData->BulkChunkId, FIoReadOptions(Request.Offset, Request.Size, DstView.GetData()), Priority, FIoReadCallback(), nullptr)
977   Вызывает DstView.RightChopInline(Request.Size)
980 Вызывает IssueBatch(&OutRequest, MoveTemp(Callback))
```

<a id="sym-1240927"></a>

## FDeferredMessageLog::FDeferredMessageLog

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 15 · function

```
FDeferredMessageLog::FDeferredMessageLog(const FName & InLogCategory)
```

AST · строки 15–25

```
16 Инициализирует — : LogCategory(InLogCategory)
18 Объявляет — FScopeLock MessagesLock(&MessagesCritical);
19 Объявляет — TArray<TSharedRef<FTokenizedMessage>>** ExistingCategoryMessages = Messages.Find(LogCategory);
20 Если (!ExistingCategoryMessages)
22   Объявляет — TArray<TSharedRef<FTokenizedMessage>>* CategoryMessages = new TArray<TSharedRef<FTokenizedMessage>>();
23   Вызывает Messages.Add(LogCategory, CategoryMessages)
```

<a id="sym-1240928"></a>

## FDeferredMessageLog::AddMessage

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 27 · function

```
void FDeferredMessageLog::AddMessage(TSharedRef<FTokenizedMessage> & Message)
```

AST · строки 27–33

```
29 Объявляет — FScopeLock MessagesLock(&MessagesCritical);
30 Объявляет — TArray<TSharedRef<FTokenizedMessage>>* CategoryMessages = Messages.FindRef(LogCategory);
31 Вызывает check(CategoryMessages)
32 Вызывает CategoryMessages->Add(Message)
```

<a id="sym-1240929"></a>

## FDeferredMessageLog::Info

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 35 · function

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Info(const FText & InMessage)
```

AST · строки 35–40

```
37 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, InMessage);
38 Вызывает AddMessage(Message)
39 Возвращает Message
```

<a id="sym-1240930"></a>

## FDeferredMessageLog::Warning

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 42 · function

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Warning(const FText & InMessage)
```

AST · строки 42–47

```
44 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, InMessage);
45 Вызывает AddMessage(Message)
46 Возвращает Message
```

<a id="sym-1240931"></a>

## FDeferredMessageLog::Error

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 49 · function

```
TSharedRef<FTokenizedMessage> FDeferredMessageLog::Error(const FText & InMessage)
```

AST · строки 49–54

```
51 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, InMessage);
52 Вызывает AddMessage(Message)
53 Возвращает Message
```

<a id="sym-1240932"></a>

## FDeferredMessageLog::Flush

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 56 · function

```
void FDeferredMessageLog::Flush()
```

AST · строки 56–68

```
58 Объявляет — FScopeLock MessagesLock(&MessagesCritical);
59 Перебор — for (auto& CategoryMessages : Messages)
61   Если (CategoryMessages.Value->Num())
63     Объявляет — FMessageLog LoaderLog(CategoryMessages.Key);
64     Вызывает LoaderLog.AddMessages(*CategoryMessages.Value)
65     Вызывает CategoryMessages.Value->Empty(CategoryMessages.Value->Num())
```

<a id="sym-1240933"></a>

## FDeferredMessageLog::Cleanup

Source/Runtime/CoreUObject/Private/Serialization/DeferredMessageLog.cpp, строка 70 · function

```
void FDeferredMessageLog::Cleanup()
```

AST · строки 70–77

```
72 Перебор — for (auto& CategoryMessages : Messages)
74   Операция — delete CategoryMessages.Value
76 Вызывает Messages.Empty()
```

<a id="sym-1240934"></a>

## UE::DerivedData::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 45 · function

```
FStringBuilderBase & UE::DerivedData::Private::operator <<(FStringBuilderBase & Builder,const FCookedData & CookedData)
```

Границы Ctags · строки 45–58

```
47 Операция — Builder << TEXTVIEW("Chunk: ID ")
48 Вызывает String::BytesToHexLower(MakeArrayView(CookedData.ChunkId), Builder)
49 Если (CookedData.ChunkOffset)
51   Операция — Builder << TEXTVIEW(" / Offset ") << CookedData.ChunkOffset
53 Если (CookedData.ChunkSize != MAX_uint64)
55   Операция — Builder << TEXTVIEW(" / Size ") << CookedData.ChunkSize
57 Возвращает Builder
```

<a id="sym-1240935"></a>

## UE::DerivedData::Private::FCookedData::ReferenceEquals

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 60 · function

```
bool UE::DerivedData::Private::FCookedData::ReferenceEquals(const FCookedData & Other) const
```

AST · строки 60–63

```
62 Возвращает ChunkOffset == Other.ChunkOffset && ChunkSize == Other.ChunkSize && MakeArrayView(ChunkId) == Other.ChunkId
```

<a id="sym-1240936"></a>

## UE::DerivedData::Private::FCookedData::ReferenceHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 65 · function

```
uint32 UE::DerivedData::Private::FCookedData::ReferenceHash() const
```

AST · строки 65–72

```
67 Объявляет — FXxHash64Builder Builder;
68 Вызывает Builder.Update(&ChunkOffset, sizeof(ChunkOffset))
69 Вызывает Builder.Update(&ChunkSize, sizeof(ChunkSize))
70 Вызывает Builder.Update(MakeMemoryView(ChunkId))
71 Возвращает uint32(Builder.Finalize().Hash)
```

<a id="sym-1240937"></a>

## UE::DerivedData::Private::FCookedData::Serialize

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 74 · function

```
void UE::DerivedData::Private::FCookedData::Serialize(FArchive & Ar)
```

AST · строки 74–81

```
76 Операция — Ar << ChunkOffset
77 Операция — Ar << ChunkSize
78 Операция — static_assert(sizeof(ChunkId) == sizeof(FIoChunkId));
79 Вызывает Ar.Serialize(ChunkId, sizeof(ChunkId))
80 Операция — Ar << Flags
```

<a id="sym-1240938"></a>

## UE::DerivedData::Private::FCacheKeyWithId::FCacheKeyWithId

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 94 · function

```
UE::DerivedData::Private::FCacheKeyWithId::FCacheKeyWithId(const FCacheKey & InKey,const FValueId & InId)
```

AST · строки 94–98

```
95 Инициализирует — : Key(InKey) , Id(InId)
97 Пустое тело функции.
```

<a id="sym-1240939"></a>

## UE::DerivedData::Private::FCacheKeyWithId::operator ==

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 100 · function

```
bool UE::DerivedData::Private::FCacheKeyWithId::operator ==(const FCacheKeyWithId & Other) const
```

AST · строки 100–103

```
102 Возвращает Key == Other.Key && Id == Other.Id
```

<a id="sym-1240940"></a>

## UE::DerivedData::Private::FCompositeBufferWithHash::FCompositeBufferWithHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 112 · function

```
UE::DerivedData::Private::FCompositeBufferWithHash::FCompositeBufferWithHash(ArgTypes &&...Args)
```

AST · строки 112–116

```
113 Инициализирует — : Buffer(Forward<ArgTypes>(Args)...) , Hash(FIoHash::HashBuffer(Buffer))
115 Пустое тело функции.
```

<a id="sym-1240941"></a>

## UE::DerivedData::Private::FCompositeBufferWithHash::operator ==

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 118 · function

```
bool UE::DerivedData::Private::FCompositeBufferWithHash::operator ==(const FCompositeBufferWithHash & Other) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда Other.Hash.

AST · строки 118–121

```
120 Возвращает Hash == Other.Hash
```

<a id="sym-1240942"></a>

## UE::DerivedData::Private::FEditorData::FEditorData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 128 · function

```
UE::DerivedData::Private::FEditorData::FEditorData(const FSharedString & InName,ArgTypes &&...Args)
```

AST · строки 128–132

```
129 Инициализирует — : Name(InName) , Data(Forward<ArgTypes>(Args)...)
131 Пустое тело функции.
```

<a id="sym-1240943"></a>

## UE::DerivedData::Private::FEditorData::GetName

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 134 · function

```
const FSharedString & UE::DerivedData::Private::FEditorData::GetName() const
```

Границы Ctags · строки 134–134

```
134 Возвращает Name
```

<a id="sym-1240944"></a>

## UE::DerivedData::Private::FEditorData::ReferenceEquals

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 138 · prototype

```
bool UE::DerivedData::Private::FEditorData::ReferenceEquals(const FEditorData & Other) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240951)

<a id="sym-1240945"></a>

## UE::DerivedData::Private::FEditorData::ReferenceHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 139 · prototype

```
uint32 UE::DerivedData::Private::FEditorData::ReferenceHash() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240952)

<a id="sym-1240946"></a>

## UE::DerivedData::Private::FEditorData::Visit

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 142 · function

```
void UE::DerivedData::Private::FEditorData::Visit(VisitorType && Visitor) const
```

AST · строки 142–145

```
144 Вызывает ::Visit(Visitor, Data)
```

<a id="sym-1240947"></a>

## UE::DerivedData::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 158 · function

```
FStringBuilderBase & UE::DerivedData::Private::operator <<(FStringBuilderBase & Builder,const FEditorData & EditorData)
```

Границы Ctags · строки 158–195

```
160 Операция — struct FVisitor { inline void operator()(const FCompositeBufferWithHash& BufferWithHash) const { Builder << TEXTVIEW("Buffer: Size ") << BufferWithHash.Buffer.GetSize() << TEXTVIEW(" Hash ") << BufferWithHash.Hash; } inline void operator()(const FCompressedBuffer& Buffer) const { Builder << TEXTVIEW("Buffer: CompressedSize ") << Buffer.GetCompressedSize() << TEXTVIEW(" Size ") << Buffer.GetRawSize() << TEXTVIEW(" Hash ") << Buffer.GetRawHash(); } inline void operator()(const FCacheKeyWithId& CacheKeyWithId) const { Builder << TEXTVIEW("Cache: Key ") << CacheKeyWithId.Key; if (CacheKeyWithId.Id.IsValid()) { Builder << TEXTVIEW(" ID ") << CacheKeyWithId.Id; } } FStringBuilderBase& Builder; }
189 Вызывает Visit(FVisitor{Builder}, EditorData.Data)
190 Если (!EditorData.Name.IsEmpty())
192   Операция — Builder << TEXTVIEW(" for ") << EditorData.Name
194 Возвращает Builder
```

<a id="sym-1240948"></a>

## UE::DerivedData::Private::operator <<::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 162 · function

```
void UE::DerivedData::Private::operator <<::FVisitor::operator ()(const FCompositeBufferWithHash & BufferWithHash) const
```

AST · строки 162–167

```
164 Операция — Builder << TEXTVIEW("Buffer: Size ") << BufferWithHash.Buffer.GetSize() << TEXTVIEW(" Hash ") << BufferWithHash.Hash
```

<a id="sym-1240949"></a>

## UE::DerivedData::Private::operator <<::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 169 · function

```
void UE::DerivedData::Private::operator <<::FVisitor::operator ()(const FCompressedBuffer & Buffer) const
```

AST · строки 169–175

```
171 Операция — Builder << TEXTVIEW("Buffer: CompressedSize ") << Buffer.GetCompressedSize() << TEXTVIEW(" Size ") << Buffer.GetRawSize() << TEXTVIEW(" Hash ") << Buffer.GetRawHash()
```

<a id="sym-1240950"></a>

## UE::DerivedData::Private::operator <<::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 177 · function

```
void UE::DerivedData::Private::operator <<::FVisitor::operator ()(const FCacheKeyWithId & CacheKeyWithId) const
```

AST · строки 177–184

```
179 Операция — Builder << TEXTVIEW("Cache: Key ") << CacheKeyWithId.Key
180 Если (CacheKeyWithId.Id.IsValid())
182   Операция — Builder << TEXTVIEW(" ID ") << CacheKeyWithId.Id
```

<a id="sym-1240951"></a>

## UE::DerivedData::Private::FEditorData::ReferenceEquals

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 197 · function

```
bool UE::DerivedData::Private::FEditorData::ReferenceEquals(const FEditorData & Other) const
```

AST · строки 197–221

```
199 Если (Data.GetIndex() != Other.Data.GetIndex())
201   Возвращает false
204 Если (const FCompositeBufferWithHash* BufferWithHash = Data.TryGet<FCompositeBufferWithHash>())
206   Возвращает Other.Data.Get<FCompositeBufferWithHash>().Hash == BufferWithHash->Hash
209 Если (const FCompressedBuffer* Buffer = Data.TryGet<FCompressedBuffer>())
211   Возвращает Other.Data.Get<FCompressedBuffer>().GetRawHash() == Buffer->GetRawHash()
214 Если (const FCacheKeyWithId* CacheKeyWithId = Data.TryGet<FCacheKeyWithId>())
216   Возвращает Other.Data.Get<FCacheKeyWithId>() == *CacheKeyWithId
219 Вызывает checkNoEntry()
220 Возвращает false
```

<a id="sym-1240952"></a>

## UE::DerivedData::Private::FEditorData::ReferenceHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 223 · function

```
uint32 UE::DerivedData::Private::FEditorData::ReferenceHash() const
```

AST · строки 223–247

```
225 Операция — struct FVisitor { inline void operator()(const FCompositeBufferWithHash& BufferWithHash) { Hash = GetTypeHash(BufferWithHash.Hash); } inline void operator()(const FCompressedBuffer& Buffer) { Hash = GetTypeHash(Buffer.GetRawHash()); } inline void operator()(const FCacheKeyWithId& CacheKeyWithId) { Hash = HashCombineFast(GetTypeHash(CacheKeyWithId.Key), GetTypeHash(CacheKeyWithId.Id)); } uint32 Hash = 0; }
244 Объявляет — FVisitor Visitor;
245 Вызывает Visit(Visitor)
246 Возвращает Visitor.Hash
```

<a id="sym-1240953"></a>

## UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 227 · function

```
void UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()(const FCompositeBufferWithHash & BufferWithHash)
```

AST · строки 227–230

```
229 Записывает в Hash значение GetTypeHash(BufferWithHash.Hash)
```

<a id="sym-1240954"></a>

## UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 232 · function

```
void UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()(const FCompressedBuffer & Buffer)
```

AST · строки 232–235

```
234 Записывает в Hash значение GetTypeHash(Buffer.GetRawHash())
```

<a id="sym-1240955"></a>

## UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 237 · function

```
void UE::DerivedData::Private::FEditorData::ReferenceHash::FVisitor::operator ()(const FCacheKeyWithId & CacheKeyWithId)
```

AST · строки 237–240

```
239 Записывает в Hash значение HashCombineFast(GetTypeHash(CacheKeyWithId.Key), GetTypeHash(CacheKeyWithId.Id))
```

<a id="sym-1240956"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 255 · function

```
FStringBuilderBase & UE::operator <<(FStringBuilderBase & Builder,const FDerivedData & Data)
```

Границы Ctags · строки 255–271

```
257 Ветка препроцессора — #if WITH_EDITORONLY_DATA
258   Объявляет — using namespace DerivedData::Private;
259   Если (Data.EditorData)
261     Возвращает Builder << *Data.EditorData
265 Если (Data.CookedData)
267   Возвращает Builder << Data.CookedData
270 Возвращает Builder << TEXTVIEW("Null")
```

<a id="sym-1240957"></a>

## UE::FDerivedData::ReferenceEquals

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 273 · function

```
bool UE::FDerivedData::ReferenceEquals(const FDerivedData & Other) const
```

AST · строки 273–282

```
275 Ветка препроцессора — #if WITH_EDITORONLY_DATA
276   Если (EditorData && Other.EditorData)
278     Возвращает EditorData->ReferenceEquals(*Other.EditorData)
281 Возвращает CookedData.ReferenceEquals(Other.CookedData)
```

<a id="sym-1240958"></a>

## UE::FDerivedData::ReferenceHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 284 · function

```
uint32 UE::FDerivedData::ReferenceHash() const
```

AST · строки 284–293

```
286 Ветка препроцессора — #if WITH_EDITORONLY_DATA
287   Если (EditorData)
289     Возвращает EditorData->ReferenceHash()
292 Возвращает CookedData.ReferenceHash()
```

<a id="sym-1240959"></a>

## UE::FDerivedData::Serialize

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 295 · function

```
void UE::FDerivedData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 295–372

```
297 Объявляет — using namespace DerivedData::Private;
299 Если (!Ar.IsPersistent() || Ar.IsObjectReferenceCollector() || Ar.ShouldSkipBulkData())
301   Завершает вызов без значения
304 Ветка препроцессора — #if WITH_EDITORONLY_DATA
305   Объявляет — const EDerivedDataFlags Flags = GetFlags();
306   Если (EditorData && EnumHasAnyFlags(Flags, EDerivedDataFlags::Required | EDerivedDataFlags::Optional))
308     Вызывает checkf(Ar.IsSaving() && Ar.IsCooking(), TEXT("FEditorData for FDerivedData only supports saving to cooked packages. %s"), *WriteToString<256>(*this))
310     Объявляет — FLinkerSave* Linker = Cast<FLinkerSave>(Ar.GetLinker());
311     Вызывает checkf(Linker, TEXT("Serializing FDerivedData requires a linker. %s"), *WriteToString<256>(*this))
315     Ветка препроцессора — #if 1
316       Объявляет — FCookedData LocalCookedData = Linker->AddDerivedData(*this).CookedData;
317       Записывает в LocalCookedData.ChunkId[8] значение 0
318       Записывает в LocalCookedData.ChunkId[9] значение 0
319       Записывает в LocalCookedData.ChunkId[10] значение 0
320       Записывает в LocalCookedData.ChunkId[11] значение uint8(EIoChunkType::BulkData)
322       Объявляет — uint32 BulkDataFlags = BULKDATA_PayloadAtEndOfFile | BULKDATA_Size64Bit | BULKDATA_NoOffsetFixUp;
325       Если (EnumHasAnyFlags(GetFlags(), EDerivedDataFlags::Optional) && !EnumHasAnyFlags(Flags, EDerivedDataFlags::Required))
327         Обновляет BulkDataFlags операцией |= с BULKDATA_OptionalPayload
328         Записывает в LocalCookedData.ChunkId[11] значение uint8(EIoChunkType::OptionalBulkData)
331       Иначе
331         Если (EnumHasAnyFlags(Flags, EDerivedDataFlags::MemoryMapped))
333           Обновляет BulkDataFlags операцией |= с BULKDATA_MemoryMappedPayload
334           Записывает в LocalCookedData.ChunkId[11] значение uint8(EIoChunkType::MemoryMappedBulkData)
339       Объявляет — FManualResetEvent BatchComplete;
340       Объявляет — FDerivedDataIoBatch Batch;
341       Объявляет — FDerivedDataIoRequest Request = Batch.Read(*this);
342       Объявляет — FDerivedDataIoResponse Response;
343       Вызывает Batch.Dispatch(Response, [&BatchComplete] { BatchComplete.Notify(); })
344       Вызывает BatchComplete.Wait()
346       Объявляет — const FSharedBuffer Data = Response.GetData(Request);
347       Вызывает checkf(Data, TEXT("FDerivedData failed to save because data was not fetched. %s"), *WriteToString<256>(*this))
349       Объявляет — FByteBulkData& BulkData = EditorData->BulkData;
350       Вызывает BulkData.Lock(LOCK_READ_WRITE)
351       Вызывает MakeMemoryView(BulkData.Realloc(Data.GetSize()), Data.GetSize()).CopyFrom(Data)
352       Вызывает BulkData.Unlock()
353       Вызывает BulkData.SetBulkDataFlags(BulkDataFlags | BULKDATA_Force_NOT_InlinePayload)
356       Объявляет — const int32 ElementSize = 1;
357       Объявляет — const bool bAttemptFileMapping = false;
358       Объявляет — const EFileRegionType FileRegionType = EFileRegionType::None;
359       Вызывает Ar.SerializeBulkData(EditorData->BulkData, FBulkDataSerializationParams {Owner, ElementSize, FileRegionType, bAttemptFileMapping})
361       Возвращает LocalCookedData.Serialize(Ar)
365       Ветка препроцессора — #else
366         Возвращает Linker->AddDerivedData(*this).CookedData.Serialize(Ar)
371 Вызывает CookedData.Serialize(Ar)
```

<a id="sym-1240960"></a>

## UE::FDerivedData::Serialize::__anon4fbec3210102

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 343 · function

```
UE::FDerivedData::Serialize::__anon4fbec3210102
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [&BatchComplete]
343 Вызывает BatchComplete.Notify()
```

<a id="sym-1240961"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 376 · function

```
UE::FDerivedData::FDerivedData(const FSharedString & Name,const FSharedBuffer & Data)
```

AST · строки 376–381

```
377 Инициализирует — : EditorData(MakePimpl<DerivedData::Private::FEditorData, EPimplPtrMode::DeepCopy>( Name, TInPlaceType<DerivedData::Private::FCompositeBufferWithHash>(), Data))
380 Записывает в CookedData.Flags значение EDerivedDataFlags::Required
```

<a id="sym-1240962"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 383 · function

```
UE::FDerivedData::FDerivedData(const FSharedString & Name,const FCompositeBuffer & Data)
```

AST · строки 383–388

```
384 Инициализирует — : EditorData(MakePimpl<DerivedData::Private::FEditorData, EPimplPtrMode::DeepCopy>( Name, TInPlaceType<DerivedData::Private::FCompositeBufferWithHash>(), Data))
387 Записывает в CookedData.Flags значение EDerivedDataFlags::Required
```

<a id="sym-1240963"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 390 · function

```
UE::FDerivedData::FDerivedData(const FSharedString & Name,const FCompressedBuffer & Data)
```

AST · строки 390–395

```
391 Инициализирует — : EditorData(MakePimpl<DerivedData::Private::FEditorData, EPimplPtrMode::DeepCopy>( Name, TInPlaceType<FCompressedBuffer>(), Data))
394 Записывает в CookedData.Flags значение EDerivedDataFlags::Required
```

<a id="sym-1240964"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 397 · function

```
UE::FDerivedData::FDerivedData(const FSharedString & Name,const DerivedData::FCacheKey & Key)
```

AST · строки 397–402

```
398 Инициализирует — : EditorData(MakePimpl<DerivedData::Private::FEditorData, EPimplPtrMode::DeepCopy>( Name, TInPlaceType<DerivedData::Private::FCacheKeyWithId>(), Key, DerivedData::FValueId::Null))
401 Записывает в CookedData.Flags значение EDerivedDataFlags::Required
```

<a id="sym-1240965"></a>

## UE::FDerivedData::FDerivedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 404 · function

```
UE::FDerivedData::FDerivedData(const FSharedString & Name,const DerivedData::FCacheKey & Key,const DerivedData::FValueId & ValueId)
```

AST · строки 404–412

```
408 Инициализирует — : EditorData(MakePimpl<DerivedData::Private::FEditorData, EPimplPtrMode::DeepCopy>( Name, TInPlaceType<DerivedData::Private::FCacheKeyWithId>(), Key, ValueId))
411 Записывает в CookedData.Flags значение EDerivedDataFlags::Required
```

<a id="sym-1240966"></a>

## UE::FDerivedData::GetName

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 414 · function

```
const FSharedString & UE::FDerivedData::GetName() const
```

Границы Ctags · строки 414–417

```
416 Возвращает EditorData ? EditorData->GetName() : FSharedString::Empty
```

<a id="sym-1240967"></a>

## UE::FDerivedData::SetFlags

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 419 · function

```
void UE::FDerivedData::SetFlags(EDerivedDataFlags InFlags)
```

Выполняет присваивание CookedData.Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 419–422

```
421 Записывает в CookedData.Flags значение InFlags
```

<a id="sym-1240968"></a>

## UE::DerivedData::Private::ConvertToIoStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 434 · function

```
EDerivedDataIoStatus UE::DerivedData::Private::ConvertToIoStatus(EStatus Status)
```

AST · строки 434–447

```
436 Выбор ветви — switch (Status)
438   Ветка EStatus::Ok
439     Возвращает EDerivedDataIoStatus::Ok
440   Ветка EStatus::Error
441     Возвращает EDerivedDataIoStatus::Error
442   Ветка EStatus::Canceled
443     Возвращает EDerivedDataIoStatus::Canceled
444   Ветка default
445     Возвращает EDerivedDataIoStatus::Unknown
```

<a id="sym-1240969"></a>

## UE::DerivedData::Private::ConvertToDerivedDataPriority

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 449 · function

```
EPriority UE::DerivedData::Private::ConvertToDerivedDataPriority(FDerivedDataIoPriority Priority)
```

AST · строки 449–475

```
451 Если (Priority == FDerivedDataIoPriority::Blocking())
453   Возвращает EPriority::Blocking
455 Если (FDerivedDataIoPriority::Highest().InterpolateTo(FDerivedDataIoPriority::High(), 0.8f) < Priority)
457   Возвращает EPriority::Highest
459 Если (FDerivedDataIoPriority::High().InterpolateTo(FDerivedDataIoPriority::Normal(), 0.6f) < Priority)
461   Возвращает EPriority::High
463 Если (FDerivedDataIoPriority::Normal().InterpolateTo(FDerivedDataIoPriority::Low(), 0.4f) < Priority)
465   Возвращает EPriority::Normal
467 Если (FDerivedDataIoPriority::Low().InterpolateTo(FDerivedDataIoPriority::Lowest(), 0.2f) < Priority)
469   Возвращает EPriority::Low
471 Иначе
473   Возвращает EPriority::Lowest
```

<a id="sym-1240970"></a>

## UE::DerivedData::Private::ConvertToIoDispatcherPriority

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 478 · function

```
int32 UE::DerivedData::Private::ConvertToIoDispatcherPriority(FDerivedDataIoPriority Priority)
```

AST · строки 478–484

```
480 Операция — static_assert(IoDispatcherPriority_Min == FDerivedDataIoPriority::Lowest().Value);
481 Операция — static_assert(IoDispatcherPriority_Max == FDerivedDataIoPriority::Blocking().Value);
482 Операция — static_assert(IoDispatcherPriority_Medium == FDerivedDataIoPriority::Normal().Value);
483 Возвращает Priority.Value
```

<a id="sym-1240971"></a>

## UE::DerivedData::Private::FIoCookedState::FIoCookedState

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 504 · function

```
UE::DerivedData::Private::FIoCookedState::FIoCookedState(const FCookedData & InCookedData)
```

AST · строки 504–507

```
505 Инициализирует — : CookedData(InCookedData)
506 Пустое тело функции.
```

<a id="sym-1240972"></a>

## UE::DerivedData::Private::FIoEditorState::FIoEditorState

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 519 · function

```
UE::DerivedData::Private::FIoEditorState::FIoEditorState(const FEditorData & InEditorData)
```

AST · строки 519–522

```
520 Инициализирует — : EditorData(InEditorData)
521 Пустое тело функции.
```

<a id="sym-1240973"></a>

## UE::DerivedData::Private::FIoRequestState::SetStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 535 · function

```
void UE::DerivedData::Private::FIoRequestState::SetStatus(EDerivedDataIoStatus NewStatus)
```

Передаёт управление Status.store с аргументами NewStatus, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает Status.store(NewStatus, std::memory_order_release)
```

<a id="sym-1240974"></a>

## UE::DerivedData::Private::FIoResponse::Queue

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 544 · prototype

```
FDerivedDataIoRequest UE::DerivedData::Private::FIoResponse::Queue(TPimplPtr<FIoResponse> & Self,const FDerivedData & Data,const FDerivedDataIoOptions & Options,EIoRequestType Type)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240993)

<a id="sym-1240975"></a>

## UE::DerivedData::Private::FIoResponse::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 550 · prototype

```
void UE::DerivedData::Private::FIoResponse::Dispatch(TPimplPtr<FIoResponse> & Self,FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority,FDerivedDataIoComplete && OnComplete)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240994)

<a id="sym-1240976"></a>

## UE::DerivedData::Private::FIoResponse::TryGetRequest

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 556 · function

```
FIoRequestState * UE::DerivedData::Private::FIoResponse::TryGetRequest(const TPimplPtr<FIoResponse> & Self,const FDerivedDataIoRequest Handle)
```

AST · строки 556–559

```
558 Возвращает Self && Self->Requests.IsValidIndex(Handle.Index) ? &Self->Requests[Handle.Index] : nullptr
```

<a id="sym-1240977"></a>

## UE::DerivedData::Private::FIoResponse::~FIoResponse

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 561 · prototype

```
UE::DerivedData::Private::FIoResponse::~FIoResponse()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240995)

<a id="sym-1240978"></a>

## UE::DerivedData::Private::FIoResponse::SetPriority

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 563 · prototype

```
void UE::DerivedData::Private::FIoResponse::SetPriority(FDerivedDataIoPriority Priority)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240996)

<a id="sym-1240979"></a>

## UE::DerivedData::Private::FIoResponse::Cancel

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 564 · prototype

```
bool UE::DerivedData::Private::FIoResponse::Cancel()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240997)

<a id="sym-1240980"></a>

## UE::DerivedData::Private::FIoResponse::Poll

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 565 · prototype

```
bool UE::DerivedData::Private::FIoResponse::Poll() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240998)

<a id="sym-1240981"></a>

## UE::DerivedData::Private::FIoResponse::GetOverallStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 567 · prototype

```
EDerivedDataIoStatus UE::DerivedData::Private::FIoResponse::GetOverallStatus() const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240999)

<a id="sym-1240982"></a>

## UE::DerivedData::Private::FIoResponse::BeginRequest

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 570 · function

```
void UE::DerivedData::Private::FIoResponse::BeginRequest()
```

Передаёт управление RemainingRequests.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 570–570

```
570 Вызывает RemainingRequests.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1240983"></a>

## UE::DerivedData::Private::FIoResponse::EndRequest

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 571 · prototype

```
void UE::DerivedData::Private::FIoResponse::EndRequest()
```

[Разбор связанной реализации](symbols-1241.md#sym-1241000)

<a id="sym-1240984"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 587 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::Dispatch(FIoResponse & Response,FDerivedDataIoPriority Priority)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241001)

<a id="sym-1240985"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::FIoResponseDispatcher

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 590 · prototype

```
UE::DerivedData::Private::FIoResponseDispatcher::FIoResponseDispatcher()
```

Явное объявление · строки 590–590

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1240986"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 592 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked(FIoResponse & Response,FIoRequestState & Request,FIoCookedState & State)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241005)

<a id="sym-1240987"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::MakeIoReadOptions

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 594 · prototype

```
FIoReadOptions UE::DerivedData::Private::FIoResponseDispatcher::MakeIoReadOptions(const FIoCookedState & State,const FDerivedDataIoOptions & Options)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241007)

<a id="sym-1240988"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnIoRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 595 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnIoRequestComplete(FIoResponse & Response,FIoRequestState & Request,TIoStatusOr<FIoBuffer> Buffer)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241008)

<a id="sym-1240989"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 598 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor(FIoResponse & Response,FIoRequestState & Request,FIoEditorState & Editor,int32 RequestIndex)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241009)

<a id="sym-1240990"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheRecordRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 599 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheRecordRequestComplete(FIoResponse & Response,FCacheGetResponse && CacheResponse)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241016)

<a id="sym-1240991"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheValueRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 600 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheValueRequestComplete(FIoResponse & Response,FCacheGetValueResponse && CacheResponse)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241017)

<a id="sym-1240992"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheChunkRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 601 · prototype

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheChunkRequestComplete(FIoResponse & Response,FCacheGetChunkResponse && CacheResponse)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241018)

<a id="sym-1240993"></a>

## UE::DerivedData::Private::FIoResponse::Queue

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 614 · function

```
FDerivedDataIoRequest UE::DerivedData::Private::FIoResponse::Queue(TPimplPtr<FIoResponse> & Self,const FDerivedData & Data,const FDerivedDataIoOptions & Options,const EIoRequestType Type)
```

AST с фрагментами · строки 614–646

```
620 Если (!Self)
622   Записывает в Self значение MakePimpl<FIoResponse>()
625 Объявляет — const int32 Index = Self->Requests.AddDefaulted();
626 Объявляет — FIoRequestState& RequestState = Self->Requests[Index];
627 Записывает в RequestState.Options значение Options
628 Записывает в RequestState.Type значение Type
630 Объявляет — FDerivedDataIoRequest Handle;
631 Записывает в Handle.Index значение Index
633 Ветка препроцессора — #if WITH_EDITORONLY_DATA
634   Если (Data.EditorData)
636     Вызывает RequestState.State.Emplace<FIoEditorState>(*Data.EditorData)
638   Фрагмент с неоднозначным синтаксисом — else
640 Если (Data.CookedData)
642   Вызывает RequestState.State.Emplace<FIoCookedState>(Data.CookedData)
645 Возвращает Handle
```

<a id="sym-1240994"></a>

## UE::DerivedData::Private::FIoResponse::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 648 · function

```
void UE::DerivedData::Private::FIoResponse::Dispatch(TPimplPtr<FIoResponse> & InResponse,FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority,FDerivedDataIoComplete && OnComplete)
```

AST · строки 648–673

```
655 Если (!InResponse)
657   Вызывает OutResponse.Reset()
658   Если (OnComplete)
660     Вызывает Invoke(OnComplete)
665 Объявляет — FIoResponse& Self = *InResponse;
666 Записывает в Self.ResponseComplete значение MoveTemp(OnComplete)
667 Записывает в OutResponse.Response значение MoveTemp(InResponse)
670 Вызывает Self.BeginRequest()
671 Вызывает FIoResponseDispatcher::Dispatch(Self, Priority)
672 Вызывает Self.EndRequest()
```

<a id="sym-1240995"></a>

## UE::DerivedData::Private::FIoResponse::~FIoResponse

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 675 · function

```
UE::DerivedData::Private::FIoResponse::~FIoResponse()
```

AST · строки 675–679

```
677 Вызывает verifyf(Cancel(), TEXT("Requests must be complete before the response is destroyed but it has %u remaining."), RemainingRequests.load(std::memory_order_relaxed))
```

<a id="sym-1240996"></a>

## UE::DerivedData::Private::FIoResponse::SetPriority

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 681 · function

```
void UE::DerivedData::Private::FIoResponse::SetPriority(FDerivedDataIoPriority Priority)
```

AST · строки 681–695

```
683 Ветка препроцессора — #if WITH_EDITORONLY_DATA
684   Вызывает Owner.SetPriority(ConvertToDerivedDataPriority(Priority))
687 Объявляет — const int32 IoDispatcherPriority = ConvertToIoDispatcherPriority(Priority);
688 Перебор — for (FIoRequestState& Request : Requests)
690   Если (FIoCookedState* CookedState = Request.State.TryGet<FIoCookedState>())
692     Вызывает CookedState->Request.UpdatePriority(IoDispatcherPriority)
```

<a id="sym-1240997"></a>

## UE::DerivedData::Private::FIoResponse::Cancel

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 697 · function

```
bool UE::DerivedData::Private::FIoResponse::Cancel()
```

AST · строки 697–722

```
699 Если (Poll())
701   Возвращает true
704 Ветка препроцессора — #if WITH_EDITORONLY_DATA
706   Вызывает Owner.Cancel()
709 Перебор — for (FIoRequestState& Request : Requests)
711   Если (FIoCookedState* CookedState = Request.State.TryGet<FIoCookedState>())
714     Если (!CookedState->bCanceled.exchange(true, std::memory_order_relaxed))
716       Вызывает CookedState->Request.Cancel()
721 Возвращает Poll()
```

<a id="sym-1240998"></a>

## UE::DerivedData::Private::FIoResponse::Poll

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 724 · function

```
bool UE::DerivedData::Private::FIoResponse::Poll() const
```

AST · строки 724–727

```
726 Возвращает OverallStatus.load(std::memory_order_relaxed) != EDerivedDataIoStatus::Unknown
```

<a id="sym-1240999"></a>

## UE::DerivedData::Private::FIoResponse::GetOverallStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 729 · function

```
EDerivedDataIoStatus UE::DerivedData::Private::FIoResponse::GetOverallStatus() const
```

Возвращает результат OverallStatus.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает OverallStatus.load(std::memory_order_relaxed)
```

<a id="sym-1241000"></a>

## UE::DerivedData::Private::FIoResponse::EndRequest

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 734 · function

```
void UE::DerivedData::Private::FIoResponse::EndRequest()
```

AST · строки 734–755

```
736 Если (RemainingRequests.fetch_sub(1, std::memory_order_acq_rel) == 1)
739   Операция — static_assert(EDerivedDataIoStatus::Ok < EDerivedDataIoStatus::Error);
740   Операция — static_assert(EDerivedDataIoStatus::Error < EDerivedDataIoStatus::Canceled);
741   Операция — static_assert(EDerivedDataIoStatus::Canceled < EDerivedDataIoStatus::Unknown);
742   Объявляет — EDerivedDataIoStatus Status = EDerivedDataIoStatus::Ok;
743   Перебор — for (FIoRequestState& Request : Requests)
745     Записывает в Status значение FMath::Max(Status, Request.Status.load(std::memory_order_relaxed))
747   Вызывает OverallStatus.store(Status, std::memory_order_relaxed)
750   Если (FDerivedDataIoComplete OnComplete = MoveTemp(ResponseComplete))
752     Вызывает Invoke(OnComplete)
```

