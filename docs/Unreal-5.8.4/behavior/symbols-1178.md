# Записи 1177001–1178000

[По модулям](README.md) · [Предыдущий том](symbols-1177.md) · [Следующий том](symbols-1179.md)

<a id="sym-1177001"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::ReleaseArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 296 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::ReleaseArrayIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175127)

<a id="sym-1177002"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 325 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap(FAssetDataMap & InAssetDataMap,FIndirectAssetDataArrays & InIndirectAssetDataArrays)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175136)

<a id="sym-1177003"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 326 · prototype

```
FAssetPackageNameMap & UE::AssetRegistry::Private::FAssetPackageNameMap::operator =(FAssetPackageNameMap && Other)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175137)

<a id="sym-1177004"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::~FAssetPackageNameMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 327 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::~FAssetPackageNameMap()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175138)

<a id="sym-1177005"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Empty

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 329 · prototype

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Empty(int32 ReservedSize=0)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175139)

<a id="sym-1177006"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Add

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 330 · prototype

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Add(FName PackageName,FAssetDataPtrIndex AssetIndex)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175141)

<a id="sym-1177007"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Remove

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 331 · prototype

```
int32 UE::AssetRegistry::Private::FAssetPackageNameMap::Remove(FName PackageName,FAssetDataPtrIndex AssetIndex)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175142)

<a id="sym-1177008"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Shrink

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 332 · prototype

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Shrink()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175140)

<a id="sym-1177009"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Num

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 334 · prototype

```
int32 UE::AssetRegistry::Private::FAssetPackageNameMap::Num() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175143)

<a id="sym-1177010"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 335 · prototype

```
SIZE_T UE::AssetRegistry::Private::FAssetPackageNameMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175144)

<a id="sym-1177011"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::GenerateKeyArray

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 337 · prototype

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::GenerateKeyArray(TArray<FName> & OutKeys) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175145)

<a id="sym-1177012"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Find

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 343 · prototype

```
TOptional<TConstArrayView<FAssetDataPtrIndex>> UE::AssetRegistry::Private::FAssetPackageNameMap::Find(FName PackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175146)

Комментарий исходника

```
Return an arrayview to the list of FAssetDataPtrIndex stored for the given PackageName, or an empty optional
if not found. The memory at the array view can be invalidated if any non-const functions on this,
or on IndirectArrays, is called. The arrayview should be no longer used after calling any of those functions.
```

<a id="sym-1177013"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Contains

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 344 · prototype

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::Contains(FName PackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175147)

<a id="sym-1177014"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::begin

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 345 · prototype

```
FIterator UE::AssetRegistry::Private::FAssetPackageNameMap::begin() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175148)

<a id="sym-1177015"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::end

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 346 · prototype

```
FIterationSentinel UE::AssetRegistry::Private::FAssetPackageNameMap::end() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175149)

<a id="sym-1177016"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 350 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap(const FAssetPackageNameMap & Other)
```

Явное объявление · строки 350–350

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1177017"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 351 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap(FAssetPackageNameMap && Other)
```

Явное объявление · строки 351–351

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1177018"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 352 · prototype

```
FAssetPackageNameMap & UE::AssetRegistry::Private::FAssetPackageNameMap::operator =(const FAssetPackageNameMap && Other)
```

Явное объявление · строки 352–352

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1177019"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::FIterator

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 367 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::FIterator(const FAssetPackageNameMap & InOwner)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175155)

<a id="sym-1177020"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::~FIterator

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 368 · prototype

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::~FIterator()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175156)

<a id="sym-1177021"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator *

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 369 · prototype

```
FIteratorValue UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator *() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175157)

<a id="sym-1177022"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator ++

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 370 · prototype

```
FIterator & UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator ++()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175158)

<a id="sym-1177023"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 371 · prototype

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator !=(FIterationSentinel) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175159)

<a id="sym-1177024"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueToTypeHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 381 · prototype

```
uint32 UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueToTypeHash(FAssetDataOrArrayIndex Value) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175150)

<a id="sym-1177025"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueMatches

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 382 · prototype

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueMatches(FAssetDataOrArrayIndex Value,FName PackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175151)

<a id="sym-1177026"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayIndexToFirstAssetDataPtr

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 383 · prototype

```
FAssetData * UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayIndexToFirstAssetDataPtr(FAssetDataOrArrayIndex DataOrArrayIndex) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175152)

<a id="sym-1177027"></a>

## UE::AssetRegistry::Private::HashCombineQuick

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 406 · function

```
uint32 UE::AssetRegistry::Private::HashCombineQuick(uint32 A,uint32 B)
```

AST · строки 406–409

```
408 Возвращает A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2))
```

<a id="sym-1177028"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 411 · function

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FAssetData * InAssetData)
```

AST с фрагментами · строки 411–429

```
413 Если (!InAssetData)
415   Завершает вызов без значения
418 Ветка препроцессора — #if WITH_EDITORONLY_DATA
419   Если (!InAssetData->GetOptionalOuterPathName().IsNone())
421     Записывает в OuterPath значение InAssetData->GetOptionalOuterPathName()
423   Фрагмент с неоднозначным синтаксисом — else
426 Записывает в OuterPath значение InAssetData->PackageName
428 Записывает в ObjectName значение InAssetData->AssetName
```

<a id="sym-1177029"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 431 · function

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FAssetData & InAssetData)
```

AST · строки 431–434

```
432 Инициализирует — : FCachedAssetKey(&InAssetData)
433 Пустое тело функции.
```

<a id="sym-1177030"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 436 · function

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(FTopLevelAssetPath InAssetPath)
```

AST · строки 436–440

```
437 Инициализирует — : OuterPath(InAssetPath.GetPackageName()) , ObjectName(InAssetPath.GetAssetName())
439 Пустое тело функции.
```

<a id="sym-1177031"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 442 · function

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FSoftObjectPath & InObjectPath)
```

AST · строки 442–470

```
444 Если (InObjectPath.GetAssetFName().IsNone())
447   Завершает вызов без значения
449 Иначе
449   Если (InObjectPath.GetSubPathString().IsEmpty())
452     Записывает в OuterPath значение InObjectPath.GetLongPackageFName()
453     Записывает в ObjectName значение InObjectPath.GetAssetFName()
455   Иначе
458     Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
459     Вызывает InObjectPath.ToString(Builder)
461     Объявляет — const FAssetPathParts Parts = SplitIntoOuterPathAndAssetName(Builder);
464     Вызывает check(!Parts.OuterPath.IsEmpty() && !Parts.InnermostName.IsEmpty())
467     Записывает в OuterPath значение FName(Parts.OuterPath, FNAME_Find)
468     Записывает в ObjectName значение FName(Parts.InnermostName)
```

<a id="sym-1177032"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::ToString

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 471 · function

```
FString UE::AssetRegistry::Private::FCachedAssetKey::ToString() const
```

AST · строки 471–476

```
473 Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
474 Вызывает AppendString(Builder)
475 Возвращает FString(Builder)
```

<a id="sym-1177033"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::Compare

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 478 · function

```
int32 UE::AssetRegistry::Private::FCachedAssetKey::Compare(const FCachedAssetKey & Other) const
```

AST · строки 478–488

```
480 Если (OuterPath == Other.OuterPath)
482   Возвращает ObjectName.CompareIndexes(Other.ObjectName)
484 Иначе
486   Возвращает OuterPath.CompareIndexes(Other.OuterPath)
```

<a id="sym-1177034"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::AppendString

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 490 · function

```
void UE::AssetRegistry::Private::FCachedAssetKey::AppendString(FStringBuilderBase & Builder) const
```

Передаёт управление ConcatenateOuterPathAndObjectName с аргументами Builder, OuterPath, ObjectName. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает ConcatenateOuterPathAndObjectName(Builder, OuterPath, ObjectName)
```

<a id="sym-1177035"></a>

## UE::AssetRegistry::Private::operator <<

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 495 · function

```
FStringBuilderBase & UE::AssetRegistry::Private::operator <<(FStringBuilderBase & Builder,const FCachedAssetKey & Key)
```

Границы Ctags · строки 495–499

```
497 Вызывает Key.AppendString(Builder)
498 Возвращает Builder
```

<a id="sym-1177036"></a>

## UE::AssetRegistry::Private::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 501 · function

```
bool UE::AssetRegistry::Private::operator ==(const FCachedAssetKey & A,const FCachedAssetKey & B)
```

AST · строки 501–504

```
503 Возвращает A.OuterPath == B.OuterPath && A.ObjectName == B.ObjectName
```

<a id="sym-1177037"></a>

## UE::AssetRegistry::Private::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 506 · function

```
bool UE::AssetRegistry::Private::operator !=(const FCachedAssetKey & A,const FCachedAssetKey & B)
```

AST · строки 506–509

```
508 Возвращает A.OuterPath != B.OuterPath || A.ObjectName != B.ObjectName
```

<a id="sym-1177038"></a>

## UE::AssetRegistry::Private::GetTypeHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 511 · function

```
uint32 UE::AssetRegistry::Private::GetTypeHash(const FCachedAssetKey & A)
```

AST · строки 511–514

```
513 Возвращает HashCombineQuick(GetTypeHash(A.OuterPath), GetTypeHash(A.ObjectName))
```

<a id="sym-1177039"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateEmptyList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 518 · function

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateEmptyList()
```

Возвращает результат FAssetDataOrArrayIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FAssetDataOrArrayIndex()
```

<a id="sym-1177040"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 523 · function

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateAssetDataPtrIndex(FAssetDataPtrIndex AssetIndex)
```

AST · строки 523–532

```
525 Объявляет — uint32 InValue = static_cast<uint32>(AssetIndex);
526 Вызывает checkf((InValue & TypeMask) == 0, TEXT("FAssetDataPtrIndex value is too large. Value == %u. Maximum supported value == 0x7fffffff."), InValue)
529 Объявляет — FAssetDataOrArrayIndex Result;
530 Записывает в Result.Value значение static_cast<uint32>(InValue) | AssetDataType
531 Возвращает Result
```

<a id="sym-1177041"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 534 · function

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateArrayIndex(FAssetDataArrayIndex ArrayIndex)
```

AST · строки 534–543

```
536 Объявляет — uint32 InValue = static_cast<uint32>(ArrayIndex);
537 Вызывает checkf((InValue & TypeMask) == 0, TEXT("FAssetDataArrayIndex value is too large. Value == %u. Maximum supported value == 0x7fffffff."), InValue)
540 Объявляет — FAssetDataOrArrayIndex Result;
541 Записывает в Result.Value значение static_cast<uint32>(InValue) | ArrayType
542 Возвращает Result
```

<a id="sym-1177042"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsEmptyList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 545 · function

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsEmptyList() const
```

Результат определяет оператор == для левого операнда Value и правого операнда EmptyList.

AST · строки 545–548

```
547 Возвращает Value == EmptyList
```

<a id="sym-1177043"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 550 · function

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataPtrIndex() const
```

AST · строки 550–553

```
552 Возвращает (Value & TypeMask) == AssetDataType
```

<a id="sym-1177044"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 555 · function

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataArrayIndex() const
```

AST · строки 555–558

```
557 Возвращает (Value != EmptyList) & ((Value & TypeMask) == ArrayType)
```

<a id="sym-1177045"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 560 · function

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator ==(const FAssetDataOrArrayIndex & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 560–563

```
562 Возвращает Value == Other.Value
```

<a id="sym-1177046"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 565 · function

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator !=(const FAssetDataOrArrayIndex & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 565–568

```
567 Возвращает Value != Other.Value
```

<a id="sym-1177047"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 570 · function

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataPtrIndex() const
```

AST · строки 570–573

```
572 Возвращает static_cast<FAssetDataPtrIndex>(Value & ~TypeMask)
```

<a id="sym-1177048"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 575 · function

```
FAssetDataArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataArrayIndex() const
```

AST · строки 575–578

```
577 Возвращает static_cast<FAssetDataPtrIndex>(Value & ~TypeMask)
```

<a id="sym-1177049"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 580 · function

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex()
```

Границы Ctags · строки 580–584

```
583 Пустое тело функции.
```

<a id="sym-1177050"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 586 · function

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex(FArrayOrNextIndex && Other)
```

Границы Ctags с фрагментами · строки 586–603

```
588 Если (Other.bArray)
590   Записывает в bArray значение true
591   Операция — new (&Array) TArray<FAssetDataPtrIndex>(MoveTemp(Other.Array))
593   Операция — Other.Array.~TArray<FAssetDataPtrIndex>()
594   Записывает в Other.bArray значение false
595   Записывает в Other.NextIndex значение UnusedIndex
597 Иначе
599   Записывает в bArray значение false
600   Записывает в NextIndex значение Other.NextIndex
601   Записывает в Other.NextIndex значение UnusedIndex
```

<a id="sym-1177051"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::~FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 605 · function

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::~FArrayOrNextIndex()
```

Границы Ctags с фрагментами · строки 605–613

```
607 Если (bArray)
609   Операция — Array.~TArray<FAssetDataPtrIndex>()
610   Записывает в bArray значение false
611   Записывает в NextIndex значение UnusedIndex
```

<a id="sym-1177052"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::FGatherDependenciesContext

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 83 · function

```
IAssetDependencyGatherer::FGatherDependenciesContext::FGatherDependenciesContext(const FAssetData & InAssetData,const FAssetRegistryState & InAssetRegistryState,const FPathTree & InCachedPathTree,const TFunctionRef<FARCompiledFilter (const FARFilter &)> InCompileFilterFunc,TArray<FGathereredDependency> & InReturnedDependencies,TArray<FString> & InReturnedDependencyDirectories)
```

AST · строки 83–93

```
85 Инициализирует — : AssetData(InAssetData), AssetRegistryState(InAssetRegistryState), CachedPathTree(InCachedPathTree), CompileFilterFunc(InCompileFilterFunc), OutDependencies(InReturnedDependencies), OutDependencyDirectories(InReturnedDependencyDirectories)
92 Пустое тело функции.
```

<a id="sym-1177053"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 95 · function

```
const FAssetData & IAssetDependencyGatherer::FGatherDependenciesContext::GetAssetData() const
```

Границы Ctags · строки 95–95

```
95 Возвращает AssetData
```

<a id="sym-1177054"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 96 · function

```
const FAssetRegistryState & IAssetDependencyGatherer::FGatherDependenciesContext::GetAssetRegistryState() const
```

Границы Ctags · строки 96–96

```
96 Возвращает AssetRegistryState
```

<a id="sym-1177055"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetCachedPathTree

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 97 · function

```
const class FPathTree & IAssetDependencyGatherer::FGatherDependenciesContext::GetCachedPathTree() const
```

Границы Ctags · строки 97–97

```
97 Возвращает CachedPathTree
```

<a id="sym-1177056"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetCompileFilterFunc

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 98 · function

```
TFunctionRef<FARCompiledFilter (const FARFilter &)> IAssetDependencyGatherer::FGatherDependenciesContext::GetCompileFilterFunc() const
```

AST · строки 98–98

```
98 Возвращает CompileFilterFunc
```

<a id="sym-1177057"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::CompileFilter

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 99 · function

```
FARCompiledFilter IAssetDependencyGatherer::FGatherDependenciesContext::CompileFilter(FARFilter & Filter)
```

Возвращает результат CompileFilterFunc с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает CompileFilterFunc(Filter)
```

<a id="sym-1177058"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetOutDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 101 · function

```
TArray<FGathereredDependency> & IAssetDependencyGatherer::FGatherDependenciesContext::GetOutDependencies()
```

Границы Ctags · строки 101–101

```
101 Возвращает OutDependencies
```

<a id="sym-1177059"></a>

## IAssetDependencyGatherer::FGatherDependenciesContext::GetOutDependencyDirectories

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 102 · function

```
TArray<FString> & IAssetDependencyGatherer::FGatherDependenciesContext::GetOutDependencyDirectories()
```

Границы Ctags · строки 102–102

```
102 Возвращает OutDependencyDirectories
```

<a id="sym-1177060"></a>

## IAssetDependencyGatherer::GatherDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 116 · prototype

```
void IAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175165)

Комментарий исходника

```
Return the extra dependencies to add to the given AssetData, which is guaranteed to 
have ClassType equal to the class for which the Gatherer was registered.

WARNING: For high performance these callbacks are called inside the critical section of the AssetRegistry. 
Attempting to call public functions on the AssetRegistry will deadlock. 
To send queries about what assets exist, used the passed-in interface functions instead.

@param Context the various inputs/outputs provided to/from the gatherer
```

<a id="sym-1177061"></a>

## IAssetDependencyGatherer::GatherDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 123 · prototype

```
void IAssetDependencyGatherer::GatherDependencies(const FAssetData & AssetData,const FAssetRegistryState & AssetRegistryState,TFunctionRef<FARCompiledFilter (const FARFilter &)> CompileFilterFunc,TArray<IAssetDependencyGatherer::FGathereredDependency> & OutDependencies,TArray<FString> & OutDependencyDirectories) const
```

Комментарий исходника

```
Deprecated version of GatherDependencies, provided for code compatibility. Will be removed
in UE 5.8.
```

<a id="sym-1177062"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::DECLARE_MULTICAST_DELEGATE

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 134 · prototype

```
UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::DECLARE_MULTICAST_DELEGATE(FOnAssetDependencyGathererRegistered)
```

Явное объявление · строки 134–134

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetDependencyGathererRegistered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1177063"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::FRegisteredAssetDependencyGatherer

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 137 · prototype

```
UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::FRegisteredAssetDependencyGatherer()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175160)

<a id="sym-1177064"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::~FRegisteredAssetDependencyGatherer

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 138 · prototype

```
UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::~FRegisteredAssetDependencyGatherer()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175161)

<a id="sym-1177065"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetAssetClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 140 · prototype

```
UClass * UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetAssetClass() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177066"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 141 · prototype

```
void UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependencies(IAssetDependencyGatherer::FGatherDependenciesContext & Context) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177067"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::ForEach

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 143 · prototype

```
void UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::ForEach(TFunctionRef<void (FRegisteredAssetDependencyGatherer *)> Func)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175163)

<a id="sym-1177068"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::IsEmpty

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 144 · function

```
bool UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::IsEmpty()
```

AST · строки 144–144

```
144 Возвращает !GetRegisteredList()
```

<a id="sym-1177069"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependenciesForGatherer

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 146 · prototype

```
void UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependenciesForGatherer(IAssetDependencyGatherer * GathererInterface,IAssetDependencyGatherer::FGatherDependenciesContext & Context,const char * InGathererClass) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175164)

<a id="sym-1177070"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetRegisteredList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDependencyGatherer.h, строка 149 · prototype

```
TLinkedList<FRegisteredAssetDependencyGatherer * > * & UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetRegisteredList()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175162)

<a id="sym-1177071"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 57 · prototype

```
ENUM_CLASS_FLAGS(EAssetsWithOuterForPathsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1177072"></a>

## UAssetRegistryHelpers::GetAssetRegistry

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 66 · prototype

```
TScriptInterface<IAssetRegistry> UAssetRegistryHelpers::GetAssetRegistry()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175876)

<a id="sym-1177073"></a>

## UAssetRegistryHelpers::CreateAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 75 · prototype

```
FAssetData UAssetRegistryHelpers::CreateAssetData(const UObject * InAsset,bool bAllowBlueprintClass=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175877)

Комментарий исходника

```
Creates asset data from a UObject. 

@param InAsset	The asset to create asset data for
@param bAllowBlueprintClass	By default trying to create asset data for a blueprint class will create one for the UBlueprint instead
```

<a id="sym-1177074"></a>

## UAssetRegistryHelpers::IsValid

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 79 · prototype

```
bool UAssetRegistryHelpers::IsValid(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175878)

Комментарий исходника

```
Checks to see if this AssetData refers to an asset or is NULL
```

<a id="sym-1177075"></a>

## UAssetRegistryHelpers::IsUAsset

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 83 · prototype

```
bool UAssetRegistryHelpers::IsUAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175879)

Комментарий исходника

```
Returns true if this is the primary asset in a package, true for maps and assets but false for secondary objects like class redirectors
```

<a id="sym-1177076"></a>

## UAssetRegistryHelpers::IsRedirector

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 87 · prototype

```
bool UAssetRegistryHelpers::IsRedirector(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175881)

Комментарий исходника

```
Returns true if the this asset is a redirector.
```

<a id="sym-1177077"></a>

## UAssetRegistryHelpers::GetFullName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 91 · prototype

```
FString UAssetRegistryHelpers::GetFullName(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175880)

Комментарий исходника

```
Returns the full name for the asset in the form: Class ObjectPath
```

<a id="sym-1177078"></a>

## UAssetRegistryHelpers::ToSoftObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 95 · prototype

```
FSoftObjectPath UAssetRegistryHelpers::ToSoftObjectPath(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175882)

Комментарий исходника

```
Convert to a SoftObjectPath for loading
```

<a id="sym-1177079"></a>

## UAssetRegistryHelpers::GetClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 98 · prototype

```
UClass * UAssetRegistryHelpers::GetClass(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175883)

<a id="sym-1177080"></a>

## UAssetRegistryHelpers::GetAsset

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 102 · prototype

```
UObject * UAssetRegistryHelpers::GetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175884)

Комментарий исходника

```
Returns the asset UObject if it is loaded or loads the asset if it is unloaded then returns the result
```

<a id="sym-1177081"></a>

## UAssetRegistryHelpers::IsAssetLoaded

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 106 · prototype

```
bool UAssetRegistryHelpers::IsAssetLoaded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175885)

Комментарий исходника

```
Returns true if the asset is loaded
```

<a id="sym-1177082"></a>

## UAssetRegistryHelpers::IsAssetCooked

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 111 · prototype

```
bool UAssetRegistryHelpers::IsAssetCooked(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175886)

Комментарий исходника

```
Returns true if the asset is cooked
```

<a id="sym-1177083"></a>

## UAssetRegistryHelpers::AssetHasEditorOnlyData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 115 · prototype

```
bool UAssetRegistryHelpers::AssetHasEditorOnlyData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175887)

Комментарий исходника

```
Returns true if the asset has its editor-only data
```

<a id="sym-1177084"></a>

## UAssetRegistryHelpers::GetExportTextName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 120 · prototype

```
FString UAssetRegistryHelpers::GetExportTextName(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175888)

Комментарий исходника

```
Returns the name for the asset in the form: Class'ObjectPath'
```

<a id="sym-1177085"></a>

## UAssetRegistryHelpers::GetTagValue

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 124 · prototype

```
bool UAssetRegistryHelpers::GetTagValue(const FAssetData & InAssetData,const FName & InTagName,FString & OutTagValue)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175889)

Комментарий исходника

```
Gets the value associated with the given tag as a string
```

<a id="sym-1177086"></a>

## UAssetRegistryHelpers::SetFilterTagsAndValues

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 130 · prototype

```
FARFilter UAssetRegistryHelpers::SetFilterTagsAndValues(const FARFilter & InFilter,const TArray<FTagAndValue> & InTagsAndValues)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175890)

Комментарий исходника

```
Populates the FARFilters tags and values map with the passed in tags and values
```

<a id="sym-1177087"></a>

## UAssetRegistryHelpers::GetBlueprintAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 134 · prototype

```
void UAssetRegistryHelpers::GetBlueprintAssets(const FARFilter & InFilter,TArray<FAssetData> & OutAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175899)

Комментарий исходника

```
Gets asset data for all blueprint assets that match the filter. ClassPaths in the filter specify the blueprint's parent class.
```

<a id="sym-1177088"></a>

## UAssetRegistryHelpers::GetDerivedClassAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 142 · prototype

```
void UAssetRegistryHelpers::GetDerivedClassAssetData(const TArray<FTopLevelAssetPath> & InBaseClasses,TArray<FAssetData> & OutDerivedClassAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175901)

Комментарий исходника

```
Gets a list of FAssetData for all child classes, loaded or unloaded, if you have a native UClass* convert it
to a FTopLevelAssetPath using UClass::GetClassPathName. The list of derived types can be quite large, but
this function attempts to be as efficient as possible for large asset sets.
```

<a id="sym-1177089"></a>

## UAssetRegistryHelpers::FindAssetNativeClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 150 · prototype

```
UClass * UAssetRegistryHelpers::FindAssetNativeClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175891)

Комментарий исходника

```
Returns the first native class of the asset type that can be found.  Normally this is just the FAssetData::GetClass(),
however if the class is a blueprint generated class it may not be loaded.  In which case GetAncestorClassNames will
be used to find the first native super class.  This can be slow if temporary caching mode is not on.
```

<a id="sym-1177090"></a>

## UAssetRegistryHelpers::DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 152 · prototype

```
UAssetRegistryHelpers::DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FSortingPredicate,const FAssetData &,Left,const FAssetData &,Right)
```

Явное объявление · строки 152–152

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSortingPredicate,const FAssetData &,Left,const FAssetData &,Right). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1177091"></a>

## UAssetRegistryHelpers::SortByPredicate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 161 · prototype

```
void UAssetRegistryHelpers::SortByPredicate(TArray<FAssetData> & Assets,FSortingPredicate SortingPredicate,EAssetRegistrySortOrder SortOrder)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175892)

Комментарий исходника

```
Sorts the assets based on a custom Blueprint delegate.

@param Assets The assets to sort
@param SortingPredicate Implements a Left <= Right relation
@param SortOrder Whether to sort ascending or descending
```

<a id="sym-1177092"></a>

## UAssetRegistryHelpers::SortByAssetName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 170 · prototype

```
void UAssetRegistryHelpers::SortByAssetName(TArray<FAssetData> & Assets,EAssetRegistrySortOrder SortOrder)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175894)

Комментарий исходника

```
Sorts the assets by their asset name.

@param Assets The assets to sort
@param SortOrder Whether to sort ascending or descending
```

<a id="sym-1177093"></a>

## UAssetRegistryHelpers::FindReferencersOfAssetOfClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 175 · prototype

```
void UAssetRegistryHelpers::FindReferencersOfAssetOfClass(UObject * AssetInstance,TConstArrayView<UClass * > InMatchClasses,TArray<FAssetData> & OutAssetDatas)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175896)

Комментарий исходника

```
Finds references of the provided asset that are of the a class contained in the InMatchClasses set.
```

<a id="sym-1177094"></a>

## UAssetRegistryHelpers::FindReferencersOfAssetOfClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 180 · prototype

```
void UAssetRegistryHelpers::FindReferencersOfAssetOfClass(const FAssetIdentifier & InAssetIdentifier,TConstArrayView<UClass * > InMatchClasses,TArray<FAssetData> & OutAssetDatas)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175897)

Комментарий исходника

```
Finds references of the provided asset that are of the a class contained in the InMatchClasses set.
```

<a id="sym-1177095"></a>

## UAssetRegistryHelpers::FTemporaryCachingModeScope::FTemporaryCachingModeScope

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 185 · prototype

```
UAssetRegistryHelpers::FTemporaryCachingModeScope::FTemporaryCachingModeScope(bool InTempCachingMode)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175903)

<a id="sym-1177096"></a>

## UAssetRegistryHelpers::FTemporaryCachingModeScope::~FTemporaryCachingModeScope

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 186 · prototype

```
UAssetRegistryHelpers::FTemporaryCachingModeScope::~FTemporaryCachingModeScope()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175904)

<a id="sym-1177097"></a>

## UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 193 · prototype

```
bool UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(const FAssetData & AssetData,const TSet<FTopLevelAssetPath> & ClassNameSet)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175902)

Комментарий исходника

```
Checks to see if the given asset data is a blueprint with a base class in the ClassNameSet. This checks the parent asset tag
```

<a id="sym-1177098"></a>

## UAssetRegistryHelpers::FixupRedirectedAssetPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 199 · prototype

```
void UAssetRegistryHelpers::FixupRedirectedAssetPath(FName & InOutAssetPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175906)

Комментарий исходника

```
Resolves the provided asset path using asset redirectors.
@param	InOutAssetPath	Asset path to resolve [In/Out].
```

<a id="sym-1177099"></a>

## UAssetRegistryHelpers::FixupRedirectedAssetPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 205 · prototype

```
void UAssetRegistryHelpers::FixupRedirectedAssetPath(FSoftObjectPath & InOutSoftObjectPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175905)

Комментарий исходника

```
Resolves the provided soft object asset path using asset redirectors.
@param	InOutSoftObjectPath	Asset path to resolve [In/Out].
```

<a id="sym-1177100"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 217 · prototype

```
TArray<FAssetData> UAssetRegistryHelpers::GetAssetsWithOuterForPaths(TConstArrayView<FName> InPackagePaths,FName InOuterPath,bool bInRecursivePaths=false,bool bInIncludeOnlyOnDiskAsset=false,bool bInExactOuter=true)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175907)

Комментарий исходника

```
Returns all the corresponding assets from the provided paths that are outered to the provided outer name.
@param	InPackagePaths List of package paths to scan for assets.
@param	InOuterPath The outer path to filter asset with.
@param	bInRecursivePaths If we should scan recursively or not.
@param	bInIncludeOnlyOnDiskAsset If we should only include on disk assets.
@param	bInExactOuter If we should only return assets directly outered to the provided outer.
```

<a id="sym-1177101"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryHelpers.h, строка 225 · prototype

```
TArray<FAssetData> UAssetRegistryHelpers::GetAssetsWithOuterForPaths(TConstArrayView<FName> InPackagePaths,FName InOuterPath,EAssetsWithOuterForPathsFlags InFlags=(EAssetsWithOuterForPathsFlags::ExactOuter|EAssetsWithOuterForPathsFlags::ScanPaths))
```

[Разбор связанной реализации](symbols-1176.md#sym-1175908)

Комментарий исходника

```
Returns all the corresponding assets from the provided paths that are outered to the provided outer name.
@param	InPackagePaths List of package paths to scan for assets.
@param	InOuterPath The outer path to filter asset with.
@param	InFlags The flags to control the behavior of this function, see EAssetsWithOuterForPathsFlags
```

<a id="sym-1177102"></a>

## FAssetRegistryModule::StartupModule

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 32 · prototype

```
void FAssetRegistryModule::StartupModule()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176101)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1177103"></a>

## FAssetRegistryModule::Get

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 34 · function

```
IAssetRegistry & FAssetRegistryModule::Get() const
```

Возвращает результат IAssetRegistry::GetChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает IAssetRegistry::GetChecked()
```

<a id="sym-1177104"></a>

## FAssetRegistryModule::IsValid

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 40 · function

```
bool FAssetRegistryModule::IsValid() const
```

AST · строки 40–43

```
42 Возвращает IAssetRegistry::Get() != nullptr
```

<a id="sym-1177105"></a>

## FAssetRegistryModule::TryGet

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 46 · function

```
IAssetRegistry * FAssetRegistryModule::TryGet() const
```

Возвращает результат IAssetRegistry::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает IAssetRegistry::Get()
```

<a id="sym-1177106"></a>

## FAssetRegistryModule::GetRegistry

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 51 · function

```
IAssetRegistry & FAssetRegistryModule::GetRegistry()
```

Возвращает результат IAssetRegistry::GetChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–54

```
53 Возвращает IAssetRegistry::GetChecked()
```

<a id="sym-1177107"></a>

## FAssetRegistryModule::TickAssetRegistry

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 56 · function

```
void FAssetRegistryModule::TickAssetRegistry(float DeltaTime)
```

AST · строки 56–59

```
58 Вызывает IAssetRegistry::GetChecked().Tick(DeltaTime)
```

<a id="sym-1177108"></a>

## FAssetRegistryModule::AssetCreated

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 61 · function

```
void FAssetRegistryModule::AssetCreated(UObject * NewAsset)
```

AST · строки 61–64

```
63 Вызывает IAssetRegistry::GetChecked().AssetCreated(NewAsset)
```

<a id="sym-1177109"></a>

## FAssetRegistryModule::AssetDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 66 · function

```
void FAssetRegistryModule::AssetDeleted(UObject * DeletedAsset)
```

AST · строки 66–69

```
68 Вызывает IAssetRegistry::GetChecked().AssetDeleted(DeletedAsset)
```

<a id="sym-1177110"></a>

## FAssetRegistryModule::AssetRenamed

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 71 · function

```
void FAssetRegistryModule::AssetRenamed(const UObject * RenamedAsset,const FString & OldObjectPath)
```

AST · строки 71–74

```
73 Вызывает IAssetRegistry::GetChecked().AssetRenamed(RenamedAsset, OldObjectPath)
```

<a id="sym-1177111"></a>

## FAssetRegistryModule::AssetsSaved

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 76 · function

```
void FAssetRegistryModule::AssetsSaved(TArray<FAssetData> && SavedAssets)
```

AST · строки 76–79

```
78 Вызывает IAssetRegistry::GetChecked().AssetsSaved(MoveTemp(SavedAssets))
```

<a id="sym-1177112"></a>

## FAssetRegistryModule::PackageDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 81 · function

```
void FAssetRegistryModule::PackageDeleted(UPackage * DeletedPackage)
```

AST · строки 81–84

```
83 Вызывает IAssetRegistry::GetChecked().PackageDeleted(DeletedPackage)
```

<a id="sym-1177113"></a>

## FAssetRegistryModule::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 87 · function

```
void FAssetRegistryModule::GetDependencies(FName InPackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ())
```

AST · строки 87–90

```
89 Вызывает IAssetRegistry::GetChecked().GetDependencies(InPackageName, OutDependencies, Category, Flags)
```

<a id="sym-1177114"></a>

## FAssetRegistryModule::TryGetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 92 · function

```
UE::AssetRegistry::EExists FAssetRegistryModule::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

AST · строки 92–100

```
94 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
95 Если (!AssetRegistry)
97   Возвращает UE::AssetRegistry::EExists::Unknown
99 Возвращает AssetRegistry->TryGetAssetByObjectPath(ObjectPath, OutAssetData)
```

<a id="sym-1177115"></a>

## FAssetRegistryModule::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 102 · function

```
UE::AssetRegistry::EExists FAssetRegistryModule::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutAssetPackageData,bool bFailIfLockHeld) const
```

AST · строки 102–106

```
104 Объявляет — FName OutCorrectCasePackageName;
105 Возвращает TryGetAssetPackageData(PackageName, OutAssetPackageData, OutCorrectCasePackageName, bFailIfLockHeld)
```

<a id="sym-1177116"></a>

## FAssetRegistryModule::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 108 · function

```
UE::AssetRegistry::EExists FAssetRegistryModule::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutAssetPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld) const
```

AST · строки 108–116

```
110 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
111 Если (!AssetRegistry)
113   Возвращает UE::AssetRegistry::EExists::Unknown
115 Возвращает AssetRegistry->TryGetAssetPackageData(PackageName, OutAssetPackageData, OutCorrectCasePackageName, bFailIfLockHeld)
```

<a id="sym-1177117"></a>

## FAssetRegistryModule::EnumerateAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 118 · function

```
bool FAssetRegistryModule::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

AST · строки 118–127

```
121 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
122 Если (!AssetRegistry)
124   Возвращает false
126 Возвращает AssetRegistry->EnumerateAssets(Filter, Callback, InEnumerateFlags)
```

<a id="sym-1177118"></a>

## FAssetRegistryModule::RegisterOnAssetsAddedDelegate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 129 · function

```
bool FAssetRegistryModule::RegisterOnAssetsAddedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

AST · строки 129–138

```
131 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
132 Если (!AssetRegistry)
134   Возвращает false
136 Записывает в OutHandle значение AssetRegistry->OnAssetsAdded().AddLambda(Function)
137 Возвращает true
```

<a id="sym-1177119"></a>

## FAssetRegistryModule::UnregisterOnAssetsAddedDelegate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 140 · function

```
bool FAssetRegistryModule::UnregisterOnAssetsAddedDelegate(const FDelegateHandle & Handle)
```

AST · строки 140–148

```
142 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
143 Если (!AssetRegistry)
145   Возвращает false
147 Возвращает AssetRegistry->OnAssetsAdded().Remove(Handle)
```

<a id="sym-1177120"></a>

## FAssetRegistryModule::RegisterOnAssetsRemovedDelegate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 150 · function

```
bool FAssetRegistryModule::RegisterOnAssetsRemovedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

AST · строки 150–159

```
152 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
153 Если (!AssetRegistry)
155   Возвращает false
157 Записывает в OutHandle значение AssetRegistry->OnAssetsRemoved().AddLambda(Function)
158 Возвращает true
```

<a id="sym-1177121"></a>

## FAssetRegistryModule::UnregisterOnAssetsRemovedDelegate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryModule.h, строка 161 · function

```
bool FAssetRegistryModule::UnregisterOnAssetsRemovedDelegate(const FDelegateHandle & Handle)
```

AST · строки 161–169

```
163 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
164 Если (!AssetRegistry)
166   Возвращает false
168 Возвращает AssetRegistry->OnAssetsRemoved().Remove(Handle)
```

<a id="sym-1177122"></a>

## FAssetRegistrySerializationOptions::FAssetRegistrySerializationOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 62 · prototype

```
FAssetRegistrySerializationOptions::FAssetRegistrySerializationOptions(UE::AssetRegistry::ESerializationTarget Target=UE::AssetRegistry::ESerializationTarget::ForGame)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177231)

<a id="sym-1177123"></a>

## FAssetRegistrySerializationOptions::DisableFilters

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 120 · prototype

```
void FAssetRegistrySerializationOptions::DisableFilters()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177232)

Комментарий исходника

```
Disable all filters
```

<a id="sym-1177124"></a>

## FAssetRegistrySerializationOptions::InitForDevelopment

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 123 · prototype

```
void FAssetRegistrySerializationOptions::InitForDevelopment()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177233)

<a id="sym-1177125"></a>

## FAssetRegistryLoadOptions::FAssetRegistryLoadOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 128 · prototype

```
FAssetRegistryLoadOptions::FAssetRegistryLoadOptions()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177126"></a>

## FAssetRegistryLoadOptions::FAssetRegistryLoadOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 129 · prototype

```
FAssetRegistryLoadOptions::FAssetRegistryLoadOptions(const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177234)

<a id="sym-1177127"></a>

## FAssetRegistryState::FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 204 · prototype

```
FAssetRegistryState::FAssetRegistryState()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177235)

<a id="sym-1177128"></a>

## FAssetRegistryState::FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 205 · prototype

```
FAssetRegistryState::FAssetRegistryState(const FAssetRegistryState &)
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1177129"></a>

## FAssetRegistryState::FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 206 · prototype

```
FAssetRegistryState::FAssetRegistryState(FAssetRegistryState && Rhs)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177236)

<a id="sym-1177130"></a>

## FAssetRegistryState::~FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 207 · prototype

```
FAssetRegistryState::~FAssetRegistryState()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176104)

<a id="sym-1177131"></a>

## FAssetRegistryState::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 209 · prototype

```
FAssetRegistryState & FAssetRegistryState::operator =(const FAssetRegistryState &)
```

Явное объявление · строки 209–209

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1177132"></a>

## FAssetRegistryState::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 210 · prototype

```
FAssetRegistryState & FAssetRegistryState::operator =(FAssetRegistryState && O)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176103)

<a id="sym-1177133"></a>

## FAssetRegistryState::HasAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 220 · prototype

```
bool FAssetRegistryState::HasAssets(const FName PackagePath,bool bARFiltering=false) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176133)

Комментарий исходника

```
Does the given path contain assets?
@param bARFiltering Whether to apply filtering from UE::AssetRegistry::FFiltering (false by default)
@note This function doesn't recurse into sub-paths.
```

<a id="sym-1177134"></a>

## FAssetRegistryState::GetAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 233 · prototype

```
bool FAssetRegistryState::GetAssets(const FARCompiledFilter & Filter,const TSet<FName> & PackageNamesToSkip,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=false) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176135)

Комментарий исходника

```
Gets asset data for all assets that match the filter.
Assets returned must satisfy every filter component if there is at least one element in the component's array.
Assets will satisfy a component if they match any of the elements in it.

@param Filter filter to apply to the assets in the AssetRegistry
@param PackageNamesToSkip explicit list of packages to skip, because they were already added
@param OutAssetData the list of assets in this path
@param bSkipARFilteredAssets If true, skip assets that are skipped by UE::AssetRegistry::FFiltering
(false by default)
```

<a id="sym-1177135"></a>

## FAssetRegistryState::EnumerateAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 247 · prototype

```
bool FAssetRegistryState::EnumerateAssets(const FARCompiledFilter & Filter,const TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,EEnumerateAssetsFlags InEnumerateFlags=EEnumerateAssetsFlags::AllowUnfilteredArAssets) const
```

Комментарий исходника

```
Enumerate asset data for all assets that match the filter.
Assets returned must satisfy every filter component if there is at least one element in the component's array.
Assets will satisfy a component if they match any of the elements in it.

@param Filter filter to apply to the assets in the AssetRegistry
@param PackageNamesToSkip explicit list of packages to skip, because they were already added
@param Callback function to call for each asset data enumerated
@param InEnumerateFlags flags to control enumeration and filtering. Note that the default
       does not include AllowUnmountedPaths; they will be skipped by default. @see EEnumerateAssetsFlags.
```

<a id="sym-1177136"></a>

## FAssetRegistryState::GetAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 258 · prototype

```
bool FAssetRegistryState::GetAllAssets(const TSet<FName> & PackageNamesToSkip,TArray<FAssetData> & OutAssetData,bool bARFiltering=false) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176161)

Комментарий исходника

```
Gets asset data for all assets in the registry state.

@param PackageNamesToSkip explicit list of packages to skip, because they were already added
@param OutAssetData the list of assets
@param bARFiltering Whether to apply filtering from UE::AssetRegistry::FFiltering (false by default)
```

<a id="sym-1177137"></a>

## FAssetRegistryState::EnumerateAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 268 · prototype

```
void FAssetRegistryState::EnumerateAllAssets(TFunctionRef<void (const FAssetData &)> Callback,EEnumerateAssetsFlags InEnumerateFlags=EEnumerateAssetsFlags::AllowAll) const
```

Комментарий исходника

```
Enumerates asset data for all assets in the registry state.

@param Callback function to call for each asset data enumerated
@param InEnumerateFlags flags to control enumeration and filtering. The default includes
       all AllowFlags and no assets will be skipped by default. @see EEnumerateAssetsFlags.
```

<a id="sym-1177138"></a>

## FAssetRegistryState::EnumerateAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 281 · prototype

```
bool FAssetRegistryState::EnumerateAllAssets(const TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,EEnumerateAssetsFlags InEnumerateFlags=EEnumerateAssetsFlags::AllowUnfilteredArAssets) const
```

Комментарий исходника

```
Enumerates asset data for all assets in the registry state, except for assets in packages that are
in PackageNamesToSkip. Used by the AssetRegistry for scans after an in-memory scan has already been
completed.

@param PackageNamesToSkip explicit list of packages to skip, because they were already added
@param Callback function to call for each asset data enumerated
@param InEnumerateFlags flags to control enumeration and filtering. Note that the default
       does not include AllowUnmountedPaths; they will be skipped by default. @see EEnumerateAssetsFlags.
```

<a id="sym-1177139"></a>

## FAssetRegistryState::EnumerateAllPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 290 · prototype

```
void FAssetRegistryState::EnumerateAllPaths(TFunctionRef<void (FName PathName)> Callback) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176170)

Комментарий исходника

```
Calls the callback with the LongPackageName of each path that has assets as direct children.
Callback will not be called for parent paths that have childpaths with direct children but do not
have direct children of their own.
```

<a id="sym-1177140"></a>

## FAssetRegistryState::GetPackagesByName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 299 · prototype

```
void FAssetRegistryState::GetPackagesByName(FStringView PackageName,TArray<FName> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176171)

Комментарий исходника

```
Gets the LongPackageNames for all packages with the given PackageName.
Call to check existence of a LongPackageName or find all packages with a ShortPackageName.

@param PackageName Name of the package to find, may be a LongPackageName or ShortPackageName.
@param OutPackageNames All discovered matching LongPackageNames are appended to this array.
```

<a id="sym-1177141"></a>

## FAssetRegistryState::GetFirstPackageByName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 309 · prototype

```
FName FAssetRegistryState::GetFirstPackageByName(FStringView PackageName) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176172)

Комментарий исходника

```
Returns the first LongPackageName found for the given PackageName.
Issues a warning and returns the first (sorted lexically) if there is more than one.
Call to check existence of a LongPackageName or find a package with a ShortPackageName.

@param PackageName Name of the package to find, may be a LongPackageName or ShortPackageName.
@return The first LongPackageName of the matching package, or NAME_None if not found.
```

<a id="sym-1177142"></a>

## FAssetRegistryState::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 322 · prototype

```
bool FAssetRegistryState::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176173)

Комментарий исходника

```
Appends a list of packages and searchable names that are referenced by the supplied package or name.

@param AssetIdentifier	the name of the package/name for which to gather dependencies
@param OutDependencies	a list of things that are referenced by AssetIdentifier
@param Category	which category(ies) of dependencies to include in the output list.
       Dependencies matching ANY of the OR'd categories will be returned.
@param Flags	which flags are required present or not present on the dependencies.
       Dependencies matching ALL required and NONE excluded bits will be returned.
       For each potentially returned dependency, flags not applicable to their category are ignored.
```

<a id="sym-1177143"></a>

## FAssetRegistryState::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 326 · prototype

```
bool FAssetRegistryState::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176174)

<a id="sym-1177144"></a>

## FAssetRegistryState::ContainsDependency

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 342 · prototype

```
bool FAssetRegistryState::ContainsDependency(const FAssetIdentifier & AssetIdentifier,const FAssetIdentifier & QueryAsset,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176175)

Комментарий исходника

```
Return whether the supplied package references the query package.

@param PackageName The name of the package for which to inspect dependencies (eg, /Game/MyFolder/MyAsset)
@param QueryAsset Which package to look for in PackageName's dependencies
@param Category Which category(ies) of dependencies to look in for QueryAsset. Dependencies matching
       ANY of the OR'd categories will be considered.
@param Flags Which flags are required present or not present on the dependencies. Dependencies matching ALL
       required and NONE excluded bits will be considered. For each potentially considered dependency, flags not
       applicable to their category are ignored.
```

<a id="sym-1177145"></a>

## FAssetRegistryState::GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 358 · prototype

```
bool FAssetRegistryState::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176176)

Комментарий исходника

```
Appends a list of packages and searchable names that reference the supplied package or name.

@param AssetIdentifier	the name of the package/name for which to gather dependencies
@param OutReferencers	a list of things that reference AssetIdentifier
@param Category	which category(ies) of dependencies to include in the output list.
       Dependencies matching ANY of the OR'd categories will be returned.
@param Flags	which flags are required present or not present on the dependencies.
       Dependencies matching ALL required and NONE excluded bits will be returned.
       For each potentially returned dependency, flags not applicable to their category are ignored.
```

<a id="sym-1177146"></a>

## FAssetRegistryState::GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 362 · prototype

```
bool FAssetRegistryState::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176177)

<a id="sym-1177147"></a>

## FAssetRegistryState::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 373 · prototype

```
const FAssetData * FAssetRegistryState::GetAssetByObjectPath(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177237)

Комментарий исходника

```
Gets the asset data for the specified object path

@param ObjectPath the path of the object to be looked up
@return the assets data, null if not found
```

<a id="sym-1177148"></a>

## FAssetRegistryState::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 375 · prototype

```
const FAssetData * FAssetRegistryState::GetAssetByObjectPath(const UE::AssetRegistry::Private::FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177238)

<a id="sym-1177149"></a>

## FAssetRegistryState::EnumerateAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 383 · prototype

```
void FAssetRegistryState::EnumerateAssetsByPackageName(const FName PackageName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177241)

Комментарий исходника

```
Enumerates the asset datas for the specified package name

@param PackageName the path of the package to be looked up
Calls the callback once for each AssetData* in the package; callback is not called if nothing found.
```

<a id="sym-1177150"></a>

## FAssetRegistryState::CopyAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 386 · prototype

```
TArray<const FAssetData * > FAssetRegistryState::CopyAssetsByPackageName(const FName PackageName) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177244)

Комментарий исходника

```
Gets the array of AssetData pointers for the package; does not copy the AssetDatas, just the pointers.
```

<a id="sym-1177151"></a>

## FAssetRegistryState::NumAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 387 · prototype

```
int32 FAssetRegistryState::NumAssetsByPackageName(const FName PackageName) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177246)

<a id="sym-1177152"></a>

## FAssetRegistryState::EnumerateAssetsByPackagePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 389 · prototype

```
void FAssetRegistryState::EnumerateAssetsByPackagePath(FName LongPackagePathName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177247)

<a id="sym-1177153"></a>

## FAssetRegistryState::EnumerateAssetsByClassPathName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 398 · prototype

```
void FAssetRegistryState::EnumerateAssetsByClassPathName(const FTopLevelAssetPath ClassPathName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177250)

Комментарий исходника

```
Enumerates the asset datas for the specified asset class

@param ClassPathName the class path name of the assets to look for
Calls the callback once with each AssetData*, callback is not called if nothing found
```

<a id="sym-1177154"></a>

## FAssetRegistryState::EnumerateTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 406 · prototype

```
void FAssetRegistryState::EnumerateTags(TFunctionRef<bool (FName TagName)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177251)

Комментарий исходника

```
Enumerates all tags of any asset in the AssetRegistry

@param Callback the function for each tag
```

<a id="sym-1177155"></a>

## FAssetRegistryState::ContainsTag

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 409 · prototype

```
bool FAssetRegistryState::ContainsTag(FName TagName) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177252)

Комментарий исходника

```
Return whether the given TagName occurs in the tags of any asset in the AssetRegistry
```

<a id="sym-1177156"></a>

## FAssetRegistryState::EnumerateAssetsByTagName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 417 · prototype

```
void FAssetRegistryState::EnumerateAssetsByTagName(const FName TagName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176265)

Комментарий исходника

```
Enumerates the asset datas with the specified asset tag

@param TagName the tag name to search for
Callst he callback once with each AssetData*, callback is not called if nothing found
```

<a id="sym-1177157"></a>

## FAssetRegistryState::EnumerateTagToAssetDatas

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 426 · prototype

```
void FAssetRegistryState::EnumerateTagToAssetDatas(TFunctionRef<bool (FName TagName,IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)> Callback) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176266)

Комментарий исходника

```
Enumerates all tags of any asset in the AssetRegistry including function that can be called to enumerate
assets for each tag

@param Callback the function for each tag pair
```

<a id="sym-1177158"></a>

## FAssetRegistryState::GetAssetPackageDataMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 430 · prototype

```
const TMap<FName,const FAssetPackageData * > & FAssetRegistryState::GetAssetPackageDataMap() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177253)

Комментарий исходника

```
Returns const version of internal PackageName->PackageData map for fast iteration
```

<a id="sym-1177159"></a>

## FAssetRegistryState::GetPrimaryAssetsIds

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 433 · prototype

```
void FAssetRegistryState::GetPrimaryAssetsIds(TSet<FPrimaryAssetId> & OutPrimaryAssets) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176255)

Комментарий исходника

```
Get the set of primary assets contained in this state
```

<a id="sym-1177160"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 436 · prototype

```
const FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176257)

Комментарий исходника

```
Returns pointer to the asset package data
```

<a id="sym-1177161"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 437 · prototype

```
const FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName,FName & OutCorrectCasePackageName) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176259)

<a id="sym-1177162"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 439 · prototype

```
FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176258)

<a id="sym-1177163"></a>

## FAssetRegistryState::GetPackageNames

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 442 · prototype

```
void FAssetRegistryState::GetPackageNames(TArray<FName> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177254)

Комментарий исходника

```
Returns all package names
```

<a id="sym-1177164"></a>

## FAssetRegistryState::CreateOrGetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 445 · prototype

```
FAssetPackageData * FAssetRegistryState::CreateOrGetAssetPackageData(FName PackageName)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176260)

Комментарий исходника

```
Finds an existing package data, or creates a new one to modify
```

<a id="sym-1177165"></a>

## FAssetRegistryState::RemovePackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 448 · prototype

```
bool FAssetRegistryState::RemovePackageData(FName PackageName)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176261)

Комментарий исходника

```
Removes existing package data
```

<a id="sym-1177166"></a>

## FAssetRegistryState::RemovePackageDatas

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 451 · prototype

```
bool FAssetRegistryState::RemovePackageDatas(const TSet<FAssetIdentifier> & PackageNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176262)

Комментарий исходника

```
Removes existing package datas, passed in as FAssetIdentifier(PackageName) for internal performance.
```

<a id="sym-1177167"></a>

## FAssetRegistryState::AddAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 454 · prototype

```
void FAssetRegistryState::AddAssetData(FAssetData * AssetData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176224)

Комментарий исходника

```
Adds the asset data to the lookup maps
```

<a id="sym-1177168"></a>

## FAssetRegistryState::AddTagsToAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 457 · prototype

```
void FAssetRegistryState::AddTagsToAssetData(const FSoftObjectPath & InObjectPath,FAssetDataTagMap && InTagsAndValues)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176225)

Комментарий исходника

```
Add the given tags/values to the asset data associated with the given object path, if it exists
```

<a id="sym-1177169"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 460 · prototype

```
void FAssetRegistryState::UpdateAssetData(const FAssetData & NewAssetData,bool bCreateIfNotExists=false)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176230)

Комментарий исходника

```
Finds an existing asset data based on object path and updates it with the new value and updates lookup maps
```

<a id="sym-1177170"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 461 · prototype

```
void FAssetRegistryState::UpdateAssetData(FAssetData && NewAssetData,bool bCreateIfNotExists=false)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176231)

<a id="sym-1177171"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 464 · prototype

```
void FAssetRegistryState::UpdateAssetData(FAssetData * AssetData,const FAssetData & NewAssetData,bool * bOutModified=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176232)

Комментарий исходника

```
Updates an existing asset data with the new value and updates lookup maps
```

<a id="sym-1177172"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 466 · prototype

```
void FAssetRegistryState::UpdateAssetData(FAssetData * AssetData,FAssetData && NewAssetData,bool * bOutModified=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176233)

<a id="sym-1177173"></a>

## FAssetRegistryState::UpdateAssetDataPackageFlags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 476 · prototype

```
bool FAssetRegistryState::UpdateAssetDataPackageFlags(FName PackageName,uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176234)

Комментарий исходника

```
Updates all asset data package flags in the specified package

@param PackageName the package name
@param PackageFlags the package flags to set
@return True if any assets exists in the package
```

<a id="sym-1177174"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 479 · prototype

```
void FAssetRegistryState::RemoveAssetData(FAssetData * AssetData,bool bRemoveDependencyData,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176236)

Комментарий исходника

```
Removes the asset data from the lookup maps
```

<a id="sym-1177175"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 481 · prototype

```
void FAssetRegistryState::RemoveAssetData(const FSoftObjectPath & SoftObjectPath,bool bRemoveDependencyData,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176239)

<a id="sym-1177176"></a>

## FAssetRegistryState::RemoveAssetDatas

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 484 · prototype

```
void FAssetRegistryState::RemoveAssetDatas(TArrayView<FAssetData * > AssetDatas,bool bRemoveDependencyData,TBitArray<> & bOutRemovedAssetData,TBitArray<> & bOutRemovedPackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176237)

Комментарий исходника

```
Removes a set of asset data from the lookup maps.
```

<a id="sym-1177177"></a>

## FAssetRegistryState::ClearDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 491 · prototype

```
void FAssetRegistryState::ClearDependencies(const FAssetIdentifier & AssetIdentifier,UE::AssetRegistry::EDependencyCategory Category)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176178)

Комментарий исходника

```
Clear all dependencies of the given category from the given AssetIdentifier (e.g. package).
Also clears the referencer link from each of the dependencies.
```

<a id="sym-1177178"></a>

## FAssetRegistryState::AddDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 497 · prototype

```
void FAssetRegistryState::AddDependencies(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Dependencies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176179)

Комментарий исходника

```
Add the given dependencies to the given AssetIdentifier (e.g. package).
Also adds a referencer link on each of the dependencies.
```

<a id="sym-1177179"></a>

## FAssetRegistryState::SetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 503 · prototype

```
void FAssetRegistryState::SetDependencies(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Dependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176180)

Комментарий исходника

```
Clears existing dependencies of the given Category(s) and assigns the input Dependencies. Gives an error if 
any elements of Dependencies are outside of the Category(s).
```

<a id="sym-1177180"></a>

## FAssetRegistryState::ClearReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 510 · prototype

```
void FAssetRegistryState::ClearReferencers(const FAssetIdentifier & AssetIdentifier,UE::AssetRegistry::EDependencyCategory Category)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176181)

Комментарий исходника

```
Clear all referencers of the given category from the given AssetIdentifier (e.g. package).
Also clears the dependency link from each of the referencers.
```

<a id="sym-1177181"></a>

## FAssetRegistryState::AddReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 516 · prototype

```
void FAssetRegistryState::AddReferencers(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Referencers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176182)

Комментарий исходника

```
Add a dependency on the given AssetIdentifier (e.g. package) from each of the Referencers.
Also adds a referencer link to each referencer on the AssetIdentifer's node.
```

<a id="sym-1177182"></a>

## FAssetRegistryState::SetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 522 · prototype

```
void FAssetRegistryState::SetReferencers(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Referencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176183)

Комментарий исходника

```
Clears existing referencers of the given Category(s) and assigns the input Referencers. Gives an error if
any elements of Referencers are outside of the Category(s).
```

<a id="sym-1177183"></a>

## FAssetRegistryState::Reset

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 527 · prototype

```
void FAssetRegistryState::Reset()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176105)

Комментарий исходника

```
Resets to default state
```

<a id="sym-1177184"></a>

## FAssetRegistryState::InitializeFromExisting

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 529 · prototype

```
void FAssetRegistryState::InitializeFromExisting(const FAssetRegistryState & Existing,const FAssetRegistrySerializationOptions & Options,EInitializationMode InitializationMode=EInitializationMode::Rebuild,FAssetRegistryAppendResult * OutAppendResult=nullptr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177257)

<a id="sym-1177185"></a>

## FAssetRegistryState::ConsumeExisting

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 540 · prototype

```
void FAssetRegistryState::ConsumeExisting(FAssetRegistryState && Existing,const FAssetRegistrySerializationOptions & Options,FAssetRegistryAppendResult * OutAppendResult=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176120)

Комментарий исходника

```
Similar to InitializeFromExisting, but it moves the allocations over from InState into *this rather than
copying them. It also shares the InState's existing FStore (if any) rather than creating a new one.
This function is used for faster consumption of states loaded internally by the AssetRegistry.
This function is less general than InitializeFromExisting to reduce complexity; it only supports
EInitializationMode::OnlyUpdateNew and does not support filter flags on the input Options; all instances
of FAssetDatas, FAssetPackageDatas, and FDependsNodes are kept
The InState is reset to empty by this function.
```

<a id="sym-1177186"></a>

## FAssetRegistryState::PruneAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 552 · prototype

```
void FAssetRegistryState::PruneAssetData(const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const TSet<int32> ChunksToKeep,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176125)

Комментарий исходника

```
Prunes an asset cache, this removes asset data, nodes, and package data that isn't needed. 
@param RequiredPackages If set, only these packages will be maintained. If empty it will keep all
       unless filtered by other parameters
@param RemovePackages These packages will be removed from the current set
@param ChunksToKeep The list of chunks that are allowed to remain. Any assets in other chunks are pruned.
       If empty, all assets are kept regardless of chunk
@param Options Serialization options to read filter info from
```

<a id="sym-1177187"></a>

## FAssetRegistryState::PruneAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 554 · prototype

```
void FAssetRegistryState::PruneAssetData(const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176124)

<a id="sym-1177188"></a>

## FAssetRegistryState::Prune

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 556 · prototype

```
void FAssetRegistryState::Prune(const FAssetRegistryPruneOptions & PruneOptions)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176126)

<a id="sym-1177189"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 571 · prototype

```
void FAssetRegistryState::InitializeFromExistingAndPrune(const FAssetRegistryState & ExistingState,const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const TSet<int32> ChunksToKeep,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176108)

Комментарий исходника

```
Initializes a cache from an existing using a set of filters.
This is more efficient than calling InitializeFromExisting and then PruneAssetData.

@param ExistingState State to use initialize from
@param RequiredPackages If set, only these packages will be maintained.
       If empty it will keep all unless filtered by other parameters.
@param RemovePackages These packages will be removed from the current set
@param ChunksToKeep The list of chunks that are allowed to remain. Any assets in other chunks are pruned.
       If empty, all assets are kept regardless of chunk
@param Options Serialization options to read filter info from
```

<a id="sym-1177190"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 576 · prototype

```
void FAssetRegistryState::FilterTags(const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176226)

Комментарий исходника

```
Edit every AssetData's Tags to remove Tags that are filtered out by the filtering rules in Options.
```

<a id="sym-1177191"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 578 · prototype

```
void FAssetRegistryState::FilterTags(FAssetData & InOutAssetData,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176227)

Комментарий исходника

```
Filter a given AssetData's Tags to remove Tags that are filtered out by the filtering rules in Options.
```

<a id="sym-1177192"></a>

## FAssetRegistryState::Serialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 582 · prototype

```
bool FAssetRegistryState::Serialize(FArchive & Ar,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176184)

Комментарий исходника

```
Serialize the registry to/from a file, skipping editor only data
```

<a id="sym-1177193"></a>

## FAssetRegistryState::Save

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 585 · prototype

```
bool FAssetRegistryState::Save(FArchive & Ar,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176191)

Комментарий исходника

```
Save without editor-only data
```

<a id="sym-1177194"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 586 · prototype

```
bool FAssetRegistryState::Load(FArchive & Ar,const FAssetRegistryLoadOptions & Options=FAssetRegistryLoadOptions (),FAssetRegistryVersion::Type * OutVersion=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176195)

<a id="sym-1177195"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 589 · prototype

```
bool FAssetRegistryState::Load(FArchive & Ar,const FAssetRegistryLoadOptions & Options,FAssetRegistryLoadResults & OutResults)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176196)

<a id="sym-1177196"></a>

## FAssetRegistryState::LoadFromDisk

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 598 · prototype

```
bool FAssetRegistryState::LoadFromDisk(const TCHAR * InPath,const FAssetRegistryLoadOptions & InOptions,FAssetRegistryState & OutState,FAssetRegistryVersion::Type * OutVersion=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176197)

Комментарий исходника

```
Example Usage:
FAssetRegistryState AR;
bool bSucceeded = FAssetRegistryState::LoadFromDisk(TEXT("Path/To/AR"), FAssetRegistryLoadOptions(), AR);
```

<a id="sym-1177197"></a>

## FAssetRegistryState::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 602 · prototype

```
SIZE_T FAssetRegistryState::GetAllocatedSize(bool bLogDetailed=false) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176206)

Комментарий исходника

```
Returns memory size of entire registry, optionally logging sizes
```

<a id="sym-1177198"></a>

## FAssetRegistryState::IsFilterValid

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 605 · prototype

```
bool FAssetRegistryState::IsFilterValid(const FARCompiledFilter & Filter)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176264)

Комментарий исходника

```
Checks a filter to make sure there are no illegal entries
```

<a id="sym-1177199"></a>

## FAssetRegistryState::GetNumAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 608 · prototype

```
int32 FAssetRegistryState::GetNumAssets() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177255)

Комментарий исходника

```
Returns the number of assets in this state
```

<a id="sym-1177200"></a>

## FAssetRegistryState::GetNumPackages

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 611 · prototype

```
int32 FAssetRegistryState::GetNumPackages() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177256)

Комментарий исходника

```
Returns the number of packages in this state
```

<a id="sym-1177201"></a>

## FAssetRegistryState::Dump

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 626 · prototype

```
void FAssetRegistryState::Dump(const TArray<FString> & Arguments,TArray<FString> & OutPages,int32 LinesPerPage=1) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176282)

Комментарий исходника

```
Writes out the state in textual form. Use arguments to control which segments to emit.
@param Arguments List of segments to emit.
       Possible values: 'ObjectPath', 'PackageName', 'Path', 'Class', 'Tag', 'Dependencies' and 'PackageData'.
@param OutPages Textual representation will be written to this array;
       each entry will have LinesPerPage lines of the full dump.
@param LinesPerPage - how many lines should be combined into each string element of OutPages,
       for e.g. breaking up the dump into separate files.
       To facilitate diffing between similar-but-different registries, the actual number of lines per page will
       be slightly less than LinesPerPage; we introduce partially deterministic pagebreaks near the end of
       each page.
```

<a id="sym-1177202"></a>

## FAssetRegistryState::EnumerateAllMutableAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 632 · prototype

```
void FAssetRegistryState::EnumerateAllMutableAssets(TFunctionRef<void (FAssetData &)> Callback,EEnumerateAssetsFlags InEnumerateFlags=EEnumerateAssetsFlags::AllowAll) const
```

Комментарий исходника

```
Accessors of mutable FAssetData*, for friend classes
```

<a id="sym-1177203"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 640 · prototype

```
TArray<FAssetData * > FAssetRegistryState::GetMutableAssetsSortedByObjectPath()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176186)

Комментарий исходника

```
Copy the results of EnumerateAllMutableAssets into an array of pointers and sort it by the FAssetData's
objectpaths. Do not use this unless you need them sorted; it is wasteful to sort. Use EnumerateAllMutableAssets
instead, and make your own array. Uses ParallelSort, so do not call this function within functions that are
already running in parallel.
```

<a id="sym-1177204"></a>

## FAssetRegistryState::GetMutableAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 642 · prototype

```
FAssetData * FAssetRegistryState::GetMutableAssetByObjectPath(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177239)

<a id="sym-1177205"></a>

## FAssetRegistryState::GetMutableAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 643 · prototype

```
FAssetData * FAssetRegistryState::GetMutableAssetByObjectPath(const UE::AssetRegistry::Private::FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177240)

<a id="sym-1177206"></a>

## FAssetRegistryState::EnumerateMutableAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 644 · prototype

```
void FAssetRegistryState::EnumerateMutableAssetsByPackageName(const FName PackageName,TFunctionRef<bool (FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177243)

<a id="sym-1177207"></a>

## FAssetRegistryState::EnumerateMutableAssetsByPackagePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 646 · prototype

```
void FAssetRegistryState::EnumerateMutableAssetsByPackagePath(FName LongPackagePathName,TFunctionRef<bool (FAssetData * AssetData)> Callback) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177249)

<a id="sym-1177208"></a>

## FAssetRegistryState::InitializeFromExisting

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 650 · prototype

```
void FAssetRegistryState::InitializeFromExisting(const FAssetDataMap & AssetDataMap,const TMap<FAssetIdentifier,FDependsNode * > & DependsNodeMap,const TMap<FName,FAssetPackageData * > & AssetPackageDataMap,const FAssetRegistrySerializationOptions & Options,EInitializationMode InitializationMode=EInitializationMode::Rebuild,FAssetRegistryAppendResult * OutAppendResult=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176115)

Комментарий исходника

```
Initializes cache from existing set of asset data and depends nodes
```

<a id="sym-1177209"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 658 · prototype

```
void FAssetRegistryState::Load(Archive && Ar,const FAssetRegistryHeader & Header,const FAssetRegistryLoadOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176198)

<a id="sym-1177210"></a>

## FAssetRegistryState::SetAssetDatas

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 661 · prototype

```
void FAssetRegistryState::SetAssetDatas(TConstArrayView<FAssetData * > AssetDatas,const FAssetRegistryLoadOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176213)

Комментарий исходника

```
Initialize the lookup maps
```

<a id="sym-1177211"></a>

## FAssetRegistryState::ResolveRedirector

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 664 · prototype

```
FDependsNode * FAssetRegistryState::ResolveRedirector(FDependsNode * InDependency,const FAssetDataMap & InAllowedAssets,TMap<FDependsNode *,FDependsNode * > & InCache) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176209)

Комментарий исходника

```
Find the first non-redirector dependency node starting from InDependency.
```

<a id="sym-1177212"></a>

## FAssetRegistryState::FindDependsNode

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 668 · prototype

```
FDependsNode * FAssetRegistryState::FindDependsNode(const FAssetIdentifier & Identifier) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176247)

Комментарий исходника

```
Finds an existing node for the given package and returns it, or returns null if one isn't found
```

<a id="sym-1177213"></a>

## FAssetRegistryState::CreateOrFindDependsNode

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 671 · prototype

```
FDependsNode * FAssetRegistryState::CreateOrFindDependsNode(const FAssetIdentifier & Identifier,bool * bAlreadyExists=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176248)

Комментарий исходника

```
Creates a node in the CachedDependsNodes map or finds the existing node and returns it
```

<a id="sym-1177214"></a>

## FAssetRegistryState::RemoveDependsNode

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 674 · prototype

```
bool FAssetRegistryState::RemoveDependsNode(const FAssetIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176249)

Комментарий исходника

```
Removes the depends node and updates the dependencies to no longer contain it as a referencer.
```

<a id="sym-1177215"></a>

## FAssetRegistryState::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 685 · prototype

```
FAssetRegistryState::FRIEND_ENUM_CLASS_FLAGS(ERemoveDependsFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1177216"></a>

## FAssetRegistryState::RemoveDependsNodes

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 688 · prototype

```
bool FAssetRegistryState::RemoveDependsNodes(const TSet<FAssetIdentifier> & Identifiers,ERemoveDependsFlags Flags=ERemoveDependsFlags::None)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176250)

Комментарий исходника

```
Removes a set of depends nodes and updates their dependencies to no longer contain them as a referencer.
```

<a id="sym-1177217"></a>

## FAssetRegistryState::RemovePackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 693 · prototype

```
bool FAssetRegistryState::RemovePackageData(const TSet<FAssetIdentifier,SetKeyFuncs,SetAllocator> & AssetIdentifiers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176263)

Комментарий исходника

```
Removes a set of existing package data. Returns true if any were removed, false if all already did not exist.
```

<a id="sym-1177218"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 696 · prototype

```
void FAssetRegistryState::FilterTags(const FAssetDataTagMapSharedView & InTagsAndValues,FAssetDataTagMap & OutTagsAndValues,const TSet<FName> * ClassSpecificFilterList,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176106)

Комментарий исходника

```
Filter a set of tags and output a copy of the filtered set.
```

<a id="sym-1177219"></a>

## FAssetRegistryState::FilterBundles

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 700 · prototype

```
TSharedPtr<FAssetBundleData> FAssetRegistryState::FilterBundles(const TSharedPtr<FAssetBundleData> & InAssetBundles,const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176107)

Комментарий исходника

```
Filter asset bundles and output a copy of the filtered set or input AssetBundles if nothing was filtered
```

<a id="sym-1177220"></a>

## FAssetRegistryState::LoadDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 703 · prototype

```
void FAssetRegistryState::LoadDependencies(FArchive & Ar,const FAssetRegistryLoadOptions & Options,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176199)

<a id="sym-1177221"></a>

## FAssetRegistryState::LoadDependenciesImpl

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 705 · prototype

```
void FAssetRegistryState::LoadDependenciesImpl(FArchive & Ar,const FAssetRegistryLoadOptions & Options,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176200)

<a id="sym-1177222"></a>

## FAssetRegistryState::LegacyLoadDependencies_BeforeFlags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 706 · prototype

```
void FAssetRegistryState::LegacyLoadDependencies_BeforeFlags(FArchive & Ar,bool bSerializeDependencies,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176204)

<a id="sym-1177223"></a>

## FAssetRegistryState::SetTagsOnExistingAsset

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 708 · prototype

```
void FAssetRegistryState::SetTagsOnExistingAsset(FAssetData * AssetData,FAssetDataTagMap && NewTags)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176228)

<a id="sym-1177224"></a>

## FAssetRegistryState::SetDependencyNodeSorting

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 710 · prototype

```
void FAssetRegistryState::SetDependencyNodeSorting(bool bSortDependencies,bool bSortReferencers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176229)

<a id="sym-1177225"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 712 · prototype

```
void FAssetRegistryState::RemoveAssetData(FAssetData * AssetData,const FCachedAssetKey & Key,bool bRemoveDependencyData,UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176240)

<a id="sym-1177226"></a>

## FAssetRegistryState::RemoveAssetDatasImpl

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 720 · prototype

```
void FAssetRegistryState::RemoveAssetDatasImpl(TArrayView<FAssetData * > AssetDatas,bool bRemoveDependencyData,TBitArray<BitArrayAllocator> & bOutRemovedAssetData,TBitArray<BitArrayAllocator> & bOutRemovedPackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176238)

<a id="sym-1177227"></a>

## FAssetRegistryState::RemoveAssetDatasImpl

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 724 · prototype

```
void FAssetRegistryState::RemoveAssetDatasImpl(TArrayView<FAssetData * > AssetDatas,TArrayView<const FCachedAssetKey> Keys,bool bRemoveDependencyData,TArrayView<UE::AssetRegistry::Private::FAssetDataPtrIndex> AssetIndices,TBitArray<BitArrayAllocator> & bOutRemovedAssetDatas,TBitArray<BitArrayAllocator> & bOutRemovedPackageDatas)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176241)

<a id="sym-1177228"></a>

## FAssetRegistryState::Shrink

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 732 · prototype

```
void FAssetRegistryState::Shrink()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176246)

Комментарий исходника

```
Free slack memory accumulated in cache containers.
```

<a id="sym-1177229"></a>

## FAssetRegistryState::IsPackageUnmountedAndFiltered

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 740 · prototype

```
bool FAssetRegistryState::IsPackageUnmountedAndFiltered(const FName PackageName) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176268)

Комментарий исходника

```
Returns true if the given package should be filtered from the results because the package belongs
to an unmounted content path.
This can only happen when loading a cooked asset registry (@see bCookedGlobalAssetRegistryState),
as it may contain state for plugins that are not currently loaded.
```

<a id="sym-1177230"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 817 · prototype

```
ENUM_CLASS_FLAGS(FAssetRegistryState::ERemoveDependsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1177231"></a>

## FAssetRegistrySerializationOptions::FAssetRegistrySerializationOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 819 · function

```
FAssetRegistrySerializationOptions::FAssetRegistrySerializationOptions(UE::AssetRegistry::ESerializationTarget Target)
```

AST · строки 819–826

```
822 Если (Target == UE::AssetRegistry::ESerializationTarget::ForDevelopment)
824   Вызывает InitForDevelopment()
```

<a id="sym-1177232"></a>

## FAssetRegistrySerializationOptions::DisableFilters

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 828 · function

```
void FAssetRegistrySerializationOptions::DisableFilters()
```

AST · строки 828–835

```
830 Записывает в bFilterAssetDataWithNoTags значение false
831 Записывает в bFilterDependenciesWithNoTags значение false
832 Записывает в bFilterSearchableNames значение false
833 Записывает в bUseAssetRegistryTagsAllowListInsteadOfDenyList значение false
834 Вызывает CookFilterlistTagsByClass.Empty()
```

<a id="sym-1177233"></a>

## FAssetRegistrySerializationOptions::InitForDevelopment

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 837 · function

```
void FAssetRegistrySerializationOptions::InitForDevelopment()
```

AST · строки 837–845

```
839 Записывает в bSerializeAssetRegistry значение true
840 Записывает в bSerializeDependencies значение true
841 Записывает в bSerializeSearchableNameDependencies значение true
842 Записывает в bSerializeManageDependencies значение true
843 Записывает в bSerializePackageData значение true
844 Вызывает DisableFilters()
```

<a id="sym-1177234"></a>

## FAssetRegistryLoadOptions::FAssetRegistryLoadOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 847 · function

```
FAssetRegistryLoadOptions::FAssetRegistryLoadOptions(const FAssetRegistrySerializationOptions & Options)
```

AST · строки 847–851

```
848 Инициализирует — : bLoadDependencies(Options.bSerializeDependencies) , bLoadPackageData(Options.bSerializePackageData)
850 Пустое тело функции.
```

<a id="sym-1177235"></a>

## FAssetRegistryState::FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 853 · function

```
FAssetRegistryState::FAssetRegistryState()
```

AST · строки 853–858

```
855 Инициализирует — : CachedAssetsByPackageName(CachedAssets, IndirectAssetDataArrays)
857 Пустое тело функции.
```

<a id="sym-1177236"></a>

## FAssetRegistryState::FAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 860 · function

```
FAssetRegistryState::FAssetRegistryState(FAssetRegistryState && Rhs)
```

AST · строки 860–866

```
862 Инициализирует — : CachedAssetsByPackageName(CachedAssets, IndirectAssetDataArrays)
865 Записывает в *this значение MoveTemp(Rhs)
```

<a id="sym-1177237"></a>

## FAssetRegistryState::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 868 · function

```
const FAssetData * FAssetRegistryState::GetAssetByObjectPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 868–871

```
870 Возвращает GetAssetByObjectPath(UE::AssetRegistry::Private::FCachedAssetKey(ObjectPath))
```

<a id="sym-1177238"></a>

## FAssetRegistryState::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 873 · function

```
const FAssetData * FAssetRegistryState::GetAssetByObjectPath(const UE::AssetRegistry::Private::FCachedAssetKey & Key) const
```

Возвращает результат GetMutableAssetByObjectPath с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–877

```
876 Возвращает GetMutableAssetByObjectPath(Key)
```

<a id="sym-1177239"></a>

## FAssetRegistryState::GetMutableAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 879 · function

```
FAssetData * FAssetRegistryState::GetMutableAssetByObjectPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 879–882

```
881 Возвращает GetMutableAssetByObjectPath(UE::AssetRegistry::Private::FCachedAssetKey(ObjectPath))
```

<a id="sym-1177240"></a>

## FAssetRegistryState::GetMutableAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 884 · function

```
FAssetData * FAssetRegistryState::GetMutableAssetByObjectPath(const UE::AssetRegistry::Private::FCachedAssetKey & Key) const
```

AST · строки 884–889

```
887 Объявляет — FAssetData* const* FoundAsset = CachedAssets.Find(Key);
888 Возвращает FoundAsset ? *FoundAsset : nullptr
```

<a id="sym-1177241"></a>

## FAssetRegistryState::EnumerateAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 891 · function

```
void FAssetRegistryState::EnumerateAssetsByPackageName(const FName PackageName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

AST · строки 891–898

```
894 Вызывает EnumerateMutableAssetsByPackageName(PackageName, [&Callback](FAssetData* AssetData) { return Callback(AssetData); })
```

<a id="sym-1177242"></a>

## FAssetRegistryState::EnumerateAssetsByPackageName::__anon485a6d460102

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 895 · function

```
FAssetRegistryState::EnumerateAssetsByPackageName::__anon485a6d460102(FAssetData* AssetData)
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — [&Callback]
896 Возвращает Callback(AssetData)
```

<a id="sym-1177243"></a>

## FAssetRegistryState::EnumerateMutableAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 900 · function

```
void FAssetRegistryState::EnumerateMutableAssetsByPackageName(const FName PackageName,TFunctionRef<bool (FAssetData * AssetData)> Callback) const
```

AST · строки 900–929

```
903 Объявляет — using namespace UE::AssetRegistry::Private;
905 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
906   Если (const TArray<FAssetData*, TInlineAllocator<1>>* FoundAssetArray = CachedAssetsByPackageName.Find(PackageName))
909     Перебор — for (FAssetData* AssetData : *FoundAssetArray)
911       Если (!Callback(AssetData))
913         Выходит из ближайшего цикла или switch — break;
917   Ветка препроцессора — #else
918     Если (TOptional<TConstArrayView<FAssetDataPtrIndex>> AssetArray = CachedAssetsByPackageName.Find(PackageName))
920       Перебор — for (FAssetDataPtrIndex Index : *AssetArray)
922         Если (!Callback(CachedAssets[Index]))
924           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1177244"></a>

## FAssetRegistryState::CopyAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 931 · function

```
TArray<const FAssetData * > FAssetRegistryState::CopyAssetsByPackageName(const FName PackageName) const
```

AST · строки 931–941

```
933 Объявляет — TArray<const FAssetData*> Result;
934 Вызывает Result.Reserve(NumAssetsByPackageName(PackageName))
935 Вызывает EnumerateAssetsByPackageName(PackageName, [&Result](const FAssetData* AssetData) { Result.Add(AssetData); return true; })
940 Возвращает Result
```

<a id="sym-1177245"></a>

## FAssetRegistryState::CopyAssetsByPackageName::__anon485a6d460202

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 936 · function

```
FAssetRegistryState::CopyAssetsByPackageName::__anon485a6d460202(const FAssetData* AssetData)
```

Лямбда AST · строки 936–939

```
935 Захват лямбды — [&Result]
937 Вызывает Result.Add(AssetData)
938 Возвращает true
```

<a id="sym-1177246"></a>

## FAssetRegistryState::NumAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 943 · function

```
int32 FAssetRegistryState::NumAssetsByPackageName(const FName PackageName) const
```

AST · строки 943–952

```
945 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
946   Объявляет — const auto* Array = CachedAssetsByPackageName.Find(PackageName);
947   Возвращает Array ? Array->Num() : 0
948   Ветка препроцессора — #else
949     Объявляет — const TOptional<TConstArrayView<FAssetDataPtrIndex>> Array = CachedAssetsByPackageName.Find(PackageName);
950     Возвращает Array ? Array->Num() : 0
```

<a id="sym-1177247"></a>

## FAssetRegistryState::EnumerateAssetsByPackagePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 954 · function

```
void FAssetRegistryState::EnumerateAssetsByPackagePath(FName LongPackagePathName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

AST · строки 954–961

```
957 Вызывает EnumerateMutableAssetsByPackagePath(LongPackagePathName, [&Callback](FAssetData* AssetData) { return Callback(AssetData); })
```

<a id="sym-1177248"></a>

## FAssetRegistryState::EnumerateAssetsByPackagePath::__anon485a6d460302

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 958 · function

```
FAssetRegistryState::EnumerateAssetsByPackagePath::__anon485a6d460302(FAssetData* AssetData)
```

Лямбда AST · строки 958–960

```
957 Захват лямбды — [&Callback]
959 Возвращает Callback(AssetData)
```

<a id="sym-1177249"></a>

## FAssetRegistryState::EnumerateMutableAssetsByPackagePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 963 · function

```
void FAssetRegistryState::EnumerateMutableAssetsByPackagePath(FName LongPackagePathName,TFunctionRef<bool (FAssetData * AssetData)> Callback) const
```

AST · строки 963–993

```
966 Объявляет — using namespace UE::AssetRegistry::Private;
968 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
969   Объявляет — const TArray<FAssetData*>* AssetsInPath = CachedAssetsByPath.Find(LongPackagePathName);
970   Если (AssetsInPath)
972     Перебор — for (FAssetData* AssetData : *AssetsInPath)
974       Если (!Callback(AssetData))
976         Выходит из ближайшего цикла или switch — break;
980   Ветка препроцессора — #else
981     Объявляет — const TArray<FAssetDataPtrIndex>* AssetsInPath = CachedAssetsByPath.Find(LongPackagePathName);
982     Если (AssetsInPath)
984       Перебор — for (FAssetDataPtrIndex AssetIndex : *AssetsInPath)
986         Если (!Callback(CachedAssets[AssetIndex]))
988           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1177250"></a>

## FAssetRegistryState::EnumerateAssetsByClassPathName

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 995 · function

```
void FAssetRegistryState::EnumerateAssetsByClassPathName(const FTopLevelAssetPath ClassPathName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

AST · строки 995–1020

```
998 Объявляет — using namespace UE::AssetRegistry::Private;
1000 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1001   Если (const TArray<FAssetData*>* FoundAssetArray = CachedAssetsByClass.Find(ClassPathName))
1003     Перебор — for (FAssetData* AssetData : *FoundAssetArray)
1005       Вызывает Callback(AssetData)
1008   Ветка препроцессора — #else
1009     Если (const TArray<FAssetDataPtrIndex>* FoundAssetArray = CachedAssetsByClass.Find(ClassPathName))
1011       Перебор — for (FAssetDataPtrIndex AssetIndex : *FoundAssetArray)
1013         Если (!Callback(CachedAssets[AssetIndex]))
1015           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1177251"></a>

## FAssetRegistryState::EnumerateTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1022 · function

```
void FAssetRegistryState::EnumerateTags(TFunctionRef<bool (FName TagName)> Callback) const
```

AST с фрагментами · строки 1022–1035

```
1024 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
1025   Перебор — for (const auto& Pair : CachedAssetsByTag) #else
1027     Перебор — for (const TPair<FName, TSet<FTopLevelAssetPath>>& Pair : CachedClassesByTag)
1027       Операция — 
1030 Если (!Callback(Pair.Key))
1032   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1177252"></a>

## FAssetRegistryState::ContainsTag

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1037 · function

```
bool FAssetRegistryState::ContainsTag(FName TagName) const
```

AST · строки 1037–1044

```
1039 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
1040   Возвращает CachedAssetsByTag.Contains(TagName)
1041   Ветка препроцессора — #else
1042     Возвращает CachedClassesByTag.Contains(TagName)
```

<a id="sym-1177253"></a>

## FAssetRegistryState::GetAssetPackageDataMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1046 · function

```
const TMap<FName,const FAssetPackageData * > & FAssetRegistryState::GetAssetPackageDataMap() const
```

Границы Ctags · строки 1046–1049

```
1048 Возвращает reinterpret_cast<const TMap<FName, const FAssetPackageData*>&>(CachedPackageData)
```

<a id="sym-1177254"></a>

## FAssetRegistryState::GetPackageNames

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1051 · function

```
void FAssetRegistryState::GetPackageNames(TArray<FName> & OutPackageNames) const
```

AST · строки 1051–1058

```
1053 Вызывает OutPackageNames.Reserve(CachedAssetsByPackageName.Num())
1054 Перебор — for (const auto& It : CachedAssetsByPackageName)
1056   Вызывает OutPackageNames.Add(It.Key)
```

<a id="sym-1177255"></a>

## FAssetRegistryState::GetNumAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1060 · function

```
int32 FAssetRegistryState::GetNumAssets() const
```

AST · строки 1060–1063

```
1062 Возвращает NumAssets
```

<a id="sym-1177256"></a>

## FAssetRegistryState::GetNumPackages

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1065 · function

```
int32 FAssetRegistryState::GetNumPackages() const
```

Возвращает результат CachedAssetsByPackageName.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает CachedAssetsByPackageName.Num()
```

<a id="sym-1177257"></a>

## FAssetRegistryState::InitializeFromExisting

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetRegistryState.h, строка 1070 · function

```
void FAssetRegistryState::InitializeFromExisting(const FAssetRegistryState & Existing,const FAssetRegistrySerializationOptions & Options,EInitializationMode InitializationMode,FAssetRegistryAppendResult * OutAppendResult)
```

Передаёт управление InitializeFromExisting с аргументами Existing.CachedAssets, Existing.CachedDependsNodes, Existing.CachedPackageData, Options, InitializationMode, OutAppendResult. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1077

```
1075 Вызывает InitializeFromExisting(Existing.CachedAssets, Existing.CachedDependsNodes, Existing.CachedPackageData, Options, InitializationMode, OutAppendResult)
```

<a id="sym-1177258"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 71 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EScanFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1177259"></a>

## UE::AssetRegistry::LexToString

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 73 · prototype

```
FString UE::AssetRegistry::LexToString(EScanFlags Flags)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175167)

<a id="sym-1177260"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 81 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EAssetSetManagerAssetFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1177261"></a>

## FAssetRegistryDependencyOptions::GetPackageQuery

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 150 · prototype

```
bool FAssetRegistryDependencyOptions::GetPackageQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175573)

<a id="sym-1177262"></a>

## FAssetRegistryDependencyOptions::GetSearchableNameQuery

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 151 · prototype

```
bool FAssetRegistryDependencyOptions::GetSearchableNameQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175574)

<a id="sym-1177263"></a>

## FAssetRegistryDependencyOptions::GetManageQuery

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 152 · prototype

```
bool FAssetRegistryDependencyOptions::GetManageQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175575)

<a id="sym-1177264"></a>

## FAssetDependency::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 190 · function

```
bool FAssetDependency::operator ==(const FAssetDependency & Other) const
```

AST · строки 190–193

```
192 Возвращает AssetId == Other.AssetId && Category == Other.Category && Properties == Other.Properties
```

<a id="sym-1177265"></a>

## FAssetDependency::LexicalLess

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 194 · function

```
bool FAssetDependency::LexicalLess(const FAssetDependency & Other) const
```

AST · строки 194–205

```
196 Если (!(AssetId == Other.AssetId))
198   Возвращает AssetId.LexicalLess(Other.AssetId)
200 Если (Category != Other.Category)
202   Возвращает Category < Other.Category
204 Возвращает Properties < Other.Properties
```

<a id="sym-1177266"></a>

## FAssetDependency::PackageDependency

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 207 · function

```
FAssetDependency FAssetDependency::PackageDependency(FName PackageName,UE::AssetRegistry::EDependencyProperty Properties)
```

AST · строки 207–211

```
209 Возвращает FAssetDependency{ FAssetIdentifier(PackageName), UE::AssetRegistry::EDependencyCategory::Package, Properties }
```

<a id="sym-1177267"></a>

## GetTypeHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 213 · function

```
uint32 GetTypeHash(const FAssetDependency & InHash)
```

AST · строки 213–220

```
215 Объявляет — uint32 Hash = GetTypeHash(InHash.AssetId);
216 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InHash.Category))
217 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InHash.Properties))
219 Возвращает Hash
```

<a id="sym-1177268"></a>

## FAssetDependency::WriteCompactBinary

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 223 · prototype

```
void FAssetDependency::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175576)

<a id="sym-1177269"></a>

## operator <<

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 225 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FAssetDependency & Dependency)
```

Границы Ctags · строки 225–230

```
228 Вызывает Dependency.WriteCompactBinary(Writer)
229 Возвращает Writer
```

<a id="sym-1177270"></a>

## IAssetRegistry::Get

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 268 · function

```
IAssetRegistry * IAssetRegistry::Get()
```

Возвращает результат UE::AssetRegistry::Private::IAssetRegistrySingleton::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает UE::AssetRegistry::Private::IAssetRegistrySingleton::Get()
```

<a id="sym-1177271"></a>

## IAssetRegistry::GetChecked

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 272 · function

```
IAssetRegistry & IAssetRegistry::GetChecked()
```

Границы Ctags · строки 272–277

```
274 Объявляет — IAssetRegistry* Singleton = UE::AssetRegistry::Private::IAssetRegistrySingleton::Get();
275 Вызывает check(Singleton)
276 Возвращает *Singleton
```

<a id="sym-1177272"></a>

## IAssetRegistry::HasAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 286 · prototype

```
bool IAssetRegistry::HasAssets(const FName PackagePath,const bool bRecursive=false) const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177273"></a>

## IAssetRegistry::GetAssetsByPackageName

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 298 · prototype

```
bool IAssetRegistry::GetAssetsByPackageName(FName PackageName,TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177274"></a>

## IAssetRegistry::GetAssetsByPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 311 · prototype

```
bool IAssetRegistry::GetAssetsByPath(FName PackagePath,TArray<FAssetData> & OutAssetData,bool bRecursive=false,bool bIncludeOnlyOnDiskAssets=false) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177275"></a>

## IAssetRegistry::GetAssetsByPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 324 · prototype

```
bool IAssetRegistry::GetAssetsByPaths(TArray<FName> PackagePaths,TArray<FAssetData> & OutAssetData,bool bRecursive=false,bool bIncludeOnlyOnDiskAssets=false) const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177276"></a>

## IAssetRegistry::GetAssetsByClass

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 335 · prototype

```
bool IAssetRegistry::GetAssetsByClass(FTopLevelAssetPath ClassPathName,TArray<FAssetData> & OutAssetData,bool bSearchSubClasses=false) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177277"></a>

## IAssetRegistry::GetAssetsByTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 343 · prototype

```
bool IAssetRegistry::GetAssetsByTags(const TArray<FName> & AssetTags,TArray<FAssetData> & OutAssetData) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177278"></a>

## IAssetRegistry::GetAssetsByTagValues

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 351 · prototype

```
bool IAssetRegistry::GetAssetsByTagValues(const TMultiMap<FName,FString> & AssetTagsAndValues,TArray<FAssetData> & OutAssetData) const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177279"></a>

## IAssetRegistry::GetAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 363 · prototype

```
bool IAssetRegistry::GetAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177280"></a>

## IAssetRegistry::GetAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 364 · prototype

```
bool IAssetRegistry::GetAssets(const FARCompiledFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177281"></a>

## IAssetRegistry::GetInMemoryAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 378 · prototype

```
bool IAssetRegistry::GetInMemoryAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177282"></a>

## IAssetRegistry::GetInMemoryAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 379 · prototype

```
bool IAssetRegistry::GetInMemoryAssets(const FARCompiledFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177283"></a>

## IAssetRegistry::EnumerateAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 394 · prototype

```
bool IAssetRegistry::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177284"></a>

## IAssetRegistry::EnumerateAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 396 · prototype

```
bool IAssetRegistry::EnumerateAssets(const FARCompiledFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177285"></a>

## IAssetRegistry::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 401 · prototype

```
FAssetData IAssetRegistry::GetAssetByObjectPath(const FName ObjectPath,bool bIncludeOnlyOnDiskAssets=false) const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177286"></a>

## IAssetRegistry::K2_GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 413 · prototype

```
FAssetData IAssetRegistry::K2_GetAssetByObjectPath(const FSoftObjectPath & ObjectPath,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175189)

Комментарий исходника

```
Gets the asset data for the specified object path

@param ObjectPath the path of the object to be looked up
@param bIncludeOnlyOnDiskAssets If true, use only DiskGatheredData, do not calculate from UObjects.
       @see IAssetRegistry class header for bIncludeOnlyOnDiskAssets.
@param bSkipARFilteredAssets If true, skips Objects that return true for IsAsset but are not assets in the current platform.
@return the assets data;Will be invalid if object could not be found
```

<a id="sym-1177287"></a>

## IAssetRegistry::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 425 · prototype

```
FAssetData IAssetRegistry::GetAssetByObjectPath(const FSoftObjectPath & ObjectPath,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177288"></a>

## IAssetRegistry::TryGetAssetByObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 435 · prototype

```
UE::AssetRegistry::EExists IAssetRegistry::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177289"></a>

## IAssetRegistry::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 447 · prototype

```
UE::AssetRegistry::EExists IAssetRegistry::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutAssetPackageData,bool bFailIfLockHeld=false) const
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177290"></a>

## IAssetRegistry::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 461 · prototype

```
UE::AssetRegistry::EExists IAssetRegistry::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutAssetPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld=false) const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177291"></a>

## IAssetRegistry::GetAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 471 · prototype

```
bool IAssetRegistry::GetAllAssets(TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets=false) const
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177292"></a>

## IAssetRegistry::EnumerateAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 483 · prototype

```
bool IAssetRegistry::EnumerateAllAssets(TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177293"></a>

## IAssetRegistry::GetPackagesByName

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 493 · prototype

```
void IAssetRegistry::GetPackagesByName(FStringView PackageName,TArray<FName> & OutPackageNames) const
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177294"></a>

## IAssetRegistry::GetFirstPackageByName

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 503 · prototype

```
FName IAssetRegistry::GetFirstPackageByName(FStringView PackageName) const
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177295"></a>

## IAssetRegistry::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 517 · prototype

```
bool IAssetRegistry::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177296"></a>

## IAssetRegistry::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 520 · prototype

```
bool IAssetRegistry::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177297"></a>

## IAssetRegistry::GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 536 · prototype

```
bool IAssetRegistry::GetDependencies(FName PackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177298"></a>

## IAssetRegistry::ContainsDependency

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 552 · prototype

```
bool IAssetRegistry::ContainsDependency(FName PackageName,FName QueryDependencyName,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177299"></a>

## IAssetRegistry::K2_GetDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 565 · prototype

```
bool IAssetRegistry::K2_GetDependencies(FName PackageName,const FAssetRegistryDependencyOptions & DependencyOptions,TArray<FName> & OutDependencies) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175307)

<a id="sym-1177300"></a>

## IAssetRegistry::GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 580 · prototype

```
bool IAssetRegistry::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177301"></a>

## IAssetRegistry::GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 583 · prototype

```
bool IAssetRegistry::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177302"></a>

## IAssetRegistry::GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 598 · prototype

```
bool IAssetRegistry::GetReferencers(FName PackageName,TArray<FName> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177303"></a>

## IAssetRegistry::K2_GetReferencers

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 611 · prototype

```
bool IAssetRegistry::K2_GetReferencers(FName PackageName,const FAssetRegistryDependencyOptions & ReferenceOptions,TArray<FName> & OutReferencers) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175311)

<a id="sym-1177304"></a>

## IAssetRegistry::GetAssetPackageDataCopy

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 615 · prototype

```
TOptional<FAssetPackageData> IAssetRegistry::GetAssetPackageDataCopy(FName PackageName) const
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177305"></a>

## IAssetRegistry::GetAssetPackageDatasCopy

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 618 · prototype

```
TArray<TOptional<FAssetPackageData>> IAssetRegistry::GetAssetPackageDatasCopy(TArrayView<FName> PackageNames) const
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177306"></a>

## IAssetRegistry::EnumerateAllPackages

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 628 · prototype

```
void IAssetRegistry::EnumerateAllPackages(TFunctionRef<void (FName PackageName,const FAssetPackageData & PackageData)> Callback,UE::AssetRegistry::EEnumeratePackagesFlags InEnumerateFlags=UE::AssetRegistry::EEnumeratePackagesFlags::None) const
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177307"></a>

## IAssetRegistry::DoesPackageExistOnDisk

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 640 · prototype

```
bool IAssetRegistry::DoesPackageExistOnDisk(FName PackageName,FString * OutCorrectCasePackageName=nullptr,FString * OutExtension=nullptr) const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177308"></a>

## IAssetRegistry::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 647 · prototype

```
FSoftObjectPath IAssetRegistry::GetRedirectedObjectPath(const FSoftObjectPath & ObjectPath)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177309"></a>

## IAssetRegistry::GetAncestorClassNames

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 655 · prototype

```
bool IAssetRegistry::GetAncestorClassNames(FTopLevelAssetPath ClassPathName,TArray<FTopLevelAssetPath> & OutAncestorClassNames) const
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177310"></a>

## IAssetRegistry::GetDerivedClassNames

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 664 · prototype

```
void IAssetRegistry::GetDerivedClassNames(const TArray<FTopLevelAssetPath> & ClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames,TSet<FTopLevelAssetPath> & OutDerivedClassNames) const
```

Явное объявление · строки 664–664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177311"></a>

## IAssetRegistry::GetAllCachedPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 669 · prototype

```
void IAssetRegistry::GetAllCachedPaths(TArray<FString> & OutPathList) const
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177312"></a>

## IAssetRegistry::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 672 · prototype

```
void IAssetRegistry::EnumerateAllCachedPaths(TFunctionRef<bool (FString)> Callback) const
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177313"></a>

## IAssetRegistry::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 675 · prototype

```
void IAssetRegistry::EnumerateAllCachedPaths(TFunctionRef<bool (FName)> Callback) const
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177314"></a>

## IAssetRegistry::GetSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 679 · prototype

```
void IAssetRegistry::GetSubPaths(const FString & InBasePath,TArray<FString> & OutPathList,bool bInRecurse) const
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177315"></a>

## IAssetRegistry::GetSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 682 · prototype

```
void IAssetRegistry::GetSubPaths(const FName & InBasePath,TArray<FName> & OutPathList,bool bInRecurse) const
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177316"></a>

## IAssetRegistry::EnumerateSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 685 · prototype

```
void IAssetRegistry::EnumerateSubPaths(const FString & InBasePath,TFunctionRef<bool (FString)> Callback,bool bInRecurse) const
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177317"></a>

## IAssetRegistry::EnumerateSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 688 · prototype

```
void IAssetRegistry::EnumerateSubPaths(const FName InBasePath,TFunctionRef<bool (FName)> Callback,bool bInRecurse) const
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177318"></a>

## IAssetRegistry::RunAssetsThroughFilter

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 692 · prototype

```
void IAssetRegistry::RunAssetsThroughFilter(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177319"></a>

## IAssetRegistry::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 696 · prototype

```
void IAssetRegistry::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177320"></a>

## IAssetRegistry::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 699 · prototype

```
void IAssetRegistry::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARCompiledFilter & CompiledFilter) const
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177321"></a>

## IAssetRegistry::IsAssetIncludedByFilter

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 702 · prototype

```
bool IAssetRegistry::IsAssetIncludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177322"></a>

## IAssetRegistry::IsAssetExcludedByFilter

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 705 · prototype

```
bool IAssetRegistry::IsAssetExcludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177323"></a>

## IAssetRegistry::CompileFilter

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 708 · prototype

```
void IAssetRegistry::CompileFilter(const FARFilter & InFilter,FARCompiledFilter & OutCompiledFilter) const
```

Явное объявление · строки 708–708

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177324"></a>

## IAssetRegistry::SetTemporaryCachingMode

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 714 · prototype

```
void IAssetRegistry::SetTemporaryCachingMode(bool bEnable)
```

Явное объявление · строки 714–714

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177325"></a>

## IAssetRegistry::SetTemporaryCachingModeInvalidated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 719 · prototype

```
void IAssetRegistry::SetTemporaryCachingModeInvalidated()
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177326"></a>

## IAssetRegistry::GetTemporaryCachingMode

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 722 · prototype

```
bool IAssetRegistry::GetTemporaryCachingMode() const
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177327"></a>

## IAssetRegistry::GetAssetAvailability

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 729 · prototype

```
EAssetAvailability::Type IAssetRegistry::GetAssetAvailability(const FAssetData & AssetData) const
```

Явное объявление · строки 729–729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177328"></a>

## IAssetRegistry::GetAssetAvailabilityProgress

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 737 · prototype

```
float IAssetRegistry::GetAssetAvailabilityProgress(const FAssetData & AssetData,EAssetAvailabilityProgressReportingType::Type ReportType) const
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177329"></a>

## IAssetRegistry::GetAssetAvailabilityProgressTypeSupported

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 744 · prototype

```
bool IAssetRegistry::GetAssetAvailabilityProgressTypeSupported(EAssetAvailabilityProgressReportingType::Type ReportType) const
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177330"></a>

## IAssetRegistry::PrioritizeAssetInstall

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 751 · prototype

```
void IAssetRegistry::PrioritizeAssetInstall(const FAssetData & AssetData) const
```

Явное объявление · строки 751–751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177331"></a>

## IAssetRegistry::HasVerseFiles

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 760 · prototype

```
bool IAssetRegistry::HasVerseFiles(FName PackagePath,bool bRecursive=false) const
```

Явное объявление · строки 760–760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177332"></a>

## IAssetRegistry::GetVerseFilesByPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 770 · prototype

```
bool IAssetRegistry::GetVerseFilesByPath(FName PackagePath,TArray<FName> & OutFilePaths,bool bRecursive=false) const
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177333"></a>

## IAssetRegistry::AddPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 776 · prototype

```
bool IAssetRegistry::AddPath(const FString & PathToAdd)
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177334"></a>

## IAssetRegistry::RemovePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 782 · prototype

```
bool IAssetRegistry::RemovePath(const FString & PathToRemove)
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177335"></a>

## IAssetRegistry::PathExists

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 785 · prototype

```
bool IAssetRegistry::PathExists(const FString & PathToTest) const
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177336"></a>

## IAssetRegistry::PathExists

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 786 · prototype

```
bool IAssetRegistry::PathExists(const FName PathToTest) const
```

Явное объявление · строки 786–786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177337"></a>

## IAssetRegistry::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 793 · prototype

```
void IAssetRegistry::ScanPathsSynchronous(const TArray<FString> & InPaths,bool bForceRescan=false,bool bIgnoreDenyListScanFilters=false)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177338"></a>

## IAssetRegistry::ScanFilesSynchronous

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 801 · prototype

```
void IAssetRegistry::ScanFilesSynchronous(const TArray<FString> & InFilePaths,bool bForceRescan=false)
```

Явное объявление · строки 801–801

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177339"></a>

## IAssetRegistry::ScanSynchronous

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 804 · prototype

```
void IAssetRegistry::ScanSynchronous(const TArray<FString> & InPaths,const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags InScanFlags=UE::AssetRegistry::EScanFlags::None)
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177340"></a>

## IAssetRegistry::SearchAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 809 · prototype

```
void IAssetRegistry::SearchAllAssets(bool bSynchronousSearch)
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177341"></a>

## IAssetRegistry::IsSearchAllAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 816 · prototype

```
bool IAssetRegistry::IsSearchAllAssets() const
```

Явное объявление · строки 816–816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177342"></a>

## IAssetRegistry::IsSearchAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 823 · prototype

```
bool IAssetRegistry::IsSearchAsync() const
```

Явное объявление · строки 823–823

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177343"></a>

## IAssetRegistry::WaitForCompletion

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 830 · prototype

```
void IAssetRegistry::WaitForCompletion()
```

Явное объявление · строки 830–830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177344"></a>

## IAssetRegistry::WaitForPremadeAssetRegistry

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 836 · prototype

```
void IAssetRegistry::WaitForPremadeAssetRegistry()
```

Явное объявление · строки 836–836

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177345"></a>

## IAssetRegistry::ClearGathererCache

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 842 · prototype

```
void IAssetRegistry::ClearGathererCache()
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177346"></a>

## IAssetRegistry::WaitForPackage

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 846 · prototype

```
void IAssetRegistry::WaitForPackage(const FString & PackageName)
```

Явное объявление · строки 846–846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177347"></a>

## IAssetRegistry::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 853 · prototype

```
void IAssetRegistry::PrioritizeSearchPath(const FString & PathToPrioritize)
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177348"></a>

## IAssetRegistry::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 857 · prototype

```
void IAssetRegistry::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths)
```

Явное объявление · строки 857–857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177349"></a>

## IAssetRegistry::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 858 · prototype

```
void IAssetRegistry::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags ScanFlags)
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177350"></a>

## IAssetRegistry::DECLARE_EVENT_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 861 · prototype

```
IAssetRegistry::DECLARE_EVENT_OneParam(IAssetRegistry,FFilesBlockedEvent,const TArray<FString> &)
```

Явное объявление · строки 861–861

```
Объявляет событие. Аргументы объявления — (IAssetRegistry,FFilesBlockedEvent,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1177351"></a>

## IAssetRegistry::OnFilesBlocked

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 862 · prototype

```
FFilesBlockedEvent & IAssetRegistry::OnFilesBlocked()
```

Явное объявление · строки 862–862

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177352"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 869 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FPathsEvent,TConstArrayView<FStringView>)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Events for when paths (folders/directories) are added to and removed from the asset registry.
Both batch and singular events will be called for the same set of paths in all cases.
Prefer the batched versions as the singular versions will be deprecated in a future release.
```

<a id="sym-1177353"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 870 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FPathAddedEvent,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1177354"></a>

## IAssetRegistry::DECLARE_EVENT_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 871 · prototype

```
IAssetRegistry::DECLARE_EVENT_OneParam(IAssetRegistry,FPathRemovedEvent,const FString &)
```

Явное объявление · строки 871–871

```
Объявляет событие. Аргументы объявления — (IAssetRegistry,FPathRemovedEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1177355"></a>

## IAssetRegistry::OnPathsAdded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 872 · prototype

```
FPathsEvent & IAssetRegistry::OnPathsAdded()
```

Явное объявление · строки 872–872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177356"></a>

## IAssetRegistry::OnPathsRemoved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 873 · prototype

```
FPathsEvent & IAssetRegistry::OnPathsRemoved()
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177357"></a>

## IAssetRegistry::OnPathAdded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 874 · prototype

```
FPathAddedEvent & IAssetRegistry::OnPathAdded()
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177358"></a>

## IAssetRegistry::OnPathRemoved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 875 · prototype

```
FPathRemovedEvent & IAssetRegistry::OnPathRemoved()
```

Явное объявление · строки 875–875

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177359"></a>

## IAssetRegistry::AssetCreated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 878 · prototype

```
void IAssetRegistry::AssetCreated(UObject * NewAsset)
```

Явное объявление · строки 878–878

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177360"></a>

## IAssetRegistry::AssetDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 881 · prototype

```
void IAssetRegistry::AssetDeleted(UObject * DeletedAsset)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177361"></a>

## IAssetRegistry::AssetRenamed

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 884 · prototype

```
void IAssetRegistry::AssetRenamed(const UObject * RenamedAsset,const FString & OldObjectPath)
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177362"></a>

## IAssetRegistry::AssetsSaved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 890 · prototype

```
void IAssetRegistry::AssetsSaved(TArray<FAssetData> && Assets)
```

Явное объявление · строки 890–890

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177363"></a>

## IAssetRegistry::AssetUpdateTags

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 903 · prototype

```
void IAssetRegistry::AssetUpdateTags(UObject * Object,EAssetRegistryTagsCaller Caller)
```

Явное объявление · строки 903–903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177364"></a>

## IAssetRegistry::VerseCreated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 906 · prototype

```
bool IAssetRegistry::VerseCreated(const FString & FilePathOnDisk)
```

Явное объявление · строки 906–906

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177365"></a>

## IAssetRegistry::VerseDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 909 · prototype

```
bool IAssetRegistry::VerseDeleted(const FString & FilePathOnDisk)
```

Явное объявление · строки 909–909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177366"></a>

## IAssetRegistry::PackageDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 912 · prototype

```
void IAssetRegistry::PackageDeleted(UPackage * DeletedPackage)
```

Явное объявление · строки 912–912

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177367"></a>

## IAssetRegistry::AssetTagsFinalized

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 915 · prototype

```
void IAssetRegistry::AssetTagsFinalized(const UObject & FinalizedAsset)
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177368"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 917 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAssetsEvent,TConstArrayView<FAssetData>)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1177369"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 924 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FAssetCollisionEvent,FAssetData &,FAssetData &,FAssetData * &)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
EXPERIMENTAL: event for when duplicated assets are found and needs to be resolved, this is experimental as it's
a counter measure for a situation that shouldn't happen. Also, DO NOT CALL AssetRegistry functions from delegate
subscribers; doing so will create a deadlock.
```

<a id="sym-1177370"></a>

## IAssetRegistry::OnAssetCollision_Private

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 925 · prototype

```
FAssetCollisionEvent & IAssetRegistry::OnAssetCollision_Private()
```

Явное объявление · строки 925–925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177371"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 928 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAssetAddedEvent,const FAssetData &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when assets are added to the registry
```

<a id="sym-1177372"></a>

## IAssetRegistry::OnAssetAdded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 929 · prototype

```
FAssetAddedEvent & IAssetRegistry::OnAssetAdded()
```

Явное объявление · строки 929–929

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177373"></a>

## IAssetRegistry::OnAssetsAdded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 932 · prototype

```
FAssetsEvent & IAssetRegistry::OnAssetsAdded()
```

Явное объявление · строки 932–932

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177374"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 935 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAssetRemovedEvent,const FAssetData &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when assets are removed from the registry
```

<a id="sym-1177375"></a>

## IAssetRegistry::OnAssetRemoved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 936 · prototype

```
FAssetRemovedEvent & IAssetRegistry::OnAssetRemoved()
```

Явное объявление · строки 936–936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177376"></a>

## IAssetRegistry::OnAssetsRemoved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 939 · prototype

```
FAssetsEvent & IAssetRegistry::OnAssetsRemoved()
```

Явное объявление · строки 939–939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177377"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 942 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FAssetRenamedEvent,const FAssetData &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Event for when assets are renamed in the registry
```

<a id="sym-1177378"></a>

## IAssetRegistry::OnAssetRenamed

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 943 · prototype

```
FAssetRenamedEvent & IAssetRegistry::OnAssetRenamed()
```

Явное объявление · строки 943–943

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177379"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 946 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FAssetUpdatedEvent,const FAssetData &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when assets are updated in the registry
```

<a id="sym-1177380"></a>

## IAssetRegistry::OnAssetUpdated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 947 · prototype

```
FAssetUpdatedEvent & IAssetRegistry::OnAssetUpdated()
```

Явное объявление · строки 947–947

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177381"></a>

## IAssetRegistry::OnAssetsUpdated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 950 · prototype

```
FAssetsEvent & IAssetRegistry::OnAssetsUpdated()
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177382"></a>

## IAssetRegistry::OnAssetUpdatedOnDisk

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 953 · prototype

```
FAssetUpdatedEvent & IAssetRegistry::OnAssetUpdatedOnDisk()
```

Явное объявление · строки 953–953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177383"></a>

## IAssetRegistry::OnAssetsUpdatedOnDisk

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 956 · prototype

```
FAssetsEvent & IAssetRegistry::OnAssetsUpdatedOnDisk()
```

Явное объявление · строки 956–956

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177384"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 959 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FInMemoryAssetCreatedEvent,UObject *)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when in-memory assets are created
```

<a id="sym-1177385"></a>

## IAssetRegistry::OnInMemoryAssetCreated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 960 · prototype

```
FInMemoryAssetCreatedEvent & IAssetRegistry::OnInMemoryAssetCreated()
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177386"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 963 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FInMemoryAssetDeletedEvent,UObject *)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when assets are deleted
```

<a id="sym-1177387"></a>

## IAssetRegistry::OnInMemoryAssetDeleted

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 964 · prototype

```
FInMemoryAssetDeletedEvent & IAssetRegistry::OnInMemoryAssetDeleted()
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177388"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 967 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FVerseAddedEvent,const FName)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when Verse files are added to the registry
```

<a id="sym-1177389"></a>

## IAssetRegistry::OnVerseAdded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 968 · prototype

```
FVerseAddedEvent & IAssetRegistry::OnVerseAdded()
```

Явное объявление · строки 968–968

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177390"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 971 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FVerseRemovedEvent,const FName)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event for when Verse files are removed from the registry
```

<a id="sym-1177391"></a>

## IAssetRegistry::OnVerseRemoved

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 972 · prototype

```
FVerseRemovedEvent & IAssetRegistry::OnVerseRemoved()
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177392"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 975 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE(FFilesLoadedEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Event for when the asset registry is done loading files
```

<a id="sym-1177393"></a>

## IAssetRegistry::OnFilesLoaded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 976 · prototype

```
FFilesLoadedEvent & IAssetRegistry::OnFilesLoaded()
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177394"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 978 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE(FScanStartedEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1177395"></a>

## IAssetRegistry::OnScanStarted

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 979 · prototype

```
FScanStartedEvent & IAssetRegistry::OnScanStarted()
```

Явное объявление · строки 979–979

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177396"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 981 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE(FScanEndedEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1177397"></a>

## IAssetRegistry::OnScanEnded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 982 · prototype

```
FScanEndedEvent & IAssetRegistry::OnScanEnded()
```

Явное объявление · строки 982–982

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177398"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 987 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE(FKnownGathersCompleteEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Event for when the asset registry is done with all currently known gathers. This will fire after both the
 initial asset scan and again after each subsequent batch of additional mount searches
```

<a id="sym-1177399"></a>

## IAssetRegistry::OnKnownGathersComplete

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 988 · prototype

```
FKnownGathersCompleteEvent & IAssetRegistry::OnKnownGathersComplete()
```

Явное объявление · строки 988–988

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177400"></a>

## IAssetRegistry::FFileLoadProgressUpdateData::FFileLoadProgressUpdateData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 993 · function

```
IAssetRegistry::FFileLoadProgressUpdateData::FFileLoadProgressUpdateData(int32 InNumTotalAssets,int32 InNumAssetsProcessedByAssetRegistry,int32 InNumAssetsPendingDataLoad,bool InIsDiscoveringAssetFiles)
```

AST · строки 993–1000

```
995 Инициализирует — : NumTotalAssets(InNumTotalAssets) , NumAssetsProcessedByAssetRegistry(InNumAssetsProcessedByAssetRegistry) , NumAssetsPendingDataLoad(InNumAssetsPendingDataLoad) , bIsDiscoveringAssetFiles(InIsDiscoveringAssetFiles)
999 Пустое тело функции.
```

<a id="sym-1177401"></a>

## IAssetRegistry::FFileLoadProgressUpdateData::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1002 · function

```
bool IAssetRegistry::FFileLoadProgressUpdateData::operator ==(const FFileLoadProgressUpdateData & Other) const
```

AST · строки 1002–1008

```
1004 Возвращает NumTotalAssets == Other.NumTotalAssets && NumAssetsProcessedByAssetRegistry == Other.NumAssetsProcessedByAssetRegistry && NumAssetsPendingDataLoad == Other.NumAssetsPendingDataLoad && bIsDiscoveringAssetFiles == Other.bIsDiscoveringAssetFiles
```

<a id="sym-1177402"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1017 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FFileLoadProgressUpdatedEvent,const FFileLoadProgressUpdateData &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Event to update the progress of the background file load
```

<a id="sym-1177403"></a>

## IAssetRegistry::OnFileLoadProgressUpdated

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1018 · prototype

```
FFileLoadProgressUpdatedEvent & IAssetRegistry::OnFileLoadProgressUpdated()
```

Явное объявление · строки 1018–1018

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177404"></a>

## IAssetRegistry::IsLoadingAssets

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1025 · prototype

```
bool IAssetRegistry::IsLoadingAssets() const
```

Явное объявление · строки 1025–1025

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177405"></a>

## IAssetRegistry::IsGathering

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1030 · prototype

```
bool IAssetRegistry::IsGathering() const
```

Явное объявление · строки 1030–1030

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177406"></a>

## IAssetRegistry::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1035 · prototype

```
bool IAssetRegistry::HasSerializedDiscoveryCache() const
```

Явное объявление · строки 1035–1035

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177407"></a>

## IAssetRegistry::ShouldUpdateDiskCacheAfterLoad

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1038 · prototype

```
bool IAssetRegistry::ShouldUpdateDiskCacheAfterLoad() const
```

Явное объявление · строки 1038–1038

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177408"></a>

## IAssetRegistry::Tick

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1041 · prototype

```
void IAssetRegistry::Tick(float DeltaTime)
```

Явное объявление · строки 1041–1041

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177409"></a>

## IAssetRegistry::Serialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1044 · prototype

```
void IAssetRegistry::Serialize(FArchive & Ar)
```

Явное объявление · строки 1044–1044

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177410"></a>

## IAssetRegistry::Serialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1045 · prototype

```
void IAssetRegistry::Serialize(FStructuredArchive::FRecord Record)
```

Явное объявление · строки 1045–1045

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177411"></a>

## IAssetRegistry::AppendState

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1048 · prototype

```
void IAssetRegistry::AppendState(const FAssetRegistryState & InState,UE::AssetRegistry::EAppendMode AppendMode=UE::AssetRegistry::EAppendMode::Append)
```

Явное объявление · строки 1048–1048

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177412"></a>

## IAssetRegistry::ActiveMountsIsEnabled

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1068 · prototype

```
bool IAssetRegistry::ActiveMountsIsEnabled()
```

Явное объявление · строки 1068–1068

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177413"></a>

## IAssetRegistry::ActiveMountsInitialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1077 · prototype

```
void IAssetRegistry::ActiveMountsInitialize()
```

Явное объявление · строки 1077–1077

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177414"></a>

## IAssetRegistry::ActiveMountsRegisterAndLoadFilePathSynchronous

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1089 · prototype

```
bool IAssetRegistry::ActiveMountsRegisterAndLoadFilePathSynchronous(FStringView StateFilePath)
```

Явное объявление · строки 1089–1089

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177415"></a>

## IAssetRegistry::ActiveMountsRegisterAndLoadFilePathAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1096 · prototype

```
void IAssetRegistry::ActiveMountsRegisterAndLoadFilePathAsync(FStringView StateFilePath,TFunction<void (bool bSucceeded)> OnComplete=TFunction<void (bool bSucceeded)> (),UE::Tasks::ETaskPriority TaskPriority=UE::Tasks::ETaskPriority::Default)
```

Явное объявление · строки 1096–1096

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177416"></a>

## IAssetRegistry::ActiveMountsLoadAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1111 · prototype

```
void IAssetRegistry::ActiveMountsLoadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

Явное объявление · строки 1111–1111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177417"></a>

## IAssetRegistry::ActiveMountsReloadAllAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1122 · prototype

```
void IAssetRegistry::ActiveMountsReloadAllAsync(TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

Явное объявление · строки 1122–1122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177418"></a>

## IAssetRegistry::ActiveMountsUnloadAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1135 · prototype

```
void IAssetRegistry::ActiveMountsUnloadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

Явное объявление · строки 1135–1135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177419"></a>

## IAssetRegistry::ActiveMountsUnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1147 · prototype

```
void IAssetRegistry::ActiveMountsUnloadAllUnmountedAsync(TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

Явное объявление · строки 1147–1147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177420"></a>

## IAssetRegistry::ActiveMountsIsLoaded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1155 · prototype

```
bool IAssetRegistry::ActiveMountsIsLoaded(FStringView MountPointLongPackageName)
```

Явное объявление · строки 1155–1155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177421"></a>

## IAssetRegistry::ActiveMountsIsInProgress

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1160 · prototype

```
bool IAssetRegistry::ActiveMountsIsInProgress()
```

Явное объявление · строки 1160–1160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177422"></a>

## IAssetRegistry::ActiveMountsReportWhenIdle

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1170 · prototype

```
void IAssetRegistry::ActiveMountsReportWhenIdle(TFunction<void ()> OnIdle)
```

Явное объявление · строки 1170–1170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177423"></a>

## IAssetRegistry::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1173 · prototype

```
SIZE_T IAssetRegistry::GetAllocatedSize(bool bLogDetailed=false) const
```

Явное объявление · строки 1173–1173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177424"></a>

## IAssetRegistry::InitializeTemporaryAssetRegistryState

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1184 · prototype

```
void IAssetRegistry::InitializeTemporaryAssetRegistryState(FAssetRegistryState & OutState,const FAssetRegistrySerializationOptions & Options,bool bRefreshExisting=false,const TSet<FName> & RequiredPackages=TSet<FName> (),const TSet<FName> & RemovePackages=TSet<FName> ()) const
```

Явное объявление · строки 1184–1184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177425"></a>

## IAssetRegistry::DumpState

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1200 · prototype

```
void IAssetRegistry::DumpState(const TArray<FString> & Arguments,TArray<FString> & OutPages,int32 LinesPerPage=1) const
```

Явное объявление · строки 1200–1200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177426"></a>

## IAssetRegistry::GetCachedEmptyPackagesCopy

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1204 · prototype

```
TSet<FName> IAssetRegistry::GetCachedEmptyPackagesCopy() const
```

Явное объявление · строки 1204–1204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177427"></a>

## IAssetRegistry::ContainsTag

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1207 · prototype

```
bool IAssetRegistry::ContainsTag(FName TagName) const
```

Явное объявление · строки 1207–1207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177428"></a>

## IAssetRegistry::InitializeSerializationOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1211 · prototype

```
void IAssetRegistry::InitializeSerializationOptions(FAssetRegistrySerializationOptions & Options,const FString & PlatformIniName,UE::AssetRegistry::ESerializationTarget Target) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175190)

Комментарий исходника

```
Fills in FAssetRegistrySerializationOptions from ini, optionally using a target platform ini name
```

<a id="sym-1177429"></a>

## IAssetRegistry::InitializeSerializationOptions

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1216 · prototype

```
void IAssetRegistry::InitializeSerializationOptions(FAssetRegistrySerializationOptions & Options,const ITargetPlatform * TargetPlatform=nullptr,UE::AssetRegistry::ESerializationTarget Target=UE::AssetRegistry::ESerializationTarget::ForGame) const
```

Явное объявление · строки 1216–1216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177430"></a>

## IAssetRegistry::FLoadPackageRegistryData::FLoadPackageRegistryData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1222 · prototype

```
IAssetRegistry::FLoadPackageRegistryData::FLoadPackageRegistryData(bool bInGetDependencies=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175191)

<a id="sym-1177431"></a>

## IAssetRegistry::FLoadPackageRegistryData::~FLoadPackageRegistryData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1223 · prototype

```
IAssetRegistry::FLoadPackageRegistryData::~FLoadPackageRegistryData()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175192)

<a id="sym-1177432"></a>

## IAssetRegistry::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1231 · prototype

```
void IAssetRegistry::LoadPackageRegistryData(FArchive & Ar,FLoadPackageRegistryData & InOutData) const
```

Явное объявление · строки 1231–1231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177433"></a>

## IAssetRegistry::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1234 · prototype

```
void IAssetRegistry::LoadPackageRegistryData(const FString & PackageFilename,FLoadPackageRegistryData & InOutData) const
```

Явное объявление · строки 1234–1234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177434"></a>

## IAssetRegistry::ReadLockEnumerateAllTagToAssetDatas

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1244 · prototype

```
void IAssetRegistry::ReadLockEnumerateAllTagToAssetDatas(TFunctionRef<bool (FName TagName,FEnumerateAssetDatasFunc EnumerateAssets)> Callback) const
```

Явное объявление · строки 1244–1244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177435"></a>

## IAssetRegistry::IsPathBeautificationNeeded

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1266 · prototype

```
bool IAssetRegistry::IsPathBeautificationNeeded(const FString & InAssetPath) const
```

Явное объявление · строки 1266–1266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177436"></a>

## IAssetRegistry::FPauseBackgroundProcessingScope::FPauseBackgroundProcessingScope

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1274 · function

```
IAssetRegistry::FPauseBackgroundProcessingScope::FPauseBackgroundProcessingScope()
```

AST · строки 1274–1274

```
1274 Вызывает IAssetRegistry::GetChecked().RequestPauseBackgroundProcessing()
```

<a id="sym-1177437"></a>

## IAssetRegistry::FPauseBackgroundProcessingScope::~FPauseBackgroundProcessingScope

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1275 · function

```
IAssetRegistry::FPauseBackgroundProcessingScope::~FPauseBackgroundProcessingScope()
```

AST · строки 1275–1275

```
1275 Вызывает IAssetRegistry::GetChecked().RequestResumeBackgroundProcessing()
```

<a id="sym-1177438"></a>

## IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1283 · prototype

```
IAssetRegistry::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FEnumerateAssetsEvent,const FARCompiledFilter &,UE::AssetRegistry::EEnumerateAssetsFlags)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Event triggered when a query of the AssetRegistry's on-disk assets is made.
The event is triggered only if the filter is valid.
The event is not triggered for queries of in-memory assets only, such as GetInMemoryAssets.
```

<a id="sym-1177439"></a>

## IAssetRegistry::FSuspendPathsMounting::FSuspendPathsMounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1294 · function

```
UE_NODISCARD_CTOR IAssetRegistry::FSuspendPathsMounting::FSuspendPathsMounting()
```

AST · строки 1294–1294

```
1294 Вызывает IAssetRegistry::GetChecked().SuspendPathsMounting()
```

<a id="sym-1177440"></a>

## IAssetRegistry::FSuspendPathsMounting::~FSuspendPathsMounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1295 · function

```
IAssetRegistry::FSuspendPathsMounting::~FSuspendPathsMounting()
```

AST · строки 1295–1295

```
1295 Объявляет — IAssetRegistry* AR = IAssetRegistry::Get();
1295 Если (AR)
1295   Вызывает AR->ResumePathsMounting()
```

<a id="sym-1177441"></a>

## IAssetRegistry::FSuspendPathsDismounting::FSuspendPathsDismounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1305 · function

```
UE_NODISCARD_CTOR IAssetRegistry::FSuspendPathsDismounting::FSuspendPathsDismounting()
```

AST · строки 1305–1305

```
1305 Вызывает IAssetRegistry::GetChecked().SuspendPathsDismounting()
```

<a id="sym-1177442"></a>

## IAssetRegistry::FSuspendPathsDismounting::~FSuspendPathsDismounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1306 · function

```
IAssetRegistry::FSuspendPathsDismounting::~FSuspendPathsDismounting()
```

AST · строки 1306–1306

```
1306 Объявляет — IAssetRegistry* AR = IAssetRegistry::Get();
1306 Если (AR)
1306   Вызывает AR->ResumePathsDismounting()
```

<a id="sym-1177443"></a>

## IAssetRegistry::SuspendPathsMounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1312 · function

```
void IAssetRegistry::SuspendPathsMounting()
```

Границы Ctags · строки 1312–1312

```
1312 Пустое тело функции.
```

<a id="sym-1177444"></a>

## IAssetRegistry::ResumePathsMounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1313 · function

```
void IAssetRegistry::ResumePathsMounting()
```

Границы Ctags · строки 1313–1313

```
1313 Пустое тело функции.
```

<a id="sym-1177445"></a>

## IAssetRegistry::SuspendPathsDismounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1314 · function

```
void IAssetRegistry::SuspendPathsDismounting()
```

Границы Ctags · строки 1314–1314

```
1314 Пустое тело функции.
```

<a id="sym-1177446"></a>

## IAssetRegistry::ResumePathsDismounting

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1315 · function

```
void IAssetRegistry::ResumePathsDismounting()
```

Границы Ctags · строки 1315–1315

```
1315 Пустое тело функции.
```

<a id="sym-1177447"></a>

## IAssetRegistry::RequestPauseBackgroundProcessing

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1318 · function

```
void IAssetRegistry::RequestPauseBackgroundProcessing()
```

AST · строки 1318–1318

```
1318 Пустое тело функции.
```

<a id="sym-1177448"></a>

## IAssetRegistry::RequestResumeBackgroundProcessing

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1319 · function

```
void IAssetRegistry::RequestResumeBackgroundProcessing()
```

AST · строки 1319–1319

```
1319 Пустое тело функции.
```

<a id="sym-1177449"></a>

## IAssetRegistry::SetManageReferences

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1325 · prototype

```
void IAssetRegistry::SetManageReferences(const TMultiMap<FAssetIdentifier,FAssetIdentifier> & ManagerMap,bool bClearExisting,UE::AssetRegistry::EDependencyCategory RecurseType,TSet<FDependsNode * > & ExistingManagedNodes,ShouldSetManagerPredicate ShouldSetManager=nullptr)
```

Явное объявление · строки 1325–1325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177450"></a>

## IAssetRegistry::SetManageReferences

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1335 · prototype

```
void IAssetRegistry::SetManageReferences(UE::AssetRegistry::FSetManageReferencesContext & Context)
```

Явное объявление · строки 1335–1335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177451"></a>

## IAssetRegistry::SetPrimaryAssetIdForObjectPath

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1341 · prototype

```
bool IAssetRegistry::SetPrimaryAssetIdForObjectPath(const FSoftObjectPath & ObjectPath,FPrimaryAssetId PrimaryAssetId)
```

Явное объявление · строки 1341–1341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177452"></a>

## IAssetRegistry::CopyManageDependenciesToState

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1350 · prototype

```
void IAssetRegistry::CopyManageDependenciesToState(FAssetRegistryState & InOutState) const
```

Явное объявление · строки 1350–1350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177453"></a>

## UE::AssetRegistry::FDeserializePackageData::DoSerialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1369 · prototype

```
bool UE::AssetRegistry::FDeserializePackageData::DoSerialize(FArchive & BinaryArchive,const FPackageFileSummary & PackageFileSummary,EReadPackageDataMainErrorCode & OutError)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176679)

<a id="sym-1177454"></a>

## UE::AssetRegistry::FDeserializeObjectPackageData::DoSerialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1379 · prototype

```
bool UE::AssetRegistry::FDeserializeObjectPackageData::DoSerialize(FArchive & BinaryArchive,EReadPackageDataMainErrorCode & OutError)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176680)

<a id="sym-1177455"></a>

## UE::AssetRegistry::FDeserializeTagData::DoSerialize

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1387 · prototype

```
bool UE::AssetRegistry::FDeserializeTagData::DoSerialize(FArchive & BinaryArchive,EReadPackageDataMainErrorCode & OutError)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176681)

<a id="sym-1177456"></a>

## UE::AssetRegistry::ReadPackageDataMain

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1394 · prototype

```
bool UE::AssetRegistry::ReadPackageDataMain(FArchive & BinaryArchive,const FString & PackageName,const FPackageFileSummary & PackageFileSummary,int64 & OutDependencyDataOffset,TArray<FAssetData * > & OutAssetDataList,EReadPackageDataMainErrorCode & OutError,const TArray<FObjectImport> * InImports=nullptr,const TArray<FObjectExport> * InExports=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176682)

Комментарий исходника

```
Functions to read and write the data used by the AssetRegistry in each package; the format of this data is
separate from the format of the data in the asset registry.
WritePackageData is declared in AssetRegistryInterface.h, in the CoreUObject module, because it is needed by
SavePackage in CoreUObject
```

<a id="sym-1177457"></a>

## UE::AssetRegistry::ReadPackageDataDependencies

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1413 · prototype

```
bool UE::AssetRegistry::ReadPackageDataDependencies(FReadPackageDataDependenciesArgs & Args)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176683)

<a id="sym-1177458"></a>

## UE::AssetRegistry::GetAssetForPackages

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1420 · prototype

```
void UE::AssetRegistry::GetAssetForPackages(TConstArrayView<FName> PackageNames,TMap<FName,FAssetData> & OutPackageToAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175619)

Комментарий исходника

```
Given a list of packages, gather the most important assets for each package.
If multiple assets are in a package, the most important asset will be added.
If a package does not exist or does not have any assets, no entry will be added for that package name.
```

<a id="sym-1177459"></a>

## UE::AssetRegistry::GetMostImportantAsset

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1452 · prototype

```
const FAssetData * UE::AssetRegistry::GetMostImportantAsset(TConstArrayView<const FAssetData * > PackageAssetDatas,EGetMostImportantAssetFlags InFlags=EGetMostImportantAssetFlags::None)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175617)

Комментарий исходника

```
Given a list of asset datas for a specific package, find an asset considered "most important" or "representative".
This is distinct from a Primary asset, and is used for user facing representation of a package or other cases
where you need to relate information about a package to an asset.

Usually there is only 1 asset per package so this is straightforward, however in the multiple asset case it:
 Tries to find the "UAsset" via the FAssetData::IsUAsset() function. (i.e. asset name matches package name)
 If none exist, tries to find a "Top Level Asset" using FAssetData::IsToplevelAsset(). (i.e. outer == package)
 If only one exists, use that.
 Otherwise, if EGetMostImportantAssetFlags::RequireOneTopLevelAsset isn't set, gather the set of possibles and
 return the first sorted on asset class then name.
    If no top level assets, all package assets
    If multiple top level assets, all top level assets

A good source for PackageAssetDatas is FAssetRegistryState::GetAssetsByPackageName.
```

<a id="sym-1177460"></a>

## UE::AssetRegistry::ShouldSearchAllAssetsAtStart

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1458 · prototype

```
bool UE::AssetRegistry::ShouldSearchAllAssetsAtStart()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175620)

Комментарий исходника

```
Returns true if the asset registry should start searching all assets on startup
```

<a id="sym-1177461"></a>

## GetDevelopmentAssetRegistryFilename

Source/Runtime/AssetRegistry/Public/AssetRegistry/IAssetRegistry.h, строка 1491 · prototype

```
const TCHAR * GetDevelopmentAssetRegistryFilename()
```

Комментарий исходника

```
Returns the filename without filepath for the DevelopmentAssetRegistry written by the cooker.
```

<a id="sym-1177462"></a>

## FPathTree::FPathTree

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 15 · prototype

```
FPathTree::FPathTree()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176686)

<a id="sym-1177463"></a>

## FPathTree::EnsureAdditionalCapacity

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 19 · prototype

```
void FPathTree::EnsureAdditionalCapacity(int32 NumNewPaths)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176687)

Комментарий исходника

```
Reserve extra space for the expected number of paths that will be added in future. 
Count is added to the current number of stored paths and not any previous reservation.
```

<a id="sym-1177464"></a>

## FPathTree::CachePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 22 · prototype

```
bool FPathTree::CachePath(FName Path,TFunctionRef<void (FName)> OnPathAdded)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176688)

Комментарий исходника

```
Adds the specified path to the tree, creating nodes as needed and calling OnPathAdded for any new paths added. Returns true if the specified path was actually added (as opposed to already existed)
```

<a id="sym-1177465"></a>

## FPathTree::RemovePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 25 · prototype

```
bool FPathTree::RemovePath(FName Path,TFunctionRef<void (FName)> OnPathRemoved)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176690)

Комментарий исходника

```
Removes the specified path from the tree, calling OnPathRemoved for any existing paths removed. Returns true if the path was found and removed.
```

<a id="sym-1177466"></a>

## FPathTree::PathExists

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 28 · prototype

```
bool FPathTree::PathExists(FName Path) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176692)

Комментарий исходника

```
Checks whether the given path is one that we know about
```

<a id="sym-1177467"></a>

## FPathTree::GetAllPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 31 · prototype

```
bool FPathTree::GetAllPaths(TSet<FName> & OutPaths) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176693)

Комментарий исходника

```
Get all of the paths we know about
```

<a id="sym-1177468"></a>

## FPathTree::EnumerateAllPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 34 · prototype

```
void FPathTree::EnumerateAllPaths(TFunctionRef<bool (FName)> Callback) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176695)

Комментарий исходника

```
Enumerate all of the paths we know about
```

<a id="sym-1177469"></a>

## FPathTree::GetSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 37 · prototype

```
bool FPathTree::GetSubPaths(FName BasePath,TSet<FName> & OutPaths,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176696)

Комментарий исходника

```
Recursively gathers all child paths from the specified base path relative to this node
```

<a id="sym-1177470"></a>

## FPathTree::EnumerateSubPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 40 · prototype

```
bool FPathTree::EnumerateSubPaths(FName BasePath,TFunctionRef<bool (FName)> Callback,bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176699)

Комментарий исходника

```
Recursively enumerates all child paths from the specified base path relative to this node
```

<a id="sym-1177471"></a>

## FPathTree::Shrink

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 43 · prototype

```
void FPathTree::Shrink()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176700)

Комментарий исходника

```
Shrinks the internal structures reducing the memory they use.
```

<a id="sym-1177472"></a>

## FPathTree::NumPaths

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 45 · function

```
int32 FPathTree::NumPaths() const
```

Возвращает результат ParentPathToChildPaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ParentPathToChildPaths.Num()
```

<a id="sym-1177473"></a>

## FPathTree::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 50 · function

```
SIZE_T FPathTree::GetAllocatedSize(void) const
```

AST · строки 50–60

```
52 Объявляет — SIZE_T AllocatedSize = ParentPathToChildPaths.GetAllocatedSize() + ChildPathToParentPath.GetAllocatedSize();
54 Перебор — for (const TPair<FName, TSet<FName>>& Pair : ParentPathToChildPaths)
56   Обновляет AllocatedSize операцией += с Pair.Value.GetAllocatedSize()
59 Возвращает AllocatedSize
```

<a id="sym-1177474"></a>

## FPathTree::NormalizePackagePath

Source/Runtime/AssetRegistry/Public/AssetRegistry/PathTree.h, строка 63 · prototype

```
FName FPathTree::NormalizePackagePath(FName In)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176698)

Комментарий исходника

```
Normalize the given PackagePath (/Game/SubDir) by removing a trailing slash if it exists.
```

<a id="sym-1177475"></a>

## __anon68d12a1b0102

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 18 · function

```
__anon68d12a1b0102(const FKeyAndValue& A, const FKeyAndValue& B)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает A.Key < B.Key
```

<a id="sym-1177476"></a>

## __anon68d12a1b0202

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 22 · function

```
__anon68d12a1b0202(const FKeyAndValue& A, const FKeyAndValue& B)
```

Лямбда AST · строки 22–29

```
21 Захват лямбды — []
23 Объявляет — int32 Diff = A.Key - B.Key;
24 Если (Diff != 0)
26   Возвращает Diff < 0
28 Возвращает A.Value < B.Value
```

<a id="sym-1177477"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 34 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177478"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 35 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177479"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 39 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177480"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 40 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177481"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 44 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177482"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 45 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177483"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 51 · prototype

```
Algo::ParallelSort(TestCase,CompareKeyAndValueKey)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177484"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 52 · prototype

```
CHECK(Algo::IsSorted (TestCase,CompareKeyAndValueFull))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177485"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 65 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177486"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 66 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177487"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 76 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177488"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 77 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177489"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 88 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177490"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 89 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177491"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 99 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177492"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 100 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177493"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 110 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177494"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 111 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177495"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 121 · prototype

```
Algo::ParallelSort(TestCase,CompareKeyAndValueKey)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177496"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 122 · prototype

```
CHECK(Algo::IsSorted (TestCase,CompareKeyAndValueFull))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177497"></a>

## SetNum

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 130 · prototype

```
TestCase. SetNum(Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1177498"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 136 · prototype

```
Algo::ParallelSort(TestCase)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2501](symbols-1177.md#sym-1176186)

<a id="sym-1177499"></a>

## CHECK

Source/Runtime/AssetRegistry/Tests/ParallelSortTests.cpp, строка 137 · prototype

```
CHECK(Algo::IsSorted (TestCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1177500"></a>

## __anon831722030102

Source/Runtime/AssetRegistry/Tests/PathTreeTests.cpp, строка 13 · function

```
__anon831722030102(FName NewPath)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [&NewPaths]
13 Вызывает NewPaths.Add(NewPath)
```

<a id="sym-1177501"></a>

## GetAllPaths

Source/Runtime/AssetRegistry/Tests/PathTreeTests.cpp, строка 35 · prototype

```
Tree. GetAllPaths(AllPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1177502"></a>

## __anon831722030202

Source/Runtime/AssetRegistry/Tests/PathTreeTests.cpp, строка 60 · function

```
__anon831722030202(FName Path)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [&RemovedPaths]
60 Вызывает RemovedPaths.Add(Path)
```

<a id="sym-1177503"></a>

## FAudioAnalyzeTask::FAudioAnalyzeTask

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 35 · prototype

```
FAudioAnalyzeTask::FAudioAnalyzeTask(TUniquePtr<Audio::FAnalyzerFacade> & InAnalyzerFacade,int32 InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177554)

<a id="sym-1177504"></a>

## FAudioAnalyzeTask::SetAnalyzerControls

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 38 · prototype

```
void FAudioAnalyzeTask::SetAnalyzerControls(TSharedPtr<Audio::IAnalyzerControls> InControls)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177556)

Комментарий исходника

```
Set in the task the current state of the analyzer controls
```

<a id="sym-1177505"></a>

## FAudioAnalyzeTask::SetAudioBuffer

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 41 · prototype

```
void FAudioAnalyzeTask::SetAudioBuffer(TArray<float> && InAudioData)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177555)

Комментарий исходника

```
Give the task the audio data to analyze
```

<a id="sym-1177506"></a>

## FAudioAnalyzeTask::GetAudioBuffer

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 44 · function

```
TArray<float> && FAudioAnalyzeTask::GetAudioBuffer()
```

Возвращает результат MoveTemp с аргументами AudioData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–44

```
44 Возвращает MoveTemp(AudioData)
```

<a id="sym-1177507"></a>

## FAudioAnalyzeTask::DoWork

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 47 · prototype

```
void FAudioAnalyzeTask::DoWork()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177557)

Комментарий исходника

```
Does the task work
```

<a id="sym-1177508"></a>

## FAudioAnalyzeTask::GetStatId

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 49 · function

```
TStatId FAudioAnalyzeTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами AudioAnalyzeTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(AudioAnalyzeTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1177509"></a>

## FAudioAnalyzeTask::GetResults

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 52 · function

```
TUniquePtr<Audio::IAnalyzerResult> FAudioAnalyzeTask::GetResults()
```

Возвращает результат MoveTemp с аргументами Results. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает MoveTemp(Results)
```

<a id="sym-1177510"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 96 · prototype

```
void UAudioAnalyzer::StartAnalyzing(const UObject * WorldContextObject,UAudioBus * AudioBusToAnalyze)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177560)

Комментарий исходника

```
Starts analyzing audio from the given audio bus. Optionally override the audio bus desired to analyze.
```

<a id="sym-1177511"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 100 · prototype

```
void UAudioAnalyzer::StartAnalyzing(UWorld * InWorld,UAudioBus * AudioBusToAnalyze)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177558)

Комментарий исходника

```
Starts analyzing using the given world.
```

<a id="sym-1177512"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 102 · prototype

```
void UAudioAnalyzer::StartAnalyzing(const Audio::FDeviceId InAudioDeviceId,UAudioBus * AudioBusToAnalyze)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177559)

<a id="sym-1177513"></a>

## UAudioAnalyzer::StopAnalyzing

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 106 · prototype

```
void UAudioAnalyzer::StopAnalyzing(const UObject * WorldContextObject=nullptr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177561)

Комментарий исходника

```
Stops analyzing audio.
```

<a id="sym-1177514"></a>

## UAudioAnalyzer::GetSettings

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 112 · prototype

```
TUniquePtr<Audio::IAnalyzerSettings> UAudioAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177566)

Комментарий исходника

```
Implementations can override this method to create settings objects
specific for their analyzer.
```

<a id="sym-1177515"></a>

## UAudioAnalyzer::GetAnalyzerControls

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 118 · prototype

```
TSharedPtr<Audio::IAnalyzerControls> UAudioAnalyzer::GetAnalyzerControls() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177567)

Комментарий исходника

```
Implementations can override this method to create controls objects
specific for their analyzer.
```

<a id="sym-1177516"></a>

## UAudioAnalyzer::BroadcastResults

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 121 · function

```
void UAudioAnalyzer::BroadcastResults()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1177517"></a>

## UAudioAnalyzer::BeginDestroy

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 124 · prototype

```
void UAudioAnalyzer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177564)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1177518"></a>

## UAudioAnalyzer::IsReadyForAnalysis

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 129 · prototype

```
bool UAudioAnalyzer::IsReadyForAnalysis() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177562)

Комментарий исходника

```
Returns if this audio analyzer has enough audio queued up and is ready for analysis.
```

<a id="sym-1177519"></a>

## UAudioAnalyzer::DoAnalysis

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 132 · prototype

```
bool UAudioAnalyzer::DoAnalysis()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177563)

Комментарий исходника

```
Does the actual analysis and casts the results to the derived classes type. Returns true if there results to broadcast.
```

<a id="sym-1177520"></a>

## UAudioAnalyzer::GetResults

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 137 · function

```
TUniquePtr<ResultType> UAudioAnalyzer::GetResults()
```

AST · строки 137–140

```
139 Возвращает TUniquePtr<ResultType>(static_cast<ResultType*>(ResultsInternal.Release()))
```

<a id="sym-1177521"></a>

## UAudioAnalyzer::GetAnalyzerFactoryName

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 143 · prototype

```
FName UAudioAnalyzer::GetAnalyzerFactoryName() const
```

Явное объявление · строки 143–143

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1177522"></a>

## UAudioAnalyzer::GetSettingsFromProperty

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzer.h, строка 151 · prototype

```
UAudioAnalyzerSettings * UAudioAnalyzer::GetSettingsFromProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177565)

Комментарий исходника

```
Returns UAudioAnalyzerSettings* if property points to a valid UAudioAnalyzerSettings, otherwise returns nullptr.
```

<a id="sym-1177523"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerAsset.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE(FAnalyzeAudioDelegate)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FAnalyzeAudioDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1177524"></a>

## UAudioAnalyzerAssetBase::HasAssetActions

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerAsset.h, строка 24 · function

```
bool UAudioAnalyzerAssetBase::HasAssetActions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1177525"></a>

## UAudioAnalyzerAssetBase::GetAssetActionName

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerAsset.h, строка 29 · prototype

```
FText UAudioAnalyzerAssetBase::GetAssetActionName() const
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1177526"></a>

## UAudioAnalyzerAssetBase::GetSupportedClass

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerAsset.h, строка 34 · prototype

```
UClass * UAudioAnalyzerAssetBase::GetSupportedClass() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1177527"></a>

## UAudioAnalyzerAssetBase::GetTypeColor

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerAsset.h, строка 39 · function

```
FColor UAudioAnalyzerAssetBase::GetTypeColor() const
```

Возвращает результат FColor с аргументами 100.0f, 100.0f, 100.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FColor(100.0f, 100.0f, 100.0f)
```

<a id="sym-1177528"></a>

## UAudioAnalyzerNRTSettings::PostEditChangeProperty

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 40 · prototype

```
void UAudioAnalyzerNRTSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177580)

Комментарий исходника

```
Called when a UPROPERTY of this class is edited. Triggers
reanalysis of audio.

This determines whether to trigger analysis by calling ShouldEventTriggerAnalysis(...)
```

<a id="sym-1177529"></a>

## UAudioAnalyzerNRTSettings::ShouldEventTriggerAnalysis

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 46 · prototype

```
bool UAudioAnalyzerNRTSettings::ShouldEventTriggerAnalysis(struct FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177581)

Комментарий исходника

```
This returns true when the PropertyChangeEvent is due to update a setting property. 
Override this method in order to customize this behavior.
```

<a id="sym-1177530"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 52 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAudioAnalyzerNRTAnalysisComplete)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioAnalyzerNRTAnalysisComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1177531"></a>

## UAudioAnalyzerNRT::SetSound

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 92 · prototype

```
void UAudioAnalyzerNRT::SetSound(USoundWave * InSound)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177582)

<a id="sym-1177532"></a>

## UAudioAnalyzerNRT::GetResult

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 101 · function

```
TSharedPtr<ResultType,ESPMode::ThreadSafe> UAudioAnalyzerNRT::GetResult()
```

AST · строки 101–109

```
103 Объявляет — TSharedPtr<ResultType, ESPMode::ThreadSafe> ReturnedResult;
105 Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
106 Записывает в ReturnedResult значение StaticCastSharedPtr<ResultType>(Result)
108 Возвращает ReturnedResult
```

<a id="sym-1177533"></a>

## UAudioAnalyzerNRT::GetResult

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 117 · function

```
TSharedPtr<const ResultType,ESPMode::ThreadSafe> UAudioAnalyzerNRT::GetResult() const
```

AST · строки 117–125

```
119 Объявляет — TSharedPtr<const ResultType, ESPMode::ThreadSafe> ReturnedResult;
121 Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
122 Записывает в ReturnedResult значение StaticCastSharedPtr<const ResultType>(Result)
124 Возвращает ReturnedResult
```

<a id="sym-1177534"></a>

## UAudioAnalyzerNRT::GetSettings

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 131 · prototype

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UAudioAnalyzerNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177591)

Комментарий исходника

```
Implementations can override this method to create settings objects
specific for their analyzer.
```

<a id="sym-1177535"></a>

## UAudioAnalyzerNRT::Serialize

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 136 · prototype

```
void UAudioAnalyzerNRT::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177590)

Комментарий исходника

```
Performs serialization of results.
```

<a id="sym-1177536"></a>

## UAudioAnalyzerNRT::SetResult

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 140 · prototype

```
void UAudioAnalyzerNRT::SetResult(FResultSharedPtr NewResult)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177588)

<a id="sym-1177537"></a>

## UAudioAnalyzerNRT::SetResultIfLatest

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 143 · prototype

```
void UAudioAnalyzerNRT::SetResultIfLatest(FResultSharedPtr NewResult,FResultId InResultId)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177589)

Комментарий исходника

```
This will only store the result if the passed InResultId matches the CurrentResultId.
```

<a id="sym-1177538"></a>

## UAudioAnalyzerNRT::PreEditChange

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 150 · prototype

```
void UAudioAnalyzerNRT::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177583)

Комментарий исходника

```
Called before a UPROPERTY of this class is edited. This checks to see
if the UPROPERTY is a UAudioAnalyzerNRTSettings. If so, the previous settings' 
AnalyzeAudioDelegate will be unbound from this object's AnalyzeAudio()
```

<a id="sym-1177539"></a>

## UAudioAnalyzerNRT::PostEditChangeProperty

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 159 · prototype

```
void UAudioAnalyzerNRT::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177584)

Комментарий исходника

```
Called when a UPROPERTY of this class is edited. Triggering 
reanalysis of audio when appropriate and binds new settings if the UPROPERTY
is a UAudioAnalyzerNRTSettings derived object.

This determines whether to trigger analysis by calling ShouldEventTriggerAnalysis(...)
```

<a id="sym-1177540"></a>

## UAudioAnalyzerNRT::ShouldEventTriggerAnalysis

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 164 · prototype

```
bool UAudioAnalyzerNRT::ShouldEventTriggerAnalysis(struct FPropertyChangedEvent & PropertyChangeEvent)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177585)

Комментарий исходника

```
Returns true when the PropertyChangeEvent is due to update SoundWave or Settings.
```

<a id="sym-1177541"></a>

## UAudioAnalyzerNRT::AnalyzeAudio

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 168 · prototype

```
void UAudioAnalyzerNRT::AnalyzeAudio()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177586)

Комментарий исходника

```
Performs the analaysis of the audio
```

<a id="sym-1177542"></a>

## UAudioAnalyzerNRT::SetSettingsDelegate

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 183 · prototype

```
void UAudioAnalyzerNRT::SetSettingsDelegate(UAudioAnalyzerNRTSettings * InSettings)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177592)

Комментарий исходника

```
This sets the AnalyzeAudio callback to the delegate in settings.
```

<a id="sym-1177543"></a>

## UAudioAnalyzerNRT::RemoveSettingsDelegate

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 186 · prototype

```
void UAudioAnalyzerNRT::RemoveSettingsDelegate(UAudioAnalyzerNRTSettings * InSettings)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177593)

Комментарий исходника

```
This removes the existing delegate handle from the current settings object
```

<a id="sym-1177544"></a>

## UAudioAnalyzerNRT::GetAnalyzerNRTFactoryName

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 190 · prototype

```
FName UAudioAnalyzerNRT::GetAnalyzerNRTFactoryName() const
```

Явное объявление · строки 190–190

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1177545"></a>

## UAudioAnalyzerNRT::GetSettingsFromProperty

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerNRT.h, строка 195 · prototype

```
UAudioAnalyzerNRTSettings * UAudioAnalyzerNRT::GetSettingsFromProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177587)

Комментарий исходника

```
Returns UAudioAnalyzerNRTSettings* if property points to a valid UAudioAnalyzerNRTSettings, otherwise returns nullptr.
```

<a id="sym-1177546"></a>

## UAudioAnalyzerSubsystem::UAudioAnalyzerSubsystem

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 22 · prototype

```
UAudioAnalyzerSubsystem::UAudioAnalyzerSubsystem()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177598)

<a id="sym-1177547"></a>

## UAudioAnalyzerSubsystem::~UAudioAnalyzerSubsystem

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 23 · prototype

```
UAudioAnalyzerSubsystem::~UAudioAnalyzerSubsystem()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177599)

<a id="sym-1177548"></a>

## UAudioAnalyzerSubsystem::Tick

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 25 · prototype

```
bool UAudioAnalyzerSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177601)

<a id="sym-1177549"></a>

## UAudioAnalyzerSubsystem::Initialize

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 28 · prototype

```
void UAudioAnalyzerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177602)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-1177550"></a>

## UAudioAnalyzerSubsystem::Deinitialize

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 29 · prototype

```
void UAudioAnalyzerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177603)

<a id="sym-1177551"></a>

## UAudioAnalyzerSubsystem::RegisterAudioAnalyzer

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 32 · prototype

```
void UAudioAnalyzerSubsystem::RegisterAudioAnalyzer(UAudioAnalyzer * InAnalyzer)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177604)

<a id="sym-1177552"></a>

## UAudioAnalyzerSubsystem::UnregisterAudioAnalyzer

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 33 · prototype

```
void UAudioAnalyzerSubsystem::UnregisterAudioAnalyzer(UAudioAnalyzer * InAnalyzer)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177605)

<a id="sym-1177553"></a>

## UAudioAnalyzerSubsystem::Get

Source/Runtime/AudioAnalyzer/Classes/AudioAnalyzerSubsystem.h, строка 35 · prototype

```
UAudioAnalyzerSubsystem * UAudioAnalyzerSubsystem::Get()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177600)

<a id="sym-1177554"></a>

## FAudioAnalyzeTask::FAudioAnalyzeTask

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 18 · function

```
FAudioAnalyzeTask::FAudioAnalyzeTask(TUniquePtr<Audio::FAnalyzerFacade> & InAnalyzerFacade,int32 InSampleRate,int32 InNumChannels)
```

AST · строки 18–23

```
19 Инициализирует — : AnalyzerFacade(InAnalyzerFacade.Release()) , SampleRate(InSampleRate) , NumChannels(InNumChannels)
22 Пустое тело функции.
```

<a id="sym-1177555"></a>

## FAudioAnalyzeTask::SetAudioBuffer

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 25 · function

```
void FAudioAnalyzeTask::SetAudioBuffer(TArray<float> && InAudioData)
```

AST · строки 25–28

```
27 Записывает в AudioData значение MoveTemp(InAudioData)
```

<a id="sym-1177556"></a>

## FAudioAnalyzeTask::SetAnalyzerControls

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 30 · function

```
void FAudioAnalyzeTask::SetAnalyzerControls(TSharedPtr<Audio::IAnalyzerControls> InControls)
```

Выполняет присваивание AnalyzerControls из InControls. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в AnalyzerControls значение InControls
```

<a id="sym-1177557"></a>

## FAudioAnalyzeTask::DoWork

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 35 · function

```
void FAudioAnalyzeTask::DoWork()
```

AST · строки 35–39

```
37 Вызывает check(AnalyzerFacade)
38 Записывает в Results значение AnalyzerFacade->AnalyzeAudioBuffer(AudioData, NumChannels, SampleRate, AnalyzerControls)
```

<a id="sym-1177558"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 41 · function

```
void UAudioAnalyzer::StartAnalyzing(UWorld * InWorld,UAudioBus * AudioBusToAnalyze)
```

AST · строки 41–55

```
43 Если (!InWorld)
45   Завершает вызов без значения
48 Объявляет — const FAudioDeviceHandle AudioDevice = InWorld->GetAudioDevice();
49 Если (!AudioDevice.IsValid())
51   Завершает вызов без значения
54 Вызывает StartAnalyzing(AudioDevice.GetDeviceID(), AudioBusToAnalyze)
```

<a id="sym-1177559"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 57 · function

```
void UAudioAnalyzer::StartAnalyzing(const Audio::FDeviceId InAudioDeviceId,UAudioBus * AudioBusToAnalyze)
```

AST · строки 57–126

```
59 Если (!AudioBusToAnalyze)
61   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Unable to analyze audio without an audio bus to analyze.")
62   Завершает вызов без значения
65 Объявляет — const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
66 Если (!AudioDeviceManager)
68   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Unable to analyze audio with a null audio device manager.")
69   Завершает вызов без значения
72 Объявляет — const Audio::FMixerDevice* MixerDevice = static_cast<const Audio::FMixerDevice*>(AudioDeviceManager->GetAudioDeviceRaw(InAudioDeviceId));
74 Если (!MixerDevice)
76   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Audio analyzer only works with the audio mixer.")
77   Завершает вызов без значения
81 Если (!AudioAnalyzerSubsystem)
83   Записывает в AudioAnalyzerSubsystem значение UAudioAnalyzerSubsystem::Get()
87 Записывает в AudioBus значение AudioBusToAnalyze
89 Записывает в NumBusChannels значение AudioBus->GetNumChannels()
90 Вызывает check(NumBusChannels > 0)
92 Записывает в AudioMixerSampleRate значение (int32)MixerDevice->GetSampleRate()
95 Если (!AnalyzerFactory)
97   Записывает в AnalyzerFactory значение Audio::GetAnalyzerFactory(GetAnalyzerFactoryName())
99 Вызывает checkf(AnalyzerFactory != nullptr, TEXT("Need to register the factory as a modular feature for the analyzer '%s'."), *GetAnalyzerFactoryName().ToString())
102 Объявляет — uint32 AudioBusId = AudioBus->GetUniqueID();
103 Объявляет — int32 NumChannels = (int32)AudioBus->AudioBusChannels + 1;
105 Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
106 Вызывает check(AudioBusSubsystem)
107 Объявляет — Audio::FAudioBusKey AudioBusKey = Audio::FAudioBusKey(AudioBusId);
109 Объявляет — const FString AudioAnalyzerBusName = FString::Format(TEXT("_Analyzer_{0}_AudioBusId_{1}"), { *GetName(), AudioBusId });
110 Вызывает AudioBusSubsystem->StartAudioBus(AudioBusKey, AudioAnalyzerBusName, NumChannels, false)
113 Записывает в NumFramesPerBufferToAnalyze значение MixerDevice->GetNumOutputFrames()
114 Записывает в PatchOutputStrongPtr значение AudioBusSubsystem->AddPatchOutputForAudioBus(AudioBusKey, NumFramesPerBufferToAnalyze, NumChannels)
119 Если (AudioAnalyzerSubsystem)
121   Вызывает AudioAnalyzerSubsystem->RegisterAudioAnalyzer(this)
125 Записывает в AnalyzerFacade значение MakeUnique<Audio::FAnalyzerFacade>(GetSettings(AudioMixerSampleRate, NumBusChannels), AnalyzerFactory)
```

<a id="sym-1177560"></a>

## UAudioAnalyzer::StartAnalyzing

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 129 · function

```
void UAudioAnalyzer::StartAnalyzing(const UObject * WorldContextObject,UAudioBus * AudioBusToAnalyze)
```

AST · строки 129–151

```
131 Если (!AudioBusToAnalyze)
133   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Unable to analyze audio without an audio bus to analyze.")
134   Завершает вызов без значения
138 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
139 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->GetNetMode() == NM_DedicatedServer)
141   Завершает вызов без значения
144 Объявляет — const FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice();
145 Если (!AudioDevice.IsValid())
147   Завершает вызов без значения
150 Вызывает StartAnalyzing(AudioDevice.GetDeviceID(), AudioBusToAnalyze)
```

<a id="sym-1177561"></a>

## UAudioAnalyzer::StopAnalyzing

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 153 · function

```
void UAudioAnalyzer::StopAnalyzing(const UObject * WorldContextObject)
```

AST · строки 153–163

```
155 Если (AudioAnalyzerSubsystem)
158   Вызывает AudioAnalyzerSubsystem->UnregisterAudioAnalyzer(this)
161   Записывает в PatchOutputStrongPtr значение nullptr
```

<a id="sym-1177562"></a>

## UAudioAnalyzer::IsReadyForAnalysis

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 165 · function

```
bool UAudioAnalyzer::IsReadyForAnalysis() const
```

AST · строки 165–185

```
167 Вызывает check(AudioBus != nullptr)
170 Если (AnalysisTask.IsValid() && !AnalysisTask->IsWorkDone())
172   Возвращает false
176 Если (PatchOutputStrongPtr.IsValid())
178   Объявляет — int32 NumSamplesAvailable = PatchOutputStrongPtr->GetNumSamplesAvailable();
179   Объявляет — int32 NumAudioBusChannels = AudioBus->GetNumChannels();
180   Вызывает check(NumAudioBusChannels > 0)
181   Объявляет — int32 NumFramesAvailable = NumSamplesAvailable / NumAudioBusChannels;
182   Возвращает NumFramesAvailable >= NumFramesPerBufferToAnalyze
184 Возвращает false
```

<a id="sym-1177563"></a>

## UAudioAnalyzer::DoAnalysis

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 187 · function

```
bool UAudioAnalyzer::DoAnalysis()
```

AST · строки 187–234

```
189 Объявляет — bool bHasResults = false;
192 Если (AnalysisTask.IsValid())
194   Вызывает check(AnalysisTask->IsWorkDone())
197   Вызывает AnalysisTask->EnsureCompletion()
200   Объявляет — FAudioAnalyzeTask& Task = AnalysisTask->GetTask();
201   Записывает в ResultsInternal значение Task.GetResults()
204   Записывает в AnalysisBuffer значение Task.GetAudioBuffer()
206   Записывает в bHasResults значение true
208 Иначе
211   Записывает в AnalysisTask значение TSharedPtr<FAsyncTask<FAudioAnalyzeTask>>(new FAsyncTask<FAudioAnalyzeTask>(AnalyzerFacade, AudioMixerSampleRate, NumBusChannels))
215 Вызывает check(AnalysisTask.IsValid() && AnalysisTask->IsDone())
218 Объявляет — int32 NumSamplesAvailable = PatchOutputStrongPtr->GetNumSamplesAvailable();
220 Вызывает AnalysisBuffer.Reset()
221 Вызывает AnalysisBuffer.AddUninitialized(NumSamplesAvailable)
222 Вызывает PatchOutputStrongPtr->PopAudio(AnalysisBuffer.GetData(), NumSamplesAvailable, false)
224 Вызывает check(AudioMixerSampleRate != 0)
225 Вызывает check(NumBusChannels != 0)
227 Объявляет — FAudioAnalyzeTask& Task = AnalysisTask->GetTask();
228 Вызывает Task.SetAnalyzerControls(GetAnalyzerControls())
229 Вызывает Task.SetAudioBuffer(MoveTemp(AnalysisBuffer))
231 Вызывает AnalysisTask->StartBackgroundTask()
233 Возвращает bHasResults
```

<a id="sym-1177564"></a>

## UAudioAnalyzer::BeginDestroy

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 236 · function

```
void UAudioAnalyzer::BeginDestroy()
```

AST · строки 236–250

```
238 Вызывает Super::BeginDestroy()
240 Если (AnalysisTask.IsValid())
242   Вызывает AnalysisTask->EnsureCompletion()
246 Если (AudioAnalyzerSubsystem)
248   Вызывает AudioAnalyzerSubsystem->UnregisterAudioAnalyzer(this)
```

<a id="sym-1177565"></a>

## UAudioAnalyzer::GetSettingsFromProperty

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 252 · function

```
UAudioAnalyzerSettings * UAudioAnalyzer::GetSettingsFromProperty(FProperty * Property)
```

AST · строки 252–276

```
254 Если (nullptr == Property)
256   Возвращает nullptr
259 Если (Property->IsA(FObjectPropertyBase::StaticClass()))
261   Объявляет — FObjectPropertyBase* ObjectPropertyBase = CastFieldChecked<FObjectPropertyBase>(Property);
263   Если (nullptr == ObjectPropertyBase)
265     Возвращает nullptr
268   Если (ObjectPropertyBase->PropertyClass->IsChildOf(UAudioAnalyzerSettings::StaticClass()))
270     Объявляет — UObject* PropertyObject = ObjectPropertyBase->GetObjectPropertyValue_InContainer(this);
271     Возвращает Cast<UAudioAnalyzerSettings>(PropertyObject)
275 Возвращает nullptr
```

<a id="sym-1177566"></a>

## UAudioAnalyzer::GetSettings

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 278 · function

```
TUniquePtr<Audio::IAnalyzerSettings> UAudioAnalyzer::GetSettings(const int32 InSampleRate,const int32 InNumChannels) const
```

AST · строки 278–281

```
280 Возвращает MakeUnique<Audio::IAnalyzerSettings>()
```

<a id="sym-1177567"></a>

## UAudioAnalyzer::GetAnalyzerControls

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzer.cpp, строка 283 · function

```
TSharedPtr<Audio::IAnalyzerControls> UAudioAnalyzer::GetAnalyzerControls() const
```

AST · строки 283–286

```
285 Возвращает AnalyzerControls
```

<a id="sym-1177568"></a>

## Audio::GetAnalyzerFactory

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerFacade.cpp, строка 11 · function

```
IAnalyzerFactory * Audio::GetAnalyzerFactory(FName InFactoryName)
```

AST с фрагментами · строки 11–38

```
13 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE // Get all analyzer nrt factories implementations. IModularFeatures::Get().LockModularFeatureList();
17 Объявляет — TArray<IAnalyzerFactory*> RegisteredFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAnalyzerFactory>(IAnalyzerFactory::GetModularFeatureName());
18 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
21 Объявляет — TArray<IAnalyzerFactory*> MatchingFactories = RegisteredFactories.FilterByPredicate([InFactoryName](IAnalyzerFactory* Factory) { check(nullptr != Factory); return Factory->GetName() == InFactoryName; });
23 Если (0 == MatchingFactories.Num())
26   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to find factory of type '%ls' with name '%ls'", *IAnalyzerFactory::GetModularFeatureName().ToString(), *InFactoryName.ToString())
28   Возвращает nullptr
31 Если (MatchingFactories.Num() > 1)
34   Вызывает UE_LOGF(LogAudioAnalyzer, Warning, "Found multiple factories of type '%ls' with name '%ls'. Factory names should be unique.", *IAnalyzerFactory::GetModularFeatureName().ToString(), *InFactoryName.ToString())
37 Возвращает MatchingFactories[0]
```

<a id="sym-1177569"></a>

## Audio::GetAnalyzerFactory::__anon88a2b5460102

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerFacade.cpp, строка 21 · function

```
Audio::GetAnalyzerFactory::__anon88a2b5460102(IAnalyzerFactory* Factory)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [InFactoryName]
21 Вызывает check(nullptr != Factory)
21 Возвращает Factory->GetName() == InFactoryName
```

<a id="sym-1177570"></a>

## Audio::FAnalyzerFacade::FAnalyzerFacade

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerFacade.cpp, строка 40 · function

```
Audio::FAnalyzerFacade::FAnalyzerFacade(TUniquePtr<IAnalyzerSettings> InSettings,IAnalyzerFactory * InFactory)
```

AST · строки 40–44

```
41 Инициализирует — : Settings(MoveTemp(InSettings)) , Factory(InFactory)
43 Пустое тело функции.
```

<a id="sym-1177571"></a>

## Audio::FAnalyzerFacade::AnalyzeAudioBuffer

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerFacade.cpp, строка 46 · function

```
TUniquePtr<IAnalyzerResult> Audio::FAnalyzerFacade::AnalyzeAudioBuffer(const TArray<float> & InAudioBuffer,int32 InNumChannels,float InSampleRate,TSharedPtr<IAnalyzerControls> InControls)
```

AST · строки 46–87

```
48 Вызывает LLM_SCOPE_BYTAG(Audio_Analysis)
50 Если (nullptr == Factory)
52   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Cannot analyze audio due to null factory")
54   Возвращает TUniquePtr<IAnalyzerResult>()
58 Если (!Worker.IsValid())
60   Объявляет — FAnalyzerParameters AnalyzerParameters(InSampleRate, InNumChannels);
61   Записывает в Worker значение Factory->NewWorker(AnalyzerParameters, Settings.Get())
65 Если (!Worker.IsValid())
67   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to create IAnalyzerWorker with factory of type '%ls' with name '%ls'", *IAnalyzerFactory::GetModularFeatureName().ToString(), *Factory->GetName().ToString())
69   Возвращает TUniquePtr<IAnalyzerResult>()
72 Объявляет — TUniquePtr<IAnalyzerResult> Result = Factory->NewResult();
75 Если (!Result.IsValid())
77   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to create IAnalyzerResult with factory of type '%ls' with name '%ls'", *Audio::IAnalyzerFactory::GetModularFeatureName().ToString(), *Factory->GetName().ToString())
79   Возвращает TUniquePtr<IAnalyzerResult>()
83 Вызывает Worker->SetControls(InControls)
84 Вызывает Worker->Analyze(MakeArrayView(InAudioBuffer), Result.Get())
86 Возвращает Result
```

<a id="sym-1177572"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioAnalyzer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1177573"></a>

## FAudioAnalyzerModule::StartupModule

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerModule.cpp, строка 14 · function

```
void FAudioAnalyzerModule::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1177574"></a>

## FAudioAnalyzerModule::ShutdownModule

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerModule.cpp, строка 18 · function

```
void FAudioAnalyzerModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1177575"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FAudioAnalyzerModule,AudioAnalyzer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1177576"></a>

## __anond288eb460111::FAudioAnalyzeNRTTask::FAudioAnalyzeNRTTask

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 19 · function

```
__anond288eb460111::FAudioAnalyzeNRTTask::FAudioAnalyzeNRTTask(TWeakObjectPtr<UAudioAnalyzerNRT> InAnalyzerUObject,const UAudioAnalyzerNRT::FResultId InResultId,TUniquePtr<Audio::FAnalyzerNRTFacade> && InAnalyzerFacade,TArray<uint8> && InRawWaveData,int32 InNumChannels,float InSampleRate)
```

AST · строки 19–32

```
26 Инициализирует — : AnalyzerUObject(InAnalyzerUObject) , ResultId(InResultId) , AnalyzerFacade(MoveTemp(InAnalyzerFacade)) , RawWaveData(MoveTemp(InRawWaveData)) , NumChannels(InNumChannels) , SampleRate(InSampleRate)
32 Пустое тело функции.
```

<a id="sym-1177577"></a>

## __anond288eb460111::FAudioAnalyzeNRTTask::DoWork

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 34 · function

```
void __anond288eb460111::FAudioAnalyzeNRTTask::DoWork()
```

AST · строки 34–46

```
36 Объявляет — TUniquePtr<Audio::IAnalyzerNRTResult> Result = AnalyzerFacade->AnalyzePCM16Audio(RawWaveData, NumChannels, SampleRate);
38 Объявляет — UAudioAnalyzerNRT::FResultSharedPtr ResultPtr(Result.Release());
40 Вызывает AsyncTask(ENamedThreads::GameThread, [Analyzer = AnalyzerUObject, ThisResultId = ResultId, ResultPtr]() { if (Analyzer.IsValid()) { Analyzer->SetResultIfLatest(ResultPtr, ThisResultId); } })
```

<a id="sym-1177578"></a>

## __anond288eb460111::FAudioAnalyzeNRTTask::DoWork::__anond288eb460202

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 40 · function

```
__anond288eb460111::FAudioAnalyzeNRTTask::DoWork::__anond288eb460202()
```

Лямбда AST · строки 40–45

```
40 Захват лямбды — [Analyzer = AnalyzerUObject, ThisResultId = ResultId, ResultPtr]
41 Если (Analyzer.IsValid())
43   Вызывает Analyzer->SetResultIfLatest(ResultPtr, ThisResultId)
```

<a id="sym-1177579"></a>

## __anond288eb460111::FAudioAnalyzeNRTTask::GetStatId

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 48 · function

```
TStatId __anond288eb460111::FAudioAnalyzeNRTTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами AudioAnalyzeNRTTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(AudioAnalyzeNRTTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1177580"></a>

## UAudioAnalyzerNRTSettings::PostEditChangeProperty

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 64 · function

```
void UAudioAnalyzerNRTSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 64–72

```
66 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
68 Если (ShouldEventTriggerAnalysis(PropertyChangedEvent))
70   Вызывает AnalyzeAudioDelegate.Broadcast()
```

<a id="sym-1177581"></a>

## UAudioAnalyzerNRTSettings::ShouldEventTriggerAnalysis

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 74 · function

```
bool UAudioAnalyzerNRTSettings::ShouldEventTriggerAnalysis(struct FPropertyChangedEvent & PropertyChangeEvent)
```

Результат определяет оператор != для левого операнда PropertyChangeEvent.ChangeType и правого операнда EPropertyChangeType::Interactive.

AST · строки 74–78

```
77 Возвращает PropertyChangeEvent.ChangeType != EPropertyChangeType::Interactive
```

<a id="sym-1177582"></a>

## UAudioAnalyzerNRT::SetSound

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 84 · function

```
void UAudioAnalyzerNRT::SetSound(USoundWave * InSound)
```

Выполняет присваивание Sound из InSound. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в Sound значение InSound
```

<a id="sym-1177583"></a>

## UAudioAnalyzerNRT::PreEditChange

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 89 · function

```
void UAudioAnalyzerNRT::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 89–101

```
93 Вызывает Super::PreEditChange(PropertyAboutToChange)
95 Объявляет — UAudioAnalyzerNRTSettings* Settings = GetSettingsFromProperty(PropertyAboutToChange);
97 Если (Settings)
99   Вызывает RemoveSettingsDelegate(Settings)
```

<a id="sym-1177584"></a>

## UAudioAnalyzerNRT::PostEditChangeProperty

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 103 · function

```
void UAudioAnalyzerNRT::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 103–120

```
105 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
108 Объявляет — UAudioAnalyzerNRTSettings* Settings = GetSettingsFromProperty(PropertyChangedEvent.Property);
110 Если (Settings)
113   Вызывает SetSettingsDelegate(Settings)
116 Если (ShouldEventTriggerAnalysis(PropertyChangedEvent))
118   Вызывает AnalyzeAudio()
```

<a id="sym-1177585"></a>

## UAudioAnalyzerNRT::ShouldEventTriggerAnalysis

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 122 · function

```
bool UAudioAnalyzerNRT::ShouldEventTriggerAnalysis(struct FPropertyChangedEvent & PropertyChangeEvent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–126

```
125 Возвращает true
```

<a id="sym-1177586"></a>

## UAudioAnalyzerNRT::AnalyzeAudio

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 128 · function

```
void UAudioAnalyzerNRT::AnalyzeAudio()
```

AST · строки 128–187

```
130 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE check(IsInGameThread());
135 Объявляет — FResultId ThisResultId = ++CurrentResultId;
137 Если (nullptr != Sound)
139   Если (Sound->bProcedural)
141     Вызывает UE_LOGF(LogAudioAnalyzer, Warning, "Soundwave '%ls' is procedural. NRT audio analysis is not currently supported for this.", *Sound->GetFullName())
142     Вызывает SetResult(nullptr)
143     Завершает вызов без значения
147   Если (Sound->ChannelSizes.Num() > 0)
149     Вызывает UE_LOGF(LogAudioAnalyzer, Warning, "Soundwave '%ls' has multi-channel audio (channels greater than 2). Audio analysis is not currently supported for this yet.", *Sound->GetFullName())
150     Вызывает SetResult(nullptr)
151     Завершает вызов без значения
155   Объявляет — TArray<uint8> RawWaveData;
156   Объявляет — uint32 SampleRate = 0;
157   Объявляет — uint16 NumChannels = 0;
159   Если (!Sound->GetImportedSoundWaveData(RawWaveData, SampleRate, NumChannels))
161     Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Could not analyze audio due to failed import of sound wave data from Soundwave '%ls'.", *Sound->GetFullName())
162     Вызывает SetResult(nullptr)
163     Завершает вызов без значения
166   Если (SampleRate == 0 || NumChannels == 0)
168     Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to parse the raw imported data for '%ls' for analysis.", *Sound->GetFullName())
169     Вызывает SetResult(nullptr)
170     Завершает вызов без значения
174   Объявляет — TUniquePtr<Audio::FAnalyzerNRTFacade> BatchAnalyzer = MakeUnique<Audio::FAnalyzerNRTFacade>(GetSettings(SampleRate, NumChannels), GetAnalyzerNRTFactoryName());
177   Объявляет — TWeakObjectPtr<UAudioAnalyzerNRT> AnalyzerPtr(this);
180   Вызывает (new FAutoDeleteAsyncTask<FAudioAnalyzeNRTTask>(AnalyzerPtr, ThisResultId, MoveTemp(BatchAnalyzer), MoveTemp(RawWaveData), NumChannels, SampleRate))->StartBackgroundTask()
182 Иначе
185   Вызывает SetResult(nullptr)
```

<a id="sym-1177587"></a>

## UAudioAnalyzerNRT::GetSettingsFromProperty

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 190 · function

```
UAudioAnalyzerNRTSettings * UAudioAnalyzerNRT::GetSettingsFromProperty(FProperty * Property)
```

AST · строки 190–214

```
192 Если (nullptr == Property)
194   Возвращает nullptr
197 Если (Property->IsA(FObjectPropertyBase::StaticClass()))
199   Объявляет — FObjectPropertyBase* ObjectPropertyBase = CastFieldChecked<FObjectPropertyBase>(Property);
201   Если (nullptr == ObjectPropertyBase)
203     Возвращает nullptr
206   Если (ObjectPropertyBase->PropertyClass->IsChildOf(UAudioAnalyzerNRTSettings::StaticClass()))
208     Объявляет — UObject* PropertyObject = ObjectPropertyBase->GetObjectPropertyValue_InContainer(this);
209     Возвращает Cast<UAudioAnalyzerNRTSettings>(PropertyObject)
213 Возвращает nullptr
```

<a id="sym-1177588"></a>

## UAudioAnalyzerNRT::SetResult

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 216 · function

```
void UAudioAnalyzerNRT::SetResult(FResultSharedPtr NewResult)
```

AST · строки 216–237

```
218 Вызывает check(IsInGameThread())
221 Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
222 Записывает в Result значение NewResult
223 Если (Result.IsValid())
225   Записывает в DurationInSeconds значение Result->GetDurationInSeconds()
227 Иначе
229   Записывает в DurationInSeconds значение 0.f
231 Вызывает Modify()
232 Ветка препроцессора — #if WITH_EDITORONLY_DATA
233   Вызывает OnAnalysisComplete.Broadcast()
```

<a id="sym-1177589"></a>

## UAudioAnalyzerNRT::SetResultIfLatest

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 239 · function

```
void UAudioAnalyzerNRT::SetResultIfLatest(FResultSharedPtr NewResult,FResultId InResultId)
```

AST · строки 239–261

```
242 Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
243 Объявляет — const FResultId ResultId = CurrentResultId.Load();
245 Если (ResultId == InResultId)
247   Записывает в Result значение NewResult
248   Если (Result.IsValid())
250     Записывает в DurationInSeconds значение Result->GetDurationInSeconds()
252   Иначе
254     Записывает в DurationInSeconds значение 0.f
256   Вызывает Modify()
257   Ветка препроцессора — #if WITH_EDITORONLY_DATA
258     Вызывает OnAnalysisComplete.Broadcast()
```

<a id="sym-1177590"></a>

## UAudioAnalyzerNRT::Serialize

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 266 · function

```
void UAudioAnalyzerNRT::Serialize(FArchive & Ar)
```

AST · строки 266–295

```
269 Вызывает Super::Serialize(Ar)
273 Если (!Result.IsValid())
275   Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
277     Объявляет — Audio::IAnalyzerNRTFactory* Factory = Audio::GetAnalyzerNRTFactory(GetAnalyzerNRTFactoryName());
279     Если (nullptr != Factory)
283       Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
284       Записывает в Result значение Factory->NewResultShared<ESPMode::ThreadSafe>()
290 Если (Result.IsValid())
292   Объявляет — FScopeLock ResultLock(&ResultCriticalSection);
293   Вызывает Result->Serialize(Ar)
```

<a id="sym-1177591"></a>

## UAudioAnalyzerNRT::GetSettings

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 297 · function

```
TUniquePtr<Audio::IAnalyzerNRTSettings> UAudioAnalyzerNRT::GetSettings(const float InSampleRate,const int32 InNumChannels) const
```

AST с фрагментами · строки 297–302

```
299 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE return MakeUnique<Audio::IAnalyzerNRTSettings>();
```

<a id="sym-1177592"></a>

## UAudioAnalyzerNRT::SetSettingsDelegate

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 305 · function

```
void UAudioAnalyzerNRT::SetSettingsDelegate(UAudioAnalyzerNRTSettings * InSettings)
```

AST · строки 305–322

```
307 Если (InSettings)
309   Если (AnalyzeAudioDelegateHandles.Contains(InSettings))
312     Завершает вызов без значения
315   Объявляет — FDelegateHandle DelegateHandle = InSettings->AnalyzeAudioDelegate.AddUObject(this, &UAudioAnalyzerNRT::AnalyzeAudio);
317   Если (DelegateHandle.IsValid())
319     Вызывает AnalyzeAudioDelegateHandles.Add(InSettings, DelegateHandle)
```

<a id="sym-1177593"></a>

## UAudioAnalyzerNRT::RemoveSettingsDelegate

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRT.cpp, строка 324 · function

```
void UAudioAnalyzerNRT::RemoveSettingsDelegate(UAudioAnalyzerNRTSettings * InSettings)
```

AST · строки 324–340

```
326 Если (InSettings)
328   Если (AnalyzeAudioDelegateHandles.Contains(InSettings))
330     Объявляет — FDelegateHandle DelegateHandle = AnalyzeAudioDelegateHandles[InSettings];
332     Если (DelegateHandle.IsValid())
334       Вызывает InSettings->AnalyzeAudioDelegate.Remove(DelegateHandle)
337     Вызывает AnalyzeAudioDelegateHandles.Remove(InSettings)
```

<a id="sym-1177594"></a>

## Audio::GetAnalyzerNRTFactory

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRTFacade.cpp, строка 12 · function

```
IAnalyzerNRTFactory * Audio::GetAnalyzerNRTFactory(FName InFactoryName)
```

AST · строки 12–37

```
15 Вызывает IModularFeatures::Get().LockModularFeatureList()
16 Объявляет — TArray<IAnalyzerNRTFactory*> RegisteredFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAnalyzerNRTFactory>(IAnalyzerNRTFactory::GetModularFeatureName());
17 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
20 Объявляет — TArray<IAnalyzerNRTFactory*> MatchingFactories = RegisteredFactories.FilterByPredicate([InFactoryName](IAnalyzerNRTFactory* Factory) { check(nullptr != Factory); return Factory->GetName() == InFactoryName; });
22 Если (0 == MatchingFactories.Num())
25   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to find factory of type '%ls' with name '%ls'", *IAnalyzerNRTFactory::GetModularFeatureName().ToString(), *InFactoryName.ToString())
27   Возвращает nullptr
30 Если (MatchingFactories.Num() > 1)
33   Вызывает UE_LOGF(LogAudioAnalyzer, Warning, "Found multiple factories of type '%ls' with name '%ls'. Factory names should be unique.", *IAnalyzerNRTFactory::GetModularFeatureName().ToString(), *InFactoryName.ToString())
36 Возвращает MatchingFactories[0]
```

<a id="sym-1177595"></a>

## Audio::GetAnalyzerNRTFactory::__anon413f995a0102

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRTFacade.cpp, строка 20 · function

```
Audio::GetAnalyzerNRTFactory::__anon413f995a0102(IAnalyzerNRTFactory* Factory)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [InFactoryName]
20 Вызывает check(nullptr != Factory)
20 Возвращает Factory->GetName() == InFactoryName
```

<a id="sym-1177596"></a>

## Audio::FAnalyzerNRTFacade::FAnalyzerNRTFacade

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRTFacade.cpp, строка 46 · function

```
Audio::FAnalyzerNRTFacade::FAnalyzerNRTFacade(TUniquePtr<IAnalyzerNRTSettings> InSettings,const FName & InFactoryName)
```

AST · строки 46–49

```
47 Инициализирует — : Settings(MoveTemp(InSettings)) , FactoryName(InFactoryName)
49 Пустое тело функции.
```

<a id="sym-1177597"></a>

## Audio::FAnalyzerNRTFacade::AnalyzePCM16Audio

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerNRTFacade.cpp, строка 54 · function

```
TUniquePtr<IAnalyzerNRTResult> Audio::FAnalyzerNRTFacade::AnalyzePCM16Audio(const TArray<uint8> & InRawWaveData,int32 InNumChannels,float InSampleRate)
```

AST с фрагментами · строки 54–98

```
56 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE // Get analyzer factory IAnalyzerNRTFactory* Factory = GetAnalyzerNRTFactory(FactoryName);
61 Если (nullptr == Factory)
63   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Cannot analyze audio due to null factory")
65   Возвращает TUniquePtr<IAnalyzerNRTResult>()
69 Объявляет — FAnalyzerNRTParameters AnalyzerNRTParameters(InSampleRate, InNumChannels);
71 Объявляет — TUniquePtr<IAnalyzerNRTResult> Result = Factory->NewResult();
72 Объявляет — TUniquePtr<IAnalyzerNRTWorker> Worker = Factory->NewWorker(AnalyzerNRTParameters, Settings.Get());
75 Если (!Worker.IsValid())
77   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to create IAnalyzerNRTWorker with factory of type '%ls' with name '%ls'", *IAnalyzerNRTFactory::GetModularFeatureName().ToString(), *Factory->GetName().ToString())
79   Возвращает TUniquePtr<IAnalyzerNRTResult>()
83 Если (!Result.IsValid())
85   Вызывает UE_LOGF(LogAudioAnalyzer, Error, "Failed to create IAnalyzerNRTResult with factory of type '%ls' with name '%ls'", *Audio::IAnalyzerNRTFactory::GetModularFeatureName().ToString(), *Factory->GetName().ToString())
87   Возвращает TUniquePtr<IAnalyzerNRTResult>()
91 Объявляет — TSampleBuffer<float> FloatSamples((const int16*)InRawWaveData.GetData(), InRawWaveData.Num() / 2, InNumChannels, InSampleRate);
94 Вызывает Worker->Analyze(FloatSamples.GetArrayView(), Result.Get())
95 Вызывает Worker->Finalize(Result.Get())
97 Возвращает Result
```

<a id="sym-1177598"></a>

## UAudioAnalyzerSubsystem::UAudioAnalyzerSubsystem

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 11 · function

```
UAudioAnalyzerSubsystem::UAudioAnalyzerSubsystem()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1177599"></a>

## UAudioAnalyzerSubsystem::~UAudioAnalyzerSubsystem

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 15 · function

```
UAudioAnalyzerSubsystem::~UAudioAnalyzerSubsystem()
```

AST · строки 15–23

```
17 Если (TickerHandle.IsValid())
19   Вызывает FTSTicker::RemoveTicker(TickerHandle)
20   Вызывает TickerHandle.Reset()
22 Вызывает AudioAnalyzers.Reset()
```

<a id="sym-1177600"></a>

## UAudioAnalyzerSubsystem::Get

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 25 · function

```
UAudioAnalyzerSubsystem * UAudioAnalyzerSubsystem::Get()
```

AST · строки 25–32

```
27 Если (GEngine)
29   Возвращает GEngine->GetEngineSubsystem<UAudioAnalyzerSubsystem>()
31 Возвращает nullptr
```

<a id="sym-1177601"></a>

## UAudioAnalyzerSubsystem::Tick

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 34 · function

```
bool UAudioAnalyzerSubsystem::Tick(float DeltaTime)
```

AST с фрагментами · строки 34–53

```
36 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE // Loop through all analyzers and if they're ready to analyze, do it for (UAudioAnalyzer* Analyzer : AudioAnalyzers)
41 Если (Analyzer)
43   Если (Analyzer->IsReadyForAnalysis())
45     Если (Analyzer->DoAnalysis())
47       Вызывает Analyzer->BroadcastResults()
52 Возвращает true
```

<a id="sym-1177602"></a>

## UAudioAnalyzerSubsystem::Initialize

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 55 · function

```
void UAudioAnalyzerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Super::Initialize(Collection)
```

<a id="sym-1177603"></a>

## UAudioAnalyzerSubsystem::Deinitialize

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 60 · function

```
void UAudioAnalyzerSubsystem::Deinitialize()
```

AST с фрагментами · строки 60–66

```
62 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE // Release our audio analyzers AudioAnalyzers.Reset();
```

<a id="sym-1177604"></a>

## UAudioAnalyzerSubsystem::RegisterAudioAnalyzer

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 68 · function

```
void UAudioAnalyzerSubsystem::RegisterAudioAnalyzer(UAudioAnalyzer * InAnalyzer)
```

AST с фрагментами · строки 68–77

```
70 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE if (!TickerHandle.IsValid())
74 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UAudioAnalyzerSubsystem::Tick), 0.0f)
76 Вызывает AudioAnalyzers.AddUnique(InAnalyzer)
```

<a id="sym-1177605"></a>

## UAudioAnalyzerSubsystem::UnregisterAudioAnalyzer

Source/Runtime/AudioAnalyzer/Private/AudioAnalyzerSubsystem.cpp, строка 79 · function

```
void UAudioAnalyzerSubsystem::UnregisterAudioAnalyzer(UAudioAnalyzer * InAnalyzer)
```

AST с фрагментами · строки 79–89

```
81 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE AudioAnalyzers.Remove(InAnalyzer);
84 Если (AudioAnalyzers.IsEmpty() && TickerHandle.IsValid())
86   Вызывает FTSTicker::RemoveTicker(TickerHandle)
87   Вызывает TickerHandle.Reset()
```

<a id="sym-1177606"></a>

## Audio::GetAnalyzerFactory

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerFacade.h, строка 15 · prototype

```
IAnalyzerFactory * Audio::GetAnalyzerFactory(FName InFactoryName)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177568)

<a id="sym-1177607"></a>

## Audio::FAnalyzerFacade::FAnalyzerFacade

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerFacade.h, строка 27 · prototype

```
Audio::FAnalyzerFacade::FAnalyzerFacade(TUniquePtr<IAnalyzerSettings> InSettings,IAnalyzerFactory * InFactory)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177570)

Комментарий исходника

```
Create an FAnalyzerBatch with the analyzer settings and factory name.
```

<a id="sym-1177608"></a>

## Audio::FAnalyzerFacade::AnalyzeAudioBuffer

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerFacade.h, строка 32 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FAnalyzerFacade::AnalyzeAudioBuffer(const TArray<float> & InAudioBuffer,int32 InNumChannels,float InSampleRate,TSharedPtr<IAnalyzerControls> InControls)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177571)

Комментарий исходника

```
Analyze the audio buffer.
```

<a id="sym-1177609"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioAnalyzer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1177610"></a>

## FAudioAnalyzerModule::StartupModule

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerModule.h, строка 20 · prototype

```
void FAudioAnalyzerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177573)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1177611"></a>

## FAudioAnalyzerModule::ShutdownModule

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerModule.h, строка 21 · prototype

```
void FAudioAnalyzerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177574)

<a id="sym-1177612"></a>

## Audio::GetAnalyzerNRTFactory

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerNRTFacade.h, строка 15 · prototype

```
IAnalyzerNRTFactory * Audio::GetAnalyzerNRTFactory(FName InFactoryName)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177594)

<a id="sym-1177613"></a>

## Audio::FAnalyzerNRTFacade::FAnalyzerNRTFacade

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerNRTFacade.h, строка 28 · prototype

```
Audio::FAnalyzerNRTFacade::FAnalyzerNRTFacade(TUniquePtr<IAnalyzerNRTSettings> InSettings,const FName & InFactoryName)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177596)

Комментарий исходника

```
Create an FAnalyzerNRTFacade with the analyzer settings and factory name.
```

<a id="sym-1177614"></a>

## Audio::FAnalyzerNRTFacade::AnalyzePCM16Audio

Source/Runtime/AudioAnalyzer/Public/AudioAnalyzerNRTFacade.h, строка 33 · prototype

```
TUniquePtr<IAnalyzerNRTResult> Audio::FAnalyzerNRTFacade::AnalyzePCM16Audio(const TArray<uint8> & InRawWaveData,int32 InNumChannels,float InSampleRate)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177597)

Комментарий исходника

```
Analyze an entire PCM16 encoded audio object.  Audio for the entire sound should be contained within InRawWaveData.
```

<a id="sym-1177615"></a>

## Audio::FAnalyzerParameters::FAnalyzerParameters

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 21 · function

```
Audio::FAnalyzerParameters::FAnalyzerParameters(int32 InSampleRate=0,int32 InNumChannels=0)
```

AST · строки 21–24

```
22 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels)
24 Пустое тело функции.
```

<a id="sym-1177616"></a>

## Audio::IAnalyzerSettings::~IAnalyzerSettings

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 35 · prototype

```
Audio::IAnalyzerSettings::~IAnalyzerSettings()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177617"></a>

## Audio::IAnalyzerResult::~IAnalyzerResult

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 46 · prototype

```
Audio::IAnalyzerResult::~IAnalyzerResult()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177618"></a>

## Audio::IAnalyzerControls::~IAnalyzerControls

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 57 · prototype

```
Audio::IAnalyzerControls::~IAnalyzerControls()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177619"></a>

## Audio::IAnalyzerWorker::~IAnalyzerWorker

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 64 · prototype

```
Audio::IAnalyzerWorker::~IAnalyzerWorker()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177620"></a>

## Audio::IAnalyzerWorker::Analyze

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 66 · prototype

```
void Audio::IAnalyzerWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177621"></a>

## Audio::IAnalyzerWorker::SetControls

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 68 · function

```
void Audio::IAnalyzerWorker::SetControls(TSharedPtr<IAnalyzerControls> InAnalyzerControls)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1177622"></a>

## Audio::IAnalyzerWorker::ClearControls

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 69 · function

```
void Audio::IAnalyzerWorker::ClearControls()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1177623"></a>

## Audio::IAnalyzerFactory::~IAnalyzerFactory

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 76 · prototype

```
Audio::IAnalyzerFactory::~IAnalyzerFactory()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177624"></a>

## Audio::IAnalyzerFactory::GetModularFeatureName

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 80 · function

```
FName Audio::IAnalyzerFactory::GetModularFeatureName()
```

AST · строки 80–84

```
82 Объявляет — static FName AudioExtFeatureName = FName("AudioAnalyzerPlugin");
83 Возвращает AudioExtFeatureName
```

<a id="sym-1177625"></a>

## Audio::IAnalyzerFactory::GetName

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 87 · prototype

```
FName Audio::IAnalyzerFactory::GetName() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177626"></a>

## Audio::IAnalyzerFactory::GetTitle

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 90 · prototype

```
FString Audio::IAnalyzerFactory::GetTitle() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177627"></a>

## Audio::IAnalyzerFactory::NewResult

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 93 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::IAnalyzerFactory::NewResult() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177628"></a>

## Audio::IAnalyzerFactory::NewResultShared

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 97 · function

```
TSharedPtr<IAnalyzerResult,Mode> Audio::IAnalyzerFactory::NewResultShared() const
```

AST · строки 97–102

```
99 Объявляет — TUniquePtr<Audio::IAnalyzerResult> Result = NewResult();
101 Возвращает TSharedPtr<Audio::IAnalyzerResult, Mode>(Result.Release())
```

<a id="sym-1177629"></a>

## Audio::IAnalyzerFactory::NewWorker

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerInterface.h, строка 105 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::IAnalyzerFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177630"></a>

## Audio::FAnalyzerNRTParameters::FAnalyzerNRTParameters

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 26 · function

```
Audio::FAnalyzerNRTParameters::FAnalyzerNRTParameters(float InSampleRate=0.0f,int32 InNumChannels=0)
```

AST · строки 26–29

```
27 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels)
29 Пустое тело функции.
```

<a id="sym-1177631"></a>

## Audio::IAnalyzerNRTSettings::~IAnalyzerNRTSettings

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 40 · prototype

```
Audio::IAnalyzerNRTSettings::~IAnalyzerNRTSettings()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177632"></a>

## Audio::IAnalyzerNRTResult::~IAnalyzerNRTResult

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 51 · prototype

```
Audio::IAnalyzerNRTResult::~IAnalyzerNRTResult()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177633"></a>

## Audio::IAnalyzerNRTResult::Serialize

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 54 · prototype

```
void Audio::IAnalyzerNRTResult::Serialize(FArchive & Archive)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177634"></a>

## Audio::IAnalyzerNRTResult::CopyFrom

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 58 · function

```
void Audio::IAnalyzerNRTResult::CopyFrom(IAnalyzerNRTResult * SourceResult)
```

AST · строки 58–64

```
60 Объявляет — FBitWriter SerializedResult;
61 Вызывает SourceResult->Serialize(SerializedResult)
62 Объявляет — FBitReader DeserializedResult = FBitReader(SerializedResult.GetData(), SerializedResult.GetNumBytes() * 8);
63 Вызывает Serialize(DeserializedResult)
```

<a id="sym-1177635"></a>

## Audio::IAnalyzerNRTResult::GetDurationInSeconds

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 67 · prototype

```
float Audio::IAnalyzerNRTResult::GetDurationInSeconds() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177636"></a>

## Audio::IAnalyzerNRTWorker::~IAnalyzerNRTWorker

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 78 · prototype

```
Audio::IAnalyzerNRTWorker::~IAnalyzerNRTWorker()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177637"></a>

## Audio::IAnalyzerNRTWorker::Analyze

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 84 · prototype

```
void Audio::IAnalyzerNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177638"></a>

## Audio::IAnalyzerNRTWorker::Finalize

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 89 · prototype

```
void Audio::IAnalyzerNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177639"></a>

## Audio::IAnalyzerNRTFactory::~IAnalyzerNRTFactory

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 99 · prototype

```
Audio::IAnalyzerNRTFactory::~IAnalyzerNRTFactory()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177640"></a>

## Audio::IAnalyzerNRTFactory::GetModularFeatureName

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 103 · function

```
FName Audio::IAnalyzerNRTFactory::GetModularFeatureName()
```

AST · строки 103–107

```
105 Объявляет — static FName AudioExtFeatureName = FName("AudioAnalyzerNRTPlugin");
106 Возвращает AudioExtFeatureName
```

<a id="sym-1177641"></a>

## Audio::IAnalyzerNRTFactory::GetName

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 110 · prototype

```
FName Audio::IAnalyzerNRTFactory::GetName() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177642"></a>

## Audio::IAnalyzerNRTFactory::GetTitle

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 113 · prototype

```
FString Audio::IAnalyzerNRTFactory::GetTitle() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177643"></a>

## Audio::IAnalyzerNRTFactory::NewResult

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 116 · prototype

```
TUniquePtr<IAnalyzerNRTResult> Audio::IAnalyzerNRTFactory::NewResult() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177644"></a>

## Audio::IAnalyzerNRTFactory::NewResultShared

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 120 · function

```
TSharedPtr<IAnalyzerNRTResult,Mode> Audio::IAnalyzerNRTFactory::NewResultShared() const
```

AST · строки 120–125

```
122 Объявляет — TUniquePtr<Audio::IAnalyzerNRTResult> Result = NewResult();
124 Возвращает TSharedPtr<Audio::IAnalyzerNRTResult, Mode>(Result.Release())
```

<a id="sym-1177645"></a>

## Audio::IAnalyzerNRTFactory::NewWorker

Source/Runtime/AudioAnalyzer/Public/IAudioAnalyzerNRTInterface.h, строка 128 · prototype

```
TUniquePtr<IAnalyzerNRTWorker> Audio::IAnalyzerNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177646"></a>

## Audio::FAudioCapture::FAudioCapture

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 14 · function

```
Audio::FAudioCapture::FAudioCapture()
```

AST · строки 14–17

```
16 Записывает в Impl значение CreateImpl()
```

<a id="sym-1177647"></a>

## Audio::FAudioCapture::~FAudioCapture

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 19 · function

```
Audio::FAudioCapture::~FAudioCapture()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1177648"></a>

## Audio::FAudioCapture::RegisterUser

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 23 · function

```
bool Audio::FAudioCapture::RegisterUser(const TCHAR * UserId)
```

AST · строки 23–31

```
25 Если (Impl.IsValid())
27   Возвращает Impl->RegisterUser(UserId)
30 Возвращает false
```

<a id="sym-1177649"></a>

## Audio::FAudioCapture::UnregisterUser

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 33 · function

```
bool Audio::FAudioCapture::UnregisterUser(const TCHAR * UserId)
```

AST · строки 33–41

```
35 Если (Impl.IsValid())
37   Возвращает Impl->UnregisterUser(UserId)
40 Возвращает false
```

<a id="sym-1177650"></a>

## Audio::FAudioCapture::GetCaptureDevicesAvailable

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 43 · function

```
int32 Audio::FAudioCapture::GetCaptureDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

AST · строки 43–53

```
45 Если (Impl.IsValid())
47   Возвращает Impl->GetInputDevicesAvailable(OutDevices)
49 Иначе
51   Возвращает false
```

<a id="sym-1177651"></a>

## Audio::FAudioCapture::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 55 · function

```
bool Audio::FAudioCapture::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

AST · строки 55–63

```
57 Если (Impl.IsValid())
59   Возвращает Impl->GetCaptureDeviceInfo(OutInfo, DeviceIndex)
62 Возвращает false
```

<a id="sym-1177652"></a>

## Audio::FAudioCapture::OpenCaptureStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 66 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::FAudioCapture::OpenCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnCaptureFunction OnCapture,uint32 NumFramesDesired)
```

AST · строки 66–74

```
68 Если (Impl.IsValid())
70   Возвращает Impl->OpenCaptureStream(InParams, MoveTemp(OnCapture), NumFramesDesired)
73 Возвращает false
```

<a id="sym-1177653"></a>

## Audio::FAudioCapture::OpenAudioCaptureStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 77 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Audio::FAudioCapture::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction OnCapture,uint32 NumFramesDesired)
```

AST · строки 77–85

```
79 Если (Impl.IsValid())
81   Возвращает Impl->OpenAudioCaptureStream(InParams, MoveTemp(OnCapture), NumFramesDesired)
84 Возвращает false
```

<a id="sym-1177654"></a>

## Audio::FAudioCapture::CloseStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 87 · function

```
bool Audio::FAudioCapture::CloseStream()
```

AST · строки 87–94

```
89 Если (Impl.IsValid())
91   Возвращает Impl->CloseStream()
93 Возвращает false
```

<a id="sym-1177655"></a>

## Audio::FAudioCapture::StartStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 96 · function

```
bool Audio::FAudioCapture::StartStream()
```

AST · строки 96–103

```
98 Если (Impl.IsValid())
100   Возвращает Impl->StartStream()
102 Возвращает false
```

<a id="sym-1177656"></a>

## Audio::FAudioCapture::StopStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 105 · function

```
bool Audio::FAudioCapture::StopStream()
```

AST · строки 105–112

```
107 Если (Impl.IsValid())
109   Возвращает Impl->StopStream()
111 Возвращает false
```

<a id="sym-1177657"></a>

## Audio::FAudioCapture::AbortStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 114 · function

```
bool Audio::FAudioCapture::AbortStream()
```

AST · строки 114–121

```
116 Если (Impl.IsValid())
118   Возвращает Impl->AbortStream()
120 Возвращает false
```

<a id="sym-1177658"></a>

## Audio::FAudioCapture::GetStreamTime

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 123 · function

```
bool Audio::FAudioCapture::GetStreamTime(double & OutStreamTime) const
```

AST · строки 123–130

```
125 Если (Impl.IsValid())
127   Возвращает Impl->GetStreamTime(OutStreamTime)
129 Возвращает false
```

<a id="sym-1177659"></a>

## Audio::FAudioCapture::GetSampleRate

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 132 · function

```
int32 Audio::FAudioCapture::GetSampleRate() const
```

AST · строки 132–139

```
134 Если (Impl.IsValid())
136   Возвращает Impl->GetSampleRate()
138 Возвращает 0
```

<a id="sym-1177660"></a>

## Audio::FAudioCapture::IsStreamOpen

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 141 · function

```
bool Audio::FAudioCapture::IsStreamOpen() const
```

AST · строки 141–148

```
143 Если (Impl.IsValid())
145   Возвращает Impl->IsStreamOpen()
147 Возвращает false
```

<a id="sym-1177661"></a>

## Audio::FAudioCapture::IsCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 150 · function

```
bool Audio::FAudioCapture::IsCapturing() const
```

AST · строки 150–157

```
152 Если (Impl.IsValid())
154   Возвращает Impl->IsCapturing()
156 Возвращает false
```

<a id="sym-1177662"></a>

## Audio::FAudioCapture::GetIfHardwareFeatureIsSupported

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 159 · function

```
bool Audio::FAudioCapture::GetIfHardwareFeatureIsSupported(EHardwareInputFeature FeatureType)
```

AST · строки 159–166

```
161 Если (Impl.IsValid())
163   Возвращает Impl->GetIfHardwareFeatureIsSupported(FeatureType)
165 Возвращает false
```

<a id="sym-1177663"></a>

## Audio::FAudioCapture::SetHardwareFeatureEnabled

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 168 · function

```
void Audio::FAudioCapture::SetHardwareFeatureEnabled(EHardwareInputFeature FeatureType,bool bIsEnabled)
```

AST · строки 168–174

```
170 Если (Impl.IsValid())
172   Вызывает Impl->SetHardwareFeatureEnabled(FeatureType, bIsEnabled)
```

<a id="sym-1177664"></a>

## Audio::FAudioCaptureSynth::FAudioCaptureSynth

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 176 · function

```
Audio::FAudioCaptureSynth::FAudioCaptureSynth()
```

AST · строки 176–181

```
177 Инициализирует — : NumSamplesEnqueued(0) , bInitialized(false) , bIsCapturing(false)
180 Пустое тело функции.
```

<a id="sym-1177665"></a>

## Audio::FAudioCaptureSynth::~FAudioCaptureSynth

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 183 · function

```
Audio::FAudioCaptureSynth::~FAudioCaptureSynth()
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-1177666"></a>

## Audio::FAudioCaptureSynth::GetDefaultCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 187 · function

```
bool Audio::FAudioCaptureSynth::GetDefaultCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo)
```

Возвращает результат AudioCapture.GetCaptureDeviceInfo с аргументами OutInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает AudioCapture.GetCaptureDeviceInfo(OutInfo)
```

<a id="sym-1177667"></a>

## Audio::FAudioCaptureSynth::OpenDefaultStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 192 · function

```
bool Audio::FAudioCaptureSynth::OpenDefaultStream()
```

AST · строки 192–242

```
194 Объявляет — bool bSuccess = true;
195 Если (!AudioCapture.IsStreamOpen())
197   Объявляет — FOnAudioCaptureFunction OnCapture = [this](const void* AudioData, int32 NumFrames, int32 NumChannels, int32 SampleRate, double StreamTime, bool bOverFlow) { int32 NumSamples = NumChannels * NumFrames; FScopeLock Lock(&CaptureCriticalSection); if (bIsCapturing) { // Append the audio memory to the capture data buffer int32 Index = AudioCaptureData.AddUninitialized(NumSamples); float* AudioCaptureDataPtr = AudioCaptureData.GetData(); //Avoid reading outside of buffer boundaries if (!(AudioCaptureData.Num() + NumSamples > MaxBufferSize)) { FMemory::Memcpy(&AudioCaptureDataPtr[Index], AudioData, NumSamples * sizeof(float)); } else { UE_LOGF(LogAudioCaptureCore, Warning, "Attempt to write past end of buffer in OpenDefaultStream [%u]", AudioCaptureData.Num() + NumSamples); } } };
222   Вызывает AudioCaptureData.Reserve(2 * 2 * 48000)
224   Объявляет — FAudioCaptureDeviceParams Params = FAudioCaptureDeviceParams();
227   Если (AudioCapture.OpenAudioCaptureStream(Params, MoveTemp(OnCapture), 1024))
229     Если (!AudioCapture.StartStream())
231       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "FAudioCaptureSynth::OpenDefaultStream: Failed to start audio capture stream.")
232       Вызывает AudioCapture.CloseStream()
233       Записывает в bSuccess значение false
236   Иначе
238     Записывает в bSuccess значение false
241 Возвращает bSuccess
```

<a id="sym-1177668"></a>

## Audio::FAudioCaptureSynth::OpenDefaultStream::__anonda264e200102

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 198 · function

```
Audio::FAudioCaptureSynth::OpenDefaultStream::__anonda264e200102(const void* AudioData, int32 NumFrames, int32 NumChannels, int32 SampleRate, double StreamTime, bool bOverFlow)
```

Лямбда AST · строки 198–219

```
197 Захват лямбды — [this]
199 Объявляет — int32 NumSamples = NumChannels * NumFrames;
201 Объявляет — FScopeLock Lock(&CaptureCriticalSection);
203 Если (bIsCapturing)
206   Объявляет — int32 Index = AudioCaptureData.AddUninitialized(NumSamples);
207   Объявляет — float* AudioCaptureDataPtr = AudioCaptureData.GetData();
210   Если (!(AudioCaptureData.Num() + NumSamples > MaxBufferSize))
212     Вызывает FMemory::Memcpy(&AudioCaptureDataPtr[Index], AudioData, NumSamples * sizeof(float))
214   Иначе
216     Вызывает UE_LOGF(LogAudioCaptureCore, Warning, "Attempt to write past end of buffer in OpenDefaultStream [%u]", AudioCaptureData.Num() + NumSamples)
```

<a id="sym-1177669"></a>

## Audio::FAudioCaptureSynth::StartCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 244 · function

```
bool Audio::FAudioCaptureSynth::StartCapturing()
```

AST · строки 244–254

```
246 Объявляет — FScopeLock Lock(&CaptureCriticalSection);
248 Вызывает AudioCaptureData.Reset()
250 Вызывает check(AudioCapture.IsStreamOpen())
252 Записывает в bIsCapturing значение true
253 Возвращает true
```

<a id="sym-1177670"></a>

## Audio::FAudioCaptureSynth::StopCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 256 · function

```
void Audio::FAudioCaptureSynth::StopCapturing()
```

AST · строки 256–262

```
258 Вызывает check(AudioCapture.IsStreamOpen())
259 Вызывает check(AudioCapture.IsCapturing())
260 Объявляет — FScopeLock Lock(&CaptureCriticalSection);
261 Записывает в bIsCapturing значение false
```

<a id="sym-1177671"></a>

## Audio::FAudioCaptureSynth::AbortCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 264 · function

```
void Audio::FAudioCaptureSynth::AbortCapturing()
```

AST · строки 264–268

```
266 Вызывает AudioCapture.AbortStream()
267 Вызывает AudioCapture.CloseStream()
```

<a id="sym-1177672"></a>

## Audio::FAudioCaptureSynth::IsStreamOpen

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 270 · function

```
bool Audio::FAudioCaptureSynth::IsStreamOpen() const
```

Возвращает результат AudioCapture.IsStreamOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает AudioCapture.IsStreamOpen()
```

<a id="sym-1177673"></a>

## Audio::FAudioCaptureSynth::IsCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 275 · function

```
bool Audio::FAudioCaptureSynth::IsCapturing() const
```

AST · строки 275–278

```
277 Возвращает bIsCapturing
```

<a id="sym-1177674"></a>

## Audio::FAudioCaptureSynth::GetNumSamplesEnqueued

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 280 · function

```
int32 Audio::FAudioCaptureSynth::GetNumSamplesEnqueued()
```

AST · строки 280–284

```
282 Объявляет — FScopeLock Lock(&CaptureCriticalSection);
283 Возвращает AudioCaptureData.Num()
```

<a id="sym-1177675"></a>

## Audio::FAudioCaptureSynth::GetAudioData

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCore.cpp, строка 286 · function

```
bool Audio::FAudioCaptureSynth::GetAudioData(TArray<float> & OutAudioData)
```

AST · строки 286–313

```
288 Объявляет — FScopeLock Lock(&CaptureCriticalSection);
290 Объявляет — int32 CaptureDataSamples = AudioCaptureData.Num();
291 Если (CaptureDataSamples > 0)
294   Объявляет — int32 OutIndex = OutAudioData.AddUninitialized(CaptureDataSamples);
295   Объявляет — float* OutDataPtr = OutAudioData.GetData();
298   Если (!(OutIndex > MaxBufferSize))
300     Вызывает FMemory::Memcpy(&OutDataPtr[OutIndex], AudioCaptureData.GetData(), CaptureDataSamples * sizeof(float))
302   Иначе
304     Вызывает UE_LOGF(LogAudioCaptureCore, Warning, "Attempt to write past end of buffer in GetAudioData")
305     Возвращает false
309   Вызывает AudioCaptureData.Reset()
310   Возвращает true
312 Возвращает false
```

<a id="sym-1177676"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCoreModule.cpp, строка 8 · function

```
DEFINE_LOG_CATEGORY(LogAudioCaptureCore)
```

Границы Ctags · строки 8–14

```
12 Пустое тело функции.
```

<a id="sym-1177677"></a>

## FAudioCaptureCoreModule::ShutdownModule

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCoreModule.cpp, строка 16 · function

```
void FAudioCaptureCoreModule::ShutdownModule()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1177678"></a>

## IMPLEMENT_MODULE_AudioCaptureCore

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCoreModule.cpp, строка 23 · function

```
void IMPLEMENT_MODULE_AudioCaptureCore()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1177679"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioCaptureCore/Private/AudioCaptureCoreModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FAudioCaptureCoreModule,AudioCaptureCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1177680"></a>

## Audio::FNullAudioCaptureDevice::FNullAudioCaptureDevice

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 16 · function

```
Audio::FNullAudioCaptureDevice::FNullAudioCaptureDevice()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1177681"></a>

## Audio::FNullAudioCaptureDevice::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 19 · function

```
bool Audio::FNullAudioCaptureDevice::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1177682"></a>

## Audio::FNullAudioCaptureDevice::OpenAudioCaptureStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 20 · function

```
bool Audio::FNullAudioCaptureDevice::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction OnCapture,uint32 NumFramesDesired)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1177683"></a>

## Audio::FNullAudioCaptureDevice::CloseStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 21 · function

```
bool Audio::FNullAudioCaptureDevice::CloseStream()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1177684"></a>

## Audio::FNullAudioCaptureDevice::StartStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 22 · function

```
bool Audio::FNullAudioCaptureDevice::StartStream()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1177685"></a>

## Audio::FNullAudioCaptureDevice::StopStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 23 · function

```
bool Audio::FNullAudioCaptureDevice::StopStream()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1177686"></a>

## Audio::FNullAudioCaptureDevice::AbortStream

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 24 · function

```
bool Audio::FNullAudioCaptureDevice::AbortStream()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1177687"></a>

## Audio::FNullAudioCaptureDevice::GetStreamTime

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 25 · function

```
bool Audio::FNullAudioCaptureDevice::GetStreamTime(double & OutStreamTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1177688"></a>

## Audio::FNullAudioCaptureDevice::GetSampleRate

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 26 · function

```
int32 Audio::FNullAudioCaptureDevice::GetSampleRate() const
```

AST · строки 26–26

```
26 Возвращает 0
```

<a id="sym-1177689"></a>

## Audio::FNullAudioCaptureDevice::IsStreamOpen

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 27 · function

```
bool Audio::FNullAudioCaptureDevice::IsStreamOpen() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1177690"></a>

## Audio::FNullAudioCaptureDevice::IsCapturing

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 28 · function

```
bool Audio::FNullAudioCaptureDevice::IsCapturing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1177691"></a>

## Audio::FNullAudioCaptureDevice::OnAudioCapture

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 29 · function

```
void Audio::FNullAudioCaptureDevice::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1177692"></a>

## Audio::FNullAudioCaptureDevice::GetInputDevicesAvailable

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 30 · function

```
bool Audio::FNullAudioCaptureDevice::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1177693"></a>

## Audio::FAudioCapture::CreateImpl

Source/Runtime/AudioCaptureCore/Private/AudioCaptureInternal.h, строка 34 · function

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCapture::CreateImpl()
```

Границы Ctags · строки 34–50

```
36 Вызывает IModularFeatures::Get().LockModularFeatureList()
37 Объявляет — TArray<IAudioCaptureFactory*> AudioCaptureStreamFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioCaptureFactory>(IAudioCaptureFactory::GetModularFeatureName());
38 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
41 Если (AudioCaptureStreamFactories.Num() > 0 && AudioCaptureStreamFactories[0] != nullptr && FApp::CanEverRenderAudio())
43   Возвращает AudioCaptureStreamFactories[0]->CreateNewAudioCaptureStream()
45 Иначе
47   Вызывает UE_LOGF(LogAudioCaptureCore, Display, "No Audio Capture implementations found. Audio input will be silent.")
48   Возвращает TUniquePtr<IAudioCaptureStream>(new FNullAudioCaptureDevice())
```

<a id="sym-1177694"></a>

## Audio::FAudioCapture::FAudioCapture

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 32 · prototype

```
UE_API Audio::FAudioCapture::FAudioCapture()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177646)

<a id="sym-1177695"></a>

## Audio::FAudioCapture::~FAudioCapture

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 33 · prototype

```
UE_API Audio::FAudioCapture::~FAudioCapture()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177647)

<a id="sym-1177696"></a>

## Audio::FAudioCapture::GetCaptureDevicesAvailable

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 36 · prototype

```
UE_API int32 Audio::FAudioCapture::GetCaptureDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177650)

Комментарий исходника

```
Returns the total amount of audio devices.
```

<a id="sym-1177697"></a>

## Audio::FAudioCapture::RegisterUser

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 39 · prototype

```
UE_API bool Audio::FAudioCapture::RegisterUser(const TCHAR * UserId)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177648)

Комментарий исходника

```
Adds a user to the system so we can use its devices.
```

<a id="sym-1177698"></a>

## Audio::FAudioCapture::UnregisterUser

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 42 · prototype

```
UE_API bool Audio::FAudioCapture::UnregisterUser(const TCHAR * UserId)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177649)

Комментарий исходника

```
Removes a user added with RegisterUser.
```

<a id="sym-1177699"></a>

## Audio::FAudioCapture::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 45 · prototype

```
UE_API bool Audio::FAudioCapture::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177651)

Комментарий исходника

```
Returns the audio capture device information at the given Id.
```

<a id="sym-1177700"></a>

## Audio::FAudioCapture::OpenCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 50 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool Audio::FAudioCapture::OpenCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnCaptureFunction OnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177652)

<a id="sym-1177701"></a>

## Audio::FAudioCapture::OpenAudioCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 54 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Audio::FAudioCapture::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction OnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177653)

Комментарий исходника

```
Opens the audio capture stream with the given parameters
```

<a id="sym-1177702"></a>

## Audio::FAudioCapture::CloseStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 57 · prototype

```
UE_API bool Audio::FAudioCapture::CloseStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177654)

Комментарий исходника

```
Closes the audio capture stream
```

<a id="sym-1177703"></a>

## Audio::FAudioCapture::StartStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 60 · prototype

```
UE_API bool Audio::FAudioCapture::StartStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177655)

Комментарий исходника

```
Start the audio capture stream
```

<a id="sym-1177704"></a>

## Audio::FAudioCapture::StopStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 63 · prototype

```
UE_API bool Audio::FAudioCapture::StopStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177656)

Комментарий исходника

```
Stop the audio capture stream
```

<a id="sym-1177705"></a>

## Audio::FAudioCapture::AbortStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 66 · prototype

```
UE_API bool Audio::FAudioCapture::AbortStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177657)

Комментарий исходника

```
Abort the audio capture stream (stop and close)
```

<a id="sym-1177706"></a>

## Audio::FAudioCapture::GetStreamTime

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 69 · prototype

```
UE_API bool Audio::FAudioCapture::GetStreamTime(double & OutStreamTime) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177658)

Комментарий исходника

```
Get the stream time of the audio capture stream
```

<a id="sym-1177707"></a>

## Audio::FAudioCapture::GetSampleRate

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 72 · prototype

```
UE_API int32 Audio::FAudioCapture::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177659)

Комментарий исходника

```
Get the sample rate in use by the stream.
```

<a id="sym-1177708"></a>

## Audio::FAudioCapture::IsStreamOpen

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 75 · prototype

```
UE_API bool Audio::FAudioCapture::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177660)

Комментарий исходника

```
Returns if the audio capture stream has been opened.
```

<a id="sym-1177709"></a>

## Audio::FAudioCapture::IsCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 78 · prototype

```
UE_API bool Audio::FAudioCapture::IsCapturing() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177661)

Комментарий исходника

```
Returns true if the audio capture stream is currently capturing audio
```

<a id="sym-1177710"></a>

## Audio::FAudioCapture::GetIfHardwareFeatureIsSupported

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 80 · prototype

```
UE_API bool Audio::FAudioCapture::GetIfHardwareFeatureIsSupported(EHardwareInputFeature FeatureType)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177662)

<a id="sym-1177711"></a>

## Audio::FAudioCapture::SetHardwareFeatureEnabled

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 82 · prototype

```
UE_API void Audio::FAudioCapture::SetHardwareFeatureEnabled(EHardwareInputFeature FeatureType,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177663)

<a id="sym-1177712"></a>

## Audio::FAudioCapture::CreateImpl

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 86 · prototype

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCapture::CreateImpl()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177693)

<a id="sym-1177713"></a>

## Audio::FAudioCaptureSynth::FAudioCaptureSynth

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 94 · prototype

```
UE_API Audio::FAudioCaptureSynth::FAudioCaptureSynth()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177664)

<a id="sym-1177714"></a>

## Audio::FAudioCaptureSynth::~FAudioCaptureSynth

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 95 · prototype

```
UE_API Audio::FAudioCaptureSynth::~FAudioCaptureSynth()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177665)

<a id="sym-1177715"></a>

## Audio::FAudioCaptureSynth::GetDefaultCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 98 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::GetDefaultCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177666)

Комментарий исходника

```
Gets the default capture device info
```

<a id="sym-1177716"></a>

## Audio::FAudioCaptureSynth::OpenDefaultStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 101 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::OpenDefaultStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177667)

Комментарий исходника

```
Opens up a stream to the default capture device
```

<a id="sym-1177717"></a>

## Audio::FAudioCaptureSynth::StartCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 104 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::StartCapturing()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177669)

Комментарий исходника

```
Starts capturing audio
```

<a id="sym-1177718"></a>

## Audio::FAudioCaptureSynth::StopCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 107 · prototype

```
UE_API void Audio::FAudioCaptureSynth::StopCapturing()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177670)

Комментарий исходника

```
Stops capturing audio
```

<a id="sym-1177719"></a>

## Audio::FAudioCaptureSynth::AbortCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 110 · prototype

```
UE_API void Audio::FAudioCaptureSynth::AbortCapturing()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177671)

Комментарий исходника

```
Immediately stop capturing audio
```

<a id="sym-1177720"></a>

## Audio::FAudioCaptureSynth::IsStreamOpen

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 113 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177672)

Комментарий исходника

```
Returned if the capture synth is closed
```

<a id="sym-1177721"></a>

## Audio::FAudioCaptureSynth::IsCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 116 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::IsCapturing() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177673)

Комментарий исходника

```
Returns true if the capture synth is capturing audio
```

<a id="sym-1177722"></a>

## Audio::FAudioCaptureSynth::GetAudioData

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 120 · prototype

```
UE_API bool Audio::FAudioCaptureSynth::GetAudioData(TArray<float> & OutAudioData)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177675)

Комментарий исходника

```
Retrieves audio data from the capture synth.
This returns audio only if there was non-zero audio since this function was last called.
```

<a id="sym-1177723"></a>

## Audio::FAudioCaptureSynth::GetNumSamplesEnqueued

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCore.h, строка 123 · prototype

```
UE_API int32 Audio::FAudioCaptureSynth::GetNumSamplesEnqueued()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177674)

Комментарий исходника

```
Returns the number of samples enqueued in the capture synth
```

<a id="sym-1177724"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioCaptureCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1177725"></a>

## FAudioCaptureCoreModule::StartupModule

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCoreModule.h, строка 16 · prototype

```
void FAudioCaptureCoreModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1177726"></a>

## FAudioCaptureCoreModule::ShutdownModule

Source/Runtime/AudioCaptureCore/Public/AudioCaptureCoreModule.h, строка 17 · prototype

```
void FAudioCaptureCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177677)

<a id="sym-1177727"></a>

## Audio::IAudioCaptureStream::IAudioCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 67 · function

```
Audio::IAudioCaptureStream::IAudioCaptureStream()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1177728"></a>

## Audio::IAudioCaptureStream::~IAudioCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 68 · prototype

```
Audio::IAudioCaptureStream::~IAudioCaptureStream()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177729"></a>

## Audio::IAudioCaptureStream::RegisterUser

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 72 · function

```
bool Audio::IAudioCaptureStream::RegisterUser(const TCHAR * UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1177730"></a>

## Audio::IAudioCaptureStream::UnregisterUser

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 74 · function

```
bool Audio::IAudioCaptureStream::UnregisterUser(const TCHAR * UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1177731"></a>

## Audio::IAudioCaptureStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 76 · prototype

```
bool Audio::IAudioCaptureStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177732"></a>

## Audio::IAudioCaptureStream::OpenCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 80 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::IAudioCaptureStream::OpenCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

AST · строки 80–88

```
82 Объявляет — FOnAudioCaptureFunction OnCaptureCallback = [InOnCapture](const void* InBuffer, int32 InNumFrames, int32 InNumChannels, int32 InSampleRate, double InStreamTime, bool bInOverflow) { InOnCapture((const float*)InBuffer, InNumFrames, InNumChannels, InSampleRate, InStreamTime, bInOverflow); };
87 Возвращает OpenAudioCaptureStream(InParams, OnCaptureCallback, NumFramesDesired)
```

<a id="sym-1177733"></a>

## Audio::IAudioCaptureStream::OpenCaptureStream::__anon37b202410102

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 83 · function

```
Audio::IAudioCaptureStream::OpenCaptureStream::__anon37b202410102(const void* InBuffer, int32 InNumFrames, int32 InNumChannels, int32 InSampleRate, double InStreamTime, bool bInOverflow)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [InOnCapture]
84 Вызывает InOnCapture((const float*)InBuffer, InNumFrames, InNumChannels, InSampleRate, InStreamTime, bInOverflow)
```

<a id="sym-1177734"></a>

## Audio::IAudioCaptureStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 91 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Audio::IAudioCaptureStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177735"></a>

## Audio::IAudioCaptureStream::CloseStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 93 · prototype

```
bool Audio::IAudioCaptureStream::CloseStream()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177736"></a>

## Audio::IAudioCaptureStream::StartStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 95 · prototype

```
bool Audio::IAudioCaptureStream::StartStream()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177737"></a>

## Audio::IAudioCaptureStream::StopStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 97 · prototype

```
bool Audio::IAudioCaptureStream::StopStream()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177738"></a>

## Audio::IAudioCaptureStream::AbortStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 99 · prototype

```
bool Audio::IAudioCaptureStream::AbortStream()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177739"></a>

## Audio::IAudioCaptureStream::GetStreamTime

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 101 · prototype

```
bool Audio::IAudioCaptureStream::GetStreamTime(double & OutStreamTime)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177740"></a>

## Audio::IAudioCaptureStream::GetSampleRate

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 103 · prototype

```
int32 Audio::IAudioCaptureStream::GetSampleRate() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177741"></a>

## Audio::IAudioCaptureStream::IsStreamOpen

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 105 · prototype

```
bool Audio::IAudioCaptureStream::IsStreamOpen() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177742"></a>

## Audio::IAudioCaptureStream::IsCapturing

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 107 · prototype

```
bool Audio::IAudioCaptureStream::IsCapturing() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177743"></a>

## Audio::IAudioCaptureStream::OnAudioCapture

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 110 · prototype

```
void Audio::IAudioCaptureStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177744"></a>

## Audio::IAudioCaptureStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 113 · prototype

```
bool Audio::IAudioCaptureStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177745"></a>

## Audio::IAudioCaptureStream::GetIfHardwareFeatureIsSupported

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 115 · function

```
bool Audio::IAudioCaptureStream::GetIfHardwareFeatureIsSupported(EHardwareInputFeature FeatureType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1177746"></a>

## Audio::IAudioCaptureStream::SetHardwareFeatureEnabled

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 120 · function

```
void Audio::IAudioCaptureStream::SetHardwareFeatureEnabled(EHardwareInputFeature FeatureType,bool bEnabled)
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1177747"></a>

## Audio::IAudioCaptureFactory::IAudioCaptureFactory

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 128 · function

```
Audio::IAudioCaptureFactory::IAudioCaptureFactory()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1177748"></a>

## Audio::IAudioCaptureFactory::~IAudioCaptureFactory

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 129 · prototype

```
Audio::IAudioCaptureFactory::~IAudioCaptureFactory()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1177749"></a>

## Audio::IAudioCaptureFactory::GetModularFeatureName

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 132 · function

```
FName Audio::IAudioCaptureFactory::GetModularFeatureName()
```

AST · строки 132–136

```
134 Объявляет — static FName AudioCaptureFeatureName = FName("AudioCaptureStream");
135 Возвращает AudioCaptureFeatureName
```

<a id="sym-1177750"></a>

## Audio::IAudioCaptureFactory::CreateNewAudioCaptureStream

Source/Runtime/AudioCaptureCore/Public/AudioCaptureDeviceInterface.h, строка 138 · prototype

```
TUniquePtr<IAudioCaptureStream> Audio::IAudioCaptureFactory::CreateNewAudioCaptureStream()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1177751"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioCaptureAndroid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1177752"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioCaptureAndroid)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1177753"></a>

## Audio::FAudioCaptureAndroidStream::FAudioCaptureAndroidStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 10 · function

```
Audio::FAudioCaptureAndroidStream::FAudioCaptureAndroidStream()
```

Границы Ctags · строки 10–14

```
13 Пустое тело функции.
```

<a id="sym-1177754"></a>

## Audio::FAudioCaptureAndroidStream::onAudioReady

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 16 · function

```
oboe::DataCallbackResult Audio::FAudioCaptureAndroidStream::onAudioReady(oboe::AudioStream * oboeStream,void * audioData,int32 numFrames)
```

Границы Ctags · строки 16–20

```
18 Вызывает OnAudioCapture(audioData, numFrames, 0.0, false)
19 Возвращает oboe::DataCallbackResult::Continue
```

<a id="sym-1177755"></a>

## Audio::FAudioCaptureAndroidStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 22 · function

```
bool Audio::FAudioCaptureAndroidStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

Границы Ctags · строки 22–29

```
25 Записывает в OutInfo.DeviceName значение TEXT("Default Android Audio Device")
26 Записывает в OutInfo.InputChannels значение NumChannels
27 Записывает в OutInfo.PreferredSampleRate значение SampleRate
28 Возвращает true
```

<a id="sym-1177756"></a>

## Audio::FAudioCaptureAndroidStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 31 · function

```
bool Audio::FAudioCaptureAndroidStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

Границы Ctags с фрагментами · строки 31–60

```
34 Объявляет — oboe::AudioStreamBuilder StreamBuilder;
35 Вызывает StreamBuilder.setDeviceId(0)
36 Вызывает StreamBuilder.setCallback(this)
37 Вызывает StreamBuilder.setDirection(oboe::Direction::Input)
38 Вызывает StreamBuilder.setSampleRate(SampleRate)
39 Вызывает StreamBuilder.setChannelCount(NumChannels)
40 Вызывает StreamBuilder.setFormat(oboe::AudioFormat::Float)
43 Объявляет — oboe::AudioStream* NewStream;
44 Объявляет — oboe::Result Result = StreamBuilder.openStream(&NewStream);
46 Объявляет — bool bSuccess = Result == oboe::Result::OK;
48 Вызывает InputOboeStream.Reset(NewStream)
50 Записывает в OnCapture значение MoveTemp(InOnCapture)
52 Если (!bSuccess)
55   Объявляет — FString ErrorString(UTF8_TO_TCHAR(convertToText(Result)));
56   Вызывает UE_LOGF(LogAudioCaptureAndroid, Error, "Failed to open oboe capture stream: %ls", *ErrorString)
59 Возвращает bSuccess
```

<a id="sym-1177757"></a>

## Audio::FAudioCaptureAndroidStream::CloseStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 62 · function

```
bool Audio::FAudioCaptureAndroidStream::CloseStream()
```

Границы Ctags · строки 62–71

```
64 Если (InputOboeStream)
66   Вызывает InputOboeStream->close()
67   Вызывает InputOboeStream.Reset()
70 Возвращает true
```

<a id="sym-1177758"></a>

## Audio::FAudioCaptureAndroidStream::StartStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 73 · function

```
bool Audio::FAudioCaptureAndroidStream::StartStream()
```

Границы Ctags · строки 73–81

```
75 Если (!InputOboeStream)
77   Возвращает false
80 Возвращает InputOboeStream->requestStart() == oboe::Result::OK
```

<a id="sym-1177759"></a>

## Audio::FAudioCaptureAndroidStream::StopStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 83 · function

```
bool Audio::FAudioCaptureAndroidStream::StopStream()
```

Границы Ctags · строки 83–91

```
85 Если (!InputOboeStream)
87   Возвращает false
90 Возвращает InputOboeStream->stop() == oboe::Result::OK
```

<a id="sym-1177760"></a>

## Audio::FAudioCaptureAndroidStream::AbortStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 93 · function

```
bool Audio::FAudioCaptureAndroidStream::AbortStream()
```

Возвращает результат CloseStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–96

```
95 Возвращает CloseStream()
```

<a id="sym-1177761"></a>

## Audio::FAudioCaptureAndroidStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 98 · function

```
bool Audio::FAudioCaptureAndroidStream::GetStreamTime(double & OutStreamTime)
```

Границы Ctags · строки 98–110

```
100 Если (!InputOboeStream)
102   Возвращает false
105 Объявляет — int64 FramesRead = InputOboeStream->getFramesRead();
106 Объявляет — const oboe::ResultWithValue<oboe::FrameTimestamp> Timestamp = InputOboeStream->getTimestamp(CLOCK_MONOTONIC);
106 Операция — ;
107 Объявляет — int64 OutTimestampNanoseconds = Timestamp.value().timestamp;
108 Записывает в OutStreamTime значение ((double)OutTimestampNanoseconds) / oboe::kNanosPerSecond
109 Возвращает Timestamp.error() == oboe::Result::OK
```

<a id="sym-1177762"></a>

## Audio::FAudioCaptureAndroidStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 112 · function

```
bool Audio::FAudioCaptureAndroidStream::IsStreamOpen() const
```

Результат определяет оператор != для левого операнда InputOboeStream и правого операнда nullptr.

Границы Ctags · строки 112–115

```
114 Возвращает InputOboeStream != nullptr
```

<a id="sym-1177763"></a>

## Audio::FAudioCaptureAndroidStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 117 · function

```
bool Audio::FAudioCaptureAndroidStream::IsCapturing() const
```

Границы Ctags · строки 117–127

```
119 Если (InputOboeStream)
121   Возвращает InputOboeStream->getState() == oboe::StreamState::Started
123 Иначе
125   Возвращает false
```

<a id="sym-1177764"></a>

## Audio::FAudioCaptureAndroidStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 129 · function

```
void Audio::FAudioCaptureAndroidStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

Границы Ctags · строки 129–133

```
131 Объявляет — const float* FloatBuffer = static_cast<float*>(InBuffer);
132 Вызывает OnCapture(FloatBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow)
```

<a id="sym-1177765"></a>

## Audio::FAudioCaptureAndroidStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.cpp, строка 135 · function

```
bool Audio::FAudioCaptureAndroidStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

Границы Ctags · строки 135–144

```
138 Вызывает OutDevices.Reset()
140 Объявляет — FCaptureDeviceInfo& DeviceInfo = OutDevices.AddDefaulted_GetRef();
141 Вызывает GetCaptureDeviceInfo(DeviceInfo, 0)
143 Возвращает true
```

<a id="sym-1177766"></a>

## Audio::FAudioCaptureAndroidStream::FAudioCaptureAndroidStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 12 · prototype

```
Audio::FAudioCaptureAndroidStream::FAudioCaptureAndroidStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177753)

<a id="sym-1177767"></a>

## Audio::FAudioCaptureAndroidStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 14 · prototype

```
bool Audio::FAudioCaptureAndroidStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177755)

<a id="sym-1177768"></a>

## Audio::FAudioCaptureAndroidStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 15 · prototype

```
bool Audio::FAudioCaptureAndroidStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177756)

<a id="sym-1177769"></a>

## Audio::FAudioCaptureAndroidStream::CloseStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 16 · prototype

```
bool Audio::FAudioCaptureAndroidStream::CloseStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177757)

<a id="sym-1177770"></a>

## Audio::FAudioCaptureAndroidStream::StartStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 17 · prototype

```
bool Audio::FAudioCaptureAndroidStream::StartStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177758)

<a id="sym-1177771"></a>

## Audio::FAudioCaptureAndroidStream::StopStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 18 · prototype

```
bool Audio::FAudioCaptureAndroidStream::StopStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177759)

<a id="sym-1177772"></a>

## Audio::FAudioCaptureAndroidStream::AbortStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 19 · prototype

```
bool Audio::FAudioCaptureAndroidStream::AbortStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177760)

<a id="sym-1177773"></a>

## Audio::FAudioCaptureAndroidStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 20 · prototype

```
bool Audio::FAudioCaptureAndroidStream::GetStreamTime(double & OutStreamTime)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177761)

<a id="sym-1177774"></a>

## Audio::FAudioCaptureAndroidStream::GetSampleRate

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 21 · function

```
int32 Audio::FAudioCaptureAndroidStream::GetSampleRate() const
```

AST · строки 21–21

```
21 Возвращает SampleRate
```

<a id="sym-1177775"></a>

## Audio::FAudioCaptureAndroidStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 22 · prototype

```
bool Audio::FAudioCaptureAndroidStream::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177762)

<a id="sym-1177776"></a>

## Audio::FAudioCaptureAndroidStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 23 · prototype

```
bool Audio::FAudioCaptureAndroidStream::IsCapturing() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177763)

<a id="sym-1177777"></a>

## Audio::FAudioCaptureAndroidStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 24 · prototype

```
void Audio::FAudioCaptureAndroidStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177764)

<a id="sym-1177778"></a>

## Audio::FAudioCaptureAndroidStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 25 · prototype

```
bool Audio::FAudioCaptureAndroidStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177765)

<a id="sym-1177779"></a>

## Audio::FAudioCaptureAndroidStream::onAudioReady

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroid.h, строка 28 · prototype

```
oboe::DataCallbackResult Audio::FAudioCaptureAndroidStream::onAudioReady(oboe::AudioStream * oboeStream,void * audioData,int32 numFrames)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177754)

Комментарий исходника

```
begin oboe::AudioStreamCallback
```

<a id="sym-1177780"></a>

## Audio::FAudioCaptureAndroidFactory::CreateNewAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroidModule.cpp, строка 14 · function

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCaptureAndroidFactory::CreateNewAudioCaptureStream()
```

AST · строки 14–17

```
16 Возвращает TUniquePtr<IAudioCaptureStream>(new FAudioCaptureAndroidStream())
```

<a id="sym-1177781"></a>

## Audio::FAudioCaptureAndroidModule::StartupModule

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroidModule.cpp, строка 26 · function

```
void Audio::FAudioCaptureAndroidModule::StartupModule()
```

AST · строки 26–29

```
28 Вызывает IModularFeatures::Get().RegisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1177782"></a>

## Audio::FAudioCaptureAndroidModule::ShutdownModule

Source/Runtime/AudioCaptureImplementations/Android/AudioCaptureAndroid/Private/AudioCaptureAndroidModule.cpp, строка 31 · function

```
void Audio::FAudioCaptureAndroidModule::ShutdownModule()
```

AST · строки 31–34

```
33 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1177783"></a>

## GetAudioFormatFromEncoding

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 11 · function

```
bool GetAudioFormatFromEncoding(Audio::EPCMAudioEncoding InEncoding,RtAudioFormat & OutAudioFormat)
```

AST · строки 11–48

```
13 Выбор ветви — switch (InEncoding)
15   Ветка Audio::EPCMAudioEncoding::PCM_8
16     Записывает в OutAudioFormat значение RTAUDIO_SINT8
17     Выходит из ближайшего цикла или switch — break;
19   Ветка Audio::EPCMAudioEncoding::PCM_16
20     Записывает в OutAudioFormat значение RTAUDIO_SINT16
21     Выходит из ближайшего цикла или switch — break;
23   Ветка Audio::EPCMAudioEncoding::PCM_24
24     Записывает в OutAudioFormat значение RTAUDIO_SINT24
25     Выходит из ближайшего цикла или switch — break;
27   Ветка Audio::EPCMAudioEncoding::PCM_32
28     Записывает в OutAudioFormat значение RTAUDIO_SINT32
29     Выходит из ближайшего цикла или switch — break;
32   Ветка Audio::EPCMAudioEncoding::UNKNOWN
33   Ветка Audio::EPCMAudioEncoding::FLOATING_POINT_32
34     Записывает в OutAudioFormat значение RTAUDIO_FLOAT32
35     Выходит из ближайшего цикла или switch — break;
37   Ветка Audio::EPCMAudioEncoding::FLOATING_POINT_64
38     Записывает в OutAudioFormat значение RTAUDIO_FLOAT64
39     Выходит из ближайшего цикла или switch — break;
42   Ветка Audio::EPCMAudioEncoding::PCM_24_IN_32
43   Ветка default
44     Возвращает false
47 Возвращает true
```

<a id="sym-1177784"></a>

## Audio::FAudioCaptureRtAudioStream::FAudioCaptureRtAudioStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 51 · function

```
Audio::FAudioCaptureRtAudioStream::FAudioCaptureRtAudioStream()
```

Границы Ctags · строки 51–55

```
54 Пустое тело функции.
```

<a id="sym-1177785"></a>

## OnAudioCaptureCallback

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 58 · function

```
int32 OnAudioCaptureCallback(void * OutBuffer,void * InBuffer,uint32 InBufferFrames,double StreamTime,RtAudioStreamStatus AudioStreamStatus,void * InUserData)
```

AST · строки 58–64

```
60 Объявляет — Audio::FAudioCaptureRtAudioStream* AudioCapture = (Audio::FAudioCaptureRtAudioStream*) InUserData;
62 Вызывает AudioCapture->OnAudioCapture(InBuffer, InBufferFrames, StreamTime, AudioStreamStatus == RTAUDIO_INPUT_OVERFLOW)
63 Возвращает 0
```

<a id="sym-1177786"></a>

## Audio::FAudioCaptureRtAudioStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 68 · function

```
bool Audio::FAudioCaptureRtAudioStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

Границы Ctags · строки 68–110

```
70 Ветка препроцессора — #if WITH_RTAUDIO
71   Объявляет — static const TCHAR* Action = TEXT("get device info");
72   Защищённый блок — try
74     Объявляет — uint32 InputDeviceId = GetDefaultInputDevice();
75     Если (DeviceIndex != DefaultDeviceIndex)
77       Записывает в InputDeviceId значение DeviceIndex
80     Объявляет — RtAudio::DeviceInfo DeviceInfo = CaptureDevice.getDeviceInfo(InputDeviceId);
82     Записывает в OutInfo.DeviceName значение FString(FUTF8ToTCHAR(DeviceInfo.name.c_str()))
83     Записывает в OutInfo.DeviceId значение FString(FUTF8ToTCHAR(DeviceInfo.deviceId.c_str()))
84     Записывает в OutInfo.InputChannels значение DeviceInfo.inputChannels
85     Записывает в OutInfo.PreferredSampleRate значение DeviceInfo.preferredSampleRate
87     Если (OutInfo.DeviceId.IsEmpty())
91       Записывает в OutInfo.DeviceId значение FString::Printf(TEXT("%s_%d"), *OutInfo.DeviceName, InputDeviceId)
94     Обработчик исключения — catch (const std::exception& e)
96       Объявляет — FString Message(e.what());
97       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
98       Возвращает false
100     Обработчик исключения — catch (...)
102       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
103       Возвращает false
106   Возвращает true
107   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
108     Возвращает false
```

<a id="sym-1177787"></a>

## Audio::FAudioCaptureRtAudioStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 112 · function

```
bool Audio::FAudioCaptureRtAudioStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

Границы Ctags · строки 112–216

```
114 Ветка препроцессора — #if WITH_RTAUDIO
115   Объявляет — static const TCHAR* Action = TEXT("open RtAudio stream");
116   Защищённый блок — try
118     Объявляет — uint32 InputDeviceId = GetDefaultInputDevice();
119     Если (InParams.DeviceIndex != DefaultDeviceIndex)
123       Объявляет — uint32 NumInputDevices = 0;
124       Объявляет — bool DeviceFound = false;
125       Объявляет — uint32 NumDevices = CaptureDevice.getDeviceCount();
126       Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < NumDevices; DeviceIndex++)
128         Объявляет — FCaptureDeviceInfo DeviceInfo;
129         Вызывает GetCaptureDeviceInfo(DeviceInfo, DeviceIndex)
130         Объявляет — bool IsInput = DeviceInfo.InputChannels > 0;
131         Если (!IsInput)
133           Переходит к следующей итерации — continue;
135         Если (NumInputDevices == InParams.DeviceIndex)
137           Записывает в DeviceFound значение true
138           Записывает в InputDeviceId значение DeviceIndex
139           Выходит из ближайшего цикла или switch — break;
141         Операция — NumInputDevices++
143       Если (!DeviceFound)
145         Возвращает false
149     Объявляет — RtAudio::DeviceInfo DeviceInfo = CaptureDevice.getDeviceInfo(InputDeviceId);
151     Объявляет — RtAudio::StreamParameters RtAudioStreamParams;
152     Записывает в RtAudioStreamParams.deviceId значение InputDeviceId
153     Записывает в RtAudioStreamParams.firstChannel значение 0
155     Если (InParams.NumInputChannels == InvalidDeviceChannelCount)
157       Записывает в RtAudioStreamParams.nChannels значение FMath::Min((int32)DeviceInfo.inputChannels, 8)
159     Иначе
161       Записывает в RtAudioStreamParams.nChannels значение InParams.NumInputChannels
164     Если (CaptureDevice.isStreamOpen())
166       Вызывает CaptureDevice.stopStream()
167       Вызывает CaptureDevice.closeStream()
170     Объявляет — uint32 NumFrames = NumFramesDesired;
171     Записывает в NumChannels значение RtAudioStreamParams.nChannels
172     Записывает в OnCapture значение MoveTemp(InOnCapture)
174     Если (InParams.SampleRate == InvalidDeviceSampleRate)
176       Записывает в SampleRate значение DeviceInfo.preferredSampleRate
178     Иначе
180       Записывает в SampleRate значение InParams.SampleRate
183     Объявляет — RtAudioFormat AudioFormat;
184     Если (GetAudioFormatFromEncoding(InParams.PCMAudioEncoding, AudioFormat))
187       Вызывает CaptureDevice.openStream(nullptr, &RtAudioStreamParams, AudioFormat, SampleRate, &NumFrames, &OnAudioCaptureCallback, this)
188       Если (!CaptureDevice.isStreamOpen())
190         Возвращает false
193     Иначе
195       Возвращает false
198     Записывает в SampleRate значение CaptureDevice.getStreamSampleRate()
200     Обработчик исключения — catch (const std::exception& e)
202       Объявляет — FString Message(e.what());
203       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
204       Возвращает false
206     Обработчик исключения — catch (...)
208       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
209       Возвращает false
212   Возвращает true
213   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
214     Возвращает false
```

<a id="sym-1177788"></a>

## Audio::FAudioCaptureRtAudioStream::CloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 218 · function

```
bool Audio::FAudioCaptureRtAudioStream::CloseStream()
```

Границы Ctags · строки 218–244

```
220 Ветка препроцессора — #if WITH_RTAUDIO
221   Объявляет — static const TCHAR* Action = TEXT("close RtAudio stream");
222   Защищённый блок — try
224     Если (CaptureDevice.isStreamOpen())
226       Вызывает CaptureDevice.closeStream()
227       Возвращает true
230     Обработчик исключения — catch (const std::exception& e)
232       Объявляет — FString Message(e.what());
233       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
235     Обработчик исключения — catch (...)
237       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
240   Возвращает false
241   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
242     Возвращает false
```

<a id="sym-1177789"></a>

## Audio::FAudioCaptureRtAudioStream::StartStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 246 · function

```
bool Audio::FAudioCaptureRtAudioStream::StartStream()
```

Границы Ctags · строки 246–269

```
248 Ветка препроцессора — #if WITH_RTAUDIO
249   Объявляет — static const TCHAR* Action = TEXT("start RtAudio stream");
250   Защищённый блок — try
252     Вызывает CaptureDevice.startStream()
253     Возвращает true
255     Обработчик исключения — catch (const std::exception& e)
257       Объявляет — FString Message(e.what());
258       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
260     Обработчик исключения — catch (...)
262       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
265   Возвращает false
266   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
267     Возвращает false
```

<a id="sym-1177790"></a>

## Audio::FAudioCaptureRtAudioStream::StopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 271 · function

```
bool Audio::FAudioCaptureRtAudioStream::StopStream()
```

Границы Ctags · строки 271–297

```
273 Ветка препроцессора — #if WITH_RTAUDIO
274   Объявляет — static const TCHAR* Action = TEXT("stop RtAudio stream");
275   Защищённый блок — try
277     Если (CaptureDevice.isStreamOpen())
279       Вызывает CaptureDevice.stopStream()
280       Возвращает true
283     Обработчик исключения — catch (const std::exception& e)
285       Объявляет — FString Message(e.what());
286       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
288     Обработчик исключения — catch (...)
290       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
293   Возвращает false
294   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
295     Возвращает false
```

<a id="sym-1177791"></a>

## Audio::FAudioCaptureRtAudioStream::AbortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 299 · function

```
bool Audio::FAudioCaptureRtAudioStream::AbortStream()
```

Границы Ctags · строки 299–325

```
301 Ветка препроцессора — #if WITH_RTAUDIO
302   Объявляет — static const TCHAR* Action = TEXT("abort RtAudio stream");
303   Защищённый блок — try
305     Если (CaptureDevice.isStreamOpen())
307       Вызывает CaptureDevice.abortStream()
308       Возвращает true
311     Обработчик исключения — catch (const std::exception& e)
313       Объявляет — FString Message(e.what());
314       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
316     Обработчик исключения — catch (...)
318       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
321   Возвращает false
322   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
323     Возвращает false
```

<a id="sym-1177792"></a>

## Audio::FAudioCaptureRtAudioStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 327 · function

```
bool Audio::FAudioCaptureRtAudioStream::GetStreamTime(double & OutStreamTime)
```

Границы Ctags · строки 327–350

```
329 Ветка препроцессора — #if WITH_RTAUDIO
330   Объявляет — static const TCHAR* Action = TEXT("get RtAudio stream time");
331   Защищённый блок — try
333     Записывает в OutStreamTime значение CaptureDevice.getStreamTime()
334     Возвращает true
336     Обработчик исключения — catch (const std::exception& e)
338       Объявляет — FString Message(e.what());
339       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
341     Обработчик исключения — catch (...)
343       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
346   Возвращает false
347   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
348     Возвращает false
```

<a id="sym-1177793"></a>

## Audio::FAudioCaptureRtAudioStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 352 · function

```
bool Audio::FAudioCaptureRtAudioStream::IsStreamOpen() const
```

Границы Ctags · строки 352–374

```
354 Ветка препроцессора — #if WITH_RTAUDIO
355   Объявляет — static const TCHAR* Action = TEXT("check if RtAudio stream is open");
356   Защищённый блок — try
358     Возвращает CaptureDevice.isStreamOpen()
360     Обработчик исключения — catch (const std::exception& e)
362       Объявляет — FString Message(e.what());
363       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
365     Обработчик исключения — catch (...)
367       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
370   Возвращает false
371   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
372     Возвращает false
```

<a id="sym-1177794"></a>

## Audio::FAudioCaptureRtAudioStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 376 · function

```
bool Audio::FAudioCaptureRtAudioStream::IsCapturing() const
```

Границы Ctags · строки 376–398

```
378 Ветка препроцессора — #if WITH_RTAUDIO
379   Объявляет — static const TCHAR* Action = TEXT("check if RtAudio stream is running");
380   Защищённый блок — try
382     Возвращает CaptureDevice.isStreamRunning()
384     Обработчик исключения — catch (const std::exception& e)
386       Объявляет — FString Message(e.what());
387       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
389     Обработчик исключения — catch (...)
391       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
394   Возвращает false
395   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
396     Возвращает false
```

<a id="sym-1177795"></a>

## Audio::FAudioCaptureRtAudioStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 400 · function

```
void Audio::FAudioCaptureRtAudioStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

Границы Ctags · строки 400–405

```
402 Ветка препроцессора — #if WITH_RTAUDIO
403   Вызывает OnCapture(InBuffer, InBufferFrames, NumChannels, SampleRate, StreamTime, bOverflow)
```

<a id="sym-1177796"></a>

## Audio::FAudioCaptureRtAudioStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 407 · function

```
bool Audio::FAudioCaptureRtAudioStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

Границы Ctags · строки 407–443

```
409 Ветка препроцессора — #if WITH_RTAUDIO
410   Объявляет — static const TCHAR* Action = TEXT("get input devices available RtAudio");
411   Защищённый блок — try
413     Объявляет — uint32 NumDevices = CaptureDevice.getDeviceCount();
414     Вызывает OutDevices.Reset()
416     Цикл — for (uint32 DeviceIndex = 0; DeviceIndex < NumDevices; DeviceIndex++)
418       Объявляет — FCaptureDeviceInfo DeviceInfo;
419       Вызывает GetCaptureDeviceInfo(DeviceInfo, DeviceIndex)
420       Объявляет — bool IsInput = DeviceInfo.InputChannels > 0;
421       Если (IsInput)
423         Вызывает OutDevices.Add(DeviceInfo)
427     Возвращает true
429     Обработчик исключения — catch (const std::exception& e)
431       Объявляет — FString Message(e.what());
432       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
434     Обработчик исключения — catch (...)
436       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
439   Возвращает false
440   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
441     Возвращает false
```

<a id="sym-1177797"></a>

## Audio::FAudioCaptureRtAudioStream::GetDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.cpp, строка 445 · function

```
uint32 Audio::FAudioCaptureRtAudioStream::GetDefaultInputDevice()
```

Границы Ctags · строки 445–467

```
447 Ветка препроцессора — #if WITH_RTAUDIO
448   Объявляет — static const TCHAR* Action = TEXT("get default input device");
449   Защищённый блок — try
451     Возвращает CaptureDevice.getDefaultInputDevice()
453     Обработчик исключения — catch (const std::exception& e)
455       Объявляет — FString Message(e.what());
456       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls: %ls.", Action, *Message)
458     Обработчик исключения — catch (...)
460       Вызывает UE_LOGF(LogAudioCaptureCore, Error, "Failed to %ls.", Action)
463   Возвращает InvalidDeviceID
464   Ветка препроцессора — #else // ^^^ WITH_RTAUDIO vvv !WITH_RTAUDIO
465     Возвращает InvalidDeviceID
```

<a id="sym-1177798"></a>

## Audio::FAudioCaptureRtAudioStream::FAudioCaptureRtAudioStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 25 · prototype

```
Audio::FAudioCaptureRtAudioStream::FAudioCaptureRtAudioStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177784)

<a id="sym-1177799"></a>

## Audio::FAudioCaptureRtAudioStream::GetCaptureDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 27 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::GetCaptureDeviceInfo(FCaptureDeviceInfo & OutInfo,int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177786)

<a id="sym-1177800"></a>

## Audio::FAudioCaptureRtAudioStream::OpenAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 28 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::OpenAudioCaptureStream(const FAudioCaptureDeviceParams & InParams,FOnAudioCaptureFunction InOnCapture,uint32 NumFramesDesired)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177787)

<a id="sym-1177801"></a>

## Audio::FAudioCaptureRtAudioStream::CloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 29 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::CloseStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177788)

<a id="sym-1177802"></a>

## Audio::FAudioCaptureRtAudioStream::StartStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 30 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::StartStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177789)

<a id="sym-1177803"></a>

## Audio::FAudioCaptureRtAudioStream::StopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 31 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::StopStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177790)

<a id="sym-1177804"></a>

## Audio::FAudioCaptureRtAudioStream::AbortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 32 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::AbortStream()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177791)

<a id="sym-1177805"></a>

## Audio::FAudioCaptureRtAudioStream::GetStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 33 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::GetStreamTime(double & OutStreamTime)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177792)

<a id="sym-1177806"></a>

## Audio::FAudioCaptureRtAudioStream::GetSampleRate

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 34 · function

```
int32 Audio::FAudioCaptureRtAudioStream::GetSampleRate() const
```

AST · строки 34–34

```
34 Возвращает SampleRate
```

<a id="sym-1177807"></a>

## Audio::FAudioCaptureRtAudioStream::IsStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 35 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::IsStreamOpen() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177793)

<a id="sym-1177808"></a>

## Audio::FAudioCaptureRtAudioStream::IsCapturing

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 36 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::IsCapturing() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177794)

<a id="sym-1177809"></a>

## Audio::FAudioCaptureRtAudioStream::OnAudioCapture

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 37 · prototype

```
void Audio::FAudioCaptureRtAudioStream::OnAudioCapture(void * InBuffer,uint32 InBufferFrames,double StreamTime,bool bOverflow)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177795)

<a id="sym-1177810"></a>

## Audio::FAudioCaptureRtAudioStream::GetInputDevicesAvailable

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 38 · prototype

```
bool Audio::FAudioCaptureRtAudioStream::GetInputDevicesAvailable(TArray<FCaptureDeviceInfo> & OutDevices)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177796)

<a id="sym-1177811"></a>

## Audio::FAudioCaptureRtAudioStream::GetDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudio.h, строка 45 · prototype

```
uint32 Audio::FAudioCaptureRtAudioStream::GetDefaultInputDevice()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177797)

<a id="sym-1177812"></a>

## Audio::FAudioCaptureRtAudioFactory::CreateNewAudioCaptureStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudioModule.cpp, строка 15 · function

```
TUniquePtr<IAudioCaptureStream> Audio::FAudioCaptureRtAudioFactory::CreateNewAudioCaptureStream()
```

AST · строки 15–18

```
17 Возвращает TUniquePtr<IAudioCaptureStream>(new FAudioCaptureRtAudioStream())
```

<a id="sym-1177813"></a>

## Audio::FAudioCaptureRtAudioModule::StartupModule

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudioModule.cpp, строка 27 · function

```
void Audio::FAudioCaptureRtAudioModule::StartupModule()
```

AST · строки 27–30

```
29 Вызывает IModularFeatures::Get().RegisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1177814"></a>

## Audio::FAudioCaptureRtAudioModule::ShutdownModule

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/AudioCaptureRtAudioModule.cpp, строка 32 · function

```
void Audio::FAudioCaptureRtAudioModule::ShutdownModule()
```

AST · строки 32–35

```
34 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAudioCaptureFactory::GetModularFeatureName(), &AudioCaptureFactory)
```

<a id="sym-1177815"></a>

## throw_wrapper

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 76 · function

```
void throw_wrapper(const RtAudioError & Error)
```

Передаёт управление Error.printMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Error.printMessage()
```

<a id="sym-1177816"></a>

## convertCharPointerToStdString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 91 · function

```
std::string convertCharPointerToStdString(const char * text)
```

Возвращает результат std::string с аргументами text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает std::string(text)
```

<a id="sym-1177817"></a>

## convertCharPointerToStdString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 96 · function

```
std::string convertCharPointerToStdString(const wchar_t * text)
```

AST · строки 96–102

```
98 Объявляет — int length = WideCharToMultiByte(CP_UTF8, 0, text, -1, NULL, 0, NULL, NULL);
99 Объявляет — std::string s( length-1, '\0' );
100 Вызывает WideCharToMultiByte(CP_UTF8, 0, text, -1, &s[0], length, NULL, NULL)
101 Возвращает s
```

<a id="sym-1177818"></a>

## convertGuidToStdString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 104 · function

```
std::string convertGuidToStdString(LPGUID guid)
```

AST · строки 104–121

```
106 Объявляет — char result[39];
107 Если (guid)
109   Вызывает snprintf( result, sizeof(result), "{%08lx-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x}", guid->Data1, guid->Data2, guid->Data3, guid->Data4[0], guid->Data4[1], guid->Data4[2], guid->Data4[3], guid->Data4[4], guid->Data4[5], guid->Data4[6], guid->Data4[7])
115 Иначе
117   Записывает в result[0] значение '\0'
120 Возвращает result
```

<a id="sym-1177819"></a>

## RtAudio::getVersion

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 140 · function

```
std::string RtAudio::getVersion(void)
```

AST · строки 140–143

```
142 Возвращает RTAUDIO_VERSION
```

<a id="sym-1177820"></a>

## RtAudio::getCompiledApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 145 · function

```
void RtAudio::getCompiledApi(std::vector<RtAudio::Api> & apis)
```

AST · строки 145–178

```
147 Вызывает apis.clear()
151 Ветка препроцессора — #if defined(__UNIX_JACK__)
152   Вызывает apis.push_back( UNIX_JACK )
154 Ветка препроцессора — #if defined(__LINUX_ALSA__)
155   Вызывает apis.push_back( LINUX_ALSA )
157 Ветка препроцессора — #if defined(__LINUX_PULSE__)
158   Вызывает apis.push_back( LINUX_PULSE )
160 Ветка препроцессора — #if defined(__LINUX_OSS__)
161   Вызывает apis.push_back( LINUX_OSS )
163 Ветка препроцессора — #if defined(__WINDOWS_ASIO__)
164   Вызывает apis.push_back( WINDOWS_ASIO )
166 Ветка препроцессора — #if defined(__WINDOWS_WASAPI__)
167   Вызывает apis.push_back( WINDOWS_WASAPI )
169 Ветка препроцессора — #if defined(__WINDOWS_DS__)
170   Вызывает apis.push_back( WINDOWS_DS )
172 Ветка препроцессора — #if defined(__MACOSX_CORE__)
173   Вызывает apis.push_back( MACOSX_CORE )
175 Ветка препроцессора — #if defined(__RTAUDIO_DUMMY__)
176   Вызывает apis.push_back( RTAUDIO_DUMMY )
```

<a id="sym-1177821"></a>

## RtAudio::openRtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 180 · function

```
void RtAudio::openRtApi(RtAudio::Api api)
```

AST · строки 180–222

```
182 Если ( rtapi_ )
183   Операция — delete rtapi_
184 Записывает в rtapi_ значение 0
186 Ветка препроцессора — #if defined(__UNIX_JACK__)
187   Если ( api == UNIX_JACK )
188     Записывает в rtapi_ значение new RtApiJack()
190 Ветка препроцессора — #if defined(__LINUX_ALSA__)
191   Если ( api == LINUX_ALSA )
192     Записывает в rtapi_ значение new RtApiAlsa()
194 Ветка препроцессора — #if defined(__LINUX_PULSE__)
195   Если ( api == LINUX_PULSE )
196     Записывает в rtapi_ значение new RtApiPulse()
198 Ветка препроцессора — #if defined(__LINUX_OSS__)
199   Если ( api == LINUX_OSS )
200     Записывает в rtapi_ значение new RtApiOss()
202 Ветка препроцессора — #if defined(__WINDOWS_ASIO__)
203   Если ( api == WINDOWS_ASIO )
204     Записывает в rtapi_ значение new RtApiAsio()
206 Ветка препроцессора — #if defined(__WINDOWS_WASAPI__)
207   Если ( api == WINDOWS_WASAPI )
208     Записывает в rtapi_ значение new RtApiWasapi()
210 Ветка препроцессора — #if defined(__WINDOWS_DS__)
211   Если ( api == WINDOWS_DS )
212     Записывает в rtapi_ значение new RtApiDs()
214 Ветка препроцессора — #if defined(__MACOSX_CORE__)
215   Если ( api == MACOSX_CORE )
216     Записывает в rtapi_ значение new RtApiCore()
218 Ветка препроцессора — #if defined(__RTAUDIO_DUMMY__)
219   Если ( api == RTAUDIO_DUMMY )
220     Записывает в rtapi_ значение new RtApiDummy()
```

<a id="sym-1177822"></a>

## RtAudio::RtAudio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 224 · function

```
RtAudio::RtAudio(RtAudio::Api api)
```

AST · строки 224–254

```
226 Записывает в rtapi_ значение 0
228 Если ( api != UNSPECIFIED )
230   Вызывает openRtApi( api )
231   Если ( rtapi_ )
231     Завершает вызов без значения
235   Вызывает UE_LOGF(LogAudioCaptureCore, Warning, "RtAudio has no compiled support for specified API argument.")
240 Объявляет — std::vector< RtAudio::Api > apis;
241 Вызывает getCompiledApi( apis )
242 Цикл — for ( unsigned int i=0; i<apis.size(); i++ )
243   Вызывает openRtApi( apis[i] )
244   Если ( rtapi_ && rtapi_->getDeviceCount() )
244     Выходит из ближайшего цикла или switch — break;
247 Если ( rtapi_ )
247   Завершает вызов без значения
253 Вызывает UE_LOGF(LogAudioCaptureCore, Error, "RtAudio has no compiled API support found.")
```

<a id="sym-1177823"></a>

## RtAudio::~RtAudio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 256 · function

```
RtAudio::~RtAudio()
```

AST · строки 256–260

```
258 Если ( rtapi_ )
259   Операция — delete rtapi_
```

<a id="sym-1177824"></a>

## RtAudio::openStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 262 · function

```
void RtAudio::openStream(RtAudio::StreamParameters * outputParameters,RtAudio::StreamParameters * inputParameters,RtAudioFormat format,unsigned int sampleRate,unsigned int * bufferFrames,RtAudioCallback callback,void * userData,RtAudio::StreamOptions * options,RtAudioErrorCallback errorCallback)
```

Возвращает результат rtapi_->openStream с аргументами  outputParameters, inputParameters, format, sampleRate, bufferFrames, callback, userData, options, errorCallback . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–273

```
270 Возвращает rtapi_->openStream( outputParameters, inputParameters, format, sampleRate, bufferFrames, callback, userData, options, errorCallback )
```

<a id="sym-1177825"></a>

## RtApi::RtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 282 · function

```
RtApi::RtApi()
```

AST · строки 282–292

```
284 Записывает в stream_.state значение STREAM_CLOSED
285 Записывает в stream_.mode значение UNINITIALIZED
286 Записывает в stream_.apiHandle значение 0
287 Записывает в stream_.userBuffer[0] значение 0
288 Записывает в stream_.userBuffer[1] значение 0
289 Вызывает MUTEX_INITIALIZE( &stream_.mutex )
290 Записывает в showWarnings_ значение true
291 Записывает в firstErrorOccurred_ значение false
```

<a id="sym-1177826"></a>

## RtApi::~RtApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 294 · function

```
RtApi::~RtApi()
```

Передаёт управление MUTEX_DESTROY с аргументами  &stream_.mutex . Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает MUTEX_DESTROY( &stream_.mutex )
```

<a id="sym-1177827"></a>

## RtApi::openStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 299 · function

```
void RtApi::openStream(RtAudio::StreamParameters * oParams,RtAudio::StreamParameters * iParams,RtAudioFormat format,unsigned int sampleRate,unsigned int * bufferFrames,RtAudioCallback callback,void * userData,RtAudio::StreamOptions * options,RtAudioErrorCallback errorCallback)
```

AST · строки 299–390

```
307 Если ( stream_.state != STREAM_CLOSED )
308   Записывает в errorText_ значение "RtApi::openStream: a stream is already open!"
309   Вызывает error( RtAudioError::INVALID_USE )
310   Завершает вызов без значения
314 Вызывает clearStreamInfo()
316 Если ( oParams && oParams->nChannels < 1 )
317   Записывает в errorText_ значение "RtApi::openStream: a non-NULL output StreamParameters structure cannot have an nChannels value less than one."
318   Вызывает error( RtAudioError::INVALID_USE )
319   Завершает вызов без значения
322 Если ( iParams && iParams->nChannels < 1 )
323   Записывает в errorText_ значение "RtApi::openStream: a non-NULL input StreamParameters structure cannot have an nChannels value less than one."
324   Вызывает error( RtAudioError::INVALID_USE )
325   Завершает вызов без значения
328 Если ( oParams == NULL && iParams == NULL )
329   Записывает в errorText_ значение "RtApi::openStream: input and output StreamParameters structures are both NULL!"
330   Вызывает error( RtAudioError::INVALID_USE )
331   Завершает вызов без значения
334 Если ( formatBytes(format) == 0 )
335   Записывает в errorText_ значение "RtApi::openStream: 'format' parameter value is undefined."
336   Вызывает error( RtAudioError::INVALID_USE )
337   Завершает вызов без значения
340 Объявляет — unsigned int nDevices = getDeviceCount();
341 Объявляет — unsigned int oChannels = 0;
342 Если ( oParams )
343   Записывает в oChannels значение oParams->nChannels
344   Если ( oParams->deviceId >= nDevices )
345     Записывает в errorText_ значение "RtApi::openStream: output device parameter value is invalid."
346     Вызывает error( RtAudioError::INVALID_USE )
347     Завершает вызов без значения
351 Объявляет — unsigned int iChannels = 0;
352 Если ( iParams )
353   Записывает в iChannels значение iParams->nChannels
354   Если ( iParams->deviceId >= nDevices )
355     Записывает в errorText_ значение "RtApi::openStream: input device parameter value is invalid."
356     Вызывает error( RtAudioError::INVALID_USE )
357     Завершает вызов без значения
361 Объявляет — bool result;
363 Если ( oChannels > 0 )
365   Записывает в result значение probeDeviceOpen( oParams->deviceId, OUTPUT, oChannels, oParams->firstChannel, sampleRate, format, bufferFrames, options )
367   Если ( result == false )
368     Вызывает error( RtAudioError::SYSTEM_ERROR )
369     Завершает вызов без значения
373 Если ( iChannels > 0 )
375   Записывает в result значение probeDeviceOpen( iParams->deviceId, INPUT, iChannels, iParams->firstChannel, sampleRate, format, bufferFrames, options )
377   Если ( result == false )
378     Если ( oChannels > 0 )
378       Вызывает closeStream()
379     Вызывает error( RtAudioError::SYSTEM_ERROR )
380     Завершает вызов без значения
384 Записывает в stream_.callbackInfo.callback значение (void *) callback
385 Записывает в stream_.callbackInfo.userData значение userData
386 Записывает в stream_.callbackInfo.errorCallback значение (void *) errorCallback
388 Если ( options )
388   Записывает в options->numberOfBuffers значение stream_.nBuffers
389 Записывает в stream_.state значение STREAM_STOPPED
```

<a id="sym-1177828"></a>

## RtApi::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 392 · function

```
unsigned int RtApi::getDefaultInputDevice(void)
```

AST · строки 392–396

```
395 Возвращает 0
```

<a id="sym-1177829"></a>

## RtApi::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 398 · function

```
unsigned int RtApi::getDefaultOutputDevice(void)
```

AST · строки 398–402

```
401 Возвращает 0
```

<a id="sym-1177830"></a>

## RtApi::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 404 · function

```
void RtApi::closeStream(void)
```

AST · строки 404–408

```
407 Завершает вызов без значения
```

<a id="sym-1177831"></a>

## RtApi::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 410 · function

```
bool RtApi::probeDeviceOpen(unsigned int,StreamMode,unsigned int,unsigned int,unsigned int,RtAudioFormat,unsigned int *,RtAudio::StreamOptions *)
```

AST · строки 410–417

```
416 Возвращает FAILURE
```

<a id="sym-1177832"></a>

## RtApi::tickStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 419 · function

```
void RtApi::tickStreamTime(void)
```

AST · строки 419–430

```
425 Обновляет stream_.streamTime операцией += с ( stream_.bufferSize * 1.0 / stream_.sampleRate )
427 Ветка препроцессора — #if defined( HAVE_GETTIMEOFDAY )
428   Вызывает gettimeofday( &stream_.lastTickTimestamp, NULL )
```

<a id="sym-1177833"></a>

## RtApi::getStreamLatency

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 432 · function

```
long RtApi::getStreamLatency(void)
```

AST · строки 432–443

```
434 Вызывает verifyStream()
436 Объявляет — long totalLatency = 0;
437 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
438   Записывает в totalLatency значение stream_.latency[0]
439 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
440   Обновляет totalLatency операцией += с stream_.latency[1]
442 Возвращает totalLatency
```

<a id="sym-1177834"></a>

## RtApi::getStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 445 · function

```
double RtApi::getStreamTime(void)
```

AST · строки 445–466

```
447 Вызывает verifyStream()
449 Ветка препроцессора — #if defined( HAVE_GETTIMEOFDAY )
452   Объявляет — struct timeval then;
453   Объявляет — struct timeval now;
455   Если ( stream_.state != STREAM_RUNNING || stream_.streamTime == 0.0 )
456     Возвращает stream_.streamTime
458   Вызывает gettimeofday( &now, NULL )
459   Записывает в then значение stream_.lastTickTimestamp
460   Возвращает stream_.streamTime + ((now.tv_sec + 0.000001 * now.tv_usec) - (then.tv_sec + 0.000001 * then.tv_usec))
463   Ветка препроцессора — #else
464     Возвращает stream_.streamTime
```

<a id="sym-1177835"></a>

## RtApi::setStreamTime

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 468 · function

```
void RtApi::setStreamTime(double time)
```

AST · строки 468–477

```
470 Вызывает verifyStream()
472 Если ( time >= 0.0 )
473   Записывает в stream_.streamTime значение time
474 Ветка препроцессора — #if defined( HAVE_GETTIMEOFDAY )
475   Вызывает gettimeofday( &stream_.lastTickTimestamp, NULL )
```

<a id="sym-1177836"></a>

## RtApi::getStreamSampleRate

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 479 · function

```
unsigned int RtApi::getStreamSampleRate(void)
```

AST · строки 479–484

```
481 Вызывает verifyStream()
483 Возвращает stream_.sampleRate
```

<a id="sym-1177837"></a>

## CoreHandle::CoreHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 525 · function

```
CoreHandle::CoreHandle()
```

AST · строки 525–526

```
526 Инициализирует — :deviceBuffer(0), drainCounter(0), internalDrain(false)
526 Записывает в nStreams[0] значение 1
526 Записывает в nStreams[1] значение 1
526 Записывает в id[0] значение 0
526 Записывает в id[1] значение 0
526 Записывает в xrun[0] значение false
526 Записывает в xrun[1] значение false
```

<a id="sym-1177838"></a>

## RtApiCore::RtApiCore

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 529 · function

```
RtApiCore::RtApiCore()
```

AST · строки 529–546

```
531 Ветка препроцессора — #if defined( AVAILABLE_MAC_OS_X_VERSION_10_6_AND_LATER )
536   Объявляет — CFRunLoopRef theRunLoop = NULL;
537   Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyRunLoop, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
540   Объявляет — OSStatus result = AudioObjectSetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, sizeof(CFRunLoopRef), &theRunLoop);
541   Если ( result != noErr )
542     Записывает в errorText_ значение "RtApiCore::RtApiCore: error setting run loop property!"
543     Вызывает error( RtAudioError::WARNING )
```

<a id="sym-1177839"></a>

## RtApiCore::~RtApiCore

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 548 · function

```
RtApiCore::~RtApiCore()
```

AST · строки 548–554

```
553 Если ( stream_.state != STREAM_CLOSED )
553   Вызывает closeStream()
```

<a id="sym-1177840"></a>

## RtApiCore::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 556 · function

```
unsigned int RtApiCore::getDeviceCount(void)
```

AST · строки 556–569

```
559 Объявляет — UInt32 dataSize;
560 Объявляет — AudioObjectPropertyAddress propertyAddress = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
561 Объявляет — OSStatus result = AudioObjectGetPropertyDataSize( kAudioObjectSystemObject, &propertyAddress, 0, NULL, &dataSize );
562 Если ( result != noErr )
563   Записывает в errorText_ значение "RtApiCore::getDeviceCount: OS-X error getting device info!"
564   Вызывает error( RtAudioError::WARNING )
565   Возвращает 0
568 Возвращает dataSize / sizeof( AudioDeviceID )
```

<a id="sym-1177841"></a>

## RtApiCore::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 571 · function

```
unsigned int RtApiCore::getDefaultInputDevice(void)
```

AST · строки 571–602

```
573 Объявляет — unsigned int nDevices = getDeviceCount();
574 Если ( nDevices <= 1 )
574   Возвращает 0
576 Объявляет — AudioDeviceID id;
577 Объявляет — UInt32 dataSize = sizeof( AudioDeviceID );
578 Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDefaultInputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
579 Объявляет — OSStatus result = AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, &id );
580 Если ( result != noErr )
581   Записывает в errorText_ значение "RtApiCore::getDefaultInputDevice: OS-X system error getting device."
582   Вызывает error( RtAudioError::WARNING )
583   Возвращает 0
586 Обновляет dataSize операцией *= с nDevices
587 Объявляет — AudioDeviceID deviceList[ nDevices ];
588 Записывает в property.mSelector значение kAudioHardwarePropertyDevices
589 Записывает в result значение AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, (void *) &deviceList )
590 Если ( result != noErr )
591   Записывает в errorText_ значение "RtApiCore::getDefaultInputDevice: OS-X system error getting device IDs."
592   Вызывает error( RtAudioError::WARNING )
593   Возвращает 0
596 Цикл — for ( unsigned int i=0; i<nDevices; i++ )
597   Если ( id == deviceList[i] )
597     Возвращает i
599 Записывает в errorText_ значение "RtApiCore::getDefaultInputDevice: No default device found!"
600 Вызывает error( RtAudioError::WARNING )
601 Возвращает 0
```

<a id="sym-1177842"></a>

## RtApiCore::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 604 · function

```
unsigned int RtApiCore::getDefaultOutputDevice(void)
```

AST · строки 604–635

```
606 Объявляет — unsigned int nDevices = getDeviceCount();
607 Если ( nDevices <= 1 )
607   Возвращает 0
609 Объявляет — AudioDeviceID id;
610 Объявляет — UInt32 dataSize = sizeof( AudioDeviceID );
611 Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
612 Объявляет — OSStatus result = AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, &id );
613 Если ( result != noErr )
614   Записывает в errorText_ значение "RtApiCore::getDefaultOutputDevice: OS-X system error getting device."
615   Вызывает error( RtAudioError::WARNING )
616   Возвращает 0
619 Записывает в dataSize значение sizeof( AudioDeviceID ) * nDevices
620 Объявляет — AudioDeviceID deviceList[ nDevices ];
621 Записывает в property.mSelector значение kAudioHardwarePropertyDevices
622 Записывает в result значение AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, (void *) &deviceList )
623 Если ( result != noErr )
624   Записывает в errorText_ значение "RtApiCore::getDefaultOutputDevice: OS-X system error getting device IDs."
625   Вызывает error( RtAudioError::WARNING )
626   Возвращает 0
629 Цикл — for ( unsigned int i=0; i<nDevices; i++ )
630   Если ( id == deviceList[i] )
630     Возвращает i
632 Записывает в errorText_ значение "RtApiCore::getDefaultOutputDevice: No default device found!"
633 Вызывает error( RtAudioError::WARNING )
634 Возвращает 0
```

<a id="sym-1177843"></a>

## RtApiCore::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 637 · function

```
RtAudio::DeviceInfo RtApiCore::getDeviceInfo(unsigned int device)
```

AST · строки 637–863

```
639 Объявляет — RtAudio::DeviceInfo info;
640 Записывает в info.probed значение false
643 Объявляет — unsigned int nDevices = getDeviceCount();
644 Если ( nDevices == 0 )
645   Записывает в errorText_ значение "RtApiCore::getDeviceInfo: no devices found!"
646   Вызывает error( RtAudioError::INVALID_USE )
647   Возвращает info
650 Если ( device >= nDevices )
651   Записывает в errorText_ значение "RtApiCore::getDeviceInfo: device ID is invalid!"
652   Вызывает error( RtAudioError::INVALID_USE )
653   Возвращает info
656 Объявляет — AudioDeviceID deviceList[ nDevices ];
657 Объявляет — UInt32 dataSize = sizeof( AudioDeviceID ) * nDevices;
658 Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
661 Объявляет — OSStatus result = AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, (void *) &deviceList );
663 Если ( result != noErr )
664   Записывает в errorText_ значение "RtApiCore::getDeviceInfo: OS-X system error getting device IDs."
665   Вызывает error( RtAudioError::WARNING )
666   Возвращает info
669 Объявляет — AudioDeviceID id = deviceList[ device ];
672 Вызывает info.name.erase()
673 Объявляет — CFStringRef cfname;
674 Записывает в dataSize значение sizeof( CFStringRef )
675 Записывает в property.mSelector значение kAudioObjectPropertyManufacturer
676 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &cfname )
677 Если ( result != noErr )
678   Операция — errorStream_ << "RtApiCore::probeDeviceInfo: system error (" << getErrorCode( result ) << ") getting device manufacturer."
679   Записывает в errorText_ значение errorStream_.str()
680   Вызывает error( RtAudioError::WARNING )
681   Возвращает info
684 Записывает в property.mSelector значение kAudioObjectPropertyName
685 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &cfname )
686 Если ( result != noErr )
687   Операция — errorStream_ << "RtApiCore::probeDeviceInfo: system error (" << getErrorCode( result ) << ") getting device name."
688   Записывает в errorText_ значение errorStream_.str()
689   Вызывает error( RtAudioError::WARNING )
690   Возвращает info
694 Объявляет — int length = CFStringGetLength(cfname);
695 Объявляет — char *name = (char *)malloc(length * 3 + 1);
696 Ветка препроцессора — #if defined( UNICODE ) || defined( _UNICODE )
697   Вызывает CFStringGetCString(cfname, name, length * 3 + 1, kCFStringEncodingUTF8)
698   Ветка препроцессора — #else
699     Вызывает CFStringGetCString(cfname, name, length * 3 + 1, CFStringGetSystemEncoding())
701 Вызывает info.name.append( (const char *)name, strlen(name) )
702 Вызывает CFRelease( cfname )
703 Вызывает free(name)
706 Объявляет — AudioBufferList *bufferList = nil;
707 Записывает в property.mSelector значение kAudioDevicePropertyStreamConfiguration
708 Записывает в property.mScope значение kAudioDevicePropertyScopeOutput
710 Записывает в dataSize значение 0
711 Записывает в result значение AudioObjectGetPropertyDataSize( id, &property, 0, NULL, &dataSize )
712 Если ( result != noErr || dataSize == 0 )
713   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting output stream configuration info for device (" << device << ")."
714   Записывает в errorText_ значение errorStream_.str()
715   Вызывает error( RtAudioError::WARNING )
716   Возвращает info
720 Записывает в bufferList значение (AudioBufferList *) malloc( dataSize )
721 Если ( bufferList == NULL )
722   Записывает в errorText_ значение "RtApiCore::getDeviceInfo: memory error allocating output AudioBufferList."
723   Вызывает error( RtAudioError::WARNING )
724   Возвращает info
727 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, bufferList )
728 Если ( result != noErr || dataSize == 0 )
729   Вызывает free( bufferList )
730   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting output stream configuration for device (" << device << ")."
731   Записывает в errorText_ значение errorStream_.str()
732   Вызывает error( RtAudioError::WARNING )
733   Возвращает info
737 Объявляет — unsigned int i, nStreams = bufferList->mNumberBuffers;
738 Цикл — for ( i=0; i<nStreams; i++ )
739   Обновляет info.outputChannels операцией += с bufferList->mBuffers[i].mNumberChannels
740 Вызывает free( bufferList )
743 Записывает в property.mScope значение kAudioDevicePropertyScopeInput
744 Записывает в result значение AudioObjectGetPropertyDataSize( id, &property, 0, NULL, &dataSize )
745 Если ( result != noErr || dataSize == 0 )
746   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting input stream configuration info for device (" << device << ")."
747   Записывает в errorText_ значение errorStream_.str()
748   Вызывает error( RtAudioError::WARNING )
749   Возвращает info
753 Записывает в bufferList значение (AudioBufferList *) malloc( dataSize )
754 Если ( bufferList == NULL )
755   Записывает в errorText_ значение "RtApiCore::getDeviceInfo: memory error allocating input AudioBufferList."
756   Вызывает error( RtAudioError::WARNING )
757   Возвращает info
760 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, bufferList )
761 Если (result != noErr || dataSize == 0)
762   Вызывает free( bufferList )
763   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting input stream configuration for device (" << device << ")."
764   Записывает в errorText_ значение errorStream_.str()
765   Вызывает error( RtAudioError::WARNING )
766   Возвращает info
770 Записывает в nStreams значение bufferList->mNumberBuffers
771 Цикл — for ( i=0; i<nStreams; i++ )
772   Обновляет info.inputChannels операцией += с bufferList->mBuffers[i].mNumberChannels
773 Вызывает free( bufferList )
776 Если ( info.outputChannels > 0 && info.inputChannels > 0 )
777   Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
780 Объявляет — bool isInput = false;
781 Если ( info.outputChannels == 0 )
781   Записывает в isInput значение true
784 Записывает в property.mSelector значение kAudioDevicePropertyAvailableNominalSampleRates
785 Если ( isInput == false )
785   Записывает в property.mScope значение kAudioDevicePropertyScopeOutput
786 Записывает в result значение AudioObjectGetPropertyDataSize( id, &property, 0, NULL, &dataSize )
787 Если ( result != kAudioHardwareNoError || dataSize == 0 )
788   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting sample rate info."
789   Записывает в errorText_ значение errorStream_.str()
790   Вызывает error( RtAudioError::WARNING )
791   Возвращает info
794 Объявляет — UInt32 nRanges = dataSize / sizeof( AudioValueRange );
795 Объявляет — AudioValueRange rangeList[ nRanges ];
796 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &rangeList )
797 Если ( result != kAudioHardwareNoError )
798   Операция — errorStream_ << "RtApiCore::getDeviceInfo: system error (" << getErrorCode( result ) << ") getting sample rates."
799   Записывает в errorText_ значение errorStream_.str()
800   Вызывает error( RtAudioError::WARNING )
801   Возвращает info
811 Объявляет — Float64 minimumRate = 1.0, maximumRate = 10000000000.0;
812 Объявляет — bool haveValueRange = false;
813 Вызывает info.sampleRates.clear()
814 Цикл — for ( UInt32 i2=0; i2 <nRanges; i2++ )
815   Если ( rangeList[i2].mMinimum == rangeList[i2].mMaximum )
816     Объявляет — unsigned int tmpSr = (unsigned int) rangeList[i2].mMinimum;
817     Вызывает info.sampleRates.push_back( tmpSr )
819     Если ( !info.preferredSampleRate || ( tmpSr <= 48000 && tmpSr > info.preferredSampleRate ) )
820       Записывает в info.preferredSampleRate значение tmpSr
822   Иначе
823     Записывает в haveValueRange значение true
824     Если ( rangeList[i2].mMinimum > minimumRate )
824       Записывает в minimumRate значение rangeList[i2].mMinimum
825     Если ( rangeList[i2].mMaximum < maximumRate )
825       Записывает в maximumRate значение rangeList[i2].mMaximum
829 Если ( haveValueRange )
830   Цикл — for ( unsigned int k=0; k<MAX_SAMPLE_RATES; k++ )
831     Если ( SAMPLE_RATES[k] >= (unsigned int) minimumRate && SAMPLE_RATES[k] <= (unsigned int) maximumRate )
832       Вызывает info.sampleRates.push_back( SAMPLE_RATES[k] )
834       Если ( !info.preferredSampleRate || ( SAMPLE_RATES[k] <= 48000 && SAMPLE_RATES[k] > info.preferredSampleRate ) )
835         Записывает в info.preferredSampleRate значение SAMPLE_RATES[k]
841 Вызывает std::sort( info.sampleRates.begin(), info.sampleRates.end() )
842 Вызывает info.sampleRates.erase( unique( info.sampleRates.begin(), info.sampleRates.end() ), info.sampleRates.end() )
844 Если ( info.sampleRates.size() == 0 )
845   Операция — errorStream_ << "RtApiCore::probeDeviceInfo: No supported sample rates found for device (" << device << ")."
846   Записывает в errorText_ значение errorStream_.str()
847   Вызывает error( RtAudioError::WARNING )
848   Возвращает info
854 Записывает в info.nativeFormats значение RTAUDIO_FLOAT32
856 Если ( info.outputChannels > 0 )
857   Если ( getDefaultOutputDevice() == device )
857     Записывает в info.isDefaultOutput значение true
858 Если ( info.inputChannels > 0 )
859   Если ( getDefaultInputDevice() == device )
859     Записывает в info.isDefaultInput значение true
861 Записывает в info.probed значение true
862 Возвращает info
```

<a id="sym-1177844"></a>

## callbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 865 · function

```
OSStatus callbackHandler(AudioDeviceID inDevice,const AudioTimeStamp *,const AudioBufferList * inInputData,const AudioTimeStamp *,AudioBufferList * outOutputData,const AudioTimeStamp *,void * infoPointer)
```

AST · строки 865–880

```
873 Объявляет — CallbackInfo *info = (CallbackInfo *) infoPointer;
875 Объявляет — RtApiCore *object = (RtApiCore *) info->object;
876 Если ( object->callbackEvent( inDevice, inInputData, outOutputData ) == false )
877   Возвращает kAudioHardwareUnspecifiedError
878 Иначе
879   Возвращает kAudioHardwareNoError
```

<a id="sym-1177845"></a>

## xrunListener

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 882 · function

```
OSStatus xrunListener(AudioObjectID,UInt32 nAddresses,const AudioObjectPropertyAddress properties[],void * handlePointer)
```

AST · строки 882–898

```
887 Объявляет — CoreHandle *handle = (CoreHandle *) handlePointer;
888 Цикл — for ( UInt32 i=0; i<nAddresses; i++ )
889   Если ( properties[i].mSelector == kAudioDeviceProcessorOverload )
890     Если ( properties[i].mScope == kAudioDevicePropertyScopeInput )
891       Записывает в handle->xrun[1] значение true
892     Иначе
893       Записывает в handle->xrun[0] значение true
897 Возвращает kAudioHardwareNoError
```

<a id="sym-1177846"></a>

## rateListener

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 900 · function

```
OSStatus rateListener(AudioObjectID inDevice,UInt32,const AudioObjectPropertyAddress[],void * ratePointer)
```

AST · строки 900–912

```
905 Объявляет — Float64 *rate = (Float64 *) ratePointer;
906 Объявляет — UInt32 dataSize = sizeof( Float64 );
907 Объявляет — AudioObjectPropertyAddress property = { kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
910 Вызывает AudioObjectGetPropertyData( inDevice, &property, 0, NULL, &dataSize, rate )
911 Возвращает kAudioHardwareNoError
```

<a id="sym-1177847"></a>

## RtApiCore::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 914 · function

```
bool RtApiCore::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 914–1431

```
920 Объявляет — unsigned int nDevices = getDeviceCount();
921 Если ( nDevices == 0 )
923   Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: no devices found!"
924   Возвращает FAILURE
927 Если ( device >= nDevices )
929   Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: device ID is invalid!"
930   Возвращает FAILURE
933 Объявляет — AudioDeviceID deviceList[ nDevices ];
934 Объявляет — UInt32 dataSize = sizeof( AudioDeviceID ) * nDevices;
935 Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
938 Объявляет — OSStatus result = AudioObjectGetPropertyData( kAudioObjectSystemObject, &property, 0, NULL, &dataSize, (void *) &deviceList );
940 Если ( result != noErr )
941   Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: OS-X system error getting device IDs."
942   Возвращает FAILURE
945 Объявляет — AudioDeviceID id = deviceList[ device ];
948 Объявляет — bool isInput = false;
949 Если ( mode == INPUT )
950   Записывает в isInput значение true
951   Записывает в property.mScope значение kAudioDevicePropertyScopeInput
953 Иначе
954   Записывает в property.mScope значение kAudioDevicePropertyScopeOutput
957 Объявляет — AudioBufferList *bufferList = nil;
958 Записывает в dataSize значение 0
959 Записывает в property.mSelector значение kAudioDevicePropertyStreamConfiguration
960 Записывает в result значение AudioObjectGetPropertyDataSize( id, &property, 0, NULL, &dataSize )
961 Если ( result != noErr || dataSize == 0 )
962   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting stream configuration info for device (" << device << ")."
963   Записывает в errorText_ значение errorStream_.str()
964   Возвращает FAILURE
968 Записывает в bufferList значение (AudioBufferList *) malloc( dataSize )
969 Если ( bufferList == NULL )
970   Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: memory error allocating AudioBufferList."
971   Возвращает FAILURE
974 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, bufferList )
975 Если (result != noErr || dataSize == 0)
976   Вызывает free( bufferList )
977   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting stream configuration for device (" << device << ")."
978   Записывает в errorText_ значение errorStream_.str()
979   Возвращает FAILURE
990 Объявляет — UInt32 iStream, offsetCounter = firstChannel;
991 Объявляет — UInt32 nStreams = bufferList->mNumberBuffers;
992 Объявляет — bool monoMode = false;
993 Объявляет — bool foundStream = false;
997 Объявляет — UInt32 deviceChannels = 0;
998 Цикл — for ( iStream=0; iStream<nStreams; iStream++ )
999   Обновляет deviceChannels операцией += с bufferList->mBuffers[iStream].mNumberChannels
1001 Если ( deviceChannels < ( channels + firstChannel ) )
1002   Вызывает free( bufferList )
1003   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: the device (" << device << ") does not support the requested channel count."
1004   Записывает в errorText_ значение errorStream_.str()
1005   Возвращает FAILURE
1009 Объявляет — UInt32 firstStream, streamCount = 1, streamChannels = 0, channelOffset = 0;
1010 Цикл — for ( iStream=0; iStream<nStreams; iStream++ )
1011   Записывает в streamChannels значение bufferList->mBuffers[iStream].mNumberChannels
1012   Если ( streamChannels >= channels + offsetCounter )
1013     Записывает в firstStream значение iStream
1014     Записывает в channelOffset значение offsetCounter
1015     Записывает в foundStream значение true
1016     Выходит из ближайшего цикла или switch — break;
1018   Если ( streamChannels > offsetCounter )
1018     Выходит из ближайшего цикла или switch — break;
1019   Обновляет offsetCounter операцией -= с streamChannels
1024 Если ( foundStream == false )
1025   Записывает в monoMode значение true
1026   Записывает в offsetCounter значение firstChannel
1027   Цикл — for ( iStream=0; iStream<nStreams; iStream++ )
1028     Записывает в streamChannels значение bufferList->mBuffers[iStream].mNumberChannels
1029     Если ( streamChannels > offsetCounter )
1029       Выходит из ближайшего цикла или switch — break;
1030     Обновляет offsetCounter операцией -= с streamChannels
1033   Записывает в firstStream значение iStream
1034   Записывает в channelOffset значение offsetCounter
1035   Объявляет — Int32 channelCounter = channels + offsetCounter - streamChannels;
1037   Если ( streamChannels > 1 )
1037     Записывает в monoMode значение false
1038   Цикл с условием — while ( channelCounter > 0 )
1039     Записывает в streamChannels значение bufferList->mBuffers[++iStream].mNumberChannels
1040     Если ( streamChannels > 1 )
1040       Записывает в monoMode значение false
1041     Обновляет channelCounter операцией -= с streamChannels
1042     Операция — streamCount++
1046 Вызывает free( bufferList )
1049 Объявляет — AudioValueRange bufferRange;
1050 Записывает в dataSize значение sizeof( AudioValueRange )
1051 Записывает в property.mSelector значение kAudioDevicePropertyBufferFrameSizeRange
1052 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &bufferRange )
1054 Если ( result != noErr )
1055   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting buffer size range for device (" << device << ")."
1056   Записывает в errorText_ значение errorStream_.str()
1057   Возвращает FAILURE
1060 Если ( bufferRange.mMinimum > *bufferSize )
1060   Записывает в *bufferSize значение (unsigned long) bufferRange.mMinimum
1061 Иначе
1061   Если ( bufferRange.mMaximum < *bufferSize )
1061     Записывает в *bufferSize значение (unsigned long) bufferRange.mMaximum
1062 Если ( options && options->flags & RTAUDIO_MINIMIZE_LATENCY )
1062   Записывает в *bufferSize значение (unsigned long) bufferRange.mMinimum
1066 Объявляет — UInt32 theSize = (UInt32) *bufferSize;
1067 Записывает в dataSize значение sizeof( UInt32 )
1068 Записывает в property.mSelector значение kAudioDevicePropertyBufferFrameSize
1069 Записывает в result значение AudioObjectSetPropertyData( id, &property, 0, NULL, dataSize, &theSize )
1071 Если ( result != noErr )
1072   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting the buffer size for device (" << device << ")."
1073   Записывает в errorText_ значение errorStream_.str()
1074   Возвращает FAILURE
1079 Записывает в *bufferSize значение theSize
1080 Если ( stream_.mode == OUTPUT && mode == INPUT && *bufferSize != stream_.bufferSize )
1081   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error setting buffer size for duplex stream on device (" << device << ")."
1082   Записывает в errorText_ значение errorStream_.str()
1083   Возвращает FAILURE
1086 Записывает в stream_.bufferSize значение *bufferSize
1087 Записывает в stream_.nBuffers значение 1
1090 Если ( options && options->flags & RTAUDIO_HOG_DEVICE )
1091   Объявляет — pid_t hog_pid;
1092   Записывает в dataSize значение sizeof( hog_pid )
1093   Записывает в property.mSelector значение kAudioDevicePropertyHogMode
1094   Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &hog_pid )
1095   Если ( result != noErr )
1096     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting 'hog' state!"
1097     Записывает в errorText_ значение errorStream_.str()
1098     Возвращает FAILURE
1101   Если ( hog_pid != getpid() )
1102     Записывает в hog_pid значение getpid()
1103     Записывает в result значение AudioObjectSetPropertyData( id, &property, 0, NULL, dataSize, &hog_pid )
1104     Если ( result != noErr )
1105       Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting 'hog' state!"
1106       Записывает в errorText_ значение errorStream_.str()
1107       Возвращает FAILURE
1113 Объявляет — Float64 nominalRate;
1114 Записывает в dataSize значение sizeof( Float64 )
1115 Записывает в property.mSelector значение kAudioDevicePropertyNominalSampleRate
1116 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &nominalRate )
1117 Если ( result != noErr )
1118   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting current sample rate."
1119   Записывает в errorText_ значение errorStream_.str()
1120   Возвращает FAILURE
1124 Если ( fabs( nominalRate - (double)sampleRate ) > 1.0 )
1127   Объявляет — Float64 reportedRate = 0.0;
1128   Объявляет — AudioObjectPropertyAddress tmp = { kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
1129   Записывает в result значение AudioObjectAddPropertyListener( id, &tmp, rateListener, (void *) &reportedRate )
1130   Если ( result != noErr )
1131     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting sample rate property listener for device (" << device << ")."
1132     Записывает в errorText_ значение errorStream_.str()
1133     Возвращает FAILURE
1136   Записывает в nominalRate значение (Float64) sampleRate
1137   Записывает в result значение AudioObjectSetPropertyData( id, &property, 0, NULL, dataSize, &nominalRate )
1138   Если ( result != noErr )
1139     Вызывает AudioObjectRemovePropertyListener( id, &tmp, rateListener, (void *) &reportedRate )
1140     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting sample rate for device (" << device << ")."
1141     Записывает в errorText_ значение errorStream_.str()
1142     Возвращает FAILURE
1146   Объявляет — UInt32 microCounter = 0;
1147   Цикл с условием — while ( reportedRate != nominalRate )
1148     Обновляет microCounter операцией += с 5000
1149     Если ( microCounter > 5000000 )
1149       Выходит из ближайшего цикла или switch — break;
1150     Вызывает usleep( 5000 )
1154   Вызывает AudioObjectRemovePropertyListener( id, &tmp, rateListener, (void *) &reportedRate )
1156   Если ( microCounter > 5000000 )
1157     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: timeout waiting for sample rate update for device (" << device << ")."
1158     Записывает в errorText_ значение errorStream_.str()
1159     Возвращает FAILURE
1165 Объявляет — AudioStreamBasicDescription description;
1166 Записывает в dataSize значение sizeof( AudioStreamBasicDescription )
1167 Записывает в property.mSelector значение kAudioStreamPropertyVirtualFormat
1168 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &description )
1169 Если ( result != noErr )
1170   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting stream format for device (" << device << ")."
1171   Записывает в errorText_ значение errorStream_.str()
1172   Возвращает FAILURE
1178 Объявляет — bool updateFormat = false;
1179 Если ( fabs( description.mSampleRate - (Float64)sampleRate ) > 1.0 )
1180   Записывает в description.mSampleRate значение (Float64) sampleRate
1181   Записывает в updateFormat значение true
1184 Если ( description.mFormatID != kAudioFormatLinearPCM )
1185   Записывает в description.mFormatID значение kAudioFormatLinearPCM
1186   Записывает в updateFormat значение true
1189 Если ( updateFormat )
1190   Записывает в result значение AudioObjectSetPropertyData( id, &property, 0, NULL, dataSize, &description )
1191   Если ( result != noErr )
1192     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting sample rate or data format for device (" << device << ")."
1193     Записывает в errorText_ значение errorStream_.str()
1194     Возвращает FAILURE
1199 Записывает в property.mSelector значение kAudioStreamPropertyPhysicalFormat
1200 Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &description )
1201 Если ( result != noErr )
1202   Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting stream physical format for device (" << device << ")."
1203   Записывает в errorText_ значение errorStream_.str()
1204   Возвращает FAILURE
1213 Если ( description.mFormatID != kAudioFormatLinearPCM || description.mBitsPerChannel < 16 )
1214   Записывает в description.mFormatID значение kAudioFormatLinearPCM
1216   Объявляет — AudioStreamBasicDescription testDescription = description;
1217   Объявляет — UInt32 formatFlags;
1220   Объявляет — std::vector< std::pair<UInt32, UInt32> > physicalFormats;
1221   Записывает в formatFlags значение (description.mFormatFlags | kLinearPCMFormatFlagIsFloat) & ~kLinearPCMFormatFlagIsSignedInteger
1222   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 32, formatFlags ) )
1223   Записывает в formatFlags значение (description.mFormatFlags | kLinearPCMFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked) & ~kLinearPCMFormatFlagIsFloat
1224   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 32, formatFlags ) )
1225   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 24, formatFlags ) )
1226   Обновляет formatFlags операцией &= с ~( kAudioFormatFlagIsPacked | kAudioFormatFlagIsAlignedHigh )
1227   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 24.2, formatFlags ) )
1228   Обновляет formatFlags операцией |= с kAudioFormatFlagIsAlignedHigh
1229   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 24.4, formatFlags ) )
1230   Записывает в formatFlags значение (description.mFormatFlags | kLinearPCMFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked) & ~kLinearPCMFormatFlagIsFloat
1231   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 16, formatFlags ) )
1232   Вызывает physicalFormats.push_back( std::pair<Float32, UInt32>( 8, formatFlags ) )
1234   Объявляет — bool setPhysicalFormat = false;
1235   Цикл — for( unsigned int i=0; i<physicalFormats.size(); i++ )
1236     Записывает в testDescription значение description
1237     Записывает в testDescription.mBitsPerChannel значение (UInt32) physicalFormats[i].first
1238     Записывает в testDescription.mFormatFlags значение physicalFormats[i].second
1239     Если ( (24 == (UInt32)physicalFormats[i].first) && ~( physicalFormats[i].second & kAudioFormatFlagIsPacked ) )
1240       Записывает в testDescription.mBytesPerFrame значение 4 * testDescription.mChannelsPerFrame
1241     Иначе
1242       Записывает в testDescription.mBytesPerFrame значение testDescription.mBitsPerChannel/8 * testDescription.mChannelsPerFrame
1243     Записывает в testDescription.mBytesPerPacket значение testDescription.mBytesPerFrame * testDescription.mFramesPerPacket
1244     Записывает в result значение AudioObjectSetPropertyData( id, &property, 0, NULL, dataSize, &testDescription )
1245     Если ( result == noErr )
1246       Записывает в setPhysicalFormat значение true
1252       Выходит из ближайшего цикла или switch — break;
1256   Если ( !setPhysicalFormat )
1257     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") setting physical data format for device (" << device << ")."
1258     Записывает в errorText_ значение errorStream_.str()
1259     Возвращает FAILURE
1264 Объявляет — UInt32 latency;
1265 Записывает в dataSize значение sizeof( UInt32 )
1266 Записывает в property.mSelector значение kAudioDevicePropertyLatency
1267 Если ( AudioObjectHasProperty( id, &property ) == true )
1268   Записывает в result значение AudioObjectGetPropertyData( id, &property, 0, NULL, &dataSize, &latency )
1269   Если ( result == kAudioHardwareNoError )
1269     Записывает в stream_.latency[ mode ] значение latency
1270   Иначе
1271     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error (" << getErrorCode( result ) << ") getting device latency for device (" << device << ")."
1272     Записывает в errorText_ значение errorStream_.str()
1273     Вызывает error( RtAudioError::WARNING )
1280 Записывает в stream_.doByteSwap[mode] значение false
1284 Записывает в stream_.userFormat значение format
1285 Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT32
1287 Если ( streamCount == 1 )
1288   Записывает в stream_.nDeviceChannels[mode] значение description.mChannelsPerFrame
1289 Иначе
1290   Записывает в stream_.nDeviceChannels[mode] значение channels
1291 Записывает в stream_.nUserChannels[mode] значение channels
1292 Записывает в stream_.channelOffset[mode] значение channelOffset
1293 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
1293   Записывает в stream_.userInterleaved значение false
1294 Иначе
1294   Записывает в stream_.userInterleaved значение true
1295 Записывает в stream_.deviceInterleaved[mode] значение true
1296 Если ( monoMode == true )
1296   Записывает в stream_.deviceInterleaved[mode] значение false
1299 Записывает в stream_.doConvertBuffer[mode] значение false
1300 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
1301   Записывает в stream_.doConvertBuffer[mode] значение true
1302 Если ( stream_.nUserChannels[mode] < stream_.nDeviceChannels[mode] )
1303   Записывает в stream_.doConvertBuffer[mode] значение true
1304 Если ( streamCount == 1 )
1305   Если ( stream_.nUserChannels[mode] > 1 && stream_.userInterleaved != stream_.deviceInterleaved[mode] )
1307     Записывает в stream_.doConvertBuffer[mode] значение true
1309 Иначе
1309   Если ( monoMode && stream_.userInterleaved )
1310     Записывает в stream_.doConvertBuffer[mode] значение true
1313 Объявляет — CoreHandle *handle = 0;
1314 Если ( stream_.apiHandle == 0 )
1315   Защищённый блок — try
1316     Записывает в handle значение new CoreHandle
1318     Обработчик исключения — catch ( std::bad_alloc& )
1319       Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: error allocating CoreHandle memory."
1320       Переходит к метке — goto error;
1323   Если ( pthread_cond_init( &handle->condition, NULL ) )
1324     Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: error initializing pthread condition variable."
1325     Переходит к метке — goto error;
1327   Записывает в stream_.apiHandle значение (void *) handle
1329 Иначе
1330   Записывает в handle значение (CoreHandle *) stream_.apiHandle
1331 Записывает в handle->iStream[mode] значение firstStream
1332 Записывает в handle->nStreams[mode] значение streamCount
1333 Записывает в handle->id[mode] значение id
1336 Объявляет — unsigned long bufferBytes;
1337 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
1339 Записывает в stream_.userBuffer[mode] значение (char *) malloc( bufferBytes * sizeof(char) )
1340 Вызывает memset( stream_.userBuffer[mode], 0, bufferBytes * sizeof(char) )
1341 Если ( stream_.userBuffer[mode] == NULL )
1342   Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: error allocating user buffer memory."
1343   Переходит к метке — goto error;
1349 Если ( stream_.doConvertBuffer[mode] && handle->nStreams[mode] > 1 )
1351   Объявляет — bool makeBuffer = true;
1352   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
1353   Если ( mode == INPUT )
1354     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
1355       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
1356       Если ( bufferBytes <= bytesOut )
1356         Записывает в makeBuffer значение false
1360   Если ( makeBuffer )
1361     Обновляет bufferBytes операцией *= с *bufferSize
1362     Если ( stream_.deviceBuffer )
1362       Вызывает free( stream_.deviceBuffer )
1363     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
1364     Если ( stream_.deviceBuffer == NULL )
1365       Записывает в errorText_ значение "RtApiCore::probeDeviceOpen: error allocating device buffer memory."
1366       Переходит к метке — goto error;
1371 Записывает в stream_.sampleRate значение sampleRate
1372 Записывает в stream_.device[mode] значение device
1373 Записывает в stream_.state значение STREAM_STOPPED
1374 Записывает в stream_.callbackInfo.object значение (void *) this
1377 Если ( stream_.doConvertBuffer[mode] )
1378   Если ( streamCount > 1 )
1378     Вызывает setConvertInfo( mode, 0 )
1379   Иначе
1379     Вызывает setConvertInfo( mode, channelOffset )
1382 Если ( mode == INPUT && stream_.mode == OUTPUT && stream_.device[0] == device )
1384   Записывает в stream_.mode значение DUPLEX
1385 Иначе
1386   Ветка препроцессора — #if defined( MAC_OS_X_VERSION_10_5 ) && ( MAC_OS_X_VERSION_MIN_REQUIRED >= MAC_OS_X_VERSION_10_5 )
1387     Записывает в result значение AudioDeviceCreateIOProcID( id, callbackHandler, (void *) &stream_.callbackInfo, &handle->procId[mode] )
1388     Ветка препроцессора — #else
1390       Записывает в result значение AudioDeviceAddIOProc( id, callbackHandler, (void *) &stream_.callbackInfo )
1392   Если ( result != noErr )
1393     Операция — errorStream_ << "RtApiCore::probeDeviceOpen: system error setting callback for device (" << device << ")."
1394     Записывает в errorText_ значение errorStream_.str()
1395     Переходит к метке — goto error;
1397   Если ( stream_.mode == OUTPUT && mode == INPUT )
1398     Записывает в stream_.mode значение DUPLEX
1399   Иначе
1400     Записывает в stream_.mode значение mode
1404 Записывает в property.mSelector значение kAudioDeviceProcessorOverload
1405 Записывает в property.mScope значение kAudioObjectPropertyScopeGlobal
1406 Записывает в result значение AudioObjectAddPropertyListener( id, &property, xrunListener, (void *) handle )
1408 Возвращает SUCCESS
1410 Операция — error: if ( handle ) { pthread_cond_destroy( &handle->condition ); delete handle; stream_.apiHandle = 0; }
1417 Цикл — for ( int i=0; i<2; i++ )
1418   Если ( stream_.userBuffer[i] )
1419     Вызывает free( stream_.userBuffer[i] )
1420     Записывает в stream_.userBuffer[i] значение 0
1424 Если ( stream_.deviceBuffer )
1425   Вызывает free( stream_.deviceBuffer )
1426   Записывает в stream_.deviceBuffer значение 0
1429 Записывает в stream_.state значение STREAM_CLOSED
1430 Возвращает FAILURE
```

<a id="sym-1177848"></a>

## RtApiCore::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1433 · function

```
void RtApiCore::closeStream(void)
```

AST · строки 1433–1507

```
1435 Если ( stream_.state == STREAM_CLOSED )
1436   Записывает в errorText_ значение "RtApiCore::closeStream(): no open stream to close!"
1437   Вызывает error( RtAudioError::WARNING )
1438   Завершает вызов без значения
1441 Объявляет — CoreHandle *handle = (CoreHandle *) stream_.apiHandle;
1442 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
1443   Если (handle)
1444     Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
1448     Записывает в property.mSelector значение kAudioDeviceProcessorOverload
1449     Записывает в property.mScope значение kAudioObjectPropertyScopeGlobal
1450     Если (AudioObjectRemovePropertyListener( handle->id[0], &property, xrunListener, (void *) handle ) != noErr)
1451       Записывает в errorText_ значение "RtApiCore::closeStream(): error removing property listener!"
1452       Вызывает error( RtAudioError::WARNING )
1455   Если ( stream_.state == STREAM_RUNNING )
1456     Вызывает AudioDeviceStop( handle->id[0], callbackHandler )
1457   Ветка препроцессора — #if defined( MAC_OS_X_VERSION_10_5 ) && ( MAC_OS_X_VERSION_MIN_REQUIRED >= MAC_OS_X_VERSION_10_5 )
1458     Вызывает AudioDeviceDestroyIOProcID( handle->id[0], handle->procId[0] )
1459     Ветка препроцессора — #else
1461       Вызывает AudioDeviceRemoveIOProc( handle->id[0], callbackHandler )
1465 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && stream_.device[0] != stream_.device[1] ) )
1466   Если (handle)
1467     Объявляет — AudioObjectPropertyAddress property = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
1471     Записывает в property.mSelector значение kAudioDeviceProcessorOverload
1472     Записывает в property.mScope значение kAudioObjectPropertyScopeGlobal
1473     Если (AudioObjectRemovePropertyListener( handle->id[1], &property, xrunListener, (void *) handle ) != noErr)
1474       Записывает в errorText_ значение "RtApiCore::closeStream(): error removing property listener!"
1475       Вызывает error( RtAudioError::WARNING )
1478   Если ( stream_.state == STREAM_RUNNING )
1479     Вызывает AudioDeviceStop( handle->id[1], callbackHandler )
1480   Ветка препроцессора — #if defined( MAC_OS_X_VERSION_10_5 ) && ( MAC_OS_X_VERSION_MIN_REQUIRED >= MAC_OS_X_VERSION_10_5 )
1481     Вызывает AudioDeviceDestroyIOProcID( handle->id[1], handle->procId[1] )
1482     Ветка препроцессора — #else
1484       Вызывает AudioDeviceRemoveIOProc( handle->id[1], callbackHandler )
1488 Цикл — for ( int i=0; i<2; i++ )
1489   Если ( stream_.userBuffer[i] )
1490     Вызывает free( stream_.userBuffer[i] )
1491     Записывает в stream_.userBuffer[i] значение 0
1495 Если ( stream_.deviceBuffer )
1496   Вызывает free( stream_.deviceBuffer )
1497   Записывает в stream_.deviceBuffer значение 0
1501 Вызывает pthread_cond_destroy( &handle->condition )
1502 Операция — delete handle
1503 Записывает в stream_.apiHandle значение 0
1505 Записывает в stream_.mode значение UNINITIALIZED
1506 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177849"></a>

## RtApiCore::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1509 · function

```
void RtApiCore::startStream(void)
```

AST · строки 1509–1548

```
1511 Вызывает verifyStream()
1512 Если ( stream_.state == STREAM_RUNNING )
1513   Записывает в errorText_ значение "RtApiCore::startStream(): the stream is already running!"
1514   Вызывает error( RtAudioError::WARNING )
1515   Завершает вызов без значения
1518 Объявляет — OSStatus result = noErr;
1519 Объявляет — CoreHandle *handle = (CoreHandle *) stream_.apiHandle;
1520 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
1522   Записывает в result значение AudioDeviceStart( handle->id[0], callbackHandler )
1523   Если ( result != noErr )
1524     Операция — errorStream_ << "RtApiCore::startStream: system error (" << getErrorCode( result ) << ") starting callback procedure on device (" << stream_.device[0] << ")."
1525     Записывает в errorText_ значение errorStream_.str()
1526     Переходит к метке — goto unlock;
1530 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && stream_.device[0] != stream_.device[1] ) )
1533   Записывает в result значение AudioDeviceStart( handle->id[1], callbackHandler )
1534   Если ( result != noErr )
1535     Операция — errorStream_ << "RtApiCore::startStream: system error starting input callback procedure on device (" << stream_.device[1] << ")."
1536     Записывает в errorText_ значение errorStream_.str()
1537     Переходит к метке — goto unlock;
1541 Записывает в handle->drainCounter значение 0
1542 Записывает в handle->internalDrain значение false
1543 Записывает в stream_.state значение STREAM_RUNNING
1545 Операция — unlock: if ( result == noErr ) return;
1547 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177850"></a>

## RtApiCore::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1550 · function

```
void RtApiCore::stopStream(void)
```

AST · строки 1550–1591

```
1552 Вызывает verifyStream()
1553 Если ( stream_.state == STREAM_STOPPED )
1554   Записывает в errorText_ значение "RtApiCore::stopStream(): the stream is already stopped!"
1555   Вызывает error( RtAudioError::WARNING )
1556   Завершает вызов без значения
1559 Объявляет — OSStatus result = noErr;
1560 Объявляет — CoreHandle *handle = (CoreHandle *) stream_.apiHandle;
1561 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
1563   Если ( handle->drainCounter == 0 )
1564     Записывает в handle->drainCounter значение 2
1565     Вызывает pthread_cond_wait( &handle->condition, &stream_.mutex )
1568   Записывает в result значение AudioDeviceStop( handle->id[0], callbackHandler )
1569   Если ( result != noErr )
1570     Операция — errorStream_ << "RtApiCore::stopStream: system error (" << getErrorCode( result ) << ") stopping callback procedure on device (" << stream_.device[0] << ")."
1571     Записывает в errorText_ значение errorStream_.str()
1572     Переходит к метке — goto unlock;
1576 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && stream_.device[0] != stream_.device[1] ) )
1578   Записывает в result значение AudioDeviceStop( handle->id[1], callbackHandler )
1579   Если ( result != noErr )
1580     Операция — errorStream_ << "RtApiCore::stopStream: system error (" << getErrorCode( result ) << ") stopping input callback procedure on device (" << stream_.device[1] << ")."
1581     Записывает в errorText_ значение errorStream_.str()
1582     Переходит к метке — goto unlock;
1586 Записывает в stream_.state значение STREAM_STOPPED
1588 Операция — unlock: if ( result == noErr ) return;
1590 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177851"></a>

## RtApiCore::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1593 · function

```
void RtApiCore::abortStream(void)
```

AST · строки 1593–1606

```
1595 Вызывает verifyStream()
1596 Если ( stream_.state == STREAM_STOPPED )
1597   Записывает в errorText_ значение "RtApiCore::abortStream(): the stream is already stopped!"
1598   Вызывает error( RtAudioError::WARNING )
1599   Завершает вызов без значения
1602 Объявляет — CoreHandle *handle = (CoreHandle *) stream_.apiHandle;
1603 Записывает в handle->drainCounter значение 2
1605 Вызывает stopStream()
```

<a id="sym-1177852"></a>

## coreStopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1613 · function

```
void * coreStopStream(void * ptr)
```

AST · строки 1613–1620

```
1615 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
1616 Объявляет — RtApiCore *object = (RtApiCore *) info->object;
1618 Вызывает object->stopStream()
1619 Вызывает pthread_exit( NULL )
```

<a id="sym-1177853"></a>

## RtApiCore::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1622 · function

```
bool RtApiCore::callbackEvent(AudioDeviceID deviceId,const AudioBufferList * inBufferList,const AudioBufferList * outBufferList)
```

AST · строки 1622–1880

```
1626 Если ( stream_.state == STREAM_STOPPED || stream_.state == STREAM_STOPPING )
1626   Возвращает SUCCESS
1627 Если ( stream_.state == STREAM_CLOSED )
1628   Записывает в errorText_ значение "RtApiCore::callbackEvent(): the stream is closed ... this shouldn't happen!"
1629   Вызывает error( RtAudioError::WARNING )
1630   Возвращает FAILURE
1633 Объявляет — CallbackInfo *info = (CallbackInfo *) &stream_.callbackInfo;
1634 Объявляет — CoreHandle *handle = (CoreHandle *) stream_.apiHandle;
1637 Если ( handle->drainCounter > 3 )
1638   Объявляет — ThreadHandle threadId;
1640   Записывает в stream_.state значение STREAM_STOPPING
1641   Если ( handle->internalDrain == true )
1642     Вызывает pthread_create( &threadId, NULL, coreStopStream, info )
1643   Иначе
1644     Вызывает pthread_cond_signal( &handle->condition )
1645   Возвращает SUCCESS
1648 Объявляет — AudioDeviceID outputDevice = handle->id[0];
1653 Если ( handle->drainCounter == 0 && ( stream_.mode != DUPLEX || deviceId == outputDevice ) )
1654   Объявляет — RtAudioCallback callback = (RtAudioCallback) info->callback;
1655   Объявляет — double streamTime = getStreamTime();
1656   Объявляет — RtAudioStreamStatus status = 0;
1657   Если ( stream_.mode != INPUT && handle->xrun[0] == true )
1658     Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
1659     Записывает в handle->xrun[0] значение false
1661   Если ( stream_.mode != OUTPUT && handle->xrun[1] == true )
1662     Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
1663     Записывает в handle->xrun[1] значение false
1666   Объявляет — int cbReturnValue = callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, info->userData );
1668   Если ( cbReturnValue == 2 )
1669     Записывает в stream_.state значение STREAM_STOPPING
1670     Записывает в handle->drainCounter значение 2
1671     Вызывает abortStream()
1672     Возвращает SUCCESS
1674   Иначе
1674     Если ( cbReturnValue == 1 )
1675       Записывает в handle->drainCounter значение 1
1676       Записывает в handle->internalDrain значение true
1680 Если ( stream_.mode == OUTPUT || ( stream_.mode == DUPLEX && deviceId == outputDevice ) )
1682   Если ( handle->drainCounter > 1 )
1684     Если ( handle->nStreams[0] == 1 )
1685       Вызывает memset( outBufferList->mBuffers[handle->iStream[0]].mData, 0, outBufferList->mBuffers[handle->iStream[0]].mDataByteSize )
1689     Иначе
1690       Цикл — for ( unsigned int i=0; i<handle->nStreams[0]; i++ )
1691         Вызывает memset( outBufferList->mBuffers[handle->iStream[0]+i].mData, 0, outBufferList->mBuffers[handle->iStream[0]+i].mDataByteSize )
1697   Иначе
1697     Если ( handle->nStreams[0] == 1 )
1698       Если ( stream_.doConvertBuffer[0] )
1699         Вызывает convertBuffer( (char *) outBufferList->mBuffers[handle->iStream[0]].mData, stream_.userBuffer[0], stream_.convertInfo[0] )
1702       Иначе
1703         Вызывает memcpy( outBufferList->mBuffers[handle->iStream[0]].mData, stream_.userBuffer[0], outBufferList->mBuffers[handle->iStream[0]].mDataByteSize )
1708     Иначе
1709       Объявляет — Float32 *inBuffer = (Float32 *) stream_.userBuffer[0];
1710       Если ( stream_.doConvertBuffer[0] )
1711         Вызывает convertBuffer( stream_.deviceBuffer, stream_.userBuffer[0], stream_.convertInfo[0] )
1712         Записывает в inBuffer значение (Float32 *) stream_.deviceBuffer
1715       Если ( stream_.deviceInterleaved[0] == false )
1716         Объявляет — UInt32 bufferBytes = outBufferList->mBuffers[handle->iStream[0]].mDataByteSize;
1717         Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[0]; i++ )
1718           Вызывает memcpy( outBufferList->mBuffers[handle->iStream[0]+i].mData, (void *)&inBuffer[i*stream_.bufferSize], bufferBytes )
1722       Иначе
1723         Объявляет — UInt32 streamChannels, channelsLeft, inJump, outJump, inOffset;
1724         Объявляет — Float32 *out, *in;
1726         Объявляет — bool inInterleaved = ( stream_.userInterleaved ) ? true : false;
1727         Объявляет — UInt32 inChannels = stream_.nUserChannels[0];
1728         Если ( stream_.doConvertBuffer[0] )
1729           Записывает в inInterleaved значение true
1730           Записывает в inChannels значение stream_.nDeviceChannels[0]
1733         Если ( inInterleaved )
1733           Записывает в inOffset значение 1
1734         Иначе
1734           Записывает в inOffset значение stream_.bufferSize
1736         Записывает в channelsLeft значение inChannels
1737         Цикл — for ( unsigned int i=0; i<handle->nStreams[0]; i++ )
1738           Записывает в in значение inBuffer
1739           Записывает в out значение (Float32 *) outBufferList->mBuffers[handle->iStream[0]+i].mData
1740           Записывает в streamChannels значение outBufferList->mBuffers[handle->iStream[0]+i].mNumberChannels
1742           Записывает в outJump значение 0
1744           Если ( i == 0 && stream_.channelOffset[0] > 0 )
1745             Обновляет streamChannels операцией -= с stream_.channelOffset[0]
1746             Записывает в outJump значение stream_.channelOffset[0]
1747             Обновляет out операцией += с outJump
1751           Если ( streamChannels > channelsLeft )
1752             Записывает в outJump значение streamChannels - channelsLeft
1753             Записывает в streamChannels значение channelsLeft
1757           Если ( inInterleaved )
1758             Записывает в inJump значение inChannels
1759             Обновляет in операцией += с inChannels - channelsLeft
1761           Иначе
1762             Записывает в inJump значение 1
1763             Обновляет in операцией += с (inChannels - channelsLeft) * inOffset
1766           Цикл — for ( unsigned int i2=0; i2<stream_.bufferSize; i2++ )
1767             Цикл — for ( unsigned int j=0; j<streamChannels; j++ )
1768               Записывает в *out++ значение in[j*inOffset]
1770             Обновляет out операцией += с outJump
1771             Обновляет in операцией += с inJump
1773           Обновляет channelsLeft операцией -= с streamChannels
1780 Если ( handle->drainCounter )
1781   Операция — handle->drainCounter++
1782   Переходит к метке — goto unlock;
1785 Объявляет — AudioDeviceID inputDevice;
1786 Записывает в inputDevice значение handle->id[1]
1787 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && deviceId == inputDevice ) )
1789   Если ( handle->nStreams[1] == 1 )
1790     Если ( stream_.doConvertBuffer[1] )
1791       Вызывает convertBuffer( stream_.userBuffer[1], (char *) inBufferList->mBuffers[handle->iStream[1]].mData, stream_.convertInfo[1] )
1795     Иначе
1796       Вызывает memcpy( stream_.userBuffer[1], inBufferList->mBuffers[handle->iStream[1]].mData, inBufferList->mBuffers[handle->iStream[1]].mDataByteSize )
1801   Иначе
1802     Объявляет — Float32 *outBuffer = (Float32 *) stream_.userBuffer[1];
1803     Если ( stream_.doConvertBuffer[1] )
1803       Записывает в outBuffer значение (Float32 *) stream_.deviceBuffer
1805     Если ( stream_.deviceInterleaved[1] == false )
1806       Объявляет — UInt32 bufferBytes = inBufferList->mBuffers[handle->iStream[1]].mDataByteSize;
1807       Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[1]; i++ )
1808         Вызывает memcpy( (void *)&outBuffer[i*stream_.bufferSize], inBufferList->mBuffers[handle->iStream[1]+i].mData, bufferBytes )
1812     Иначе
1813       Объявляет — UInt32 streamChannels, channelsLeft, inJump, outJump, outOffset;
1814       Объявляет — Float32 *out, *in;
1816       Объявляет — bool outInterleaved = ( stream_.userInterleaved ) ? true : false;
1817       Объявляет — UInt32 outChannels = stream_.nUserChannels[1];
1818       Если ( stream_.doConvertBuffer[1] )
1819         Записывает в outInterleaved значение true
1820         Записывает в outChannels значение stream_.nDeviceChannels[1]
1823       Если ( outInterleaved )
1823         Записывает в outOffset значение 1
1824       Иначе
1824         Записывает в outOffset значение stream_.bufferSize
1826       Записывает в channelsLeft значение outChannels
1827       Цикл — for ( unsigned int i=0; i<handle->nStreams[1]; i++ )
1828         Записывает в out значение outBuffer
1829         Записывает в in значение (Float32 *) inBufferList->mBuffers[handle->iStream[1]+i].mData
1830         Записывает в streamChannels значение inBufferList->mBuffers[handle->iStream[1]+i].mNumberChannels
1832         Записывает в inJump значение 0
1834         Если ( i == 0 && stream_.channelOffset[1] > 0 )
1835           Обновляет streamChannels операцией -= с stream_.channelOffset[1]
1836           Записывает в inJump значение stream_.channelOffset[1]
1837           Обновляет in операцией += с inJump
1841         Если ( streamChannels > channelsLeft )
1842           Записывает в inJump значение streamChannels - channelsLeft
1843           Записывает в streamChannels значение channelsLeft
1847         Если ( outInterleaved )
1848           Записывает в outJump значение outChannels
1849           Обновляет out операцией += с outChannels - channelsLeft
1851         Иначе
1852           Записывает в outJump значение 1
1853           Обновляет out операцией += с (outChannels - channelsLeft) * outOffset
1856         Цикл — for ( unsigned int i2=0; i2<stream_.bufferSize; i2++ )
1857           Цикл — for ( unsigned int j=0; j<streamChannels; j++ )
1858             Записывает в out[j*outOffset] значение *in++
1860           Обновляет out операцией += с outJump
1861           Обновляет in операцией += с inJump
1863         Обновляет channelsLeft операцией -= с streamChannels
1867     Если ( stream_.doConvertBuffer[1] )
1868       Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
1875 Операция — unlock: //MUTEX_UNLOCK( &stream_.mutex ); RtApi::tickStreamTime();
1879 Возвращает SUCCESS
```

<a id="sym-1177854"></a>

## RtApiCore::getErrorCode

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1882 · function

```
const char * RtApiCore::getErrorCode(OSStatus code)
```

AST · строки 1882–1922

```
1884 Выбор ветви — switch( code )
1886   Ветка kAudioHardwareNotRunningError
1887     Возвращает "kAudioHardwareNotRunningError"
1889   Ветка kAudioHardwareUnspecifiedError
1890     Возвращает "kAudioHardwareUnspecifiedError"
1892   Ветка kAudioHardwareUnknownPropertyError
1893     Возвращает "kAudioHardwareUnknownPropertyError"
1895   Ветка kAudioHardwareBadPropertySizeError
1896     Возвращает "kAudioHardwareBadPropertySizeError"
1898   Ветка kAudioHardwareIllegalOperationError
1899     Возвращает "kAudioHardwareIllegalOperationError"
1901   Ветка kAudioHardwareBadObjectError
1902     Возвращает "kAudioHardwareBadObjectError"
1904   Ветка kAudioHardwareBadDeviceError
1905     Возвращает "kAudioHardwareBadDeviceError"
1907   Ветка kAudioHardwareBadStreamError
1908     Возвращает "kAudioHardwareBadStreamError"
1910   Ветка kAudioHardwareUnsupportedOperationError
1911     Возвращает "kAudioHardwareUnsupportedOperationError"
1913   Ветка kAudioDeviceUnsupportedFormatError
1914     Возвращает "kAudioDeviceUnsupportedFormatError"
1916   Ветка kAudioDevicePermissionsError
1917     Возвращает "kAudioDevicePermissionsError"
1919   Ветка default
1920     Возвращает "CoreAudio unknown error"
```

<a id="sym-1177855"></a>

## JackHandle::JackHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1973 · function

```
JackHandle::JackHandle()
```

AST · строки 1973–1974

```
1974 Инициализирует — :client(0), drainCounter(0), internalDrain(false)
1974 Записывает в ports[0] значение 0
1974 Записывает в ports[1] значение 0
1974 Записывает в xrun[0] значение false
1974 Записывает в xrun[1] значение false
```

<a id="sym-1177856"></a>

## jackSilentError

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1978 · function

```
void jackSilentError(const char *)
```

Границы Ctags · строки 1978–1978

```
1978 Пустое тело функции.
```

<a id="sym-1177857"></a>

## RtApiJack::RtApiJack

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1981 · function

```
RtApiJack::RtApiJack()
```

AST · строки 1981–1988

```
1982 Инициализирует — :shouldAutoconnect_(true)
1984 Ветка препроцессора — #if !defined(__RTAUDIO_DEBUG__)
1986   Вызывает jack_set_error_function( &jackSilentError )
```

<a id="sym-1177858"></a>

## RtApiJack::~RtApiJack

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1990 · function

```
RtApiJack::~RtApiJack()
```

AST · строки 1990–1993

```
1992 Если ( stream_.state != STREAM_CLOSED )
1992   Вызывает closeStream()
```

<a id="sym-1177859"></a>

## RtApiJack::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 1995 · function

```
unsigned int RtApiJack::getDeviceCount(void)
```

AST · строки 1995–2026

```
1998 Объявляет — jack_options_t options = (jack_options_t) ( JackNoStartServer );
1999 Объявляет — jack_status_t *status = NULL;
2000 Объявляет — jack_client_t *client = jack_client_open( "RtApiJackCount", options, status );
2001 Если ( client == 0 )
2001   Возвращает 0
2003 Объявляет — const char **ports;
2004 Объявляет — std::string port, previousPort;
2005 Объявляет — unsigned int nChannels = 0, nDevices = 0;
2006 Записывает в ports значение jack_get_ports( client, NULL, NULL, 0 )
2007 Если ( ports )
2009   Объявляет — size_t iColon = 0;
2010   Тело цикла — do
2011     Записывает в port значение (char *) ports[ nChannels ]
2012     Записывает в iColon значение port.find(":")
2013     Если ( iColon != std::string::npos )
2014       Записывает в port значение port.substr( 0, iColon + 1 )
2015       Если ( port != previousPort )
2016         Операция — nDevices++
2017         Записывает в previousPort значение port
2010   Условие продолжения — ( ports[++nChannels] )
2021   Вызывает free( ports )
2024 Вызывает jack_client_close( client )
2025 Возвращает nDevices
```

<a id="sym-1177860"></a>

## RtApiJack::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2028 · function

```
RtAudio::DeviceInfo RtApiJack::getDeviceInfo(unsigned int device)
```

AST · строки 2028–2119

```
2030 Объявляет — RtAudio::DeviceInfo info;
2031 Записывает в info.probed значение false
2033 Объявляет — jack_options_t options = (jack_options_t) ( JackNoStartServer );
2034 Объявляет — jack_status_t *status = NULL;
2035 Объявляет — jack_client_t *client = jack_client_open( "RtApiJackInfo", options, status );
2036 Если ( client == 0 )
2037   Записывает в errorText_ значение "RtApiJack::getDeviceInfo: Jack server not found or connection error!"
2038   Вызывает error( RtAudioError::WARNING )
2039   Возвращает info
2042 Объявляет — const char **ports;
2043 Объявляет — std::string port, previousPort;
2044 Объявляет — unsigned int nPorts = 0, nDevices = 0;
2045 Записывает в ports значение jack_get_ports( client, NULL, NULL, 0 )
2046 Если ( ports )
2048   Объявляет — size_t iColon = 0;
2049   Тело цикла — do
2050     Записывает в port значение (char *) ports[ nPorts ]
2051     Записывает в iColon значение port.find(":")
2052     Если ( iColon != std::string::npos )
2053       Записывает в port значение port.substr( 0, iColon )
2054       Если ( port != previousPort )
2055         Если ( nDevices == device )
2055           Записывает в info.name значение port
2056         Операция — nDevices++
2057         Записывает в previousPort значение port
2049   Условие продолжения — ( ports[++nPorts] )
2061   Вызывает free( ports )
2064 Если ( device >= nDevices )
2065   Вызывает jack_client_close( client )
2066   Записывает в errorText_ значение "RtApiJack::getDeviceInfo: device ID is invalid!"
2067   Вызывает error( RtAudioError::INVALID_USE )
2068   Возвращает info
2072 Вызывает info.sampleRates.clear()
2074 Записывает в info.preferredSampleRate значение jack_get_sample_rate( client )
2075 Вызывает info.sampleRates.push_back( info.preferredSampleRate )
2079 Объявляет — unsigned int nChannels = 0;
2080 Записывает в ports значение jack_get_ports( client, info.name.c_str(), NULL, JackPortIsInput )
2081 Если ( ports )
2082   Цикл с условием — while ( ports[ nChannels ] )
2082     Операция — nChannels++
2083   Вызывает free( ports )
2084   Записывает в info.outputChannels значение nChannels
2088 Записывает в nChannels значение 0
2089 Записывает в ports значение jack_get_ports( client, info.name.c_str(), NULL, JackPortIsOutput )
2090 Если ( ports )
2091   Цикл с условием — while ( ports[ nChannels ] )
2091     Операция — nChannels++
2092   Вызывает free( ports )
2093   Записывает в info.inputChannels значение nChannels
2096 Если ( info.outputChannels == 0 && info.inputChannels == 0 )
2097   Вызывает jack_client_close(client)
2098   Записывает в errorText_ значение "RtApiJack::getDeviceInfo: error determining Jack input/output channels!"
2099   Вызывает error( RtAudioError::WARNING )
2100   Возвращает info
2104 Если ( info.outputChannels > 0 && info.inputChannels > 0 )
2105   Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
2108 Записывает в info.nativeFormats значение RTAUDIO_FLOAT32
2111 Если ( device == 0 && info.outputChannels > 0 )
2112   Записывает в info.isDefaultOutput значение true
2113 Если ( device == 0 && info.inputChannels > 0 )
2114   Записывает в info.isDefaultInput значение true
2116 Вызывает jack_client_close(client)
2117 Записывает в info.probed значение true
2118 Возвращает info
```

<a id="sym-1177861"></a>

## jackCallbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2121 · function

```
int jackCallbackHandler(jack_nframes_t nframes,void * infoPointer)
```

AST · строки 2121–2129

```
2123 Объявляет — CallbackInfo *info = (CallbackInfo *) infoPointer;
2125 Объявляет — RtApiJack *object = (RtApiJack *) info->object;
2126 Если ( object->callbackEvent( (unsigned long) nframes ) == false )
2126   Возвращает 1
2128 Возвращает 0
```

<a id="sym-1177862"></a>

## jackCloseStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2135 · function

```
void * jackCloseStream(void * ptr)
```

AST · строки 2135–2143

```
2137 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
2138 Объявляет — RtApiJack *object = (RtApiJack *) info->object;
2140 Вызывает object->closeStream()
2142 Вызывает pthread_exit( NULL )
```

<a id="sym-1177863"></a>

## jackShutdown

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2144 · function

```
void jackShutdown(void * infoPointer)
```

AST · строки 2144–2159

```
2146 Объявляет — CallbackInfo *info = (CallbackInfo *) infoPointer;
2147 Объявляет — RtApiJack *object = (RtApiJack *) info->object;
2154 Если ( object->isStreamRunning() == false )
2154   Завершает вызов без значения
2156 Объявляет — ThreadHandle threadId;
2157 Вызывает pthread_create( &threadId, NULL, jackCloseStream, info )
2158 Операция — std::cerr << "\nRtApiJack: the Jack server is shutting down this client ... stream stopped and closed!!\n" << std::endl
```

<a id="sym-1177864"></a>

## jackXrun

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2161 · function

```
int jackXrun(void * infoPointer)
```

AST · строки 2161–2169

```
2163 Объявляет — JackHandle *handle = (JackHandle *) infoPointer;
2165 Если ( handle->ports[0] )
2165   Записывает в handle->xrun[0] значение true
2166 Если ( handle->ports[1] )
2166   Записывает в handle->xrun[1] значение true
2168 Возвращает 0
```

<a id="sym-1177865"></a>

## RtApiJack::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2171 · function

```
bool RtApiJack::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 2171–2422

```
2176 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2179 Объявляет — jack_client_t *client = 0;
2180 Если ( mode == OUTPUT || ( mode == INPUT && stream_.mode != OUTPUT ) )
2181   Объявляет — jack_options_t jackoptions = (jack_options_t) ( JackNoStartServer );
2182   Объявляет — jack_status_t *status = NULL;
2183   Если ( options && !options->streamName.empty() )
2184     Записывает в client значение jack_client_open( options->streamName.c_str(), jackoptions, status )
2185   Иначе
2186     Записывает в client значение jack_client_open( "RtApiJack", jackoptions, status )
2187   Если ( client == 0 )
2188     Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: Jack server not found or connection error!"
2189     Вызывает error( RtAudioError::WARNING )
2190     Возвращает FAILURE
2193 Иначе
2195   Записывает в client значение handle->client
2198 Объявляет — const char **ports;
2199 Объявляет — std::string port, previousPort, deviceName;
2200 Объявляет — unsigned int nPorts = 0, nDevices = 0;
2201 Записывает в ports значение jack_get_ports( client, NULL, NULL, 0 )
2202 Если ( ports )
2204   Объявляет — size_t iColon = 0;
2205   Тело цикла — do
2206     Записывает в port значение (char *) ports[ nPorts ]
2207     Записывает в iColon значение port.find(":")
2208     Если ( iColon != std::string::npos )
2209       Записывает в port значение port.substr( 0, iColon )
2210       Если ( port != previousPort )
2211         Если ( nDevices == device )
2211           Записывает в deviceName значение port
2212         Операция — nDevices++
2213         Записывает в previousPort значение port
2205   Условие продолжения — ( ports[++nPorts] )
2217   Вызывает free( ports )
2220 Если ( device >= nDevices )
2221   Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: device ID is invalid!"
2222   Возвращает FAILURE
2227 Объявляет — unsigned int nChannels = 0;
2228 Объявляет — unsigned long flag = JackPortIsInput;
2229 Если ( mode == INPUT )
2229   Записывает в flag значение JackPortIsOutput
2230 Записывает в ports значение jack_get_ports( client, deviceName.c_str(), NULL, flag )
2231 Если ( ports )
2232   Цикл с условием — while ( ports[ nChannels ] )
2232     Операция — nChannels++
2233   Вызывает free( ports )
2237 Если ( nChannels < (channels + firstChannel) )
2238   Операция — errorStream_ << "RtApiJack::probeDeviceOpen: requested number of channels (" << channels << ") + offset (" << firstChannel << ") not found for specified device (" << device << ":" << deviceName << ")."
2239   Записывает в errorText_ значение errorStream_.str()
2240   Возвращает FAILURE
2244 Объявляет — unsigned int jackRate = jack_get_sample_rate( client );
2245 Если ( sampleRate != jackRate )
2246   Вызывает jack_client_close( client )
2247   Операция — errorStream_ << "RtApiJack::probeDeviceOpen: the requested sample rate (" << sampleRate << ") is different than the JACK server rate (" << jackRate << ")."
2248   Записывает в errorText_ значение errorStream_.str()
2249   Возвращает FAILURE
2251 Записывает в stream_.sampleRate значение jackRate
2254 Записывает в ports значение jack_get_ports( client, deviceName.c_str(), NULL, flag )
2255 Если ( ports[ firstChannel ] )
2257   Объявляет — jack_latency_callback_mode_t cbmode = (mode == INPUT ? JackCaptureLatency : JackPlaybackLatency);
2259   Объявляет — jack_latency_range_t latrange;
2259   Записывает в latrange.min значение latrange.max = 0
2261   Вызывает jack_port_get_latency_range( jack_port_by_name( client, ports[firstChannel] ), cbmode, &latrange )
2263   Записывает в stream_.latency[mode] значение latrange.min
2266 Вызывает free( ports )
2269 Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT32
2270 Записывает в stream_.userFormat значение format
2272 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
2272   Записывает в stream_.userInterleaved значение false
2273 Иначе
2273   Записывает в stream_.userInterleaved значение true
2276 Записывает в stream_.deviceInterleaved[mode] значение false
2279 Записывает в stream_.doByteSwap[mode] значение false
2283 Записывает в stream_.bufferSize значение (int) jack_get_buffer_size( client )
2284 Записывает в *bufferSize значение stream_.bufferSize
2286 Записывает в stream_.nDeviceChannels[mode] значение channels
2287 Записывает в stream_.nUserChannels[mode] значение channels
2290 Записывает в stream_.doConvertBuffer[mode] значение false
2291 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
2292   Записывает в stream_.doConvertBuffer[mode] значение true
2293 Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
2295   Записывает в stream_.doConvertBuffer[mode] значение true
2298 Если ( handle == 0 )
2299   Защищённый блок — try
2300     Записывает в handle значение new JackHandle
2302     Обработчик исключения — catch ( std::bad_alloc& )
2303       Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: error allocating JackHandle memory."
2304       Переходит к метке — goto error;
2307   Если ( pthread_cond_init(&handle->condition, NULL) )
2308     Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: error initializing pthread condition variable."
2309     Переходит к метке — goto error;
2311   Записывает в stream_.apiHandle значение (void *) handle
2312   Записывает в handle->client значение client
2314 Записывает в handle->deviceName[mode] значение deviceName
2317 Объявляет — unsigned long bufferBytes;
2318 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
2319 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
2320 Если ( stream_.userBuffer[mode] == NULL )
2321   Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: error allocating user buffer memory."
2322   Переходит к метке — goto error;
2325 Если ( stream_.doConvertBuffer[mode] )
2327   Объявляет — bool makeBuffer = true;
2328   Если ( mode == OUTPUT )
2329     Записывает в bufferBytes значение stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] )
2330   Иначе
2331     Записывает в bufferBytes значение stream_.nDeviceChannels[1] * formatBytes( stream_.deviceFormat[1] )
2332     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
2333       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes(stream_.deviceFormat[0]);
2334       Если ( bufferBytes < bytesOut )
2334         Записывает в makeBuffer значение false
2338   Если ( makeBuffer )
2339     Обновляет bufferBytes операцией *= с *bufferSize
2340     Если ( stream_.deviceBuffer )
2340       Вызывает free( stream_.deviceBuffer )
2341     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
2342     Если ( stream_.deviceBuffer == NULL )
2343       Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: error allocating device buffer memory."
2344       Переходит к метке — goto error;
2350 Записывает в handle->ports[mode] значение (jack_port_t **) malloc ( sizeof (jack_port_t *) * channels )
2351 Если ( handle->ports[mode] == NULL )
2352   Записывает в errorText_ значение "RtApiJack::probeDeviceOpen: error allocating port memory."
2353   Переходит к метке — goto error;
2356 Записывает в stream_.device[mode] значение device
2357 Записывает в stream_.channelOffset[mode] значение firstChannel
2358 Записывает в stream_.state значение STREAM_STOPPED
2359 Записывает в stream_.callbackInfo.object значение (void *) this
2361 Если ( stream_.mode == OUTPUT && mode == INPUT )
2363   Записывает в stream_.mode значение DUPLEX
2364 Иначе
2365   Записывает в stream_.mode значение mode
2366   Вызывает jack_set_process_callback( handle->client, jackCallbackHandler, (void *) &stream_.callbackInfo )
2367   Вызывает jack_set_xrun_callback( handle->client, jackXrun, (void *) &handle )
2368   Вызывает jack_on_shutdown( handle->client, jackShutdown, (void *) &stream_.callbackInfo )
2372 Объявляет — char label[64];
2373 Если ( mode == OUTPUT )
2374   Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[0]; i++ )
2375     Вызывает snprintf( label, 64, "outport %d", i )
2376     Записывает в handle->ports[0][i] значение jack_port_register( handle->client, (const char *)label, JACK_DEFAULT_AUDIO_TYPE, JackPortIsOutput, 0 )
2380 Иначе
2381   Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[1]; i++ )
2382     Вызывает snprintf( label, 64, "inport %d", i )
2383     Записывает в handle->ports[1][i] значение jack_port_register( handle->client, (const char *)label, JACK_DEFAULT_AUDIO_TYPE, JackPortIsInput, 0 )
2391 Если ( stream_.doConvertBuffer[mode] )
2391   Вызывает setConvertInfo( mode, 0 )
2393 Если ( options && options->flags & RTAUDIO_JACK_DONT_CONNECT )
2393   Записывает в shouldAutoconnect_ значение false
2395 Возвращает SUCCESS
2397 Операция — error: if ( handle ) { pthread_cond_destroy( &handle->condition ); jack_client_close( handle->client ); if ( handle->ports[0] ) free( handle->ports[0] ); if ( handle->ports[1] ) free( handle->ports[1] ); delete handle; stream_.apiHandle = 0; }
2409 Цикл — for ( int i=0; i<2; i++ )
2410   Если ( stream_.userBuffer[i] )
2411     Вызывает free( stream_.userBuffer[i] )
2412     Записывает в stream_.userBuffer[i] значение 0
2416 Если ( stream_.deviceBuffer )
2417   Вызывает free( stream_.deviceBuffer )
2418   Записывает в stream_.deviceBuffer значение 0
2421 Возвращает FAILURE
```

<a id="sym-1177866"></a>

## RtApiJack::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2424 · function

```
void RtApiJack::closeStream(void)
```

AST · строки 2424–2463

```
2426 Если ( stream_.state == STREAM_CLOSED )
2427   Записывает в errorText_ значение "RtApiJack::closeStream(): no open stream to close!"
2428   Вызывает error( RtAudioError::WARNING )
2429   Завершает вызов без значения
2432 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2433 Если ( handle )
2435   Если ( stream_.state == STREAM_RUNNING )
2436     Вызывает jack_deactivate( handle->client )
2438   Вызывает jack_client_close( handle->client )
2441 Если ( handle )
2442   Если ( handle->ports[0] )
2442     Вызывает free( handle->ports[0] )
2443   Если ( handle->ports[1] )
2443     Вызывает free( handle->ports[1] )
2444   Вызывает pthread_cond_destroy( &handle->condition )
2445   Операция — delete handle
2446   Записывает в stream_.apiHandle значение 0
2449 Цикл — for ( int i=0; i<2; i++ )
2450   Если ( stream_.userBuffer[i] )
2451     Вызывает free( stream_.userBuffer[i] )
2452     Записывает в stream_.userBuffer[i] значение 0
2456 Если ( stream_.deviceBuffer )
2457   Вызывает free( stream_.deviceBuffer )
2458   Записывает в stream_.deviceBuffer значение 0
2461 Записывает в stream_.mode значение UNINITIALIZED
2462 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177867"></a>

## RtApiJack::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2465 · function

```
void RtApiJack::startStream(void)
```

AST · строки 2465–2537

```
2467 Вызывает verifyStream()
2468 Если ( stream_.state == STREAM_RUNNING )
2469   Записывает в errorText_ значение "RtApiJack::startStream(): the stream is already running!"
2470   Вызывает error( RtAudioError::WARNING )
2471   Завершает вызов без значения
2474 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2475 Объявляет — int result = jack_activate( handle->client );
2476 Если ( result )
2477   Записывает в errorText_ значение "RtApiJack::startStream(): unable to activate JACK client!"
2478   Переходит к метке — goto unlock;
2481 Объявляет — const char **ports;
2484 Если ( shouldAutoconnect_ && (stream_.mode == OUTPUT || stream_.mode == DUPLEX) )
2485   Записывает в result значение 1
2486   Записывает в ports значение jack_get_ports( handle->client, handle->deviceName[0].c_str(), NULL, JackPortIsInput)
2487   Если ( ports == NULL)
2488     Записывает в errorText_ значение "RtApiJack::startStream(): error determining available JACK input ports!"
2489     Переходит к метке — goto unlock;
2495   Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[0]; i++ )
2496     Записывает в result значение 1
2497     Если ( ports[ stream_.channelOffset[0] + i ] )
2498       Записывает в result значение jack_connect( handle->client, jack_port_name( handle->ports[0][i] ), ports[ stream_.channelOffset[0] + i ] )
2499     Если ( result )
2500       Вызывает free( ports )
2501       Записывает в errorText_ значение "RtApiJack::startStream(): error connecting output ports!"
2502       Переходит к метке — goto unlock;
2505   Вызывает free(ports)
2508 Если ( shouldAutoconnect_ && (stream_.mode == INPUT || stream_.mode == DUPLEX) )
2509   Записывает в result значение 1
2510   Записывает в ports значение jack_get_ports( handle->client, handle->deviceName[1].c_str(), NULL, JackPortIsOutput )
2511   Если ( ports == NULL)
2512     Записывает в errorText_ значение "RtApiJack::startStream(): error determining available JACK output ports!"
2513     Переходит к метке — goto unlock;
2517   Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[1]; i++ )
2518     Записывает в result значение 1
2519     Если ( ports[ stream_.channelOffset[1] + i ] )
2520       Записывает в result значение jack_connect( handle->client, ports[ stream_.channelOffset[1] + i ], jack_port_name( handle->ports[1][i] ) )
2521     Если ( result )
2522       Вызывает free( ports )
2523       Записывает в errorText_ значение "RtApiJack::startStream(): error connecting input ports!"
2524       Переходит к метке — goto unlock;
2527   Вызывает free(ports)
2530 Записывает в handle->drainCounter значение 0
2531 Записывает в handle->internalDrain значение false
2532 Записывает в stream_.state значение STREAM_RUNNING
2534 Операция — unlock: if ( result == 0 ) return;
2536 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177868"></a>

## RtApiJack::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2539 · function

```
void RtApiJack::stopStream(void)
```

AST · строки 2539–2559

```
2541 Вызывает verifyStream()
2542 Если ( stream_.state == STREAM_STOPPED )
2543   Записывает в errorText_ значение "RtApiJack::stopStream(): the stream is already stopped!"
2544   Вызывает error( RtAudioError::WARNING )
2545   Завершает вызов без значения
2548 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2549 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
2551   Если ( handle->drainCounter == 0 )
2552     Записывает в handle->drainCounter значение 2
2553     Вызывает pthread_cond_wait( &handle->condition, &stream_.mutex )
2557 Вызывает jack_deactivate( handle->client )
2558 Записывает в stream_.state значение STREAM_STOPPED
```

<a id="sym-1177869"></a>

## RtApiJack::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2561 · function

```
void RtApiJack::abortStream(void)
```

AST · строки 2561–2574

```
2563 Вызывает verifyStream()
2564 Если ( stream_.state == STREAM_STOPPED )
2565   Записывает в errorText_ значение "RtApiJack::abortStream(): the stream is already stopped!"
2566   Вызывает error( RtAudioError::WARNING )
2567   Завершает вызов без значения
2570 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2571 Записывает в handle->drainCounter значение 2
2573 Вызывает stopStream()
```

<a id="sym-1177870"></a>

## jackStopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2581 · function

```
void * jackStopStream(void * ptr)
```

AST · строки 2581–2588

```
2583 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
2584 Объявляет — RtApiJack *object = (RtApiJack *) info->object;
2586 Вызывает object->stopStream()
2587 Вызывает pthread_exit( NULL )
```

<a id="sym-1177871"></a>

## RtApiJack::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2590 · function

```
bool RtApiJack::callbackEvent(unsigned long nframes)
```

AST · строки 2590–2702

```
2592 Если ( stream_.state == STREAM_STOPPED || stream_.state == STREAM_STOPPING )
2592   Возвращает SUCCESS
2593 Если ( stream_.state == STREAM_CLOSED )
2594   Записывает в errorText_ значение "RtApiCore::callbackEvent(): the stream is closed ... this shouldn't happen!"
2595   Вызывает error( RtAudioError::WARNING )
2596   Возвращает FAILURE
2598 Если ( stream_.bufferSize != nframes )
2599   Записывает в errorText_ значение "RtApiCore::callbackEvent(): the JACK buffer size has changed ... cannot process!"
2600   Вызывает error( RtAudioError::WARNING )
2601   Возвращает FAILURE
2604 Объявляет — CallbackInfo *info = (CallbackInfo *) &stream_.callbackInfo;
2605 Объявляет — JackHandle *handle = (JackHandle *) stream_.apiHandle;
2608 Если ( handle->drainCounter > 3 )
2609   Объявляет — ThreadHandle threadId;
2611   Записывает в stream_.state значение STREAM_STOPPING
2612   Если ( handle->internalDrain == true )
2613     Вызывает pthread_create( &threadId, NULL, jackStopStream, info )
2614   Иначе
2615     Вызывает pthread_cond_signal( &handle->condition )
2616   Возвращает SUCCESS
2620 Если ( handle->drainCounter == 0 )
2621   Объявляет — RtAudioCallback callback = (RtAudioCallback) info->callback;
2622   Объявляет — double streamTime = getStreamTime();
2623   Объявляет — RtAudioStreamStatus status = 0;
2624   Если ( stream_.mode != INPUT && handle->xrun[0] == true )
2625     Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
2626     Записывает в handle->xrun[0] значение false
2628   Если ( stream_.mode != OUTPUT && handle->xrun[1] == true )
2629     Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
2630     Записывает в handle->xrun[1] значение false
2632   Объявляет — int cbReturnValue = callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, info->userData );
2634   Если ( cbReturnValue == 2 )
2635     Записывает в stream_.state значение STREAM_STOPPING
2636     Записывает в handle->drainCounter значение 2
2637     Объявляет — ThreadHandle id;
2638     Вызывает pthread_create( &id, NULL, jackStopStream, info )
2639     Возвращает SUCCESS
2641   Иначе
2641     Если ( cbReturnValue == 1 )
2642       Записывает в handle->drainCounter значение 1
2643       Записывает в handle->internalDrain значение true
2647 Объявляет — jack_default_audio_sample_t *jackbuffer;
2648 Объявляет — unsigned long bufferBytes = nframes * sizeof( jack_default_audio_sample_t );
2649 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
2651   Если ( handle->drainCounter > 1 )
2653     Цикл — for ( unsigned int i=0; i<stream_.nDeviceChannels[0]; i++ )
2654       Записывает в jackbuffer значение (jack_default_audio_sample_t *) jack_port_get_buffer( handle->ports[0][i], (jack_nframes_t) nframes )
2655       Вызывает memset( jackbuffer, 0, bufferBytes )
2659   Иначе
2659     Если ( stream_.doConvertBuffer[0] )
2661       Вызывает convertBuffer( stream_.deviceBuffer, stream_.userBuffer[0], stream_.convertInfo[0] )
2663       Цикл — for ( unsigned int i=0; i<stream_.nDeviceChannels[0]; i++ )
2664         Записывает в jackbuffer значение (jack_default_audio_sample_t *) jack_port_get_buffer( handle->ports[0][i], (jack_nframes_t) nframes )
2665         Вызывает memcpy( jackbuffer, &stream_.deviceBuffer[i*bufferBytes], bufferBytes )
2668     Иначе
2669       Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[0]; i++ )
2670         Записывает в jackbuffer значение (jack_default_audio_sample_t *) jack_port_get_buffer( handle->ports[0][i], (jack_nframes_t) nframes )
2671         Вызывает memcpy( jackbuffer, &stream_.userBuffer[0][i*bufferBytes], bufferBytes )
2677 Если ( handle->drainCounter )
2678   Операция — handle->drainCounter++
2679   Переходит к метке — goto unlock;
2682 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
2684   Если ( stream_.doConvertBuffer[1] )
2685     Цикл — for ( unsigned int i=0; i<stream_.nDeviceChannels[1]; i++ )
2686       Записывает в jackbuffer значение (jack_default_audio_sample_t *) jack_port_get_buffer( handle->ports[1][i], (jack_nframes_t) nframes )
2687       Вызывает memcpy( &stream_.deviceBuffer[i*bufferBytes], jackbuffer, bufferBytes )
2689     Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
2691   Иначе
2692     Цикл — for ( unsigned int i=0; i<stream_.nUserChannels[1]; i++ )
2693       Записывает в jackbuffer значение (jack_default_audio_sample_t *) jack_port_get_buffer( handle->ports[1][i], (jack_nframes_t) nframes )
2694       Вызывает memcpy( &stream_.userBuffer[1][i*bufferBytes], jackbuffer, bufferBytes )
2699 Операция — unlock: RtApi::tickStreamTime();
2701 Возвращает SUCCESS
```

<a id="sym-1177872"></a>

## AsioHandle::AsioHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2742 · function

```
AsioHandle::AsioHandle()
```

AST · строки 2742–2743

```
2743 Инициализирует — :drainCounter(0), internalDrain(false), bufferInfos(0)
2743 Пустое тело функции.
```

<a id="sym-1177873"></a>

## getAsioErrorString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2747 · prototype

```
const char * getAsioErrorString(ASIOError result)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177891)

Комментарий исходника

```
Function declarations (definitions at end of section)
```

<a id="sym-1177874"></a>

## sampleRateChanged

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2748 · prototype

```
void sampleRateChanged(ASIOSampleRate sRate)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177889)

<a id="sym-1177875"></a>

## asioMessages

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2749 · prototype

```
long asioMessages(long selector,long value,void * message,double * opt)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177890)

<a id="sym-1177876"></a>

## RtApiAsio::RtApiAsio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2751 · function

```
RtApiAsio::RtApiAsio()
```

AST · строки 2751–2769

```
2756 Записывает в coInitialized_ значение false
2757 Объявляет — HRESULT hr = CoInitialize( NULL );
2758 Если ( FAILED(hr) )
2759   Записывает в errorText_ значение "RtApiAsio::ASIO requires a single-threaded appartment. Call CoInitializeEx(0,COINIT_APARTMENTTHREADED)"
2760   Вызывает error( RtAudioError::WARNING )
2762 Записывает в coInitialized_ значение true
2764 Вызывает drivers.removeCurrentDriver()
2765 Записывает в driverInfo.asioVersion значение 2
2768 Записывает в driverInfo.sysRef значение GetForegroundWindow()
```

<a id="sym-1177877"></a>

## RtApiAsio::~RtApiAsio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2771 · function

```
RtApiAsio::~RtApiAsio()
```

AST · строки 2771–2775

```
2773 Если ( stream_.state != STREAM_CLOSED )
2773   Вызывает closeStream()
2774 Если ( coInitialized_ )
2774   Вызывает CoUninitialize()
```

<a id="sym-1177878"></a>

## RtApiAsio::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2777 · function

```
unsigned int RtApiAsio::getDeviceCount(void)
```

AST · строки 2777–2780

```
2779 Возвращает (unsigned int) drivers.asioGetNumDev()
```

<a id="sym-1177879"></a>

## RtApiAsio::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2782 · function

```
RtAudio::DeviceInfo RtApiAsio::getDeviceInfo(unsigned int device)
```

AST · строки 2782–2899

```
2784 Объявляет — RtAudio::DeviceInfo info;
2785 Записывает в info.probed значение false
2788 Объявляет — unsigned int nDevices = getDeviceCount();
2789 Если ( nDevices == 0 )
2790   Записывает в errorText_ значение "RtApiAsio::getDeviceInfo: no devices found!"
2791   Вызывает error( RtAudioError::INVALID_USE )
2792   Возвращает info
2795 Если ( device >= nDevices )
2796   Записывает в errorText_ значение "RtApiAsio::getDeviceInfo: device ID is invalid!"
2797   Вызывает error( RtAudioError::INVALID_USE )
2798   Возвращает info
2802 Если ( stream_.state != STREAM_CLOSED )
2803   Если ( device >= devices_.size() )
2804     Записывает в errorText_ значение "RtApiAsio::getDeviceInfo: device ID was not present before stream was opened."
2805     Вызывает error( RtAudioError::WARNING )
2806     Возвращает info
2808   Возвращает devices_[ device ]
2811 Объявляет — char driverName[32];
2812 Объявляет — ASIOError result = drivers.asioGetDriverName( (int) device, driverName, 32 );
2813 Если ( result != ASE_OK )
2814   Операция — errorStream_ << "RtApiAsio::getDeviceInfo: unable to get driver name (" << getAsioErrorString( result ) << ")."
2815   Записывает в errorText_ значение errorStream_.str()
2816   Вызывает error( RtAudioError::WARNING )
2817   Возвращает info
2820 Записывает в info.name значение driverName
2822 Если ( !drivers.loadDriver( driverName ) )
2823   Операция — errorStream_ << "RtApiAsio::getDeviceInfo: unable to load driver (" << driverName << ")."
2824   Записывает в errorText_ значение errorStream_.str()
2825   Вызывает error( RtAudioError::WARNING )
2826   Возвращает info
2829 Записывает в result значение ASIOInit( &driverInfo )
2830 Если ( result != ASE_OK )
2831   Операция — errorStream_ << "RtApiAsio::getDeviceInfo: error (" << getAsioErrorString( result ) << ") initializing driver (" << driverName << ")."
2832   Записывает в errorText_ значение errorStream_.str()
2833   Вызывает error( RtAudioError::WARNING )
2834   Возвращает info
2838 Объявляет — long inputChannels, outputChannels;
2839 Записывает в result значение ASIOGetChannels( &inputChannels, &outputChannels )
2840 Если ( result != ASE_OK )
2841   Вызывает drivers.removeCurrentDriver()
2842   Операция — errorStream_ << "RtApiAsio::getDeviceInfo: error (" << getAsioErrorString( result ) << ") getting channel count (" << driverName << ")."
2843   Записывает в errorText_ значение errorStream_.str()
2844   Вызывает error( RtAudioError::WARNING )
2845   Возвращает info
2848 Записывает в info.outputChannels значение outputChannels
2849 Записывает в info.inputChannels значение inputChannels
2850 Если ( info.outputChannels > 0 && info.inputChannels > 0 )
2851   Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
2854 Вызывает info.sampleRates.clear()
2855 Цикл — for ( unsigned int i=0; i<MAX_SAMPLE_RATES; i++ )
2856   Записывает в result значение ASIOCanSampleRate( (ASIOSampleRate) SAMPLE_RATES[i] )
2857   Если ( result == ASE_OK )
2858     Вызывает info.sampleRates.push_back( SAMPLE_RATES[i] )
2860     Если ( !info.preferredSampleRate || ( SAMPLE_RATES[i] <= 48000 && SAMPLE_RATES[i] > info.preferredSampleRate ) )
2861       Записывает в info.preferredSampleRate значение SAMPLE_RATES[i]
2866 Объявляет — ASIOChannelInfo channelInfo;
2867 Записывает в channelInfo.channel значение 0
2868 Записывает в channelInfo.isInput значение true
2869 Если ( info.inputChannels <= 0 )
2869   Записывает в channelInfo.isInput значение false
2870 Записывает в result значение ASIOGetChannelInfo( &channelInfo )
2871 Если ( result != ASE_OK )
2872   Вызывает drivers.removeCurrentDriver()
2873   Операция — errorStream_ << "RtApiAsio::getDeviceInfo: error (" << getAsioErrorString( result ) << ") getting driver channel info (" << driverName << ")."
2874   Записывает в errorText_ значение errorStream_.str()
2875   Вызывает error( RtAudioError::WARNING )
2876   Возвращает info
2879 Записывает в info.nativeFormats значение 0
2880 Если ( channelInfo.type == ASIOSTInt16MSB || channelInfo.type == ASIOSTInt16LSB )
2881   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
2882 Иначе
2882   Если ( channelInfo.type == ASIOSTInt32MSB || channelInfo.type == ASIOSTInt32LSB )
2883     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT32
2884   Иначе
2884     Если ( channelInfo.type == ASIOSTFloat32MSB || channelInfo.type == ASIOSTFloat32LSB )
2885       Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT32
2886     Иначе
2886       Если ( channelInfo.type == ASIOSTFloat64MSB || channelInfo.type == ASIOSTFloat64LSB )
2887         Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT64
2888       Иначе
2888         Если ( channelInfo.type == ASIOSTInt24MSB || channelInfo.type == ASIOSTInt24LSB )
2889           Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT24
2891 Если ( info.outputChannels > 0 )
2892   Если ( getDefaultOutputDevice() == device )
2892     Записывает в info.isDefaultOutput значение true
2893 Если ( info.inputChannels > 0 )
2894   Если ( getDefaultInputDevice() == device )
2894     Записывает в info.isDefaultInput значение true
2896 Записывает в info.probed значение true
2897 Вызывает drivers.removeCurrentDriver()
2898 Возвращает info
```

<a id="sym-1177880"></a>

## bufferSwitch

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2901 · function

```
void bufferSwitch(long index,ASIOBool)
```

AST · строки 2901–2905

```
2903 Объявляет — RtApiAsio *object = (RtApiAsio *) asioCallbackInfo->object;
2904 Вызывает object->callbackEvent( index )
```

<a id="sym-1177881"></a>

## RtApiAsio::saveDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2907 · function

```
void RtApiAsio::saveDeviceInfo(void)
```

AST · строки 2907–2915

```
2909 Вызывает devices_.clear()
2911 Объявляет — unsigned int nDevices = getDeviceCount();
2912 Вызывает devices_.resize( nDevices )
2913 Цикл — for ( unsigned int i=0; i<nDevices; i++ )
2914   Записывает в devices_[i] значение getDeviceInfo( i )
```

<a id="sym-1177882"></a>

## RtApiAsio::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 2917 · function

```
bool RtApiAsio::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 2917–3300

```
2923 Объявляет — bool isDuplexInput = mode == INPUT && stream_.mode == OUTPUT;
2926 Если ( isDuplexInput && stream_.device[0] != device )
2927   Записывает в errorText_ значение "RtApiAsio::probeDeviceOpen: an ASIO duplex stream must use the same device for input and output!"
2928   Возвращает FAILURE
2931 Объявляет — char driverName[32];
2932 Объявляет — ASIOError result = drivers.asioGetDriverName( (int) device, driverName, 32 );
2933 Если ( result != ASE_OK )
2934   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: unable to get driver name (" << getAsioErrorString( result ) << ")."
2935   Записывает в errorText_ значение errorStream_.str()
2936   Возвращает FAILURE
2940 Если ( !isDuplexInput )
2945   Вызывает this->saveDeviceInfo()
2947   Если ( !drivers.loadDriver( driverName ) )
2948     Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: unable to load driver (" << driverName << ")."
2949     Записывает в errorText_ значение errorStream_.str()
2950     Возвращает FAILURE
2953   Записывает в result значение ASIOInit( &driverInfo )
2954   Если ( result != ASE_OK )
2955     Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: error (" << getAsioErrorString( result ) << ") initializing driver (" << driverName << ")."
2956     Записывает в errorText_ значение errorStream_.str()
2957     Возвращает FAILURE
2962 Объявляет — bool buffersAllocated = false;
2963 Объявляет — AsioHandle *handle = (AsioHandle *) stream_.apiHandle;
2964 Объявляет — unsigned int nChannels;
2968 Объявляет — long inputChannels, outputChannels;
2969 Записывает в result значение ASIOGetChannels( &inputChannels, &outputChannels )
2970 Если ( result != ASE_OK )
2971   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: error (" << getAsioErrorString( result ) << ") getting channel count (" << driverName << ")."
2972   Записывает в errorText_ значение errorStream_.str()
2973   Переходит к метке — goto error;
2976 Если ( ( mode == OUTPUT && (channels+firstChannel) > (unsigned int) outputChannels) || ( mode == INPUT && (channels+firstChannel) > (unsigned int) inputChannels) )
2978   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") does not support requested channel count (" << channels << ") + offset (" << firstChannel << ")."
2979   Записывает в errorText_ значение errorStream_.str()
2980   Переходит к метке — goto error;
2982 Записывает в stream_.nDeviceChannels[mode] значение channels
2983 Записывает в stream_.nUserChannels[mode] значение channels
2984 Записывает в stream_.channelOffset[mode] значение firstChannel
2987 Записывает в result значение ASIOCanSampleRate( (ASIOSampleRate) sampleRate )
2988 Если ( result != ASE_OK )
2989   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") does not support requested sample rate (" << sampleRate << ")."
2990   Записывает в errorText_ значение errorStream_.str()
2991   Переходит к метке — goto error;
2995 Объявляет — ASIOSampleRate currentRate;
2996 Записывает в result значение ASIOGetSampleRate( &currentRate )
2997 Если ( result != ASE_OK )
2998   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error getting sample rate."
2999   Записывает в errorText_ значение errorStream_.str()
3000   Переходит к метке — goto error;
3004 Если ( currentRate != sampleRate )
3005   Записывает в result значение ASIOSetSampleRate( (ASIOSampleRate) sampleRate )
3006   Если ( result != ASE_OK )
3007     Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error setting sample rate (" << sampleRate << ")."
3008     Записывает в errorText_ значение errorStream_.str()
3009     Переходит к метке — goto error;
3014 Объявляет — ASIOChannelInfo channelInfo;
3015 Записывает в channelInfo.channel значение 0
3016 Если ( mode == OUTPUT )
3016   Записывает в channelInfo.isInput значение false
3017 Иначе
3017   Записывает в channelInfo.isInput значение true
3018 Записывает в result значение ASIOGetChannelInfo( &channelInfo )
3019 Если ( result != ASE_OK )
3020   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error (" << getAsioErrorString( result ) << ") getting data format."
3021   Записывает в errorText_ значение errorStream_.str()
3022   Переходит к метке — goto error;
3026 Записывает в stream_.doByteSwap[mode] значение false
3027 Записывает в stream_.userFormat значение format
3028 Записывает в stream_.deviceFormat[mode] значение 0
3029 Если ( channelInfo.type == ASIOSTInt16MSB || channelInfo.type == ASIOSTInt16LSB )
3030   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
3031   Если ( channelInfo.type == ASIOSTInt16MSB )
3031     Записывает в stream_.doByteSwap[mode] значение true
3033 Иначе
3033   Если ( channelInfo.type == ASIOSTInt32MSB || channelInfo.type == ASIOSTInt32LSB )
3034     Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
3035     Если ( channelInfo.type == ASIOSTInt32MSB )
3035       Записывает в stream_.doByteSwap[mode] значение true
3037   Иначе
3037     Если ( channelInfo.type == ASIOSTFloat32MSB || channelInfo.type == ASIOSTFloat32LSB )
3038       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT32
3039       Если ( channelInfo.type == ASIOSTFloat32MSB )
3039         Записывает в stream_.doByteSwap[mode] значение true
3041     Иначе
3041       Если ( channelInfo.type == ASIOSTFloat64MSB || channelInfo.type == ASIOSTFloat64LSB )
3042         Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT64
3043         Если ( channelInfo.type == ASIOSTFloat64MSB )
3043           Записывает в stream_.doByteSwap[mode] значение true
3045       Иначе
3045         Если ( channelInfo.type == ASIOSTInt24MSB || channelInfo.type == ASIOSTInt24LSB )
3046           Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
3047           Если ( channelInfo.type == ASIOSTInt24MSB )
3047             Записывает в stream_.doByteSwap[mode] значение true
3050 Если ( stream_.deviceFormat[mode] == 0 )
3051   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") data format not supported by RtAudio."
3052   Записывает в errorText_ значение errorStream_.str()
3053   Переходит к метке — goto error;
3059 Объявляет — long minSize, maxSize, preferSize, granularity;
3060 Записывает в result значение ASIOGetBufferSize( &minSize, &maxSize, &preferSize, &granularity )
3061 Если ( result != ASE_OK )
3062   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error (" << getAsioErrorString( result ) << ") getting buffer size."
3063   Записывает в errorText_ значение errorStream_.str()
3064   Переходит к метке — goto error;
3067 Если ( isDuplexInput )
3074   Записывает в *bufferSize значение stream_.bufferSize
3076 Иначе
3077   Если ( *bufferSize == 0 )
3077     Записывает в *bufferSize значение preferSize
3078   Иначе
3078     Если ( *bufferSize < (unsigned int) minSize )
3078       Записывает в *bufferSize значение (unsigned int) minSize
3079     Иначе
3079       Если ( *bufferSize > (unsigned int) maxSize )
3079         Записывает в *bufferSize значение (unsigned int) maxSize
3080       Иначе
3080         Если ( granularity == -1 )
3082           Объявляет — int log2_of_min_size = 0;
3083           Объявляет — int log2_of_max_size = 0;
3085           Цикл — for ( unsigned int i = 0; i < sizeof(long) * 8; i++ )
3086             Если ( minSize & ((long)1 << i) )
3086               Записывает в log2_of_min_size значение i
3087             Если ( maxSize & ((long)1 << i) )
3087               Записывает в log2_of_max_size значение i
3090           Объявляет — long min_delta = std::abs( (long)*bufferSize - ((long)1 << log2_of_min_size) );
3091           Объявляет — int min_delta_num = log2_of_min_size;
3093           Цикл — for (int i = log2_of_min_size + 1; i <= log2_of_max_size; i++)
3094             Объявляет — long current_delta = std::abs( (long)*bufferSize - ((long)1 << i) );
3095             Если (current_delta < min_delta)
3096               Записывает в min_delta значение current_delta
3097               Записывает в min_delta_num значение i
3101           Записывает в *bufferSize значение ( (unsigned int)1 << min_delta_num )
3102           Если ( *bufferSize < (unsigned int) minSize )
3102             Записывает в *bufferSize значение (unsigned int) minSize
3103           Иначе
3103             Если ( *bufferSize > (unsigned int) maxSize )
3103               Записывает в *bufferSize значение (unsigned int) maxSize
3105         Иначе
3105           Если ( granularity != 0 )
3107             Записывает в *bufferSize значение (*bufferSize + granularity-1) / granularity * granularity
3120 Записывает в stream_.bufferSize значение *bufferSize
3121 Записывает в stream_.nBuffers значение 2
3123 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
3123   Записывает в stream_.userInterleaved значение false
3124 Иначе
3124   Записывает в stream_.userInterleaved значение true
3127 Записывает в stream_.deviceInterleaved[mode] значение false
3130 Если ( handle == 0 )
3131   Защищённый блок — try
3132     Записывает в handle значение new AsioHandle
3134     Обработчик исключения — catch ( std::bad_alloc& )
3135       Записывает в errorText_ значение "RtApiAsio::probeDeviceOpen: error allocating AsioHandle memory."
3136       Переходит к метке — goto error;
3138   Записывает в handle->bufferInfos значение 0
3141   Записывает в handle->condition значение CreateEvent( NULL, // no security TRUE, // manual-reset FALSE, // non-signaled initially NULL )
3145   Записывает в stream_.apiHandle значение (void *) handle
3151 Если ( mode == INPUT && stream_.mode == OUTPUT )
3152   Вызывает ASIODisposeBuffers()
3153   Если ( handle->bufferInfos )
3153     Вызывает free( handle->bufferInfos )
3157 Объявляет — unsigned int i;
3158 Записывает в nChannels значение stream_.nDeviceChannels[0] + stream_.nDeviceChannels[1]
3159 Записывает в handle->bufferInfos значение (ASIOBufferInfo *) malloc( nChannels * sizeof(ASIOBufferInfo) )
3160 Если ( handle->bufferInfos == NULL )
3161   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: error allocating bufferInfo memory for driver (" << driverName << ")."
3162   Записывает в errorText_ значение errorStream_.str()
3163   Переходит к метке — goto error;
3166 Объявляет — ASIOBufferInfo *infos;
3167 Записывает в infos значение handle->bufferInfos
3168 Цикл — for ( i=0; i<stream_.nDeviceChannels[0]; i++, infos++ )
3169   Записывает в infos->isInput значение ASIOFalse
3170   Записывает в infos->channelNum значение i + stream_.channelOffset[0]
3171   Записывает в infos->buffers[0] значение infos->buffers[1] = 0
3173 Цикл — for ( i=0; i<stream_.nDeviceChannels[1]; i++, infos++ )
3174   Записывает в infos->isInput значение ASIOTrue
3175   Записывает в infos->channelNum значение i + stream_.channelOffset[1]
3176   Записывает в infos->buffers[0] значение infos->buffers[1] = 0
3180 Записывает в stream_.sampleRate значение sampleRate
3181 Записывает в stream_.device[mode] значение device
3182 Записывает в stream_.mode значение isDuplexInput ? DUPLEX : mode
3185 Записывает в asioCallbackInfo значение &stream_.callbackInfo
3186 Записывает в stream_.callbackInfo.object значение (void *) this
3189 Записывает в asioCallbacks.bufferSwitch значение &bufferSwitch
3190 Записывает в asioCallbacks.sampleRateDidChange значение &sampleRateChanged
3191 Записывает в asioCallbacks.asioMessage значение &asioMessages
3192 Записывает в asioCallbacks.bufferSwitchTimeInfo значение NULL
3193 Записывает в result значение ASIOCreateBuffers( handle->bufferInfos, nChannels, stream_.bufferSize, &asioCallbacks )
3194 Если ( result != ASE_OK )
3198   Записывает в *bufferSize значение preferSize
3199   Записывает в stream_.bufferSize значение *bufferSize
3200   Записывает в result значение ASIOCreateBuffers( handle->bufferInfos, nChannels, stream_.bufferSize, &asioCallbacks )
3203 Если ( result != ASE_OK )
3204   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error (" << getAsioErrorString( result ) << ") creating buffers."
3205   Записывает в errorText_ значение errorStream_.str()
3206   Переходит к метке — goto error;
3208 Записывает в buffersAllocated значение true
3209 Записывает в stream_.state значение STREAM_STOPPED
3212 Записывает в stream_.doConvertBuffer[mode] значение false
3213 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
3214   Записывает в stream_.doConvertBuffer[mode] значение true
3215 Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
3217   Записывает в stream_.doConvertBuffer[mode] значение true
3220 Объявляет — unsigned long bufferBytes;
3221 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
3222 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
3223 Если ( stream_.userBuffer[mode] == NULL )
3224   Записывает в errorText_ значение "RtApiAsio::probeDeviceOpen: error allocating user buffer memory."
3225   Переходит к метке — goto error;
3228 Если ( stream_.doConvertBuffer[mode] )
3230   Объявляет — bool makeBuffer = true;
3231   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
3232   Если ( isDuplexInput && stream_.deviceBuffer )
3233     Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
3234     Если ( bufferBytes <= bytesOut )
3234       Записывает в makeBuffer значение false
3237   Если ( makeBuffer )
3238     Обновляет bufferBytes операцией *= с *bufferSize
3239     Если ( stream_.deviceBuffer )
3239       Вызывает free( stream_.deviceBuffer )
3240     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
3241     Если ( stream_.deviceBuffer == NULL )
3242       Записывает в errorText_ значение "RtApiAsio::probeDeviceOpen: error allocating device buffer memory."
3243       Переходит к метке — goto error;
3249 Объявляет — long inputLatency, outputLatency;
3250 Записывает в result значение ASIOGetLatencies( &inputLatency, &outputLatency )
3251 Если ( result != ASE_OK )
3252   Операция — errorStream_ << "RtApiAsio::probeDeviceOpen: driver (" << driverName << ") error (" << getAsioErrorString( result ) << ") getting latency."
3253   Записывает в errorText_ значение errorStream_.str()
3254   Вызывает error( RtAudioError::WARNING)
3256 Иначе
3257   Записывает в stream_.latency[0] значение outputLatency
3258   Записывает в stream_.latency[1] значение inputLatency
3264 Если ( stream_.doConvertBuffer[mode] )
3264   Вызывает setConvertInfo( mode, 0 )
3266 Возвращает SUCCESS
3268 Операция — error: if ( !isDuplexInput ) { // the cleanup for error in the duplex input, is done by RtApi::openStream // So we clean up for single channel only if ( buffersAllocated ) ASIODisposeBuffers(); drivers.removeCurrentDriver(); if ( handle ) { CloseHandle( handle->condition ); if ( handle->bufferInfos ) free( handle->bufferInfos ); delete handle; stream_.apiHandle = 0; } if ( stream_.userBuffer[mode] ) { free( stream_.userBuffer[mode] ); stream_.userBuffer[mode] = 0; } if ( stream_.deviceBuffer ) { free( stream_.deviceBuffer ); stream_.deviceBuffer = 0; } }
3299 Возвращает FAILURE
```

<a id="sym-1177883"></a>

## RtApiAsio::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3302 · function

```
void RtApiAsio::closeStream()
```

AST · строки 3302–3340

```
3304 Если ( stream_.state == STREAM_CLOSED )
3305   Записывает в errorText_ значение "RtApiAsio::closeStream(): no open stream to close!"
3306   Вызывает error( RtAudioError::WARNING )
3307   Завершает вызов без значения
3310 Если ( stream_.state == STREAM_RUNNING )
3311   Записывает в stream_.state значение STREAM_STOPPED
3312   Вызывает ASIOStop()
3314 Вызывает ASIODisposeBuffers()
3315 Вызывает drivers.removeCurrentDriver()
3317 Объявляет — AsioHandle *handle = (AsioHandle *) stream_.apiHandle;
3318 Если ( handle )
3319   Вызывает CloseHandle( handle->condition )
3320   Если ( handle->bufferInfos )
3321     Вызывает free( handle->bufferInfos )
3322   Операция — delete handle
3323   Записывает в stream_.apiHandle значение 0
3326 Цикл — for ( int i=0; i<2; i++ )
3327   Если ( stream_.userBuffer[i] )
3328     Вызывает free( stream_.userBuffer[i] )
3329     Записывает в stream_.userBuffer[i] значение 0
3333 Если ( stream_.deviceBuffer )
3334   Вызывает free( stream_.deviceBuffer )
3335   Записывает в stream_.deviceBuffer значение 0
3338 Записывает в stream_.mode значение UNINITIALIZED
3339 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177884"></a>

## RtApiAsio::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3344 · function

```
void RtApiAsio::startStream()
```

AST · строки 3344–3372

```
3346 Вызывает verifyStream()
3347 Если ( stream_.state == STREAM_RUNNING )
3348   Записывает в errorText_ значение "RtApiAsio::startStream(): the stream is already running!"
3349   Вызывает error( RtAudioError::WARNING )
3350   Завершает вызов без значения
3353 Объявляет — AsioHandle *handle = (AsioHandle *) stream_.apiHandle;
3354 Объявляет — ASIOError result = ASIOStart();
3355 Если ( result != ASE_OK )
3356   Операция — errorStream_ << "RtApiAsio::startStream: error (" << getAsioErrorString( result ) << ") starting device."
3357   Записывает в errorText_ значение errorStream_.str()
3358   Переходит к метке — goto unlock;
3361 Записывает в handle->drainCounter значение 0
3362 Записывает в handle->internalDrain значение false
3363 Вызывает ResetEvent( handle->condition )
3364 Записывает в stream_.state значение STREAM_RUNNING
3365 Записывает в asioXRun значение false
3367 Операция — unlock: stopThreadCalled = false;
3370 Если ( result == ASE_OK )
3370   Завершает вызов без значения
3371 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177885"></a>

## RtApiAsio::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3374 · function

```
void RtApiAsio::stopStream()
```

AST · строки 3374–3401

```
3376 Вызывает verifyStream()
3377 Если ( stream_.state == STREAM_STOPPED )
3378   Записывает в errorText_ значение "RtApiAsio::stopStream(): the stream is already stopped!"
3379   Вызывает error( RtAudioError::WARNING )
3380   Завершает вызов без значения
3383 Объявляет — AsioHandle *handle = (AsioHandle *) stream_.apiHandle;
3384 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
3385   Если ( handle->drainCounter == 0 )
3386     Записывает в handle->drainCounter значение 2
3387     Вызывает WaitForSingleObject( handle->condition, INFINITE )
3391 Записывает в stream_.state значение STREAM_STOPPED
3393 Объявляет — ASIOError result = ASIOStop();
3394 Если ( result != ASE_OK )
3395   Операция — errorStream_ << "RtApiAsio::stopStream: error (" << getAsioErrorString( result ) << ") stopping device."
3396   Записывает в errorText_ значение errorStream_.str()
3399 Если ( result == ASE_OK )
3399   Завершает вызов без значения
3400 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177886"></a>

## RtApiAsio::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3403 · function

```
void RtApiAsio::abortStream()
```

AST · строки 3403–3419

```
3405 Вызывает verifyStream()
3406 Если ( stream_.state == STREAM_STOPPED )
3407   Записывает в errorText_ значение "RtApiAsio::abortStream(): the stream is already stopped!"
3408   Вызывает error( RtAudioError::WARNING )
3409   Завершает вызов без значения
3418 Вызывает stopStream()
```

<a id="sym-1177887"></a>

## asioStopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3426 · function

```
unsigned __stdcall asioStopStream(void * ptr)
```

AST · строки 3426–3434

```
3428 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
3429 Объявляет — RtApiAsio *object = (RtApiAsio *) info->object;
3431 Вызывает object->stopStream()
3432 Вызывает _endthreadex( 0 )
3433 Возвращает 0
```

<a id="sym-1177888"></a>

## RtApiAsio::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3436 · function

```
bool RtApiAsio::callbackEvent(long bufferIndex)
```

AST · строки 3436–3588

```
3438 Если ( stream_.state == STREAM_STOPPED || stream_.state == STREAM_STOPPING )
3438   Возвращает SUCCESS
3439 Если ( stream_.state == STREAM_CLOSED )
3440   Записывает в errorText_ значение "RtApiAsio::callbackEvent(): the stream is closed ... this shouldn't happen!"
3441   Вызывает error( RtAudioError::WARNING )
3442   Возвращает FAILURE
3445 Объявляет — CallbackInfo *info = (CallbackInfo *) &stream_.callbackInfo;
3446 Объявляет — AsioHandle *handle = (AsioHandle *) stream_.apiHandle;
3449 Если ( handle->drainCounter > 3 )
3451   Записывает в stream_.state значение STREAM_STOPPING
3452   Если ( handle->internalDrain == false )
3453     Вызывает SetEvent( handle->condition )
3454   Иначе
3455     Объявляет — unsigned threadId;
3456     Записывает в stream_.callbackInfo.thread значение _beginthreadex( NULL, 0, &asioStopStream, &stream_.callbackInfo, 0, &threadId )
3459   Возвращает SUCCESS
3464 Если ( handle->drainCounter == 0 )
3465   Объявляет — RtAudioCallback callback = (RtAudioCallback) info->callback;
3466   Объявляет — double streamTime = getStreamTime();
3467   Объявляет — RtAudioStreamStatus status = 0;
3468   Если ( stream_.mode != INPUT && asioXRun == true )
3469     Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
3470     Записывает в asioXRun значение false
3472   Если ( stream_.mode != OUTPUT && asioXRun == true )
3473     Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
3474     Записывает в asioXRun значение false
3476   Объявляет — int cbReturnValue = callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, info->userData );
3478   Если ( cbReturnValue == 2 )
3479     Записывает в stream_.state значение STREAM_STOPPING
3480     Записывает в handle->drainCounter значение 2
3481     Объявляет — unsigned threadId;
3482     Записывает в stream_.callbackInfo.thread значение _beginthreadex( NULL, 0, &asioStopStream, &stream_.callbackInfo, 0, &threadId )
3484     Возвращает SUCCESS
3486   Иначе
3486     Если ( cbReturnValue == 1 )
3487       Записывает в handle->drainCounter значение 1
3488       Записывает в handle->internalDrain значение true
3492 Объявляет — unsigned int nChannels, bufferBytes, i, j;
3493 Записывает в nChannels значение stream_.nDeviceChannels[0] + stream_.nDeviceChannels[1]
3494 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
3496   Записывает в bufferBytes значение stream_.bufferSize * formatBytes( stream_.deviceFormat[0] )
3498   Если ( handle->drainCounter > 1 )
3500     Цикл — for ( i=0, j=0; i<nChannels; i++ )
3501       Если ( handle->bufferInfos[i].isInput != ASIOTrue )
3502         Вызывает memset( handle->bufferInfos[i].buffers[bufferIndex], 0, bufferBytes )
3506   Иначе
3506     Если ( stream_.doConvertBuffer[0] )
3508       Вызывает convertBuffer( stream_.deviceBuffer, stream_.userBuffer[0], stream_.convertInfo[0] )
3509       Если ( stream_.doByteSwap[0] )
3510         Вызывает byteSwapBuffer( stream_.deviceBuffer, stream_.bufferSize * stream_.nDeviceChannels[0], stream_.deviceFormat[0] )
3514       Цикл — for ( i=0, j=0; i<nChannels; i++ )
3515         Если ( handle->bufferInfos[i].isInput != ASIOTrue )
3516           Вызывает memcpy( handle->bufferInfos[i].buffers[bufferIndex], &stream_.deviceBuffer[j++*bufferBytes], bufferBytes )
3521     Иначе
3523       Если ( stream_.doByteSwap[0] )
3524         Вызывает byteSwapBuffer( stream_.userBuffer[0], stream_.bufferSize * stream_.nUserChannels[0], stream_.userFormat )
3528       Цикл — for ( i=0, j=0; i<nChannels; i++ )
3529         Если ( handle->bufferInfos[i].isInput != ASIOTrue )
3530           Вызывает memcpy( handle->bufferInfos[i].buffers[bufferIndex], &stream_.userBuffer[0][bufferBytes*j++], bufferBytes )
3538 Если ( handle->drainCounter )
3539   Операция — handle->drainCounter++
3540   Переходит к метке — goto unlock;
3543 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
3545   Записывает в bufferBytes значение stream_.bufferSize * formatBytes(stream_.deviceFormat[1])
3547   Если (stream_.doConvertBuffer[1])
3550     Цикл — for ( i=0, j=0; i<nChannels; i++ )
3551       Если ( handle->bufferInfos[i].isInput == ASIOTrue )
3552         Вызывает memcpy( &stream_.deviceBuffer[j++*bufferBytes], handle->bufferInfos[i].buffers[bufferIndex], bufferBytes )
3557     Если ( stream_.doByteSwap[1] )
3558       Вызывает byteSwapBuffer( stream_.deviceBuffer, stream_.bufferSize * stream_.nDeviceChannels[1], stream_.deviceFormat[1] )
3561     Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
3564   Иначе
3565     Цикл — for ( i=0, j=0; i<nChannels; i++ )
3566       Если ( handle->bufferInfos[i].isInput == ASIOTrue )
3567         Вызывает memcpy( &stream_.userBuffer[1][bufferBytes*j++], handle->bufferInfos[i].buffers[bufferIndex], bufferBytes )
3573     Если ( stream_.doByteSwap[1] )
3574       Вызывает byteSwapBuffer( stream_.userBuffer[1], stream_.bufferSize * stream_.nUserChannels[1], stream_.userFormat )
3580 Операция — unlock: // The following call was suggested by Malte Clasen. While the API // documentation indicates it should not be required, some device // drivers apparently do not function correctly without it. ASIOOutputReady();
3586 Вызывает RtApi::tickStreamTime()
3587 Возвращает SUCCESS
```

<a id="sym-1177889"></a>

## sampleRateChanged

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3590 · function

```
void sampleRateChanged(ASIOSampleRate sRate)
```

AST · строки 3590–3608

```
3598 Объявляет — RtApi *object = (RtApi *) asioCallbackInfo->object;
3599 Защищённый блок — try
3600   Вызывает object->stopStream()
3602   Обработчик исключения — catch ( RtAudioError &exception )
3603     Операция — std::cerr << "\nRtApiAsio: sampleRateChanged() error (" << exception.getMessage() << ")!\n" << std::endl
3604     Завершает вызов без значения
3607 Операция — std::cerr << "\nRtApiAsio: driver reports sample rate changed to " << sRate << " ... stream stopped!!!\n" << std::endl
```

<a id="sym-1177890"></a>

## asioMessages

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3610 · function

```
long asioMessages(long selector,long value,void *,double *)
```

AST · строки 3610–3678

```
3612 Объявляет — long ret = 0;
3614 Выбор ветви — switch( selector )
3615   Ветка kAsioSelectorSupported
3616     Если ( value == kAsioResetRequest || value == kAsioEngineVersion || value == kAsioResyncRequest || value == kAsioLatenciesChanged // The following three were added for ASIO 2.0, you don't // necessarily have to support them. || value == kAsioSupportsTimeInfo || value == kAsioSupportsTimeCode || value == kAsioSupportsInputMonitor)
3625       Записывает в ret значение 1L
3626     Выходит из ближайшего цикла или switch — break;
3627   Ветка kAsioResetRequest
3634     Операция — std::cerr << "\nRtApiAsio: driver reset requested!!!" << std::endl
3635     Записывает в ret значение 1L
3636     Выходит из ближайшего цикла или switch — break;
3637   Ветка kAsioResyncRequest
3646     Записывает в asioXRun значение true
3647     Записывает в ret значение 1L
3648     Выходит из ближайшего цикла или switch — break;
3649   Ветка kAsioLatenciesChanged
3654     Операция — std::cerr << "\nRtApiAsio: driver latency may have changed!!!" << std::endl
3655     Записывает в ret значение 1L
3656     Выходит из ближайшего цикла или switch — break;
3657   Ветка kAsioEngineVersion
3661     Записывает в ret значение 2L
3662     Выходит из ближайшего цикла или switch — break;
3663   Ветка kAsioSupportsTimeInfo
3668     Записывает в ret значение 0
3669     Выходит из ближайшего цикла или switch — break;
3670   Ветка kAsioSupportsTimeCode
3674     Записывает в ret значение 0
3675     Выходит из ближайшего цикла или switch — break;
3677 Возвращает ret
```

<a id="sym-1177891"></a>

## getAsioErrorString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3680 · function

```
const char * getAsioErrorString(ASIOError result)
```

AST · строки 3680–3703

```
3682 Операция — struct Messages { ASIOError value; const char*message; }
3688 Объявляет — static const Messages m[] = { { ASE_NotPresent, "Hardware input or output is not present or available." }, { ASE_HWMalfunction, "Hardware is malfunctioning." }, { ASE_InvalidParameter, "Invalid input parameter." }, { ASE_InvalidMode, "Invalid mode." }, { ASE_SPNotAdvancing, "Sample position not advancing." }, { ASE_NoClock, "Sample clock or rate cannot be determined or is not present." }, { ASE_NoMemory, "Not enough memory to complete the request." } };
3699 Цикл — for ( unsigned int i = 0; i < sizeof(m)/sizeof(m[0]); ++i )
3700   Если ( m[i].value == result )
3700     Возвращает m[i].message
3702 Возвращает "Unknown error."
```

<a id="sym-1177892"></a>

## WasapiBuffer::WasapiBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3752 · function

```
WasapiBuffer::WasapiBuffer()
```

AST · строки 3752–3756

```
3753 Инициализирует — : buffer_( NULL ), bufferSize_( 0 ), inIndex_( 0 ), outIndex_( 0 )
3756 Пустое тело функции.
```

<a id="sym-1177893"></a>

## WasapiBuffer::~WasapiBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3758 · function

```
WasapiBuffer::~WasapiBuffer()
```

Передаёт управление free с аргументами  buffer_ . Сам вызов записан как отдельная инструкция.

AST · строки 3758–3760

```
3759 Вызывает free( buffer_ )
```

<a id="sym-1177894"></a>

## WasapiBuffer::setBufferSize

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3763 · function

```
void WasapiBuffer::setBufferSize(unsigned int bufferSize,unsigned int formatBytes)
```

AST · строки 3763–3771

```
3764 Вызывает free( buffer_ )
3766 Записывает в buffer_ значение ( char* ) calloc( bufferSize, formatBytes )
3768 Записывает в bufferSize_ значение bufferSize
3769 Записывает в inIndex_ значение 0
3770 Записывает в outIndex_ значение 0
```

<a id="sym-1177895"></a>

## WasapiBuffer::pushBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3774 · function

```
bool WasapiBuffer::pushBuffer(char * buffer,unsigned int bufferSize,RtAudioFormat format)
```

AST · строки 3774–3832

```
3776 Если ( !buffer || // incoming buffer is NULL bufferSize == 0 || // incoming buffer has no data bufferSize > bufferSize_ )
3780   Возвращает false
3783 Объявляет — unsigned int relOutIndex = outIndex_;
3784 Объявляет — unsigned int inIndexEnd = inIndex_ + bufferSize;
3785 Если ( relOutIndex < inIndex_ && inIndexEnd >= bufferSize_ )
3786   Обновляет relOutIndex операцией += с bufferSize_
3790 Если ( inIndex_ <= relOutIndex && inIndexEnd > relOutIndex )
3791   Возвращает false
3795 Объявляет — int fromZeroSize = inIndex_ + bufferSize - bufferSize_;
3796 Записывает в fromZeroSize значение fromZeroSize < 0 ? 0 : fromZeroSize
3797 Объявляет — int fromInSize = bufferSize - fromZeroSize;
3799 Выбор ветви — switch( format )
3801   Ветка RTAUDIO_SINT8
3802     Вызывает memcpy( &( ( char* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( char ) )
3803     Вызывает memcpy( buffer_, &( ( char* ) buffer )[fromInSize], fromZeroSize * sizeof( char ) )
3804     Выходит из ближайшего цикла или switch — break;
3805   Ветка RTAUDIO_SINT16
3806     Вызывает memcpy( &( ( short* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( short ) )
3807     Вызывает memcpy( buffer_, &( ( short* ) buffer )[fromInSize], fromZeroSize * sizeof( short ) )
3808     Выходит из ближайшего цикла или switch — break;
3809   Ветка RTAUDIO_SINT24
3810     Вызывает memcpy( &( ( S24* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( S24 ) )
3811     Вызывает memcpy( buffer_, &( ( S24* ) buffer )[fromInSize], fromZeroSize * sizeof( S24 ) )
3812     Выходит из ближайшего цикла или switch — break;
3813   Ветка RTAUDIO_SINT32
3814     Вызывает memcpy( &( ( int* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( int ) )
3815     Вызывает memcpy( buffer_, &( ( int* ) buffer )[fromInSize], fromZeroSize * sizeof( int ) )
3816     Выходит из ближайшего цикла или switch — break;
3817   Ветка RTAUDIO_FLOAT32
3818     Вызывает memcpy( &( ( float* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( float ) )
3819     Вызывает memcpy( buffer_, &( ( float* ) buffer )[fromInSize], fromZeroSize * sizeof( float ) )
3820     Выходит из ближайшего цикла или switch — break;
3821   Ветка RTAUDIO_FLOAT64
3822     Вызывает memcpy( &( ( double* ) buffer_ )[inIndex_], buffer, fromInSize * sizeof( double ) )
3823     Вызывает memcpy( buffer_, &( ( double* ) buffer )[fromInSize], fromZeroSize * sizeof( double ) )
3824     Выходит из ближайшего цикла или switch — break;
3828 Обновляет inIndex_ операцией += с bufferSize
3829 Обновляет inIndex_ операцией %= с bufferSize_
3831 Возвращает true
```

<a id="sym-1177896"></a>

## WasapiBuffer::pullBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3835 · function

```
bool WasapiBuffer::pullBuffer(char * buffer,unsigned int bufferSize,RtAudioFormat format)
```

AST · строки 3835–3893

```
3837 Если ( !buffer || // incoming buffer is NULL bufferSize == 0 || // incoming buffer has no data bufferSize > bufferSize_ )
3841   Возвращает false
3844 Объявляет — unsigned int relInIndex = inIndex_;
3845 Объявляет — unsigned int outIndexEnd = outIndex_ + bufferSize;
3846 Если ( relInIndex < outIndex_ && outIndexEnd >= bufferSize_ )
3847   Обновляет relInIndex операцией += с bufferSize_
3851 Если ( outIndex_ < relInIndex && outIndexEnd > relInIndex )
3852   Возвращает false
3856 Объявляет — int fromZeroSize = outIndex_ + bufferSize - bufferSize_;
3857 Записывает в fromZeroSize значение fromZeroSize < 0 ? 0 : fromZeroSize
3858 Объявляет — int fromOutSize = bufferSize - fromZeroSize;
3860 Выбор ветви — switch( format )
3862   Ветка RTAUDIO_SINT8
3863     Вызывает memcpy( buffer, &( ( char* ) buffer_ )[outIndex_], fromOutSize * sizeof( char ) )
3864     Вызывает memcpy( &( ( char* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( char ) )
3865     Выходит из ближайшего цикла или switch — break;
3866   Ветка RTAUDIO_SINT16
3867     Вызывает memcpy( buffer, &( ( short* ) buffer_ )[outIndex_], fromOutSize * sizeof( short ) )
3868     Вызывает memcpy( &( ( short* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( short ) )
3869     Выходит из ближайшего цикла или switch — break;
3870   Ветка RTAUDIO_SINT24
3871     Вызывает memcpy( buffer, &( ( S24* ) buffer_ )[outIndex_], fromOutSize * sizeof( S24 ) )
3872     Вызывает memcpy( &( ( S24* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( S24 ) )
3873     Выходит из ближайшего цикла или switch — break;
3874   Ветка RTAUDIO_SINT32
3875     Вызывает memcpy( buffer, &( ( int* ) buffer_ )[outIndex_], fromOutSize * sizeof( int ) )
3876     Вызывает memcpy( &( ( int* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( int ) )
3877     Выходит из ближайшего цикла или switch — break;
3878   Ветка RTAUDIO_FLOAT32
3879     Вызывает memcpy( buffer, &( ( float* ) buffer_ )[outIndex_], fromOutSize * sizeof( float ) )
3880     Вызывает memcpy( &( ( float* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( float ) )
3881     Выходит из ближайшего цикла или switch — break;
3882   Ветка RTAUDIO_FLOAT64
3883     Вызывает memcpy( buffer, &( ( double* ) buffer_ )[outIndex_], fromOutSize * sizeof( double ) )
3884     Вызывает memcpy( &( ( double* ) buffer )[fromOutSize], buffer_, fromZeroSize * sizeof( double ) )
3885     Выходит из ближайшего цикла или switch — break;
3889 Обновляет outIndex_ операцией += с bufferSize
3890 Обновляет outIndex_ операцией %= с bufferSize_
3892 Возвращает true
```

<a id="sym-1177897"></a>

## WasapiHandle::WasapiHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3914 · function

```
WasapiHandle::WasapiHandle()
```

AST · строки 3914–3920

```
3915 Инициализирует — : captureAudioClient( NULL ), renderAudioClient( NULL ), captureClient( NULL ), renderClient( NULL ), captureEvent( NULL ), renderEvent( NULL )
3920 Пустое тело функции.
```

<a id="sym-1177898"></a>

## RtApiWasapi::RtApiWasapi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3925 · function

```
RtApiWasapi::RtApiWasapi()
```

AST · строки 3925–3946

```
3926 Инициализирует — : coInitialized_( false ), deviceEnumerator_( NULL )
3928 Ветка препроцессора — #if PLATFORM_WINDOWS
3930   Объявляет — HRESULT hr = CoInitialize( NULL );
3931   Если ( !FAILED( hr ) )
3932     Записывает в coInitialized_ значение true
3933   Ветка препроцессора — #else
3934     Объявляет — HRESULT hr;
3938 Записывает в hr значение CoCreateInstance( __uuidof( MMDeviceEnumerator ), NULL, CLSCTX_ALL, __uuidof( IMMDeviceEnumerator ), ( void** ) &deviceEnumerator_ )
3942 Если ( FAILED( hr ) )
3943   Записывает в errorText_ значение "RtApiWasapi::RtApiWasapi: Unable to instantiate device enumerator"
3944   Вызывает error( RtAudioError::DRIVER_ERROR )
```

<a id="sym-1177899"></a>

## RtApiWasapi::~RtApiWasapi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3950 · function

```
RtApiWasapi::~RtApiWasapi()
```

AST · строки 3950–3960

```
3952 Если ( stream_.state != STREAM_CLOSED )
3953   Вызывает closeStream()
3955 Вызывает SAFE_RELEASE( deviceEnumerator_ )
3958 Если ( coInitialized_ )
3959   Вызывает CoUninitialize()
```

<a id="sym-1177900"></a>

## RtApiWasapi::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 3964 · function

```
unsigned int RtApiWasapi::getDeviceCount(void)
```

AST · строки 3964–4009

```
3966 Объявляет — unsigned int captureDeviceCount = 0;
3967 Объявляет — unsigned int renderDeviceCount = 0;
3969 Объявляет — IMMDeviceCollection* captureDevices = NULL;
3970 Объявляет — IMMDeviceCollection* renderDevices = NULL;
3973 Вызывает errorText_.clear()
3974 Объявляет — HRESULT hr = deviceEnumerator_->EnumAudioEndpoints( eCapture, DEVICE_STATE_ACTIVE, &captureDevices );
3975 Если ( FAILED( hr ) )
3976   Записывает в errorText_ значение "RtApiWasapi::getDeviceCount: Unable to retrieve capture device collection."
3977   Переходит к метке — goto Exit;
3980 Записывает в hr значение captureDevices->GetCount( &captureDeviceCount )
3981 Если ( FAILED( hr ) )
3982   Записывает в errorText_ значение "RtApiWasapi::getDeviceCount: Unable to retrieve capture device count."
3983   Переходит к метке — goto Exit;
3987 Записывает в hr значение deviceEnumerator_->EnumAudioEndpoints( eRender, DEVICE_STATE_ACTIVE, &renderDevices )
3988 Если ( FAILED( hr ) )
3989   Записывает в errorText_ значение "RtApiWasapi::getDeviceCount: Unable to retrieve render device collection."
3990   Переходит к метке — goto Exit;
3993 Записывает в hr значение renderDevices->GetCount( &renderDeviceCount )
3994 Если ( FAILED( hr ) )
3995   Записывает в errorText_ значение "RtApiWasapi::getDeviceCount: Unable to retrieve render device count."
3996   Переходит к метке — goto Exit;
3999 Операция — Exit: // release all references SAFE_RELEASE( captureDevices );
4002 Вызывает SAFE_RELEASE( renderDevices )
4004 Если ( errorText_.empty() )
4005   Возвращает captureDeviceCount + renderDeviceCount
4007 Вызывает error( RtAudioError::DRIVER_ERROR )
4008 Возвращает 0
```

<a id="sym-1177901"></a>

## RtApiWasapi::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4013 · function

```
RtAudio::DeviceInfo RtApiWasapi::getDeviceInfo(unsigned int device)
```

AST · строки 4013–4240

```
4015 Объявляет — RtAudio::DeviceInfo info;
4016 Объявляет — unsigned int captureDeviceCount = 0;
4017 Объявляет — unsigned int renderDeviceCount = 0;
4018 Объявляет — bool isCaptureDevice = false;
4019 Объявляет — std::string defaultDeviceId;
4020 Объявляет — LPWSTR strDefaultDeviceId = NULL;
4021 Объявляет — LPWSTR strDeviceId = NULL;
4023 Объявляет — PROPVARIANT deviceNameProp = {};
4025 Объявляет — IMMDeviceCollection* captureDevices = NULL;
4026 Объявляет — IMMDeviceCollection* renderDevices = NULL;
4027 Объявляет — IMMDevice* devicePtr = NULL;
4028 Объявляет — IMMDevice* defaultDevicePtr = NULL;
4029 Объявляет — IAudioClient* audioClient = NULL;
4030 Объявляет — IPropertyStore* devicePropStore = NULL;
4031 Объявляет — IPropertyStore* defaultDevicePropStore = NULL;
4033 Объявляет — WAVEFORMATEX* deviceFormat = NULL;
4036 Записывает в info.probed значение false
4039 Вызывает errorText_.clear()
4040 Объявляет — RtAudioError::Type errorType = RtAudioError::DRIVER_ERROR;
4041 Объявляет — HRESULT hr = deviceEnumerator_->EnumAudioEndpoints( eCapture, DEVICE_STATE_ACTIVE, &captureDevices );
4042 Если ( FAILED( hr ) )
4043   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve capture device collection."
4044   Переходит к метке — goto Exit;
4047 Записывает в hr значение captureDevices->GetCount( &captureDeviceCount )
4048 Если ( FAILED( hr ) )
4049   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve capture device count."
4050   Переходит к метке — goto Exit;
4054 Записывает в hr значение deviceEnumerator_->EnumAudioEndpoints( eRender, DEVICE_STATE_ACTIVE, &renderDevices )
4055 Если ( FAILED( hr ) )
4056   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve render device collection."
4057   Переходит к метке — goto Exit;
4060 Записывает в hr значение renderDevices->GetCount( &renderDeviceCount )
4061 Если ( FAILED( hr ) )
4062   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve render device count."
4063   Переходит к метке — goto Exit;
4067 Если ( device >= captureDeviceCount + renderDeviceCount )
4068   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Invalid device index."
4069   Записывает в errorType значение RtAudioError::INVALID_USE
4070   Переходит к метке — goto Exit;
4074 Если ( device >= renderDeviceCount )
4075   Записывает в hr значение captureDevices->Item( device - renderDeviceCount, &devicePtr )
4076   Если ( FAILED( hr ) )
4077     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve capture device handle."
4078     Переходит к метке — goto Exit;
4080   Записывает в isCaptureDevice значение true
4082 Иначе
4083   Записывает в hr значение renderDevices->Item( device, &devicePtr )
4084   Если ( FAILED( hr ) )
4085     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve render device handle."
4086     Переходит к метке — goto Exit;
4088   Записывает в isCaptureDevice значение false
4092 Если ( isCaptureDevice )
4093   Записывает в hr значение deviceEnumerator_->GetDefaultAudioEndpoint( eCapture, eConsole, &defaultDevicePtr )
4094   Если ( FAILED( hr ) )
4095     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve default capture device handle."
4096     Переходит к метке — goto Exit;
4099 Иначе
4100   Записывает в hr значение deviceEnumerator_->GetDefaultAudioEndpoint( eRender, eConsole, &defaultDevicePtr )
4101   Если ( FAILED( hr ) )
4102     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve default render device handle."
4103     Переходит к метке — goto Exit;
4107 Записывает в hr значение defaultDevicePtr->GetId(&strDefaultDeviceId)
4108 Если (FAILED(hr))
4109   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to get default device Id."
4110   Переходит к метке — goto Exit;
4112 Записывает в defaultDeviceId значение convertCharPointerToStdString(strDefaultDeviceId)
4114 Записывает в hr значение devicePtr->GetId(&strDeviceId)
4115 Если (FAILED(hr))
4116   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to get device Id."
4117   Переходит к метке — goto Exit;
4119 Записывает в info.deviceId значение convertCharPointerToStdString(strDeviceId)
4121 Ветка препроцессора — #if PLATFORM_WINDOWS
4122   Записывает в hr значение defaultDevicePtr->OpenPropertyStore( STGM_READ, &defaultDevicePropStore )
4123   Если ( FAILED( hr ) )
4124     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to open default device property store."
4125     Переходит к метке — goto Exit;
4129   Записывает в hr значение devicePtr->OpenPropertyStore( STGM_READ, &devicePropStore )
4130   Если ( FAILED( hr ) )
4131     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to open device property store."
4132     Переходит к метке — goto Exit;
4135   Вызывает PropVariantInit( &deviceNameProp )
4137   Записывает в hr значение devicePropStore->GetValue( PKEY_Device_FriendlyName, &deviceNameProp )
4138   Если ( FAILED( hr ) )
4139     Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve device property: PKEY_Device_FriendlyName."
4140     Переходит к метке — goto Exit;
4143   Записывает в info.name значение convertCharPointerToStdString(deviceNameProp.pwszVal)
4144   Ветка препроцессора — #else // On Xbox One, we hardcode out defaults.
4145     Записывает в info.name значение std::string("Xbox Audio Input ")
4149 Если ( isCaptureDevice )
4150   Записывает в info.isDefaultInput значение info.deviceId == defaultDeviceId
4151   Записывает в info.isDefaultOutput значение false
4153 Иначе
4154   Записывает в info.isDefaultInput значение false
4155   Записывает в info.isDefaultOutput значение info.deviceId == defaultDeviceId
4155   Операция — ;
4159 Записывает в hr значение devicePtr->Activate( __uuidof( IAudioClient ), CLSCTX_ALL, NULL, ( void** ) &audioClient )
4160 Если ( FAILED( hr ) )
4161   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve device audio client."
4162   Переходит к метке — goto Exit;
4165 Записывает в hr значение audioClient->GetMixFormat( &deviceFormat )
4166 Если ( FAILED( hr ) )
4167   Записывает в errorText_ значение "RtApiWasapi::getDeviceInfo: Unable to retrieve device mix format."
4168   Переходит к метке — goto Exit;
4171 Если ( isCaptureDevice )
4172   Записывает в info.inputChannels значение deviceFormat->nChannels
4173   Записывает в info.outputChannels значение 0
4174   Записывает в info.duplexChannels значение 0
4176 Иначе
4177   Записывает в info.inputChannels значение 0
4178   Записывает в info.outputChannels значение deviceFormat->nChannels
4179   Записывает в info.duplexChannels значение 0
4183 Записывает в info.preferredSampleRate значение deviceFormat->nSamplesPerSec
4185 Вызывает info.sampleRates.clear()
4186 Вызывает info.sampleRates.push_back( deviceFormat->nSamplesPerSec )
4189 Записывает в info.nativeFormats значение 0
4191 Если ( deviceFormat->wFormatTag == WAVE_FORMAT_IEEE_FLOAT || ( deviceFormat->wFormatTag == WAVE_FORMAT_EXTENSIBLE && ( ( WAVEFORMATEXTENSIBLE* ) deviceFormat )->SubFormat == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT ) )
4195   Если ( deviceFormat->wBitsPerSample == 32 )
4196     Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT32
4198   Иначе
4198     Если ( deviceFormat->wBitsPerSample == 64 )
4199       Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT64
4202 Иначе
4202   Если ( deviceFormat->wFormatTag == WAVE_FORMAT_PCM || ( deviceFormat->wFormatTag == WAVE_FORMAT_EXTENSIBLE && ( ( WAVEFORMATEXTENSIBLE* ) deviceFormat )->SubFormat == KSDATAFORMAT_SUBTYPE_PCM ) )
4206     Если ( deviceFormat->wBitsPerSample == 8 )
4207       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
4209     Иначе
4209       Если ( deviceFormat->wBitsPerSample == 16 )
4210         Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
4212       Иначе
4212         Если ( deviceFormat->wBitsPerSample == 24 )
4213           Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT24
4215         Иначе
4215           Если ( deviceFormat->wBitsPerSample == 32 )
4216             Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT32
4221 Записывает в info.probed значение true
4223 Операция — Exit: // release all references PropVariantClear( &deviceNameProp );
4227 Вызывает SAFE_RELEASE( captureDevices )
4228 Вызывает SAFE_RELEASE( renderDevices )
4229 Вызывает SAFE_RELEASE( devicePtr )
4230 Вызывает SAFE_RELEASE( defaultDevicePtr )
4231 Вызывает SAFE_RELEASE( audioClient )
4232 Вызывает SAFE_RELEASE( devicePropStore )
4233 Вызывает SAFE_RELEASE( defaultDevicePropStore )
4235 Вызывает CoTaskMemFree( deviceFormat )
4237 Если ( !errorText_.empty() )
4238   Вызывает error( errorType )
4239 Возвращает info
```

<a id="sym-1177902"></a>

## RtApiWasapi::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4244 · function

```
unsigned int RtApiWasapi::getDefaultOutputDevice(void)
```

AST · строки 4244–4253

```
4246 Цикл — for ( unsigned int i = 0; i < getDeviceCount(); i++ )
4247   Если ( getDeviceInfo( i ).isDefaultOutput )
4248     Возвращает i
4252 Возвращает 0
```

<a id="sym-1177903"></a>

## RtApiWasapi::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4257 · function

```
unsigned int RtApiWasapi::getDefaultInputDevice(void)
```

AST · строки 4257–4266

```
4259 Цикл — for ( unsigned int i = 0; i < getDeviceCount(); i++ )
4260   Если ( getDeviceInfo( i ).isDefaultInput )
4261     Возвращает i
4265 Возвращает 0
```

<a id="sym-1177904"></a>

## RtApiWasapi::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4270 · function

```
void RtApiWasapi::closeStream(void)
```

AST с фрагментами · строки 4270–4311

```
4272 Если ( stream_.state == STREAM_CLOSED )
4273   Записывает в errorText_ значение "RtApiWasapi::closeStream: No open stream to close."
4274   Вызывает error( RtAudioError::WARNING )
4275   Завершает вызов без значения
4278 Если ( stream_.state != STREAM_STOPPED )
4279   Вызывает stopStream()
4282 Вызывает SAFE_RELEASE( ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient )
4283 Вызывает SAFE_RELEASE( ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient )
4285 Вызывает SAFE_RELEASE( ( ( WasapiHandle* ) stream_.apiHandle )->captureClient )
4286 Вызывает SAFE_RELEASE( ( ( WasapiHandle* ) stream_.apiHandle )->renderClient )
4288 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->captureEvent )
4289   Вызывает CloseHandle( ( ( WasapiHandle* ) stream_.apiHandle )->captureEvent )
4291 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->renderEvent )
4292   Вызывает CloseHandle( ( ( WasapiHandle* ) stream_.apiHandle )->renderEvent )
4294 Операция — delete ( WasapiHandle* ) stream_.apiHandle
4295 Записывает в stream_.apiHandle значение NULL
4297 Цикл — for ( int i = 0; i < 2; i++ )
4298   Если ( stream_.userBuffer[i] )
4299     Вызывает free( stream_.userBuffer[i] )
4300     Записывает в stream_.userBuffer[i] значение 0
4304 Если ( stream_.deviceBuffer )
4305   Вызывает free( stream_.deviceBuffer )
4306   Записывает в stream_.deviceBuffer значение 0
4310 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177905"></a>

## RtApiWasapi::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4315 · function

```
void RtApiWasapi::startStream(void)
```

AST · строки 4315–4339

```
4317 Вызывает verifyStream()
4319 Если ( stream_.state == STREAM_RUNNING )
4320   Записывает в errorText_ значение "RtApiWasapi::startStream: The stream is already running."
4321   Вызывает error( RtAudioError::WARNING )
4322   Завершает вызов без значения
4326 Записывает в stream_.state значение STREAM_RUNNING
4329 Записывает в stream_.callbackInfo.thread значение ( ThreadHandle ) CreateThread( NULL, 0, runWasapiThread, this, CREATE_SUSPENDED, NULL )
4331 Если ( !stream_.callbackInfo.thread )
4332   Записывает в errorText_ значение "RtApiWasapi::startStream: Unable to instantiate callback thread."
4333   Вызывает error( RtAudioError::THREAD_ERROR )
4335 Иначе
4336   Вызывает SetThreadPriority( ( void* ) stream_.callbackInfo.thread, stream_.callbackInfo.priority )
4337   Вызывает ResumeThread( ( void* ) stream_.callbackInfo.thread )
```

<a id="sym-1177906"></a>

## RtApiWasapi::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4343 · function

```
void RtApiWasapi::stopStream(void)
```

AST · строки 4343–4392

```
4345 Вызывает verifyStream()
4347 Если ( stream_.state == STREAM_STOPPED )
4348   Записывает в errorText_ значение "RtApiWasapi::stopStream: The stream is already stopped."
4349   Вызывает error( RtAudioError::WARNING )
4350   Завершает вызов без значения
4354 Записывает в stream_.state значение STREAM_STOPPING
4357 Цикл с условием — while( stream_.state != STREAM_STOPPED )
4358   Вызывает Sleep( 1 )
4362 Вызывает Sleep( 1000 * stream_.bufferSize / stream_.sampleRate )
4365 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient )
4366   Объявляет — HRESULT hr = ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient->Stop();
4367   Если ( FAILED( hr ) )
4368     Записывает в errorText_ значение "RtApiWasapi::stopStream: Unable to stop capture stream."
4369     Вызывает error( RtAudioError::DRIVER_ERROR )
4370     Завершает вызов без значения
4375 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient )
4376   Объявляет — HRESULT hr = ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient->Stop();
4377   Если ( FAILED( hr ) )
4378     Записывает в errorText_ значение "RtApiWasapi::stopStream: Unable to stop render stream."
4379     Вызывает error( RtAudioError::DRIVER_ERROR )
4380     Завершает вызов без значения
4385 Если ( stream_.callbackInfo.thread && !CloseHandle( ( void* ) stream_.callbackInfo.thread ) )
4386   Записывает в errorText_ значение "RtApiWasapi::stopStream: Unable to close callback thread."
4387   Вызывает error( RtAudioError::THREAD_ERROR )
4388   Завершает вызов без значения
4391 Записывает в stream_.callbackInfo.thread значение (ThreadHandle) NULL
```

<a id="sym-1177907"></a>

## RtApiWasapi::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4396 · function

```
void RtApiWasapi::abortStream(void)
```

AST · строки 4396–4442

```
4398 Вызывает verifyStream()
4400 Если ( stream_.state == STREAM_STOPPED )
4401   Записывает в errorText_ значение "RtApiWasapi::abortStream: The stream is already stopped."
4402   Вызывает error( RtAudioError::WARNING )
4403   Завершает вызов без значения
4407 Записывает в stream_.state значение STREAM_STOPPING
4410 Цикл с условием — while ( stream_.state != STREAM_STOPPED )
4411   Вызывает Sleep( 1 )
4415 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient )
4416   Объявляет — HRESULT hr = ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient->Stop();
4417   Если ( FAILED( hr ) )
4418     Записывает в errorText_ значение "RtApiWasapi::abortStream: Unable to stop capture stream."
4419     Вызывает error( RtAudioError::DRIVER_ERROR )
4420     Завершает вызов без значения
4425 Если ( ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient )
4426   Объявляет — HRESULT hr = ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient->Stop();
4427   Если ( FAILED( hr ) )
4428     Записывает в errorText_ значение "RtApiWasapi::abortStream: Unable to stop render stream."
4429     Вызывает error( RtAudioError::DRIVER_ERROR )
4430     Завершает вызов без значения
4435 Если ( stream_.callbackInfo.thread && !CloseHandle( ( void* ) stream_.callbackInfo.thread ) )
4436   Записывает в errorText_ значение "RtApiWasapi::abortStream: Unable to close callback thread."
4437   Вызывает error( RtAudioError::THREAD_ERROR )
4438   Завершает вызов без значения
4441 Записывает в stream_.callbackInfo.thread значение (ThreadHandle) NULL
```

<a id="sym-1177908"></a>

## RtApiWasapi::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4446 · function

```
bool RtApiWasapi::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 4446–4654

```
4451 Объявляет — bool methodResult = FAILURE;
4452 Объявляет — unsigned int captureDeviceCount = 0;
4453 Объявляет — unsigned int renderDeviceCount = 0;
4455 Объявляет — IMMDeviceCollection* captureDevices = NULL;
4456 Объявляет — IMMDeviceCollection* renderDevices = NULL;
4457 Объявляет — IMMDevice* devicePtr = NULL;
4458 Объявляет — WAVEFORMATEX* deviceFormat = NULL;
4459 Объявляет — unsigned int bufferBytes;
4460 Записывает в stream_.state значение STREAM_STOPPED
4461 Объявляет — RtAudio::DeviceInfo deviceInfo;
4464 Если ( !stream_.apiHandle )
4465   Записывает в stream_.apiHandle значение ( void* ) new WasapiHandle()
4468 Вызывает errorText_.clear()
4469 Объявляет — RtAudioError::Type errorType = RtAudioError::DRIVER_ERROR;
4470 Объявляет — HRESULT hr = deviceEnumerator_->EnumAudioEndpoints( eCapture, DEVICE_STATE_ACTIVE, &captureDevices );
4471 Если ( FAILED( hr ) )
4472   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve capture device collection."
4473   Переходит к метке — goto Exit;
4476 Записывает в hr значение captureDevices->GetCount( &captureDeviceCount )
4477 Если ( FAILED( hr ) )
4478   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve capture device count."
4479   Переходит к метке — goto Exit;
4483 Записывает в hr значение deviceEnumerator_->EnumAudioEndpoints( eRender, DEVICE_STATE_ACTIVE, &renderDevices )
4484 Если ( FAILED( hr ) )
4485   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve render device collection."
4486   Переходит к метке — goto Exit;
4489 Записывает в hr значение renderDevices->GetCount( &renderDeviceCount )
4490 Если ( FAILED( hr ) )
4491   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve render device count."
4492   Переходит к метке — goto Exit;
4496 Если ( device >= captureDeviceCount + renderDeviceCount )
4497   Записывает в errorType значение RtAudioError::INVALID_USE
4498   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Invalid device index."
4499   Переходит к метке — goto Exit;
4502 Записывает в deviceInfo значение getDeviceInfo( device )
4505 Если ( sampleRate != deviceInfo.preferredSampleRate )
4507   Записывает в errorType значение RtAudioError::INVALID_USE
4508   Объявляет — std::stringstream ss;
4509   Операция — ss << "RtApiWasapi::probeDeviceOpen: " << sampleRate << "Hz sample rate not supported. This device only supports " << deviceInfo.preferredSampleRate << "Hz."
4512   Записывает в errorText_ значение ss.str()
4513   Переходит к метке — goto Exit;
4517 Если ( device >= renderDeviceCount )
4518   Если ( mode != INPUT )
4519     Записывает в errorType значение RtAudioError::INVALID_USE
4520     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Capture device selected as output device."
4521     Переходит к метке — goto Exit;
4525   Объявляет — IAudioClient*& captureAudioClient = ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient;
4527   Записывает в hr значение captureDevices->Item( device - renderDeviceCount, &devicePtr )
4528   Если ( FAILED( hr ) )
4529     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve capture device handle."
4530     Переходит к метке — goto Exit;
4533   Записывает в hr значение devicePtr->Activate( __uuidof( IAudioClient ), CLSCTX_ALL, NULL, ( void** ) &captureAudioClient )
4535   Если ( FAILED( hr ) )
4536     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve device audio client."
4537     Переходит к метке — goto Exit;
4540   Записывает в hr значение captureAudioClient->GetMixFormat( &deviceFormat )
4541   Если ( FAILED( hr ) )
4542     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve device mix format."
4543     Переходит к метке — goto Exit;
4546   Записывает в stream_.nDeviceChannels[mode] значение deviceFormat->nChannels
4547   Вызывает captureAudioClient->GetStreamLatency( ( long long* ) &stream_.latency[mode] )
4549 Иначе
4550   Если ( mode != OUTPUT )
4551     Записывает в errorType значение RtAudioError::INVALID_USE
4552     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Render device selected as input device."
4553     Переходит к метке — goto Exit;
4557   Объявляет — IAudioClient*& renderAudioClient = ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient;
4559   Записывает в hr значение renderDevices->Item( device, &devicePtr )
4560   Если ( FAILED( hr ) )
4561     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve render device handle."
4562     Переходит к метке — goto Exit;
4565   Записывает в hr значение devicePtr->Activate( __uuidof( IAudioClient ), CLSCTX_ALL, NULL, ( void** ) &renderAudioClient )
4567   Если ( FAILED( hr ) )
4568     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve device audio client."
4569     Переходит к метке — goto Exit;
4572   Записывает в hr значение renderAudioClient->GetMixFormat( &deviceFormat )
4573   Если ( FAILED( hr ) )
4574     Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Unable to retrieve device mix format."
4575     Переходит к метке — goto Exit;
4578   Записывает в stream_.nDeviceChannels[mode] значение deviceFormat->nChannels
4579   Вызывает renderAudioClient->GetStreamLatency( ( long long* ) &stream_.latency[mode] )
4583 Если ( ( stream_.mode == OUTPUT && mode == INPUT ) || ( stream_.mode == INPUT && mode == OUTPUT ) )
4585   Записывает в stream_.mode значение DUPLEX
4587 Иначе
4588   Записывает в stream_.mode значение mode
4591 Записывает в stream_.device[mode] значение device
4592 Записывает в stream_.doByteSwap[mode] значение false
4593 Записывает в stream_.sampleRate значение sampleRate
4594 Записывает в stream_.bufferSize значение *bufferSize
4595 Записывает в stream_.nBuffers значение 1
4596 Записывает в stream_.nUserChannels[mode] значение channels
4597 Записывает в stream_.channelOffset[mode] значение firstChannel
4598 Записывает в stream_.userFormat значение format
4599 Записывает в stream_.deviceFormat[mode] значение deviceInfo.nativeFormats
4601 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
4602   Записывает в stream_.userInterleaved значение false
4603 Иначе
4604   Записывает в stream_.userInterleaved значение true
4605 Записывает в stream_.deviceInterleaved[mode] значение true
4608 Записывает в stream_.doConvertBuffer[mode] значение false
4609 Если ( stream_.userFormat != stream_.deviceFormat[mode] || stream_.nUserChannels[0] != stream_.nDeviceChannels[0] || stream_.nUserChannels[1] != stream_.nDeviceChannels[1])
4612   Записывает в stream_.doConvertBuffer[mode] значение true
4613 Иначе
4613   Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
4615     Записывает в stream_.doConvertBuffer[mode] значение true
4617 Если ( stream_.doConvertBuffer[mode] )
4618   Вызывает setConvertInfo( mode, 0 )
4621 Записывает в bufferBytes значение stream_.nUserChannels[mode] * stream_.bufferSize * formatBytes( stream_.userFormat )
4623 Записывает в stream_.userBuffer[mode] значение ( char* ) calloc( bufferBytes, 1 )
4624 Если ( !stream_.userBuffer[mode] )
4625   Записывает в errorType значение RtAudioError::MEMORY_ERROR
4626   Записывает в errorText_ значение "RtApiWasapi::probeDeviceOpen: Error allocating user buffer memory."
4627   Переходит к метке — goto Exit;
4630 Если ( options && options->flags & RTAUDIO_SCHEDULE_REALTIME )
4631   Записывает в stream_.callbackInfo.priority значение 15
4632 Иначе
4633   Записывает в stream_.callbackInfo.priority значение 0
4638 Записывает в methodResult значение SUCCESS
4640 Операция — Exit: //clean up SAFE_RELEASE( captureDevices );
4643 Вызывает SAFE_RELEASE( renderDevices )
4644 Вызывает SAFE_RELEASE( devicePtr )
4645 Вызывает CoTaskMemFree( deviceFormat )
4648 Если ( methodResult == FAILURE )
4649   Вызывает closeStream()
4651 Если ( !errorText_.empty() )
4652   Вызывает error( errorType )
4653 Возвращает methodResult
```

<a id="sym-1177909"></a>

## RtApiWasapi::runWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4658 · function

```
DWORD WINAPI RtApiWasapi::runWasapiThread(void * wasapiPtr)
```

AST · строки 4658–4664

```
4660 Если ( wasapiPtr )
4661   Вызывает ( ( RtApiWasapi* ) wasapiPtr )->wasapiThread()
4663 Возвращает 0
```

<a id="sym-1177910"></a>

## RtApiWasapi::stopWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4666 · function

```
DWORD WINAPI RtApiWasapi::stopWasapiThread(void * wasapiPtr)
```

AST · строки 4666–4672

```
4668 Если ( wasapiPtr )
4669   Вызывает ( ( RtApiWasapi* ) wasapiPtr )->stopStream()
4671 Возвращает 0
```

<a id="sym-1177911"></a>

## RtApiWasapi::abortWasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4674 · function

```
DWORD WINAPI RtApiWasapi::abortWasapiThread(void * wasapiPtr)
```

AST · строки 4674–4680

```
4676 Если ( wasapiPtr )
4677   Вызывает ( ( RtApiWasapi* ) wasapiPtr )->abortStream()
4679 Возвращает 0
```

<a id="sym-1177912"></a>

## RtApiWasapi::wasapiThread

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 4684 · function

```
void RtApiWasapi::wasapiThread()
```

AST · строки 4684–5165

```
4686 Ветка препроцессора — #if PLATFORM_WINDOWS
4688   Вызывает CoInitialize( NULL )
4691 Объявляет — HRESULT hr;
4693 Объявляет — IAudioClient* captureAudioClient = ( ( WasapiHandle* ) stream_.apiHandle )->captureAudioClient;
4694 Объявляет — IAudioClient* renderAudioClient = ( ( WasapiHandle* ) stream_.apiHandle )->renderAudioClient;
4695 Объявляет — IAudioCaptureClient* captureClient = ( ( WasapiHandle* ) stream_.apiHandle )->captureClient;
4696 Объявляет — IAudioRenderClient* renderClient = ( ( WasapiHandle* ) stream_.apiHandle )->renderClient;
4697 Объявляет — HANDLE captureEvent = ( ( WasapiHandle* ) stream_.apiHandle )->captureEvent;
4698 Объявляет — HANDLE renderEvent = ( ( WasapiHandle* ) stream_.apiHandle )->renderEvent;
4700 Объявляет — WAVEFORMATEX* captureFormat = NULL;
4701 Объявляет — WAVEFORMATEX* renderFormat = NULL;
4702 Объявляет — WasapiBuffer captureBuffer;
4703 Объявляет — WasapiBuffer renderBuffer;
4706 Объявляет — RtAudioCallback callback = ( RtAudioCallback ) stream_.callbackInfo.callback;
4707 Объявляет — BYTE* streamBuffer = NULL;
4708 Объявляет — unsigned long captureFlags = 0;
4709 Объявляет — unsigned int bufferFrameCount = 0;
4710 Объявляет — unsigned int numFramesPadding = 0;
4711 Объявляет — bool callbackPushed = false;
4712 Объявляет — bool callbackPulled = false;
4713 Объявляет — bool callbackStopped = false;
4714 Объявляет — int callbackResult = 0;
4716 Объявляет — unsigned int deviceBuffSize = 0;
4718 Вызывает errorText_.clear()
4719 Объявляет — RtAudioError::Type errorType = RtAudioError::DRIVER_ERROR;
4721 Ветка препроцессора — #if PLATFORM_WINDOWS
4723   Объявляет — HMODULE AvrtDll = LoadLibrary( (LPCTSTR) "AVRT.dll" );
4724   Если ( AvrtDll )
4725     Объявляет — DWORD taskIndex = 0;
4726     Объявляет — TAvSetMmThreadCharacteristicsPtr AvSetMmThreadCharacteristicsPtr = ( TAvSetMmThreadCharacteristicsPtr ) GetProcAddress( AvrtDll, "AvSetMmThreadCharacteristicsW" );
4727     Вызывает AvSetMmThreadCharacteristicsPtr( L"Pro Audio", &taskIndex )
4728     Вызывает FreeLibrary( AvrtDll )
4733 Если ( captureAudioClient )
4734   Записывает в hr значение captureAudioClient->GetMixFormat( &captureFormat )
4735   Если ( FAILED( hr ) )
4736     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve device mix format."
4737     Переходит к метке — goto Exit;
4740   Ветка препроцессора — #if PLATFORM_WINDOWS
4742     Объявляет — REFERENCE_TIME desiredBufferPeriod = ( REFERENCE_TIME ) ( ( float ) stream_.bufferSize * 10000000 / captureFormat->nSamplesPerSec );
4743     Ветка препроцессора — #else
4744       Объявляет — REFERENCE_TIME desiredBufferPeriod = 0;
4747   Если ( !captureClient )
4748     Записывает в hr значение captureAudioClient->Initialize( AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, desiredBufferPeriod, desiredBufferPeriod, captureFormat, NULL )
4754     Если ( FAILED( hr ) )
4755       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to initialize capture audio client."
4756       Переходит к метке — goto Exit;
4759     Записывает в hr значение captureAudioClient->GetService( __uuidof( IAudioCaptureClient ), ( void** ) &captureClient )
4761     Если ( FAILED( hr ) )
4762       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve capture client handle."
4763       Переходит к метке — goto Exit;
4767     Записывает в captureEvent значение CreateEvent( NULL, FALSE, FALSE, NULL )
4768     Если ( !captureEvent )
4769       Записывает в errorType значение RtAudioError::SYSTEM_ERROR
4770       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to create capture event."
4771       Переходит к метке — goto Exit;
4774     Записывает в hr значение captureAudioClient->SetEventHandle( captureEvent )
4775     Если ( FAILED( hr ) )
4776       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to set capture event handle."
4777       Переходит к метке — goto Exit;
4780     Записывает в ( ( WasapiHandle* ) stream_.apiHandle )->captureClient значение captureClient
4781     Записывает в ( ( WasapiHandle* ) stream_.apiHandle )->captureEvent значение captureEvent
4784   Объявляет — unsigned int inBufferSize = 0;
4785   Записывает в hr значение captureAudioClient->GetBufferSize( &inBufferSize )
4786   Если ( FAILED( hr ) )
4787     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to get capture buffer size."
4788     Переходит к метке — goto Exit;
4792   Объявляет — unsigned int outBufferSize = ( unsigned int ) stream_.bufferSize * stream_.nDeviceChannels[INPUT];
4793   Обновляет inBufferSize операцией *= с stream_.nDeviceChannels[INPUT]
4796   Вызывает captureBuffer.setBufferSize( inBufferSize + outBufferSize, formatBytes( stream_.deviceFormat[INPUT] ) )
4799   Записывает в hr значение captureAudioClient->Reset()
4800   Если ( FAILED( hr ) )
4801     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to reset capture stream."
4802     Переходит к метке — goto Exit;
4806   Записывает в hr значение captureAudioClient->Start()
4807   Если ( FAILED( hr ) )
4808     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to start capture stream."
4809     Переходит к метке — goto Exit;
4814 Если ( renderAudioClient )
4815   Записывает в hr значение renderAudioClient->GetMixFormat( &renderFormat )
4816   Если ( FAILED( hr ) )
4817     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve device mix format."
4818     Переходит к метке — goto Exit;
4822   Объявляет — REFERENCE_TIME desiredBufferPeriod = ( REFERENCE_TIME ) ( ( float ) stream_.bufferSize * 10000000 / renderFormat->nSamplesPerSec );
4824   Если ( !renderClient )
4825     Записывает в hr значение renderAudioClient->Initialize( AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, desiredBufferPeriod, desiredBufferPeriod, renderFormat, NULL )
4831     Если ( FAILED( hr ) )
4832       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to initialize render audio client."
4833       Переходит к метке — goto Exit;
4836     Записывает в hr значение renderAudioClient->GetService( __uuidof( IAudioRenderClient ), ( void** ) &renderClient )
4838     Если ( FAILED( hr ) )
4839       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve render client handle."
4840       Переходит к метке — goto Exit;
4844     Записывает в renderEvent значение CreateEvent( NULL, FALSE, FALSE, NULL )
4845     Если ( !renderEvent )
4846       Записывает в errorType значение RtAudioError::SYSTEM_ERROR
4847       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to create render event."
4848       Переходит к метке — goto Exit;
4851     Записывает в hr значение renderAudioClient->SetEventHandle( renderEvent )
4852     Если ( FAILED( hr ) )
4853       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to set render event handle."
4854       Переходит к метке — goto Exit;
4857     Записывает в ( ( WasapiHandle* ) stream_.apiHandle )->renderClient значение renderClient
4858     Записывает в ( ( WasapiHandle* ) stream_.apiHandle )->renderEvent значение renderEvent
4861   Объявляет — unsigned int outBufferSize = 0;
4862   Записывает в hr значение renderAudioClient->GetBufferSize( &outBufferSize )
4863   Если ( FAILED( hr ) )
4864     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to get render buffer size."
4865     Переходит к метке — goto Exit;
4869   Объявляет — unsigned int inBufferSize = ( unsigned int ) stream_.bufferSize * stream_.nDeviceChannels[OUTPUT];
4870   Обновляет outBufferSize операцией *= с stream_.nDeviceChannels[OUTPUT]
4873   Вызывает renderBuffer.setBufferSize( inBufferSize + outBufferSize, formatBytes( stream_.deviceFormat[OUTPUT] ) )
4876   Записывает в hr значение renderAudioClient->Reset()
4877   Если ( FAILED( hr ) )
4878     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to reset render stream."
4879     Переходит к метке — goto Exit;
4883   Записывает в hr значение renderAudioClient->Start()
4884   Если ( FAILED( hr ) )
4885     Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to start render stream."
4886     Переходит к метке — goto Exit;
4890 Если ( stream_.mode == INPUT )
4891   Объявляет — using namespace std;
4892   Записывает в deviceBuffSize значение stream_.bufferSize * stream_.nDeviceChannels[INPUT] * formatBytes( stream_.deviceFormat[INPUT] )
4894 Иначе
4894   Если ( stream_.mode == OUTPUT )
4895     Записывает в deviceBuffSize значение stream_.bufferSize * stream_.nDeviceChannels[OUTPUT] * formatBytes( stream_.deviceFormat[OUTPUT] )
4897   Иначе
4897     Если ( stream_.mode == DUPLEX )
4898       Записывает в deviceBuffSize значение std::max( stream_.bufferSize * stream_.nDeviceChannels[INPUT] * formatBytes( stream_.deviceFormat[INPUT] ), stream_.bufferSize * stream_.nDeviceChannels[OUTPUT] * formatBytes( stream_.deviceFormat[OUTPUT] ) )
4902 Записывает в stream_.deviceBuffer значение ( char* ) malloc( deviceBuffSize )
4903 Если ( !stream_.deviceBuffer )
4904   Записывает в errorType значение RtAudioError::MEMORY_ERROR
4905   Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Error allocating device buffer memory."
4906   Переходит к метке — goto Exit;
4910 Цикл с условием — while ( stream_.state != STREAM_STOPPING )
4911   Если ( !callbackPulled )
4917     Если ( captureAudioClient )
4919       Записывает в callbackPulled значение captureBuffer.pullBuffer( stream_.deviceBuffer, ( unsigned int ) stream_.bufferSize * stream_.nDeviceChannels[INPUT], stream_.deviceFormat[INPUT] )
4923       Если ( callbackPulled )
4924         Если ( stream_.doConvertBuffer[INPUT] )
4926           Вызывает convertBuffer( stream_.userBuffer[INPUT], stream_.deviceBuffer, stream_.convertInfo[INPUT] )
4930         Иначе
4932           Вызывает memcpy( stream_.userBuffer[INPUT], stream_.deviceBuffer, stream_.bufferSize * stream_.nUserChannels[INPUT] * formatBytes( stream_.userFormat ) )
4938     Иначе
4940       Записывает в callbackPulled значение true
4949     Если ( callbackPulled && !callbackStopped )
4951       Записывает в callbackResult значение callback( stream_.userBuffer[OUTPUT], stream_.userBuffer[INPUT], stream_.bufferSize, getStreamTime(), captureFlags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY ? RTAUDIO_INPUT_OVERFLOW : 0, stream_.callbackInfo.userData )
4959       Если ( callbackResult == 1 )
4961         Объявляет — HANDLE threadHandle = CreateThread( NULL, 0, stopWasapiThread, this, 0, NULL );
4962         Если ( !threadHandle )
4963           Записывает в errorType значение RtAudioError::THREAD_ERROR
4964           Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to instantiate stream stop thread."
4965           Переходит к метке — goto Exit;
4967         Иначе
4967           Если ( !CloseHandle( threadHandle ) )
4968             Записывает в errorType значение RtAudioError::THREAD_ERROR
4969             Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to close stream stop thread handle."
4970             Переходит к метке — goto Exit;
4973         Записывает в callbackStopped значение true
4975       Иначе
4975         Если ( callbackResult == 2 )
4977           Объявляет — HANDLE threadHandle = CreateThread( NULL, 0, abortWasapiThread, this, 0, NULL );
4978           Если ( !threadHandle )
4979             Записывает в errorType значение RtAudioError::THREAD_ERROR
4980             Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to instantiate stream abort thread."
4981             Переходит к метке — goto Exit;
4983           Иначе
4983             Если ( !CloseHandle( threadHandle ) )
4984               Записывает в errorType значение RtAudioError::THREAD_ERROR
4985               Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to close stream abort thread handle."
4986               Переходит к метке — goto Exit;
4989           Записывает в callbackStopped значение true
4999   Если ( renderAudioClient && callbackPulled )
5000     Если ( stream_.doConvertBuffer[OUTPUT] )
5002       Вызывает convertBuffer( stream_.deviceBuffer, stream_.userBuffer[OUTPUT], stream_.convertInfo[OUTPUT] )
5009     Записывает в callbackPushed значение renderBuffer.pushBuffer( stream_.deviceBuffer, stream_.bufferSize * stream_.nDeviceChannels[OUTPUT], stream_.deviceFormat[OUTPUT] )
5013   Иначе
5015     Записывает в callbackPushed значение true
5024   Если ( captureAudioClient )
5026     Если ( !callbackPulled )
5027       Вызывает WaitForSingleObject( captureEvent, INFINITE )
5031     Записывает в hr значение captureClient->GetBuffer( &streamBuffer, &bufferFrameCount, &captureFlags, NULL, NULL )
5034     Если ( FAILED( hr ) )
5035       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve capture buffer."
5036       Переходит к метке — goto Exit;
5039     Если ( bufferFrameCount != 0 )
5041       Если ( captureBuffer.pushBuffer( ( char* ) streamBuffer, bufferFrameCount * stream_.nDeviceChannels[INPUT], stream_.deviceFormat[INPUT] ) )
5046         Записывает в hr значение captureClient->ReleaseBuffer( bufferFrameCount )
5047         Если ( FAILED( hr ) )
5048           Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release capture buffer."
5049           Переходит к метке — goto Exit;
5052       Иначе
5055         Записывает в hr значение captureClient->ReleaseBuffer( 0 )
5056         Если ( FAILED( hr ) )
5057           Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release capture buffer."
5058           Переходит к метке — goto Exit;
5062     Иначе
5065       Записывает в hr значение captureClient->ReleaseBuffer( 0 )
5066       Если ( FAILED( hr ) )
5067         Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release capture buffer."
5068         Переходит к метке — goto Exit;
5080   Если ( renderAudioClient )
5082     Если ( callbackPulled && !callbackPushed )
5083       Вызывает WaitForSingleObject( renderEvent, INFINITE )
5087     Записывает в hr значение renderAudioClient->GetBufferSize( &bufferFrameCount )
5088     Если ( FAILED( hr ) )
5089       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve render buffer size."
5090       Переходит к метке — goto Exit;
5093     Записывает в hr значение renderAudioClient->GetCurrentPadding( &numFramesPadding )
5094     Если ( FAILED( hr ) )
5095       Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve render buffer padding."
5096       Переходит к метке — goto Exit;
5099     Обновляет bufferFrameCount операцией -= с numFramesPadding
5101     Если ( bufferFrameCount != 0 )
5102       Записывает в hr значение renderClient->GetBuffer( bufferFrameCount, &streamBuffer )
5103       Если ( FAILED( hr ) )
5104         Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to retrieve render buffer."
5105         Переходит к метке — goto Exit;
5110       Если ( renderBuffer.pullBuffer( ( char* ) streamBuffer, bufferFrameCount * stream_.nDeviceChannels[OUTPUT], stream_.deviceFormat[OUTPUT] ) )
5115         Записывает в hr значение renderClient->ReleaseBuffer( bufferFrameCount, 0 )
5116         Если ( FAILED( hr ) )
5117           Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release render buffer."
5118           Переходит к метке — goto Exit;
5121       Иначе
5124         Записывает в hr значение renderClient->ReleaseBuffer( 0, 0 )
5125         Если ( FAILED( hr ) )
5126           Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release render buffer."
5127           Переходит к метке — goto Exit;
5131     Иначе
5134       Записывает в hr значение renderClient->ReleaseBuffer( 0, 0 )
5135       Если ( FAILED( hr ) )
5136         Записывает в errorText_ значение "RtApiWasapi::wasapiThread: Unable to release render buffer."
5137         Переходит к метке — goto Exit;
5143   Если ( callbackPushed )
5144     Записывает в callbackPulled значение false
5146     Вызывает RtApi::tickStreamTime()
5151 Операция — Exit: // clean up CoTaskMemFree( captureFormat );
5154 Вызывает CoTaskMemFree( renderFormat )
5156 Вызывает CoUninitialize()
5159 Записывает в stream_.state значение STREAM_STOPPED
5161 Если ( errorText_.empty() )
5162   Завершает вызов без значения
5163 Иначе
5164   Вызывает error( errorType )
```

<a id="sym-1177913"></a>

## dsPointerBetween

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5200 · function

```
DWORD dsPointerBetween(DWORD pointer,DWORD laterPointer,DWORD earlierPointer,DWORD bufferSize)
```

AST · строки 5200–5206

```
5202 Если ( pointer > bufferSize )
5202   Обновляет pointer операцией -= с bufferSize
5203 Если ( laterPointer < earlierPointer )
5203   Обновляет laterPointer операцией += с bufferSize
5204 Если ( pointer < earlierPointer )
5204   Обновляет pointer операцией += с bufferSize
5205 Возвращает pointer >= earlierPointer && pointer < laterPointer
```

<a id="sym-1177914"></a>

## DsHandle::DsHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5221 · function

```
DsHandle::DsHandle()
```

AST · строки 5221–5222

```
5222 Инициализирует — :drainCounter(0), internalDrain(false)
5222 Записывает в id[0] значение 0
5222 Записывает в id[1] значение 0
5222 Записывает в buffer[0] значение 0
5222 Записывает в buffer[1] значение 0
5222 Записывает в xrun[0] значение false
5222 Записывает в xrun[1] значение false
5222 Записывает в bufferPointer[0] значение 0
5222 Записывает в bufferPointer[1] значение 0
```

<a id="sym-1177915"></a>

## deviceQueryCallback

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5227 · prototype

```
BOOL CALLBACK deviceQueryCallback(LPGUID lpguid,LPCTSTR description,LPCTSTR module,LPVOID lpContext)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177932)

Комментарий исходника

```
Declarations for utility functions, callbacks, and structures
specific to the DirectSound implementation.
```

<a id="sym-1177916"></a>

## getErrorString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5232 · prototype

```
const char * getErrorString(int code)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177933)

<a id="sym-1177917"></a>

## callbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5234 · prototype

```
unsigned __stdcall callbackHandler(void * ptr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177931)

<a id="sym-1177918"></a>

## DsDevice::DsDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5242 · function

```
DsDevice::DsDevice()
```

AST · строки 5242–5243

```
5243 Инициализирует — : found(false)
5243 Записывает в validId[0] значение false
5243 Записывает в validId[1] значение false
```

<a id="sym-1177919"></a>

## RtApiDs::RtApiDs

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5251 · function

```
RtApiDs::RtApiDs()
```

AST · строки 5251–5258

```
5255 Записывает в coInitialized_ значение false
5256 Объявляет — HRESULT hr = CoInitialize( NULL );
5257 Если ( !FAILED( hr ) )
5257   Записывает в coInitialized_ значение true
```

<a id="sym-1177920"></a>

## RtApiDs::~RtApiDs

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5260 · function

```
RtApiDs::~RtApiDs()
```

AST · строки 5260–5264

```
5262 Если ( stream_.state != STREAM_CLOSED )
5262   Вызывает closeStream()
5263 Если ( coInitialized_ )
5263   Вызывает CoUninitialize()
```

<a id="sym-1177921"></a>

## RtApiDs::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5267 · function

```
unsigned int RtApiDs::getDefaultOutputDevice(void)
```

AST · строки 5267–5270

```
5269 Возвращает 0
```

<a id="sym-1177922"></a>

## RtApiDs::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5274 · function

```
unsigned int RtApiDs::getDefaultInputDevice(void)
```

AST · строки 5274–5277

```
5276 Возвращает 0
```

<a id="sym-1177923"></a>

## RtApiDs::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5279 · function

```
unsigned int RtApiDs::getDeviceCount(void)
```

AST · строки 5279–5313

```
5283 Цикл — for ( unsigned int i=0; i<dsDevices.size(); i++ )
5284   Записывает в dsDevices[i].found значение false
5287 Объявляет — struct DsProbeData probeInfo;
5288 Записывает в probeInfo.isInput значение false
5289 Записывает в probeInfo.dsDevices значение &dsDevices
5290 Объявляет — HRESULT result = DirectSoundEnumerate( (LPDSENUMCALLBACK) deviceQueryCallback, &probeInfo );
5291 Если ( FAILED( result ) )
5292   Операция — errorStream_ << "RtApiDs::getDeviceCount: error (" << getErrorString( result ) << ") enumerating output devices!"
5293   Записывает в errorText_ значение errorStream_.str()
5294   Вызывает error( RtAudioError::WARNING )
5298 Записывает в probeInfo.isInput значение true
5299 Записывает в result значение DirectSoundCaptureEnumerate( (LPDSENUMCALLBACK) deviceQueryCallback, &probeInfo )
5300 Если ( FAILED( result ) )
5301   Операция — errorStream_ << "RtApiDs::getDeviceCount: error (" << getErrorString( result ) << ") enumerating input devices!"
5302   Записывает в errorText_ значение errorStream_.str()
5303   Вызывает error( RtAudioError::WARNING )
5307 Цикл — for ( unsigned int i=0; i<dsDevices.size(); )
5308   Если ( dsDevices[i].found == false )
5308     Вызывает dsDevices.erase( dsDevices.begin() + i )
5309   Иначе
5309     Операция — i++
5312 Возвращает static_cast<unsigned int>(dsDevices.size())
```

<a id="sym-1177924"></a>

## RtApiDs::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5315 · function

```
RtAudio::DeviceInfo RtApiDs::getDeviceInfo(unsigned int device)
```

AST · строки 5315–5507

```
5317 Объявляет — RtAudio::DeviceInfo info;
5318 Записывает в info.probed значение false
5320 Если ( dsDevices.size() == 0 )
5322   Вызывает getDeviceCount()
5323   Если ( dsDevices.size() == 0 )
5324     Записывает в errorText_ значение "RtApiDs::getDeviceInfo: no devices found!"
5325     Вызывает error( RtAudioError::INVALID_USE )
5326     Возвращает info
5330 Если ( device >= dsDevices.size() )
5331   Записывает в errorText_ значение "RtApiDs::getDeviceInfo: device ID is invalid!"
5332   Вызывает error( RtAudioError::INVALID_USE )
5333   Возвращает info
5336 Объявляет — HRESULT result;
5337 Если ( dsDevices[ device ].validId[0] == false )
5337   Переходит к метке — goto probeInput;
5339 Объявляет — LPDIRECTSOUND output;
5340 Объявляет — DSCAPS outCaps;
5341 Записывает в result значение DirectSoundCreate( dsDevices[ device ].id[0], &output, NULL )
5342 Если ( FAILED( result ) )
5343   Операция — errorStream_ << "RtApiDs::getDeviceInfo: error (" << getErrorString( result ) << ") opening output device (" << dsDevices[ device ].name << ")!"
5344   Записывает в errorText_ значение errorStream_.str()
5345   Вызывает error( RtAudioError::WARNING )
5346   Переходит к метке — goto probeInput;
5349 Записывает в outCaps.dwSize значение sizeof( outCaps )
5350 Записывает в result значение output->GetCaps( &outCaps )
5351 Если ( FAILED( result ) )
5352   Вызывает output->Release()
5353   Операция — errorStream_ << "RtApiDs::getDeviceInfo: error (" << getErrorString( result ) << ") getting capabilities!"
5354   Записывает в errorText_ значение errorStream_.str()
5355   Вызывает error( RtAudioError::WARNING )
5356   Переходит к метке — goto probeInput;
5360 Записывает в info.outputChannels значение ( outCaps.dwFlags & DSCAPS_PRIMARYSTEREO ) ? 2 : 1
5363 Вызывает info.sampleRates.clear()
5364 Цикл — for ( unsigned int k=0; k<MAX_SAMPLE_RATES; k++ )
5365   Если ( SAMPLE_RATES[k] >= (unsigned int) outCaps.dwMinSecondarySampleRate && SAMPLE_RATES[k] <= (unsigned int) outCaps.dwMaxSecondarySampleRate )
5367     Вызывает info.sampleRates.push_back( SAMPLE_RATES[k] )
5369     Если ( !info.preferredSampleRate || ( SAMPLE_RATES[k] <= 48000 && SAMPLE_RATES[k] > info.preferredSampleRate ) )
5370       Записывает в info.preferredSampleRate значение SAMPLE_RATES[k]
5375 Если ( outCaps.dwFlags & DSCAPS_PRIMARY16BIT )
5375   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5376 Если ( outCaps.dwFlags & DSCAPS_PRIMARY8BIT )
5376   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5378 Вызывает output->Release()
5380 Если ( getDefaultOutputDevice() == device )
5381   Записывает в info.isDefaultOutput значение true
5383 Если ( dsDevices[ device ].validId[1] == false )
5384   Записывает в info.name значение dsDevices[ device ].name
5385   Записывает в info.deviceId значение convertGuidToStdString(dsDevices[device].id[0])
5386   Записывает в info.probed значение true
5387   Возвращает info
5390 Операция — probeInput: LPDIRECTSOUNDCAPTURE input;
5393 Записывает в result значение DirectSoundCaptureCreate( dsDevices[ device ].id[1], &input, NULL )
5394 Если ( FAILED( result ) )
5395   Операция — errorStream_ << "RtApiDs::getDeviceInfo: error (" << getErrorString( result ) << ") opening input device (" << dsDevices[ device ].name << ")!"
5396   Записывает в errorText_ значение errorStream_.str()
5397   Вызывает error( RtAudioError::WARNING )
5398   Возвращает info
5401 Объявляет — DSCCAPS inCaps;
5402 Записывает в inCaps.dwSize значение sizeof( inCaps )
5403 Записывает в result значение input->GetCaps( &inCaps )
5404 Если ( FAILED( result ) )
5405   Вызывает input->Release()
5406   Операция — errorStream_ << "RtApiDs::getDeviceInfo: error (" << getErrorString( result ) << ") getting object capabilities (" << dsDevices[ device ].name << ")!"
5407   Записывает в errorText_ значение errorStream_.str()
5408   Вызывает error( RtAudioError::WARNING )
5409   Возвращает info
5413 Записывает в info.inputChannels значение inCaps.dwChannels
5416 Объявляет — std::vector<unsigned int> rates;
5417 Если ( inCaps.dwChannels >= 2 )
5418   Если ( inCaps.dwFormats & WAVE_FORMAT_1S16 )
5418     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5419   Если ( inCaps.dwFormats & WAVE_FORMAT_2S16 )
5419     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5420   Если ( inCaps.dwFormats & WAVE_FORMAT_4S16 )
5420     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5421   Если ( inCaps.dwFormats & WAVE_FORMAT_96S16 )
5421     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5422   Если ( inCaps.dwFormats & WAVE_FORMAT_1S08 )
5422     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5423   Если ( inCaps.dwFormats & WAVE_FORMAT_2S08 )
5423     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5424   Если ( inCaps.dwFormats & WAVE_FORMAT_4S08 )
5424     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5425   Если ( inCaps.dwFormats & WAVE_FORMAT_48S08 )
5425     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5426   Если ( inCaps.dwFormats & WAVE_FORMAT_96S08 )
5426     Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5428   Если ( info.nativeFormats & RTAUDIO_SINT16 )
5429     Если ( inCaps.dwFormats & WAVE_FORMAT_1S16 )
5429       Вызывает rates.push_back( 11025 )
5430     Если ( inCaps.dwFormats & WAVE_FORMAT_2S16 )
5430       Вызывает rates.push_back( 22050 )
5431     Если ( inCaps.dwFormats & WAVE_FORMAT_4S16 )
5431       Вызывает rates.push_back( 44100 )
5432     Если ( inCaps.dwFormats & WAVE_FORMAT_48S16 )
5432       Вызывает rates.push_back( 48000 )
5433     Если ( inCaps.dwFormats & WAVE_FORMAT_96S16 )
5433       Вызывает rates.push_back( 96000 )
5435   Иначе
5435     Если ( info.nativeFormats & RTAUDIO_SINT8 )
5436       Если ( inCaps.dwFormats & WAVE_FORMAT_1S08 )
5436         Вызывает rates.push_back( 11025 )
5437       Если ( inCaps.dwFormats & WAVE_FORMAT_2S08 )
5437         Вызывает rates.push_back( 22050 )
5438       Если ( inCaps.dwFormats & WAVE_FORMAT_4S08 )
5438         Вызывает rates.push_back( 44100 )
5439       Если ( inCaps.dwFormats & WAVE_FORMAT_48S08 )
5439         Вызывает rates.push_back( 48000 )
5440       Если ( inCaps.dwFormats & WAVE_FORMAT_96S08 )
5440         Вызывает rates.push_back( 96000 )
5443 Иначе
5443   Если ( inCaps.dwChannels == 1 )
5444     Если ( inCaps.dwFormats & WAVE_FORMAT_1M16 )
5444       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5445     Если ( inCaps.dwFormats & WAVE_FORMAT_2M16 )
5445       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5446     Если ( inCaps.dwFormats & WAVE_FORMAT_4M16 )
5446       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5447     Если ( inCaps.dwFormats & WAVE_FORMAT_96M16 )
5447       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
5448     Если ( inCaps.dwFormats & WAVE_FORMAT_1M08 )
5448       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5449     Если ( inCaps.dwFormats & WAVE_FORMAT_2M08 )
5449       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5450     Если ( inCaps.dwFormats & WAVE_FORMAT_4M08 )
5450       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5451     Если ( inCaps.dwFormats & WAVE_FORMAT_48M08 )
5451       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5452     Если ( inCaps.dwFormats & WAVE_FORMAT_96M08 )
5452       Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
5454     Если ( info.nativeFormats & RTAUDIO_SINT16 )
5455       Если ( inCaps.dwFormats & WAVE_FORMAT_1M16 )
5455         Вызывает rates.push_back( 11025 )
5456       Если ( inCaps.dwFormats & WAVE_FORMAT_2M16 )
5456         Вызывает rates.push_back( 22050 )
5457       Если ( inCaps.dwFormats & WAVE_FORMAT_4M16 )
5457         Вызывает rates.push_back( 44100 )
5458       Если ( inCaps.dwFormats & WAVE_FORMAT_48M16 )
5458         Вызывает rates.push_back( 48000 )
5459       Если ( inCaps.dwFormats & WAVE_FORMAT_96M16 )
5459         Вызывает rates.push_back( 96000 )
5461     Иначе
5461       Если ( info.nativeFormats & RTAUDIO_SINT8 )
5462         Если ( inCaps.dwFormats & WAVE_FORMAT_1M08 )
5462           Вызывает rates.push_back( 11025 )
5463         Если ( inCaps.dwFormats & WAVE_FORMAT_2M08 )
5463           Вызывает rates.push_back( 22050 )
5464         Если ( inCaps.dwFormats & WAVE_FORMAT_4M08 )
5464           Вызывает rates.push_back( 44100 )
5465         Если ( inCaps.dwFormats & WAVE_FORMAT_48M08)
5465           Вызывает rates.push_back( 48000 )
5466         Если ( inCaps.dwFormats & WAVE_FORMAT_96M08 )
5466           Вызывает rates.push_back( 96000 )
5469   Иначе
5469     Записывает в info.inputChannels значение 0
5471 Вызывает input->Release()
5473 Если ( info.inputChannels == 0 )
5473   Возвращает info
5476 Объявляет — bool found;
5477 Цикл — for ( unsigned int i=0; i<rates.size(); i++ )
5478   Записывает в found значение false
5479   Цикл — for ( unsigned int j=0; j<info.sampleRates.size(); j++ )
5480     Если ( rates[i] == info.sampleRates[j] )
5481       Записывает в found значение true
5482       Выходит из ближайшего цикла или switch — break;
5485   Если ( found == false )
5485     Вызывает info.sampleRates.push_back( rates[i] )
5487 Вызывает std::sort( info.sampleRates.begin(), info.sampleRates.end() )
5490 Цикл — for (unsigned int i = 0; i < info.sampleRates.size(); i++)
5491   Если (info.sampleRates[i] > info.preferredSampleRate && info.preferredSampleRate < 48000)
5492     Записывает в info.preferredSampleRate значение info.sampleRates[i]
5497 Если ( info.outputChannels > 0 && info.inputChannels > 0 )
5498   Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
5500 Если ( device == 0 )
5500   Записывает в info.isDefaultInput значение true
5503 Записывает в info.name значение dsDevices[ device ].name
5504 Записывает в info.deviceId значение convertGuidToStdString(dsDevices[device].id[1])
5505 Записывает в info.probed значение true
5506 Возвращает info
```

<a id="sym-1177925"></a>

## RtApiDs::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 5509 · function

```
bool RtApiDs::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 5509–6003

```
5514 Если ( channels + firstChannel > 2 )
5515   Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: DirectSound does not support more than 2 channels per device."
5516   Возвращает FAILURE
5519 Объявляет — size_t nDevices = dsDevices.size();
5520 Если ( nDevices == 0 )
5522   Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: no devices found!"
5523   Возвращает FAILURE
5526 Если ( device >= nDevices )
5528   Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: device ID is invalid!"
5529   Возвращает FAILURE
5532 Если ( mode == OUTPUT )
5533   Если ( dsDevices[ device ].validId[0] == false )
5534     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: device (" << device << ") does not support output!"
5535     Записывает в errorText_ значение errorStream_.str()
5536     Возвращает FAILURE
5539 Иначе
5540   Если ( dsDevices[ device ].validId[1] == false )
5541     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: device (" << device << ") does not support input!"
5542     Записывает в errorText_ значение errorStream_.str()
5543     Возвращает FAILURE
5555 Объявляет — HWND hWnd = GetDesktopWindow();
5560 Объявляет — int nBuffers = 0;
5561 Если ( options )
5561   Записывает в nBuffers значение options->numberOfBuffers
5562 Если ( options && options->flags & RTAUDIO_MINIMIZE_LATENCY )
5562   Записывает в nBuffers значение 2
5563 Если ( nBuffers < 2 )
5563   Записывает в nBuffers значение 3
5567 Если ( *bufferSize < 32 )
5567   Записывает в *bufferSize значение 32
5571 Объявляет — WAVEFORMATEX waveFormat;
5572 Вызывает ZeroMemory( &waveFormat, sizeof(WAVEFORMATEX) )
5573 Записывает в waveFormat.wFormatTag значение WAVE_FORMAT_PCM
5574 Записывает в waveFormat.nChannels значение channels + firstChannel
5575 Записывает в waveFormat.nSamplesPerSec значение (unsigned long) sampleRate
5580 Объявляет — DWORD dsBufferSize = MINIMUM_DEVICE_BUFFER_SIZE;
5581 Объявляет — DWORD dsPointerLeadTime = 0;
5583 Объявляет — void *ohandle = 0, *bhandle = 0;
5584 Объявляет — HRESULT result;
5585 Если ( mode == OUTPUT )
5587   Объявляет — LPDIRECTSOUND output;
5588   Записывает в result значение DirectSoundCreate( dsDevices[ device ].id[0], &output, NULL )
5589   Если ( FAILED( result ) )
5590     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") opening output device (" << dsDevices[ device ].name << ")!"
5591     Записывает в errorText_ значение errorStream_.str()
5592     Возвращает FAILURE
5595   Объявляет — DSCAPS outCaps;
5596   Записывает в outCaps.dwSize значение sizeof( outCaps )
5597   Записывает в result значение output->GetCaps( &outCaps )
5598   Если ( FAILED( result ) )
5599     Вызывает output->Release()
5600     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") getting capabilities (" << dsDevices[ device ].name << ")!"
5601     Записывает в errorText_ значение errorStream_.str()
5602     Возвращает FAILURE
5606   Если ( channels + firstChannel == 2 && !( outCaps.dwFlags & DSCAPS_PRIMARYSTEREO ) )
5607     Операция — errorStream_ << "RtApiDs::getDeviceInfo: the output device (" << dsDevices[ device ].name << ") does not support stereo playback."
5608     Записывает в errorText_ значение errorStream_.str()
5609     Возвращает FAILURE
5614   Если ( outCaps.dwFlags & DSCAPS_PRIMARY16BIT && !( format == RTAUDIO_SINT8 && outCaps.dwFlags & DSCAPS_PRIMARY8BIT ) )
5616     Записывает в waveFormat.wBitsPerSample значение 16
5617     Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
5619   Иначе
5620     Записывает в waveFormat.wBitsPerSample значение 8
5621     Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
5623   Записывает в stream_.userFormat значение format
5626   Записывает в waveFormat.nBlockAlign значение waveFormat.nChannels * waveFormat.wBitsPerSample / 8
5627   Записывает в waveFormat.nAvgBytesPerSec значение waveFormat.nSamplesPerSec * waveFormat.nBlockAlign
5628   Записывает в dsPointerLeadTime значение nBuffers * (*bufferSize) * (waveFormat.wBitsPerSample / 8) * channels
5631   Цикл с условием — while ( dsPointerLeadTime * 2U > dsBufferSize )
5632     Обновляет dsBufferSize операцией *= с 2
5637   Записывает в result значение output->SetCooperativeLevel( hWnd, DSSCL_PRIORITY )
5638   Если ( FAILED( result ) )
5639     Вызывает output->Release()
5640     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") setting cooperative level (" << dsDevices[ device ].name << ")!"
5641     Записывает в errorText_ значение errorStream_.str()
5642     Возвращает FAILURE
5649   Объявляет — DSBUFFERDESC bufferDescription;
5650   Вызывает ZeroMemory( &bufferDescription, sizeof( DSBUFFERDESC ) )
5651   Записывает в bufferDescription.dwSize значение sizeof( DSBUFFERDESC )
5652   Записывает в bufferDescription.dwFlags значение DSBCAPS_PRIMARYBUFFER
5655   Объявляет — LPDIRECTSOUNDBUFFER buffer;
5656   Записывает в result значение output->CreateSoundBuffer( &bufferDescription, &buffer, NULL )
5657   Если ( FAILED( result ) )
5658     Вызывает output->Release()
5659     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") accessing primary buffer (" << dsDevices[ device ].name << ")!"
5660     Записывает в errorText_ значение errorStream_.str()
5661     Возвращает FAILURE
5665   Записывает в result значение buffer->SetFormat( &waveFormat )
5666   Если ( FAILED( result ) )
5667     Вызывает output->Release()
5668     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") setting primary buffer format (" << dsDevices[ device ].name << ")!"
5669     Записывает в errorText_ значение errorStream_.str()
5670     Возвращает FAILURE
5674   Вызывает ZeroMemory( &bufferDescription, sizeof( DSBUFFERDESC ) )
5675   Записывает в bufferDescription.dwSize значение sizeof( DSBUFFERDESC )
5676   Записывает в bufferDescription.dwFlags значение ( DSBCAPS_STICKYFOCUS | DSBCAPS_GLOBALFOCUS | DSBCAPS_GETCURRENTPOSITION2 | DSBCAPS_LOCHARDWARE )
5680   Записывает в bufferDescription.dwBufferBytes значение dsBufferSize
5681   Записывает в bufferDescription.lpwfxFormat значение &waveFormat
5685   Записывает в result значение output->CreateSoundBuffer( &bufferDescription, &buffer, NULL )
5686   Если ( FAILED( result ) )
5687     Записывает в bufferDescription.dwFlags значение ( DSBCAPS_STICKYFOCUS | DSBCAPS_GLOBALFOCUS | DSBCAPS_GETCURRENTPOSITION2 | DSBCAPS_LOCSOFTWARE )
5691     Записывает в result значение output->CreateSoundBuffer( &bufferDescription, &buffer, NULL )
5692     Если ( FAILED( result ) )
5693       Вызывает output->Release()
5694       Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") creating secondary buffer (" << dsDevices[ device ].name << ")!"
5695       Записывает в errorText_ значение errorStream_.str()
5696       Возвращает FAILURE
5701   Объявляет — DSBCAPS dsbcaps;
5702   Записывает в dsbcaps.dwSize значение sizeof( DSBCAPS )
5703   Записывает в result значение buffer->GetCaps( &dsbcaps )
5704   Если ( FAILED( result ) )
5705     Вызывает output->Release()
5706     Вызывает buffer->Release()
5707     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") getting buffer settings (" << dsDevices[ device ].name << ")!"
5708     Записывает в errorText_ значение errorStream_.str()
5709     Возвращает FAILURE
5712   Записывает в dsBufferSize значение dsbcaps.dwBufferBytes
5715   Объявляет — LPVOID audioPtr;
5716   Объявляет — DWORD dataLen;
5717   Записывает в result значение buffer->Lock( 0, dsBufferSize, &audioPtr, &dataLen, NULL, NULL, 0 )
5718   Если ( FAILED( result ) )
5719     Вызывает output->Release()
5720     Вызывает buffer->Release()
5721     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") locking buffer (" << dsDevices[ device ].name << ")!"
5722     Записывает в errorText_ значение errorStream_.str()
5723     Возвращает FAILURE
5727   Вызывает ZeroMemory( audioPtr, dataLen )
5730   Записывает в result значение buffer->Unlock( audioPtr, dataLen, NULL, 0 )
5731   Если ( FAILED( result ) )
5732     Вызывает output->Release()
5733     Вызывает buffer->Release()
5734     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") unlocking buffer (" << dsDevices[ device ].name << ")!"
5735     Записывает в errorText_ значение errorStream_.str()
5736     Возвращает FAILURE
5739   Записывает в ohandle значение (void *) output
5740   Записывает в bhandle значение (void *) buffer
5743 Если ( mode == INPUT )
5745   Объявляет — LPDIRECTSOUNDCAPTURE input;
5746   Записывает в result значение DirectSoundCaptureCreate( dsDevices[ device ].id[1], &input, NULL )
5747   Если ( FAILED( result ) )
5748     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") opening input device (" << dsDevices[ device ].name << ")!"
5749     Записывает в errorText_ значение errorStream_.str()
5750     Возвращает FAILURE
5753   Объявляет — DSCCAPS inCaps;
5754   Записывает в inCaps.dwSize значение sizeof( inCaps )
5755   Записывает в result значение input->GetCaps( &inCaps )
5756   Если ( FAILED( result ) )
5757     Вызывает input->Release()
5758     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") getting input capabilities (" << dsDevices[ device ].name << ")!"
5759     Записывает в errorText_ значение errorStream_.str()
5760     Возвращает FAILURE
5764   Если ( inCaps.dwChannels < channels + firstChannel )
5765     Записывает в errorText_ значение "RtApiDs::getDeviceInfo: the input device does not support requested input channels."
5766     Возвращает FAILURE
5771   Объявляет — DWORD deviceFormats;
5772   Если ( channels + firstChannel == 2 )
5773     Записывает в deviceFormats значение WAVE_FORMAT_1S08 | WAVE_FORMAT_2S08 | WAVE_FORMAT_4S08 | WAVE_FORMAT_96S08
5774     Если ( format == RTAUDIO_SINT8 && inCaps.dwFormats & deviceFormats )
5775       Записывает в waveFormat.wBitsPerSample значение 8
5776       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
5778     Иначе
5779       Записывает в waveFormat.wBitsPerSample значение 16
5780       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
5783   Иначе
5784     Записывает в deviceFormats значение WAVE_FORMAT_1M08 | WAVE_FORMAT_2M08 | WAVE_FORMAT_4M08 | WAVE_FORMAT_96M08
5785     Если ( format == RTAUDIO_SINT8 && inCaps.dwFormats & deviceFormats )
5786       Записывает в waveFormat.wBitsPerSample значение 8
5787       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
5789     Иначе
5790       Записывает в waveFormat.wBitsPerSample значение 16
5791       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
5794   Записывает в stream_.userFormat значение format
5797   Записывает в waveFormat.nBlockAlign значение waveFormat.nChannels * waveFormat.wBitsPerSample / 8
5798   Записывает в waveFormat.nAvgBytesPerSec значение waveFormat.nSamplesPerSec * waveFormat.nBlockAlign
5799   Записывает в dsPointerLeadTime значение nBuffers * (*bufferSize) * (waveFormat.wBitsPerSample / 8) * channels
5802   Цикл с условием — while ( dsPointerLeadTime * 2U > dsBufferSize )
5803     Обновляет dsBufferSize операцией *= с 2
5806   Объявляет — DSCBUFFERDESC bufferDescription;
5807   Вызывает ZeroMemory( &bufferDescription, sizeof( DSCBUFFERDESC ) )
5808   Записывает в bufferDescription.dwSize значение sizeof( DSCBUFFERDESC )
5809   Записывает в bufferDescription.dwFlags значение 0
5810   Записывает в bufferDescription.dwReserved значение 0
5811   Записывает в bufferDescription.dwBufferBytes значение dsBufferSize
5812   Записывает в bufferDescription.lpwfxFormat значение &waveFormat
5815   Объявляет — LPDIRECTSOUNDCAPTUREBUFFER buffer;
5816   Записывает в result значение input->CreateCaptureBuffer( &bufferDescription, &buffer, NULL )
5817   Если ( FAILED( result ) )
5818     Вызывает input->Release()
5819     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") creating input buffer (" << dsDevices[ device ].name << ")!"
5820     Записывает в errorText_ значение errorStream_.str()
5821     Возвращает FAILURE
5825   Объявляет — DSCBCAPS dscbcaps;
5826   Записывает в dscbcaps.dwSize значение sizeof( DSCBCAPS )
5827   Записывает в result значение buffer->GetCaps( &dscbcaps )
5828   Если ( FAILED( result ) )
5829     Вызывает input->Release()
5830     Вызывает buffer->Release()
5831     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") getting buffer settings (" << dsDevices[ device ].name << ")!"
5832     Записывает в errorText_ значение errorStream_.str()
5833     Возвращает FAILURE
5836   Записывает в dsBufferSize значение dscbcaps.dwBufferBytes
5844   Объявляет — LPVOID audioPtr;
5845   Объявляет — DWORD dataLen;
5846   Записывает в result значение buffer->Lock( 0, dsBufferSize, &audioPtr, &dataLen, NULL, NULL, 0 )
5847   Если ( FAILED( result ) )
5848     Вызывает input->Release()
5849     Вызывает buffer->Release()
5850     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") locking input buffer (" << dsDevices[ device ].name << ")!"
5851     Записывает в errorText_ значение errorStream_.str()
5852     Возвращает FAILURE
5856   Вызывает ZeroMemory( audioPtr, dataLen )
5859   Записывает в result значение buffer->Unlock( audioPtr, dataLen, NULL, 0 )
5860   Если ( FAILED( result ) )
5861     Вызывает input->Release()
5862     Вызывает buffer->Release()
5863     Операция — errorStream_ << "RtApiDs::probeDeviceOpen: error (" << getErrorString( result ) << ") unlocking input buffer (" << dsDevices[ device ].name << ")!"
5864     Записывает в errorText_ значение errorStream_.str()
5865     Возвращает FAILURE
5868   Записывает в ohandle значение (void *) input
5869   Записывает в bhandle значение (void *) buffer
5873 Объявляет — DsHandle *handle = 0;
5874 Записывает в stream_.nDeviceChannels[mode] значение channels + firstChannel
5875 Записывает в stream_.nUserChannels[mode] значение channels
5876 Записывает в stream_.bufferSize значение *bufferSize
5877 Записывает в stream_.channelOffset[mode] значение firstChannel
5878 Записывает в stream_.deviceInterleaved[mode] значение true
5879 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
5879   Записывает в stream_.userInterleaved значение false
5880 Иначе
5880   Записывает в stream_.userInterleaved значение true
5883 Записывает в stream_.doConvertBuffer[mode] значение false
5884 Если (stream_.nUserChannels[mode] != stream_.nDeviceChannels[mode])
5885   Записывает в stream_.doConvertBuffer[mode] значение true
5886 Если (stream_.userFormat != stream_.deviceFormat[mode])
5887   Записывает в stream_.doConvertBuffer[mode] значение true
5888 Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
5890   Записывает в stream_.doConvertBuffer[mode] значение true
5893 Объявляет — long bufferBytes = stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat );
5894 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
5895 Если ( stream_.userBuffer[mode] == NULL )
5896   Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: error allocating user buffer memory."
5897   Переходит к метке — goto error;
5900 Если ( stream_.doConvertBuffer[mode] )
5902   Объявляет — bool makeBuffer = true;
5903   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
5904   Если ( mode == INPUT )
5905     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
5906       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
5907       Если ( bufferBytes <= (long) bytesOut )
5907         Записывает в makeBuffer значение false
5911   Если ( makeBuffer )
5912     Обновляет bufferBytes операцией *= с *bufferSize
5913     Если ( stream_.deviceBuffer )
5913       Вызывает free( stream_.deviceBuffer )
5914     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
5915     Если ( stream_.deviceBuffer == NULL )
5916       Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: error allocating device buffer memory."
5917       Переходит к метке — goto error;
5923 Если ( stream_.apiHandle == 0 )
5924   Записывает в handle значение new DsHandle
5927   Записывает в handle->condition значение CreateEvent( NULL, // no security TRUE, // manual-reset FALSE, // non-signaled initially NULL )
5931   Записывает в stream_.apiHandle значение (void *) handle
5933 Иначе
5934   Записывает в handle значение (DsHandle *) stream_.apiHandle
5935 Записывает в handle->id[mode] значение ohandle
5936 Записывает в handle->buffer[mode] значение bhandle
5937 Записывает в handle->dsBufferSize[mode] значение dsBufferSize
5938 Записывает в handle->dsPointerLeadTime[mode] значение dsPointerLeadTime
5940 Записывает в stream_.device[mode] значение device
5941 Записывает в stream_.state значение STREAM_STOPPED
5942 Если ( stream_.mode == OUTPUT && mode == INPUT )
5944   Записывает в stream_.mode значение DUPLEX
5945 Иначе
5946   Записывает в stream_.mode значение mode
5947 Записывает в stream_.nBuffers значение nBuffers
5948 Записывает в stream_.sampleRate значение sampleRate
5951 Если ( stream_.doConvertBuffer[mode] )
5951   Вызывает setConvertInfo( mode, firstChannel )
5954 Если ( stream_.callbackInfo.isRunning == false )
5955   Объявляет — unsigned threadId;
5956   Записывает в stream_.callbackInfo.isRunning значение true
5957   Записывает в stream_.callbackInfo.object значение (void *) this
5958   Записывает в stream_.callbackInfo.thread значение _beginthreadex( NULL, 0, &callbackHandler, &stream_.callbackInfo, 0, &threadId )
5960   Если ( stream_.callbackInfo.thread == 0 )
5961     Записывает в errorText_ значение "RtApiDs::probeDeviceOpen: error creating callback thread!"
5962     Переходит к метке — goto error;
5966   Вызывает SetThreadPriority( (HANDLE) stream_.callbackInfo.thread, THREAD_PRIORITY_HIGHEST )
5968 Возвращает SUCCESS
5970 Операция — error: if ( handle ) { if ( handle->buffer[0] ) { // the object pointer can be NULL and valid LPDIRECTSOUND object = (LPDIRECTSOUND) handle->id[0]; LPDIRECTSOUNDBUFFER buffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0]; if ( buffer ) buffer->Release(); object->Release(); } if ( handle->buffer[1] ) { LPDIRECTSOUNDCAPTURE object = (LPDIRECTSOUNDCAPTURE) handle->id[1]; LPDIRECTSOUNDCAPTUREBUFFER buffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1]; if ( buffer ) buffer->Release(); object->Release(); } CloseHandle( handle->condition ); delete handle; stream_.apiHandle = 0; }
5989 Цикл — for ( int i=0; i<2; i++ )
5990   Если ( stream_.userBuffer[i] )
5991     Вызывает free( stream_.userBuffer[i] )
5992     Записывает в stream_.userBuffer[i] значение 0
5996 Если ( stream_.deviceBuffer )
5997   Вызывает free( stream_.deviceBuffer )
5998   Записывает в stream_.deviceBuffer значение 0
6001 Записывает в stream_.state значение STREAM_CLOSED
6002 Возвращает FAILURE
```

<a id="sym-1177926"></a>

## RtApiDs::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6005 · function

```
void RtApiDs::closeStream()
```

AST · строки 6005–6057

```
6007 Если ( stream_.state == STREAM_CLOSED )
6008   Записывает в errorText_ значение "RtApiDs::closeStream(): no open stream to close!"
6009   Вызывает error( RtAudioError::WARNING )
6010   Завершает вызов без значения
6014 Записывает в stream_.callbackInfo.isRunning значение false
6015 Вызывает WaitForSingleObject( (HANDLE) stream_.callbackInfo.thread, INFINITE )
6016 Вызывает CloseHandle( (HANDLE) stream_.callbackInfo.thread )
6018 Объявляет — DsHandle *handle = (DsHandle *) stream_.apiHandle;
6019 Если ( handle )
6020   Если ( handle->buffer[0] )
6021     Объявляет — LPDIRECTSOUND object = (LPDIRECTSOUND) handle->id[0];
6022     Объявляет — LPDIRECTSOUNDBUFFER buffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6023     Если ( buffer )
6024       Вызывает buffer->Stop()
6025       Вызывает buffer->Release()
6027     Вызывает object->Release()
6029   Если ( handle->buffer[1] )
6030     Объявляет — LPDIRECTSOUNDCAPTURE object = (LPDIRECTSOUNDCAPTURE) handle->id[1];
6031     Объявляет — LPDIRECTSOUNDCAPTUREBUFFER buffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1];
6032     Если ( buffer )
6033       Вызывает buffer->Stop()
6034       Вызывает buffer->Release()
6036     Вызывает object->Release()
6038   Вызывает CloseHandle( handle->condition )
6039   Операция — delete handle
6040   Записывает в stream_.apiHandle значение 0
6043 Цикл — for ( int i=0; i<2; i++ )
6044   Если ( stream_.userBuffer[i] )
6045     Вызывает free( stream_.userBuffer[i] )
6046     Записывает в stream_.userBuffer[i] значение 0
6050 Если ( stream_.deviceBuffer )
6051   Вызывает free( stream_.deviceBuffer )
6052   Записывает в stream_.deviceBuffer значение 0
6055 Записывает в stream_.mode значение UNINITIALIZED
6056 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177927"></a>

## RtApiDs::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6059 · function

```
void RtApiDs::startStream()
```

AST · строки 6059–6113

```
6061 Вызывает verifyStream()
6062 Если ( stream_.state == STREAM_RUNNING )
6063   Записывает в errorText_ значение "RtApiDs::startStream(): the stream is already running!"
6064   Вызывает error( RtAudioError::WARNING )
6065   Завершает вызов без значения
6068 Объявляет — DsHandle *handle = (DsHandle *) stream_.apiHandle;
6073 Вызывает timeBeginPeriod( 1 )
6075 Записывает в buffersRolling значение false
6076 Записывает в duplexPrerollBytes значение 0
6078 Если ( stream_.mode == DUPLEX )
6080   Записывает в duplexPrerollBytes значение (int) ( 0.5 * stream_.sampleRate * formatBytes( stream_.deviceFormat[1] ) * stream_.nDeviceChannels[1] )
6083 Объявляет — HRESULT result = 0;
6084 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
6086   Объявляет — LPDIRECTSOUNDBUFFER buffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6087   Записывает в result значение buffer->Play( 0, 0, DSBPLAY_LOOPING )
6088   Если ( FAILED( result ) )
6089     Операция — errorStream_ << "RtApiDs::startStream: error (" << getErrorString( result ) << ") starting output buffer!"
6090     Записывает в errorText_ значение errorStream_.str()
6091     Переходит к метке — goto unlock;
6095 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
6097   Объявляет — LPDIRECTSOUNDCAPTUREBUFFER buffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1];
6098   Записывает в result значение buffer->Start( DSCBSTART_LOOPING )
6099   Если ( FAILED( result ) )
6100     Операция — errorStream_ << "RtApiDs::startStream: error (" << getErrorString( result ) << ") starting input buffer!"
6101     Записывает в errorText_ значение errorStream_.str()
6102     Переходит к метке — goto unlock;
6106 Записывает в handle->drainCounter значение 0
6107 Записывает в handle->internalDrain значение false
6108 Вызывает ResetEvent( handle->condition )
6109 Записывает в stream_.state значение STREAM_RUNNING
6111 Операция — unlock: if ( FAILED( result ) ) error( RtAudioError::SYSTEM_ERROR );
```

<a id="sym-1177928"></a>

## RtApiDs::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6115 · function

```
void RtApiDs::stopStream()
```

AST · строки 6115–6217

```
6117 Вызывает verifyStream()
6118 Если ( stream_.state == STREAM_STOPPED )
6119   Записывает в errorText_ значение "RtApiDs::stopStream(): the stream is already stopped!"
6120   Вызывает error( RtAudioError::WARNING )
6121   Завершает вызов без значения
6124 Объявляет — HRESULT result = 0;
6125 Объявляет — LPVOID audioPtr;
6126 Объявляет — DWORD dataLen;
6127 Объявляет — DsHandle *handle = (DsHandle *) stream_.apiHandle;
6128 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
6129   Если ( handle->drainCounter == 0 )
6130     Записывает в handle->drainCounter значение 2
6131     Вызывает WaitForSingleObject( handle->condition, INFINITE )
6134   Записывает в stream_.state значение STREAM_STOPPED
6136   Вызывает MUTEX_LOCK( &stream_.mutex )
6139   Объявляет — LPDIRECTSOUNDBUFFER buffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6140   Записывает в result значение buffer->Stop()
6141   Если ( FAILED( result ) )
6142     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") stopping output buffer!"
6143     Записывает в errorText_ значение errorStream_.str()
6144     Переходит к метке — goto unlock;
6149   Записывает в result значение buffer->Lock( 0, handle->dsBufferSize[0], &audioPtr, &dataLen, NULL, NULL, 0 )
6150   Если ( FAILED( result ) )
6151     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") locking output buffer!"
6152     Записывает в errorText_ значение errorStream_.str()
6153     Переходит к метке — goto unlock;
6157   Вызывает ZeroMemory( audioPtr, dataLen )
6160   Записывает в result значение buffer->Unlock( audioPtr, dataLen, NULL, 0 )
6161   Если ( FAILED( result ) )
6162     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") unlocking output buffer!"
6163     Записывает в errorText_ значение errorStream_.str()
6164     Переходит к метке — goto unlock;
6168   Записывает в handle->bufferPointer[0] значение 0
6171 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
6172   Объявляет — LPDIRECTSOUNDCAPTUREBUFFER buffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1];
6173   Записывает в audioPtr значение NULL
6174   Записывает в dataLen значение 0
6176   Записывает в stream_.state значение STREAM_STOPPED
6178   Если ( stream_.mode != DUPLEX )
6179     Вызывает MUTEX_LOCK( &stream_.mutex )
6181   Записывает в result значение buffer->Stop()
6182   Если ( FAILED( result ) )
6183     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") stopping input buffer!"
6184     Записывает в errorText_ значение errorStream_.str()
6185     Переходит к метке — goto unlock;
6190   Записывает в result значение buffer->Lock( 0, handle->dsBufferSize[1], &audioPtr, &dataLen, NULL, NULL, 0 )
6191   Если ( FAILED( result ) )
6192     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") locking input buffer!"
6193     Записывает в errorText_ значение errorStream_.str()
6194     Переходит к метке — goto unlock;
6198   Вызывает ZeroMemory( audioPtr, dataLen )
6201   Записывает в result значение buffer->Unlock( audioPtr, dataLen, NULL, 0 )
6202   Если ( FAILED( result ) )
6203     Операция — errorStream_ << "RtApiDs::stopStream: error (" << getErrorString( result ) << ") unlocking input buffer!"
6204     Записывает в errorText_ значение errorStream_.str()
6205     Переходит к метке — goto unlock;
6209   Записывает в handle->bufferPointer[1] значение 0
6212 Операция — unlock: timeEndPeriod( 1 );
6214 Вызывает MUTEX_UNLOCK( &stream_.mutex )
6216 Если ( FAILED( result ) )
6216   Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177929"></a>

## RtApiDs::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6219 · function

```
void RtApiDs::abortStream()
```

AST · строки 6219–6232

```
6221 Вызывает verifyStream()
6222 Если ( stream_.state == STREAM_STOPPED )
6223   Записывает в errorText_ значение "RtApiDs::abortStream(): the stream is already stopped!"
6224   Вызывает error( RtAudioError::WARNING )
6225   Завершает вызов без значения
6228 Объявляет — DsHandle *handle = (DsHandle *) stream_.apiHandle;
6229 Записывает в handle->drainCounter значение 2
6231 Вызывает stopStream()
```

<a id="sym-1177930"></a>

## RtApiDs::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6237 · function

```
void RtApiDs::callbackEvent()
```

AST · строки 6237–6649

```
6239 Если ( stream_.state == STREAM_STOPPED || stream_.state == STREAM_STOPPING )
6240   Вызывает Sleep( 50 )
6241   Завершает вызов без значения
6244 Если ( stream_.state == STREAM_CLOSED )
6245   Записывает в errorText_ значение "RtApiDs::callbackEvent(): the stream is closed ... this shouldn't happen!"
6246   Вызывает error( RtAudioError::WARNING )
6247   Завершает вызов без значения
6250 Объявляет — CallbackInfo *info = (CallbackInfo *) &stream_.callbackInfo;
6251 Объявляет — DsHandle *handle = (DsHandle *) stream_.apiHandle;
6254 Если ( handle->drainCounter > stream_.nBuffers + 2 )
6256   Записывает в stream_.state значение STREAM_STOPPING
6257   Если ( handle->internalDrain == false )
6258     Вызывает SetEvent( handle->condition )
6259   Иначе
6260     Вызывает stopStream()
6261   Завершает вызов без значения
6266 Если ( handle->drainCounter == 0 )
6267   Объявляет — RtAudioCallback callback = (RtAudioCallback) info->callback;
6268   Объявляет — double streamTime = getStreamTime();
6269   Объявляет — RtAudioStreamStatus status = 0;
6270   Если ( stream_.mode != INPUT && handle->xrun[0] == true )
6271     Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
6272     Записывает в handle->xrun[0] значение false
6274   Если ( stream_.mode != OUTPUT && handle->xrun[1] == true )
6275     Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
6276     Записывает в handle->xrun[1] значение false
6278   Объявляет — int cbReturnValue = callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, info->userData );
6280   Если ( cbReturnValue == 2 )
6281     Записывает в stream_.state значение STREAM_STOPPING
6282     Записывает в handle->drainCounter значение 2
6283     Вызывает abortStream()
6284     Завершает вызов без значения
6286   Иначе
6286     Если ( cbReturnValue == 1 )
6287       Записывает в handle->drainCounter значение 1
6288       Записывает в handle->internalDrain значение true
6292 Объявляет — HRESULT result;
6293 Объявляет — DWORD currentWritePointer, safeWritePointer;
6294 Объявляет — DWORD currentReadPointer, safeReadPointer;
6295 Объявляет — UINT nextWritePointer;
6297 Объявляет — LPVOID buffer1 = NULL;
6298 Объявляет — LPVOID buffer2 = NULL;
6299 Объявляет — DWORD bufferSize1 = 0;
6300 Объявляет — DWORD bufferSize2 = 0;
6302 Объявляет — char *buffer;
6303 Объявляет — long bufferBytes;
6305 Вызывает MUTEX_LOCK( &stream_.mutex )
6306 Если ( stream_.state == STREAM_STOPPED )
6307   Вызывает MUTEX_UNLOCK( &stream_.mutex )
6308   Завершает вызов без значения
6311 Если ( buffersRolling == false )
6312   Если ( stream_.mode == DUPLEX )
6329     Объявляет — LPDIRECTSOUNDBUFFER dsWriteBuffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6330     Объявляет — LPDIRECTSOUNDCAPTUREBUFFER dsCaptureBuffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1];
6332     Объявляет — DWORD startSafeWritePointer, startSafeReadPointer;
6334     Записывает в result значение dsWriteBuffer->GetCurrentPosition( NULL, &startSafeWritePointer )
6335     Если ( FAILED( result ) )
6336       Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current write position!"
6337       Записывает в errorText_ значение errorStream_.str()
6338       Вызывает MUTEX_UNLOCK( &stream_.mutex )
6339       Вызывает error( RtAudioError::SYSTEM_ERROR )
6340       Завершает вызов без значения
6342     Записывает в result значение dsCaptureBuffer->GetCurrentPosition( NULL, &startSafeReadPointer )
6343     Если ( FAILED( result ) )
6344       Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current read position!"
6345       Записывает в errorText_ значение errorStream_.str()
6346       Вызывает MUTEX_UNLOCK( &stream_.mutex )
6347       Вызывает error( RtAudioError::SYSTEM_ERROR )
6348       Завершает вызов без значения
6350     Цикл с условием — while ( true )
6351       Записывает в result значение dsWriteBuffer->GetCurrentPosition( NULL, &safeWritePointer )
6352       Если ( FAILED( result ) )
6353         Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current write position!"
6354         Записывает в errorText_ значение errorStream_.str()
6355         Вызывает MUTEX_UNLOCK( &stream_.mutex )
6356         Вызывает error( RtAudioError::SYSTEM_ERROR )
6357         Завершает вызов без значения
6359       Записывает в result значение dsCaptureBuffer->GetCurrentPosition( NULL, &safeReadPointer )
6360       Если ( FAILED( result ) )
6361         Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current read position!"
6362         Записывает в errorText_ значение errorStream_.str()
6363         Вызывает MUTEX_UNLOCK( &stream_.mutex )
6364         Вызывает error( RtAudioError::SYSTEM_ERROR )
6365         Завершает вызов без значения
6367       Если ( safeWritePointer != startSafeWritePointer && safeReadPointer != startSafeReadPointer )
6367         Выходит из ближайшего цикла или switch — break;
6368       Вызывает Sleep( 1 )
6373     Записывает в handle->bufferPointer[0] значение safeWritePointer + handle->dsPointerLeadTime[0]
6374     Если ( handle->bufferPointer[0] >= handle->dsBufferSize[0] )
6374       Обновляет handle->bufferPointer[0] операцией -= с handle->dsBufferSize[0]
6375     Записывает в handle->bufferPointer[1] значение safeReadPointer
6377   Иначе
6377     Если ( stream_.mode == OUTPUT )
6380       Объявляет — LPDIRECTSOUNDBUFFER dsWriteBuffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6381       Записывает в result значение dsWriteBuffer->GetCurrentPosition( &currentWritePointer, &safeWritePointer )
6382       Если ( FAILED( result ) )
6383         Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current write position!"
6384         Записывает в errorText_ значение errorStream_.str()
6385         Вызывает MUTEX_UNLOCK( &stream_.mutex )
6386         Вызывает error( RtAudioError::SYSTEM_ERROR )
6387         Завершает вызов без значения
6389       Записывает в handle->bufferPointer[0] значение safeWritePointer + handle->dsPointerLeadTime[0]
6390       Если ( handle->bufferPointer[0] >= handle->dsBufferSize[0] )
6390         Обновляет handle->bufferPointer[0] операцией -= с handle->dsBufferSize[0]
6393   Записывает в buffersRolling значение true
6396 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
6398   Объявляет — LPDIRECTSOUNDBUFFER dsBuffer = (LPDIRECTSOUNDBUFFER) handle->buffer[0];
6400   Если ( handle->drainCounter > 1 )
6401     Записывает в bufferBytes значение stream_.bufferSize * stream_.nUserChannels[0]
6402     Обновляет bufferBytes операцией *= с formatBytes( stream_.userFormat )
6403     Вызывает memset( stream_.userBuffer[0], 0, bufferBytes )
6407   Если ( stream_.doConvertBuffer[0] )
6408     Записывает в buffer значение stream_.deviceBuffer
6409     Вызывает convertBuffer( buffer, stream_.userBuffer[0], stream_.convertInfo[0] )
6410     Записывает в bufferBytes значение stream_.bufferSize * stream_.nDeviceChannels[0]
6411     Обновляет bufferBytes операцией *= с formatBytes( stream_.deviceFormat[0] )
6413   Иначе
6414     Записывает в buffer значение stream_.userBuffer[0]
6415     Записывает в bufferBytes значение stream_.bufferSize * stream_.nUserChannels[0]
6416     Обновляет bufferBytes операцией *= с formatBytes( stream_.userFormat )
6424   Если ( stream_.deviceFormat[0] == RTAUDIO_SINT8 )
6425     Цикл — for ( int i=0; i<bufferBytes; i++ )
6425       Записывает в buffer[i] значение (unsigned char) ( buffer[i] + 128 )
6427   Объявляет — DWORD dsBufferSize = handle->dsBufferSize[0];
6428   Записывает в nextWritePointer значение handle->bufferPointer[0]
6430   Объявляет — DWORD endWrite, leadPointer;
6431   Цикл с условием — while ( true )
6433     Записывает в result значение dsBuffer->GetCurrentPosition( &currentWritePointer, &safeWritePointer )
6434     Если ( FAILED( result ) )
6435       Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current write position!"
6436       Записывает в errorText_ значение errorStream_.str()
6437       Вызывает MUTEX_UNLOCK( &stream_.mutex )
6438       Вызывает error( RtAudioError::SYSTEM_ERROR )
6439       Завершает вызов без значения
6445     Записывает в leadPointer значение safeWritePointer + handle->dsPointerLeadTime[0]
6447     Если ( leadPointer > dsBufferSize )
6447       Обновляет leadPointer операцией -= с dsBufferSize
6448     Если ( leadPointer < nextWritePointer )
6448       Обновляет leadPointer операцией += с dsBufferSize
6449     Записывает в endWrite значение nextWritePointer + bufferBytes
6452     Если ( leadPointer >= endWrite )
6452       Выходит из ближайшего цикла или switch — break;
6457     Объявляет — double millis = ( endWrite - leadPointer ) * 1000.0;
6458     Обновляет millis операцией /= с ( formatBytes( stream_.deviceFormat[0]) * stream_.nDeviceChannels[0] * stream_.sampleRate)
6459     Если ( millis < 1.0 )
6459       Записывает в millis значение 1.0
6460     Вызывает Sleep( (DWORD) millis )
6463   Если ( dsPointerBetween( nextWritePointer, safeWritePointer, currentWritePointer, dsBufferSize ) || dsPointerBetween( endWrite, safeWritePointer, currentWritePointer, dsBufferSize ) )
6466     Записывает в handle->xrun[0] значение true
6467     Записывает в nextWritePointer значение safeWritePointer + handle->dsPointerLeadTime[0] - bufferBytes
6468     Если ( nextWritePointer >= dsBufferSize )
6468       Обновляет nextWritePointer операцией -= с dsBufferSize
6469     Записывает в handle->bufferPointer[0] значение nextWritePointer
6470     Записывает в endWrite значение nextWritePointer + bufferBytes
6474   Записывает в result значение dsBuffer->Lock( nextWritePointer, bufferBytes, &buffer1, &bufferSize1, &buffer2, &bufferSize2, 0 )
6476   Если ( FAILED( result ) )
6477     Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") locking buffer during playback!"
6478     Записывает в errorText_ значение errorStream_.str()
6479     Вызывает MUTEX_UNLOCK( &stream_.mutex )
6480     Вызывает error( RtAudioError::SYSTEM_ERROR )
6481     Завершает вызов без значения
6485   Вызывает CopyMemory( buffer1, buffer, bufferSize1 )
6486   Если ( buffer2 != NULL )
6486     Вызывает CopyMemory( buffer2, buffer+bufferSize1, bufferSize2 )
6489   Вызывает dsBuffer->Unlock( buffer1, bufferSize1, buffer2, bufferSize2 )
6490   Если ( FAILED( result ) )
6491     Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") unlocking buffer during playback!"
6492     Записывает в errorText_ значение errorStream_.str()
6493     Вызывает MUTEX_UNLOCK( &stream_.mutex )
6494     Вызывает error( RtAudioError::SYSTEM_ERROR )
6495     Завершает вызов без значения
6497   Записывает в nextWritePointer значение ( nextWritePointer + bufferSize1 + bufferSize2 ) % dsBufferSize
6498   Записывает в handle->bufferPointer[0] значение nextWritePointer
6502 Если ( handle->drainCounter )
6503   Операция — handle->drainCounter++
6504   Переходит к метке — goto unlock;
6507 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
6510   Если ( stream_.doConvertBuffer[1] )
6511     Записывает в buffer значение stream_.deviceBuffer
6512     Записывает в bufferBytes значение stream_.bufferSize * stream_.nDeviceChannels[1]
6513     Обновляет bufferBytes операцией *= с formatBytes( stream_.deviceFormat[1] )
6515   Иначе
6516     Записывает в buffer значение stream_.userBuffer[1]
6517     Записывает в bufferBytes значение stream_.bufferSize * stream_.nUserChannels[1]
6518     Обновляет bufferBytes операцией *= с formatBytes( stream_.userFormat )
6521   Объявляет — LPDIRECTSOUNDCAPTUREBUFFER dsBuffer = (LPDIRECTSOUNDCAPTUREBUFFER) handle->buffer[1];
6522   Объявляет — long nextReadPointer = handle->bufferPointer[1];
6523   Объявляет — DWORD dsBufferSize = handle->dsBufferSize[1];
6526   Записывает в result значение dsBuffer->GetCurrentPosition( &currentReadPointer, &safeReadPointer )
6527   Если ( FAILED( result ) )
6528     Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current read position!"
6529     Записывает в errorText_ значение errorStream_.str()
6530     Вызывает MUTEX_UNLOCK( &stream_.mutex )
6531     Вызывает error( RtAudioError::SYSTEM_ERROR )
6532     Завершает вызов без значения
6535   Если ( safeReadPointer < (DWORD)nextReadPointer )
6535     Обновляет safeReadPointer операцией += с dsBufferSize
6536   Объявляет — DWORD endRead = nextReadPointer + bufferBytes;
6552   Если ( stream_.mode == DUPLEX )
6553     Если ( safeReadPointer < endRead )
6554       Если ( duplexPrerollBytes <= 0 )
6556         Объявляет — int adjustment = endRead-safeReadPointer;
6558         Записывает в handle->xrun[1] значение true
6563         Если ( adjustment >= 2*bufferBytes )
6564           Записывает в nextReadPointer значение safeReadPointer-2*bufferBytes
6565         Иначе
6566           Записывает в nextReadPointer значение safeReadPointer-bufferBytes-adjustment
6568         Если ( nextReadPointer < 0 )
6568           Обновляет nextReadPointer операцией += с dsBufferSize
6571       Иначе
6573         Записывает в nextReadPointer значение safeReadPointer - bufferBytes
6574         Цикл с условием — while ( nextReadPointer < 0 )
6574           Обновляет nextReadPointer операцией += с dsBufferSize
6576       Записывает в endRead значение nextReadPointer + bufferBytes
6579   Иначе
6580     Цикл с условием — while ( safeReadPointer < endRead && stream_.callbackInfo.isRunning )
6582       Объявляет — double millis = (endRead - safeReadPointer) * 1000.0;
6583       Обновляет millis операцией /= с ( formatBytes(stream_.deviceFormat[1]) * stream_.nDeviceChannels[1] * stream_.sampleRate)
6584       Если ( millis < 1.0 )
6584         Записывает в millis значение 1.0
6585       Вызывает Sleep( (DWORD) millis )
6588       Записывает в result значение dsBuffer->GetCurrentPosition( &currentReadPointer, &safeReadPointer )
6589       Если ( FAILED( result ) )
6590         Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") getting current read position!"
6591         Записывает в errorText_ значение errorStream_.str()
6592         Вызывает MUTEX_UNLOCK( &stream_.mutex )
6593         Вызывает error( RtAudioError::SYSTEM_ERROR )
6594         Завершает вызов без значения
6597       Если ( safeReadPointer < (DWORD)nextReadPointer )
6597         Обновляет safeReadPointer операцией += с dsBufferSize
6602   Записывает в result значение dsBuffer->Lock( nextReadPointer, bufferBytes, &buffer1, &bufferSize1, &buffer2, &bufferSize2, 0 )
6604   Если ( FAILED( result ) )
6605     Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") locking capture buffer!"
6606     Записывает в errorText_ значение errorStream_.str()
6607     Вызывает MUTEX_UNLOCK( &stream_.mutex )
6608     Вызывает error( RtAudioError::SYSTEM_ERROR )
6609     Завершает вызов без значения
6612   Если ( duplexPrerollBytes <= 0 )
6614     Вызывает CopyMemory( buffer, buffer1, bufferSize1 )
6615     Если ( buffer2 != NULL )
6615       Вызывает CopyMemory( buffer+bufferSize1, buffer2, bufferSize2 )
6617   Иначе
6618     Вызывает memset( buffer, 0, bufferSize1 )
6619     Если ( buffer2 != NULL )
6619       Вызывает memset( buffer + bufferSize1, 0, bufferSize2 )
6620     Обновляет duplexPrerollBytes операцией -= с bufferSize1 + bufferSize2
6624   Записывает в nextReadPointer значение ( nextReadPointer + bufferSize1 + bufferSize2 ) % dsBufferSize
6625   Вызывает dsBuffer->Unlock( buffer1, bufferSize1, buffer2, bufferSize2 )
6626   Если ( FAILED( result ) )
6627     Операция — errorStream_ << "RtApiDs::callbackEvent: error (" << getErrorString( result ) << ") unlocking capture buffer!"
6628     Записывает в errorText_ значение errorStream_.str()
6629     Вызывает MUTEX_UNLOCK( &stream_.mutex )
6630     Вызывает error( RtAudioError::SYSTEM_ERROR )
6631     Завершает вызов без значения
6633   Записывает в handle->bufferPointer[1] значение nextReadPointer
6638   Если ( stream_.deviceFormat[1] == RTAUDIO_SINT8 )
6639     Цикл — for ( int j=0; j<bufferBytes; j++ )
6639       Записывает в buffer[j] значение (signed char) ( buffer[j] - 128 )
6642   Если ( stream_.doConvertBuffer[1] )
6643     Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
6646 Операция — unlock: MUTEX_UNLOCK( &stream_.mutex );
6648 Вызывает RtApi::tickStreamTime()
```

<a id="sym-1177931"></a>

## callbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6655 · function

```
unsigned __stdcall callbackHandler(void * ptr)
```

AST · строки 6655–6667

```
6657 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
6658 Объявляет — RtApiDs *object = (RtApiDs *) info->object;
6659 Объявляет — bool* isRunning = &info->isRunning;
6661 Цикл с условием — while ( *isRunning == true )
6662   Вызывает object->callbackEvent()
6665 Вызывает _endthreadex( 0 )
6666 Возвращает 0
```

<a id="sym-1177932"></a>

## deviceQueryCallback

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6669 · function

```
BOOL CALLBACK deviceQueryCallback(LPGUID lpguid,LPCTSTR description,LPCTSTR,LPVOID lpContext)
```

AST · строки 6669–6745

```
6674 Объявляет — struct DsProbeData& probeInfo = *(struct DsProbeData*) lpContext;
6675 Объявляет — std::vector<struct DsDevice>& dsDevices = *probeInfo.dsDevices;
6677 Объявляет — HRESULT hr;
6678 Объявляет — bool validDevice = false;
6679 Если ( probeInfo.isInput == true )
6680   Объявляет — DSCCAPS caps;
6681   Объявляет — LPDIRECTSOUNDCAPTURE object;
6683   Записывает в hr значение DirectSoundCaptureCreate( lpguid, &object, NULL )
6684   Если ( hr != DS_OK )
6684     Возвращает TRUE
6686   Записывает в caps.dwSize значение sizeof(caps)
6687   Записывает в hr значение object->GetCaps( &caps )
6688   Если ( hr == DS_OK )
6689     Если ( caps.dwChannels > 0 && caps.dwFormats > 0 )
6690       Записывает в validDevice значение true
6692   Вызывает object->Release()
6694 Иначе
6695   Объявляет — DSCAPS caps;
6696   Объявляет — LPDIRECTSOUND object;
6697   Записывает в hr значение DirectSoundCreate( lpguid, &object, NULL )
6698   Если ( hr != DS_OK )
6698     Возвращает TRUE
6700   Записывает в caps.dwSize значение sizeof(caps)
6701   Записывает в hr значение object->GetCaps( &caps )
6702   Если ( hr == DS_OK )
6703     Если ( caps.dwFlags & DSCAPS_PRIMARYMONO || caps.dwFlags & DSCAPS_PRIMARYSTEREO )
6704       Записывает в validDevice значение true
6706   Вызывает object->Release()
6710 Объявляет — std::string name = convertCharPointerToStdString( description );
6712 Если ( lpguid == NULL )
6713   Записывает в name значение "Default Device"
6714 Если ( validDevice )
6715   Цикл — for ( unsigned int i=0; i<dsDevices.size(); i++ )
6716     Если ( dsDevices[i].name == name )
6717       Записывает в dsDevices[i].found значение true
6718       Если ( probeInfo.isInput )
6719         Записывает в dsDevices[i].id[1] значение lpguid
6720         Записывает в dsDevices[i].validId[1] значение true
6722       Иначе
6723         Записывает в dsDevices[i].id[0] значение lpguid
6724         Записывает в dsDevices[i].validId[0] значение true
6726       Возвращает TRUE
6730   Объявляет — DsDevice device;
6731   Записывает в device.name значение name
6732   Записывает в device.found значение true
6733   Если ( probeInfo.isInput )
6734     Записывает в device.id[1] значение lpguid
6735     Записывает в device.validId[1] значение true
6737   Иначе
6738     Записывает в device.id[0] значение lpguid
6739     Записывает в device.validId[0] значение true
6741   Вызывает dsDevices.push_back( device )
6744 Возвращает TRUE
```

<a id="sym-1177933"></a>

## getErrorString

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6747 · function

```
const char * getErrorString(int code)
```

AST · строки 6747–6799

```
6749 Выбор ветви — switch ( code )
6751   Ветка DSERR_ALLOCATED
6752     Возвращает "Already allocated"
6754   Ветка DSERR_CONTROLUNAVAIL
6755     Возвращает "Control unavailable"
6757   Ветка DSERR_INVALIDPARAM
6758     Возвращает "Invalid parameter"
6760   Ветка DSERR_INVALIDCALL
6761     Возвращает "Invalid call"
6763   Ветка DSERR_GENERIC
6764     Возвращает "Generic error"
6766   Ветка DSERR_PRIOLEVELNEEDED
6767     Возвращает "Priority level needed"
6769   Ветка DSERR_OUTOFMEMORY
6770     Возвращает "Out of memory"
6772   Ветка DSERR_BADFORMAT
6773     Возвращает "The sample rate or the channel format is not supported"
6775   Ветка DSERR_UNSUPPORTED
6776     Возвращает "Not supported"
6778   Ветка DSERR_NODRIVER
6779     Возвращает "No driver"
6781   Ветка DSERR_ALREADYINITIALIZED
6782     Возвращает "Already initialized"
6784   Ветка DSERR_NOAGGREGATION
6785     Возвращает "No aggregation"
6787   Ветка DSERR_BUFFERLOST
6788     Возвращает "Buffer lost"
6790   Ветка DSERR_OTHERAPPHASPRIO
6791     Возвращает "Another application already has priority"
6793   Ветка DSERR_UNINITIALIZED
6794     Возвращает "Uninitialized"
6796   Ветка default
6797     Возвращает "DirectSound unknown error"
```

<a id="sym-1177934"></a>

## AlsaHandle::AlsaHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6821 · function

```
AlsaHandle::AlsaHandle()
```

AST · строки 6821–6822

```
6822 Инициализирует — :synchronized(false), runnable(false)
6822 Записывает в xrun[0] значение false
6822 Записывает в xrun[1] значение false
```

<a id="sym-1177935"></a>

## alsaCallbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6825 · prototype

```
void * alsaCallbackHandler(void * ptr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177947)

<a id="sym-1177936"></a>

## RtApiAlsa::RtApiAlsa

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6827 · function

```
RtApiAlsa::RtApiAlsa()
```

AST · строки 6827–6830

```
6828 Пустое тело функции.
```

<a id="sym-1177937"></a>

## RtApiAlsa::~RtApiAlsa

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6832 · function

```
RtApiAlsa::~RtApiAlsa()
```

AST · строки 6832–6835

```
6834 Если ( stream_.state != STREAM_CLOSED )
6834   Вызывает closeStream()
```

<a id="sym-1177938"></a>

## RtApiAlsa::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6837 · function

```
unsigned int RtApiAlsa::getDeviceCount(void)
```

AST · строки 6837–6881

```
6839 Объявляет — unsigned nDevices = 0;
6840 Объявляет — int result, subdevice, card;
6841 Объявляет — char name[64];
6842 Объявляет — snd_ctl_t *handle;
6845 Записывает в card значение -1
6846 Вызывает snd_card_next( &card )
6847 Цикл с условием — while ( card >= 0 )
6848   Вызывает sprintf( name, "hw:%d", card )
6849   Записывает в result значение snd_ctl_open( &handle, name, 0 )
6850   Если ( result < 0 )
6851     Операция — errorStream_ << "RtApiAlsa::getDeviceCount: control open, card = " << card << ", " << snd_strerror( result ) << "."
6852     Записывает в errorText_ значение errorStream_.str()
6853     Вызывает error( RtAudioError::WARNING )
6854     Переходит к метке — goto nextcard;
6856   Записывает в subdevice значение -1
6857   Цикл с условием — while( 1 )
6858     Записывает в result значение snd_ctl_pcm_next_device( handle, &subdevice )
6859     Если ( result < 0 )
6860       Операция — errorStream_ << "RtApiAlsa::getDeviceCount: control next device, card = " << card << ", " << snd_strerror( result ) << "."
6861       Записывает в errorText_ значение errorStream_.str()
6862       Вызывает error( RtAudioError::WARNING )
6863       Выходит из ближайшего цикла или switch — break;
6865     Если ( subdevice < 0 )
6866       Выходит из ближайшего цикла или switch — break;
6867     Операция — nDevices++
6869   Операция — nextcard: snd_ctl_close( handle );
6871   Вызывает snd_card_next( &card )
6874 Записывает в result значение snd_ctl_open( &handle, "default", 0 )
6875 Если (result == 0)
6876   Операция — nDevices++
6877   Вызывает snd_ctl_close( handle )
6880 Возвращает nDevices
```

<a id="sym-1177939"></a>

## RtApiAlsa::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 6883 · function

```
RtAudio::DeviceInfo RtApiAlsa::getDeviceInfo(unsigned int device)
```

AST · строки 6883–7168

```
6885 Объявляет — RtAudio::DeviceInfo info;
6886 Записывает в info.probed значение false
6888 Объявляет — unsigned nDevices = 0;
6889 Объявляет — int result, subdevice, card;
6890 Объявляет — char name[64];
6891 Объявляет — snd_ctl_t *chandle;
6894 Записывает в card значение -1
6895 Записывает в subdevice значение -1
6896 Вызывает snd_card_next( &card )
6897 Цикл с условием — while ( card >= 0 )
6898   Вызывает sprintf( name, "hw:%d", card )
6899   Записывает в result значение snd_ctl_open( &chandle, name, SND_CTL_NONBLOCK )
6900   Если ( result < 0 )
6901     Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: control open, card = " << card << ", " << snd_strerror( result ) << "."
6902     Записывает в errorText_ значение errorStream_.str()
6903     Вызывает error( RtAudioError::WARNING )
6904     Переходит к метке — goto nextcard;
6906   Записывает в subdevice значение -1
6907   Цикл с условием — while( 1 )
6908     Записывает в result значение snd_ctl_pcm_next_device( chandle, &subdevice )
6909     Если ( result < 0 )
6910       Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: control next device, card = " << card << ", " << snd_strerror( result ) << "."
6911       Записывает в errorText_ значение errorStream_.str()
6912       Вызывает error( RtAudioError::WARNING )
6913       Выходит из ближайшего цикла или switch — break;
6915     Если ( subdevice < 0 )
6915       Выходит из ближайшего цикла или switch — break;
6916     Если ( nDevices == device )
6917       Вызывает sprintf( name, "hw:%d,%d", card, subdevice )
6918       Переходит к метке — goto foundDevice;
6920     Операция — nDevices++
6922   Операция — nextcard: snd_ctl_close( chandle );
6924   Вызывает snd_card_next( &card )
6927 Записывает в result значение snd_ctl_open( &chandle, "default", SND_CTL_NONBLOCK )
6928 Если ( result == 0 )
6929   Если ( nDevices == device )
6930     Вызывает strcpy( name, "default" )
6931     Переходит к метке — goto foundDevice;
6933   Операция — nDevices++
6936 Если ( nDevices == 0 )
6937   Записывает в errorText_ значение "RtApiAlsa::getDeviceInfo: no devices found!"
6938   Вызывает error( RtAudioError::INVALID_USE )
6939   Возвращает info
6942 Если ( device >= nDevices )
6943   Записывает в errorText_ значение "RtApiAlsa::getDeviceInfo: device ID is invalid!"
6944   Вызывает error( RtAudioError::INVALID_USE )
6945   Возвращает info
6948 Операция — foundDevice: // If a stream is already open, we cannot probe the stream devices. // Thus, use the saved results. if ( stream_.state != STREAM_CLOSED && ( stream_.device[0] == device || stream_.device[1] == device ) ) { snd_ctl_close( chandle ); if ( device >= devices_.size() ) { errorText_ = "RtApiAlsa::getDeviceInfo: device ID was not present before stream was opened."; error( RtAudioError::WARNING ); return info; } return devices_[ device ]; }
6963 Объявляет — int openMode = SND_PCM_ASYNC;
6964 Объявляет — snd_pcm_stream_t stream;
6965 Объявляет — snd_pcm_info_t *pcminfo;
6966 Вызывает snd_pcm_info_alloca( &pcminfo )
6967 Объявляет — snd_pcm_t *phandle;
6968 Объявляет — snd_pcm_hw_params_t *params;
6969 Вызывает snd_pcm_hw_params_alloca( &params )
6972 Записывает в stream значение SND_PCM_STREAM_PLAYBACK
6973 Вызывает snd_pcm_info_set_stream( pcminfo, stream )
6974 Если ( subdevice != -1 )
6975   Вызывает snd_pcm_info_set_device( pcminfo, subdevice )
6976   Вызывает snd_pcm_info_set_subdevice( pcminfo, 0 )
6978   Записывает в result значение snd_ctl_pcm_info( chandle, pcminfo )
6979   Если ( result < 0 )
6981     Переходит к метке — goto captureProbe;
6985 Записывает в result значение snd_pcm_open( &phandle, name, stream, openMode | SND_PCM_NONBLOCK )
6986 Если ( result < 0 )
6987   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_open error for device (" << name << "), " << snd_strerror( result ) << "."
6988   Записывает в errorText_ значение errorStream_.str()
6989   Вызывает error( RtAudioError::WARNING )
6990   Переходит к метке — goto captureProbe;
6994 Записывает в result значение snd_pcm_hw_params_any( phandle, params )
6995 Если ( result < 0 )
6996   Вызывает snd_pcm_close( phandle )
6997   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_hw_params error for device (" << name << "), " << snd_strerror( result ) << "."
6998   Записывает в errorText_ значение errorStream_.str()
6999   Вызывает error( RtAudioError::WARNING )
7000   Переходит к метке — goto captureProbe;
7004 Объявляет — unsigned int value;
7005 Записывает в result значение snd_pcm_hw_params_get_channels_max( params, &value )
7006 Если ( result < 0 )
7007   Вызывает snd_pcm_close( phandle )
7008   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: error getting device (" << name << ") output channels, " << snd_strerror( result ) << "."
7009   Записывает в errorText_ значение errorStream_.str()
7010   Вызывает error( RtAudioError::WARNING )
7011   Переходит к метке — goto captureProbe;
7013 Записывает в info.outputChannels значение value
7014 Вызывает snd_pcm_close( phandle )
7016 Операция — captureProbe: stream = SND_PCM_STREAM_CAPTURE;
7018 Вызывает snd_pcm_info_set_stream( pcminfo, stream )
7021 Если ( subdevice != -1 )
7022   Записывает в result значение snd_ctl_pcm_info( chandle, pcminfo )
7023   Вызывает snd_ctl_close( chandle )
7024   Если ( result < 0 )
7026     Если ( info.outputChannels == 0 )
7026       Возвращает info
7027     Переходит к метке — goto probeParameters;
7030 Иначе
7031   Вызывает snd_ctl_close( chandle )
7033 Записывает в result значение snd_pcm_open( &phandle, name, stream, openMode | SND_PCM_NONBLOCK)
7034 Если ( result < 0 )
7035   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_open error for device (" << name << "), " << snd_strerror( result ) << "."
7036   Записывает в errorText_ значение errorStream_.str()
7037   Вызывает error( RtAudioError::WARNING )
7038   Если ( info.outputChannels == 0 )
7038     Возвращает info
7039   Переходит к метке — goto probeParameters;
7043 Записывает в result значение snd_pcm_hw_params_any( phandle, params )
7044 Если ( result < 0 )
7045   Вызывает snd_pcm_close( phandle )
7046   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_hw_params error for device (" << name << "), " << snd_strerror( result ) << "."
7047   Записывает в errorText_ значение errorStream_.str()
7048   Вызывает error( RtAudioError::WARNING )
7049   Если ( info.outputChannels == 0 )
7049     Возвращает info
7050   Переходит к метке — goto probeParameters;
7053 Записывает в result значение snd_pcm_hw_params_get_channels_max( params, &value )
7054 Если ( result < 0 )
7055   Вызывает snd_pcm_close( phandle )
7056   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: error getting device (" << name << ") input channels, " << snd_strerror( result ) << "."
7057   Записывает в errorText_ значение errorStream_.str()
7058   Вызывает error( RtAudioError::WARNING )
7059   Если ( info.outputChannels == 0 )
7059     Возвращает info
7060   Переходит к метке — goto probeParameters;
7062 Записывает в info.inputChannels значение value
7063 Вызывает snd_pcm_close( phandle )
7066 Если ( info.outputChannels > 0 && info.inputChannels > 0 )
7067   Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
7070 Если ( device == 0 && info.outputChannels > 0 )
7071   Записывает в info.isDefaultOutput значение true
7072 Если ( device == 0 && info.inputChannels > 0 )
7073   Записывает в info.isDefaultInput значение true
7075 Операция — probeParameters: // At this point, we just need to figure out the supported data // formats and sample rates. We'll proceed by opening the device in // the direction with the maximum number of channels, or playback if // they are equal. This might limit our sample rate options, but so // be it. if ( info.outputChannels >= info.inputChannels ) stream = SND_PCM_STREAM_PLAYBACK; else stream = SND_PCM_STREAM_CAPTURE;
7086 Вызывает snd_pcm_info_set_stream( pcminfo, stream )
7088 Записывает в result значение snd_pcm_open( &phandle, name, stream, openMode | SND_PCM_NONBLOCK)
7089 Если ( result < 0 )
7090   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_open error for device (" << name << "), " << snd_strerror( result ) << "."
7091   Записывает в errorText_ значение errorStream_.str()
7092   Вызывает error( RtAudioError::WARNING )
7093   Возвращает info
7097 Записывает в result значение snd_pcm_hw_params_any( phandle, params )
7098 Если ( result < 0 )
7099   Вызывает snd_pcm_close( phandle )
7100   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: snd_pcm_hw_params error for device (" << name << "), " << snd_strerror( result ) << "."
7101   Записывает в errorText_ значение errorStream_.str()
7102   Вызывает error( RtAudioError::WARNING )
7103   Возвращает info
7107 Вызывает info.sampleRates.clear()
7108 Цикл — for ( unsigned int i=0; i<MAX_SAMPLE_RATES; i++ )
7109   Если ( snd_pcm_hw_params_test_rate( phandle, params, SAMPLE_RATES[i], 0 ) == 0 )
7110     Вызывает info.sampleRates.push_back( SAMPLE_RATES[i] )
7112     Если ( !info.preferredSampleRate || ( SAMPLE_RATES[i] <= 48000 && SAMPLE_RATES[i] > info.preferredSampleRate ) )
7113       Записывает в info.preferredSampleRate значение SAMPLE_RATES[i]
7116 Если ( info.sampleRates.size() == 0 )
7117   Вызывает snd_pcm_close( phandle )
7118   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: no supported sample rates found for device (" << name << ")."
7119   Записывает в errorText_ значение errorStream_.str()
7120   Вызывает error( RtAudioError::WARNING )
7121   Возвращает info
7125 Объявляет — snd_pcm_format_t format;
7126 Записывает в info.nativeFormats значение 0
7127 Записывает в format значение SND_PCM_FORMAT_S8
7128 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7129   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
7130 Записывает в format значение SND_PCM_FORMAT_S16
7131 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7132   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
7133 Записывает в format значение SND_PCM_FORMAT_S24
7134 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7135   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT24
7136 Записывает в format значение SND_PCM_FORMAT_S32
7137 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7138   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT32
7139 Записывает в format значение SND_PCM_FORMAT_FLOAT
7140 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7141   Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT32
7142 Записывает в format значение SND_PCM_FORMAT_FLOAT64
7143 Если ( snd_pcm_hw_params_test_format( phandle, params, format ) == 0 )
7144   Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT64
7147 Если ( info.nativeFormats == 0 )
7148   Вызывает snd_pcm_close( phandle )
7149   Операция — errorStream_ << "RtApiAlsa::getDeviceInfo: pcm device (" << name << ") data format not supported by RtAudio."
7150   Записывает в errorText_ значение errorStream_.str()
7151   Вызывает error( RtAudioError::WARNING )
7152   Возвращает info
7156 Объявляет — char *cardname;
7157 Записывает в result значение snd_card_get_name( card, &cardname )
7158 Если ( result >= 0 )
7159   Вызывает sprintf( name, "hw:%s,%d", cardname, subdevice )
7160   Вызывает free( cardname )
7162 Записывает в info.name значение name
7165 Вызывает snd_pcm_close( phandle )
7166 Записывает в info.probed значение true
7167 Возвращает info
```

<a id="sym-1177940"></a>

## RtApiAlsa::saveDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7170 · function

```
void RtApiAlsa::saveDeviceInfo(void)
```

AST · строки 7170–7178

```
7172 Вызывает devices_.clear()
7174 Объявляет — unsigned int nDevices = getDeviceCount();
7175 Вызывает devices_.resize( nDevices )
7176 Цикл — for ( unsigned int i=0; i<nDevices; i++ )
7177   Записывает в devices_[i] значение getDeviceInfo( i )
```

<a id="sym-1177941"></a>

## RtApiAlsa::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7180 · function

```
bool RtApiAlsa::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 7180–7689

```
7186 Ветка препроцессора — #if defined(__RTAUDIO_DEBUG__)
7187   Объявляет — snd_output_t *out;
7188   Вызывает snd_output_stdio_attach(&out, stderr, 0)
7193 Объявляет — unsigned nDevices = 0;
7194 Объявляет — int result, subdevice, card;
7195 Объявляет — char name[64];
7196 Объявляет — snd_ctl_t *chandle;
7198 Если ( options && options->flags & RTAUDIO_ALSA_USE_DEFAULT )
7199   Вызывает snprintf(name, sizeof(name), "%s", "default")
7200 Иначе
7202   Записывает в card значение -1
7203   Вызывает snd_card_next( &card )
7204   Цикл с условием — while ( card >= 0 )
7205     Вызывает sprintf( name, "hw:%d", card )
7206     Записывает в result значение snd_ctl_open( &chandle, name, SND_CTL_NONBLOCK )
7207     Если ( result < 0 )
7208       Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: control open, card = " << card << ", " << snd_strerror( result ) << "."
7209       Записывает в errorText_ значение errorStream_.str()
7210       Возвращает FAILURE
7212     Записывает в subdevice значение -1
7213     Цикл с условием — while( 1 )
7214       Записывает в result значение snd_ctl_pcm_next_device( chandle, &subdevice )
7215       Если ( result < 0 )
7215         Выходит из ближайшего цикла или switch — break;
7216       Если ( subdevice < 0 )
7216         Выходит из ближайшего цикла или switch — break;
7217       Если ( nDevices == device )
7218         Вызывает sprintf( name, "hw:%d,%d", card, subdevice )
7219         Вызывает snd_ctl_close( chandle )
7220         Переходит к метке — goto foundDevice;
7222       Операция — nDevices++
7224     Вызывает snd_ctl_close( chandle )
7225     Вызывает snd_card_next( &card )
7228   Записывает в result значение snd_ctl_open( &chandle, "default", SND_CTL_NONBLOCK )
7229   Если ( result == 0 )
7230     Если ( nDevices == device )
7231       Вызывает strcpy( name, "default" )
7232       Переходит к метке — goto foundDevice;
7234     Операция — nDevices++
7237   Если ( nDevices == 0 )
7239     Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: no devices found!"
7240     Возвращает FAILURE
7243   Если ( device >= nDevices )
7245     Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: device ID is invalid!"
7246     Возвращает FAILURE
7250 Операция — foundDevice: // The getDeviceInfo() function will not work for a device that is // already open. Thus, we'll probe the system before opening a // stream and save the results for use by getDeviceInfo(). if ( mode == OUTPUT || ( mode == INPUT && stream_.mode != OUTPUT ) ) // only do once this->saveDeviceInfo();
7258 Объявляет — snd_pcm_stream_t stream;
7259 Если ( mode == OUTPUT )
7260   Записывает в stream значение SND_PCM_STREAM_PLAYBACK
7261 Иначе
7262   Записывает в stream значение SND_PCM_STREAM_CAPTURE
7264 Объявляет — snd_pcm_t *phandle;
7265 Объявляет — int openMode = SND_PCM_ASYNC;
7266 Записывает в result значение snd_pcm_open( &phandle, name, stream, openMode )
7267 Если ( result < 0 )
7268   Если ( mode == OUTPUT )
7269     Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: pcm device (" << name << ") won't open for output."
7270   Иначе
7271     Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: pcm device (" << name << ") won't open for input."
7272   Записывает в errorText_ значение errorStream_.str()
7273   Возвращает FAILURE
7277 Объявляет — snd_pcm_hw_params_t *hw_params;
7278 Вызывает snd_pcm_hw_params_alloca( &hw_params )
7279 Записывает в result значение snd_pcm_hw_params_any( phandle, hw_params )
7280 Если ( result < 0 )
7281   Вызывает snd_pcm_close( phandle )
7282   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error getting pcm device (" << name << ") parameters, " << snd_strerror( result ) << "."
7283   Записывает в errorText_ значение errorStream_.str()
7284   Возвращает FAILURE
7287 Ветка препроцессора — #if defined(__RTAUDIO_DEBUG__)
7288   Вызывает fprintf( stderr, "\nRtApiAlsa: dump hardware params just after device open:\n\n" )
7289   Вызывает snd_pcm_hw_params_dump( hw_params, out )
7293 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
7294   Записывает в stream_.userInterleaved значение false
7295   Записывает в result значение snd_pcm_hw_params_set_access( phandle, hw_params, SND_PCM_ACCESS_RW_NONINTERLEAVED )
7296   Если ( result < 0 )
7297     Записывает в result значение snd_pcm_hw_params_set_access( phandle, hw_params, SND_PCM_ACCESS_RW_INTERLEAVED )
7298     Записывает в stream_.deviceInterleaved[mode] значение true
7300   Иначе
7301     Записывает в stream_.deviceInterleaved[mode] значение false
7303 Иначе
7304   Записывает в stream_.userInterleaved значение true
7305   Записывает в result значение snd_pcm_hw_params_set_access( phandle, hw_params, SND_PCM_ACCESS_RW_INTERLEAVED )
7306   Если ( result < 0 )
7307     Записывает в result значение snd_pcm_hw_params_set_access( phandle, hw_params, SND_PCM_ACCESS_RW_NONINTERLEAVED )
7308     Записывает в stream_.deviceInterleaved[mode] значение false
7310   Иначе
7311     Записывает в stream_.deviceInterleaved[mode] значение true
7314 Если ( result < 0 )
7315   Вызывает snd_pcm_close( phandle )
7316   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting pcm device (" << name << ") access, " << snd_strerror( result ) << "."
7317   Записывает в errorText_ значение errorStream_.str()
7318   Возвращает FAILURE
7322 Записывает в stream_.userFormat значение format
7323 Объявляет — snd_pcm_format_t deviceFormat = SND_PCM_FORMAT_UNKNOWN;
7325 Если ( format == RTAUDIO_SINT8 )
7326   Записывает в deviceFormat значение SND_PCM_FORMAT_S8
7327 Иначе
7327   Если ( format == RTAUDIO_SINT16 )
7328     Записывает в deviceFormat значение SND_PCM_FORMAT_S16
7329   Иначе
7329     Если ( format == RTAUDIO_SINT24 )
7330       Записывает в deviceFormat значение SND_PCM_FORMAT_S24
7331     Иначе
7331       Если ( format == RTAUDIO_SINT32 )
7332         Записывает в deviceFormat значение SND_PCM_FORMAT_S32
7333       Иначе
7333         Если ( format == RTAUDIO_FLOAT32 )
7334           Записывает в deviceFormat значение SND_PCM_FORMAT_FLOAT
7335         Иначе
7335           Если ( format == RTAUDIO_FLOAT64 )
7336             Записывает в deviceFormat значение SND_PCM_FORMAT_FLOAT64
7338 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat) == 0)
7339   Записывает в stream_.deviceFormat[mode] значение format
7340   Переходит к метке — goto setFormat;
7344 Записывает в deviceFormat значение SND_PCM_FORMAT_FLOAT64
7345 Если ( snd_pcm_hw_params_test_format( phandle, hw_params, deviceFormat ) == 0 )
7346   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT64
7347   Переходит к метке — goto setFormat;
7350 Записывает в deviceFormat значение SND_PCM_FORMAT_FLOAT
7351 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat ) == 0 )
7352   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT32
7353   Переходит к метке — goto setFormat;
7356 Записывает в deviceFormat значение SND_PCM_FORMAT_S32
7357 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat ) == 0 )
7358   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
7359   Переходит к метке — goto setFormat;
7362 Записывает в deviceFormat значение SND_PCM_FORMAT_S24
7363 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat ) == 0 )
7364   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
7365   Переходит к метке — goto setFormat;
7368 Записывает в deviceFormat значение SND_PCM_FORMAT_S16
7369 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat ) == 0 )
7370   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
7371   Переходит к метке — goto setFormat;
7374 Записывает в deviceFormat значение SND_PCM_FORMAT_S8
7375 Если ( snd_pcm_hw_params_test_format(phandle, hw_params, deviceFormat ) == 0 )
7376   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
7377   Переходит к метке — goto setFormat;
7381 Вызывает snd_pcm_close( phandle )
7382 Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: pcm device " << device << " data format not supported by RtAudio."
7383 Записывает в errorText_ значение errorStream_.str()
7384 Возвращает FAILURE
7386 Операция — setFormat: result = snd_pcm_hw_params_set_format( phandle, hw_params, deviceFormat );
7388 Если ( result < 0 )
7389   Вызывает snd_pcm_close( phandle )
7390   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting pcm device (" << name << ") data format, " << snd_strerror( result ) << "."
7391   Записывает в errorText_ значение errorStream_.str()
7392   Возвращает FAILURE
7396 Записывает в stream_.doByteSwap[mode] значение false
7397 Если ( deviceFormat != SND_PCM_FORMAT_S8 )
7398   Записывает в result значение snd_pcm_format_cpu_endian( deviceFormat )
7399   Если ( result == 0 )
7400     Записывает в stream_.doByteSwap[mode] значение true
7401   Иначе
7401     Если (result < 0)
7402       Вызывает snd_pcm_close( phandle )
7403       Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error getting pcm device (" << name << ") endian-ness, " << snd_strerror( result ) << "."
7404       Записывает в errorText_ значение errorStream_.str()
7405       Возвращает FAILURE
7410 Записывает в result значение snd_pcm_hw_params_set_rate_near( phandle, hw_params, (unsigned int*) &sampleRate, 0 )
7411 Если ( result < 0 )
7412   Вызывает snd_pcm_close( phandle )
7413   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting sample rate on device (" << name << "), " << snd_strerror( result ) << "."
7414   Записывает в errorText_ значение errorStream_.str()
7415   Возвращает FAILURE
7420 Записывает в stream_.nUserChannels[mode] значение channels
7421 Объявляет — unsigned int value;
7422 Записывает в result значение snd_pcm_hw_params_get_channels_max( hw_params, &value )
7423 Объявляет — unsigned int deviceChannels = value;
7424 Если ( result < 0 || deviceChannels < channels + firstChannel )
7425   Вызывает snd_pcm_close( phandle )
7426   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: requested channel parameters not supported by device (" << name << "), " << snd_strerror( result ) << "."
7427   Записывает в errorText_ значение errorStream_.str()
7428   Возвращает FAILURE
7431 Записывает в result значение snd_pcm_hw_params_get_channels_min( hw_params, &value )
7432 Если ( result < 0 )
7433   Вызывает snd_pcm_close( phandle )
7434   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error getting minimum channels for device (" << name << "), " << snd_strerror( result ) << "."
7435   Записывает в errorText_ значение errorStream_.str()
7436   Возвращает FAILURE
7438 Записывает в deviceChannels значение value
7439 Если ( deviceChannels < channels + firstChannel )
7439   Записывает в deviceChannels значение channels + firstChannel
7440 Записывает в stream_.nDeviceChannels[mode] значение deviceChannels
7443 Записывает в result значение snd_pcm_hw_params_set_channels( phandle, hw_params, deviceChannels )
7444 Если ( result < 0 )
7445   Вызывает snd_pcm_close( phandle )
7446   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting channels for device (" << name << "), " << snd_strerror( result ) << "."
7447   Записывает в errorText_ значение errorStream_.str()
7448   Возвращает FAILURE
7452 Объявляет — int dir = 0;
7453 Объявляет — snd_pcm_uframes_t periodSize = *bufferSize;
7454 Записывает в result значение snd_pcm_hw_params_set_period_size_near( phandle, hw_params, &periodSize, &dir )
7455 Если ( result < 0 )
7456   Вызывает snd_pcm_close( phandle )
7457   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting period size for device (" << name << "), " << snd_strerror( result ) << "."
7458   Записывает в errorText_ значение errorStream_.str()
7459   Возвращает FAILURE
7461 Записывает в *bufferSize значение periodSize
7464 Объявляет — unsigned int periods = 0;
7465 Если ( options && options->flags & RTAUDIO_MINIMIZE_LATENCY )
7465   Записывает в periods значение 2
7466 Если ( options && options->numberOfBuffers > 0 )
7466   Записывает в periods значение options->numberOfBuffers
7467 Если ( periods < 2 )
7467   Записывает в periods значение 4
7468 Записывает в result значение snd_pcm_hw_params_set_periods_near( phandle, hw_params, &periods, &dir )
7469 Если ( result < 0 )
7470   Вызывает snd_pcm_close( phandle )
7471   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error setting periods for device (" << name << "), " << snd_strerror( result ) << "."
7472   Записывает в errorText_ значение errorStream_.str()
7473   Возвращает FAILURE
7478 Если ( stream_.mode == OUTPUT && mode == INPUT && *bufferSize != stream_.bufferSize )
7479   Вызывает snd_pcm_close( phandle )
7480   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: system error setting buffer size for duplex stream on device (" << name << ")."
7481   Записывает в errorText_ значение errorStream_.str()
7482   Возвращает FAILURE
7485 Записывает в stream_.bufferSize значение *bufferSize
7488 Записывает в result значение snd_pcm_hw_params( phandle, hw_params )
7489 Если ( result < 0 )
7490   Вызывает snd_pcm_close( phandle )
7491   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error installing hardware configuration on device (" << name << "), " << snd_strerror( result ) << "."
7492   Записывает в errorText_ значение errorStream_.str()
7493   Возвращает FAILURE
7496 Ветка препроцессора — #if defined(__RTAUDIO_DEBUG__)
7497   Вызывает fprintf(stderr, "\nRtApiAlsa: dump hardware params after installation:\n\n")
7498   Вызывает snd_pcm_hw_params_dump( hw_params, out )
7502 Объявляет — snd_pcm_sw_params_t *sw_params = NULL;
7503 Вызывает snd_pcm_sw_params_alloca( &sw_params )
7504 Вызывает snd_pcm_sw_params_current( phandle, sw_params )
7505 Вызывает snd_pcm_sw_params_set_start_threshold( phandle, sw_params, *bufferSize )
7506 Вызывает snd_pcm_sw_params_set_stop_threshold( phandle, sw_params, ULONG_MAX )
7507 Вызывает snd_pcm_sw_params_set_silence_threshold( phandle, sw_params, 0 )
7515 Объявляет — snd_pcm_uframes_t val;
7516 Вызывает snd_pcm_sw_params_get_boundary( sw_params, &val )
7517 Вызывает snd_pcm_sw_params_set_silence_size( phandle, sw_params, val )
7519 Записывает в result значение snd_pcm_sw_params( phandle, sw_params )
7520 Если ( result < 0 )
7521   Вызывает snd_pcm_close( phandle )
7522   Операция — errorStream_ << "RtApiAlsa::probeDeviceOpen: error installing software configuration on device (" << name << "), " << snd_strerror( result ) << "."
7523   Записывает в errorText_ значение errorStream_.str()
7524   Возвращает FAILURE
7527 Ветка препроцессора — #if defined(__RTAUDIO_DEBUG__)
7528   Вызывает fprintf(stderr, "\nRtApiAlsa: dump software params after installation:\n\n")
7529   Вызывает snd_pcm_sw_params_dump( sw_params, out )
7533 Записывает в stream_.doConvertBuffer[mode] значение false
7534 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
7535   Записывает в stream_.doConvertBuffer[mode] значение true
7536 Если ( stream_.nUserChannels[mode] < stream_.nDeviceChannels[mode] )
7537   Записывает в stream_.doConvertBuffer[mode] значение true
7538 Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
7540   Записывает в stream_.doConvertBuffer[mode] значение true
7543 Объявляет — AlsaHandle *apiInfo = 0;
7544 Если ( stream_.apiHandle == 0 )
7545   Защищённый блок — try
7546     Записывает в apiInfo значение (AlsaHandle *) new AlsaHandle
7548     Обработчик исключения — catch ( std::bad_alloc& )
7549       Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: error allocating AlsaHandle memory."
7550       Переходит к метке — goto error;
7553   Если ( pthread_cond_init( &apiInfo->runnable_cv, NULL ) )
7554     Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: error initializing pthread condition variable."
7555     Переходит к метке — goto error;
7558   Записывает в stream_.apiHandle значение (void *) apiInfo
7559   Записывает в apiInfo->handles[0] значение 0
7560   Записывает в apiInfo->handles[1] значение 0
7562 Иначе
7563   Записывает в apiInfo значение (AlsaHandle *) stream_.apiHandle
7565 Записывает в apiInfo->handles[mode] значение phandle
7566 Записывает в phandle значение 0
7569 Объявляет — unsigned long bufferBytes;
7570 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
7571 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
7572 Если ( stream_.userBuffer[mode] == NULL )
7573   Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: error allocating user buffer memory."
7574   Переходит к метке — goto error;
7577 Если ( stream_.doConvertBuffer[mode] )
7579   Объявляет — bool makeBuffer = true;
7580   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
7581   Если ( mode == INPUT )
7582     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
7583       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
7584       Если ( bufferBytes <= bytesOut )
7584         Записывает в makeBuffer значение false
7588   Если ( makeBuffer )
7589     Обновляет bufferBytes операцией *= с *bufferSize
7590     Если ( stream_.deviceBuffer )
7590       Вызывает free( stream_.deviceBuffer )
7591     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
7592     Если ( stream_.deviceBuffer == NULL )
7593       Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: error allocating device buffer memory."
7594       Переходит к метке — goto error;
7599 Записывает в stream_.sampleRate значение sampleRate
7600 Записывает в stream_.nBuffers значение periods
7601 Записывает в stream_.device[mode] значение device
7602 Записывает в stream_.state значение STREAM_STOPPED
7605 Если ( stream_.doConvertBuffer[mode] )
7605   Вызывает setConvertInfo( mode, firstChannel )
7608 Если ( stream_.mode == OUTPUT && mode == INPUT )
7610   Записывает в stream_.mode значение DUPLEX
7612   Записывает в apiInfo->synchronized значение false
7613   Если ( snd_pcm_link( apiInfo->handles[0], apiInfo->handles[1] ) == 0 )
7614     Записывает в apiInfo->synchronized значение true
7615   Иначе
7616     Записывает в errorText_ значение "RtApiAlsa::probeDeviceOpen: unable to synchronize input and output devices."
7617     Вызывает error( RtAudioError::WARNING )
7620 Иначе
7621   Записывает в stream_.mode значение mode
7624   Записывает в stream_.callbackInfo.object значение (void *) this
7632   Объявляет — pthread_attr_t attr;
7633   Вызывает pthread_attr_init( &attr )
7634   Вызывает pthread_attr_setdetachstate( &attr, PTHREAD_CREATE_JOINABLE )
7636   Ветка препроцессора — #ifdef SCHED_RR // Undefined with some OSes (eg: NetBSD 1.6.x with GNU Pthread)
7637     Если ( options && options->flags & RTAUDIO_SCHEDULE_REALTIME )
7642       Записывает в stream_.callbackInfo.doRealtime значение true
7643       Объявляет — int priority = options->priority;
7644       Объявляет — int min = sched_get_priority_min( SCHED_RR );
7645       Объявляет — int max = sched_get_priority_max( SCHED_RR );
7646       Если ( priority < min )
7646         Записывает в priority значение min
7647       Иначе
7647         Если ( priority > max )
7647           Записывает в priority значение max
7648       Записывает в stream_.callbackInfo.priority значение priority
7652   Записывает в stream_.callbackInfo.isRunning значение true
7653   Записывает в result значение pthread_create( &stream_.callbackInfo.thread, &attr, alsaCallbackHandler, &stream_.callbackInfo )
7654   Вызывает pthread_attr_destroy( &attr )
7655   Если ( result )
7656     Записывает в stream_.callbackInfo.isRunning значение false
7657     Записывает в errorText_ значение "RtApiAlsa::error creating callback thread!"
7658     Переходит к метке — goto error;
7662 Возвращает SUCCESS
7664 Операция — error: if ( apiInfo ) { pthread_cond_destroy( &apiInfo->runnable_cv ); if ( apiInfo->handles[0] ) snd_pcm_close( apiInfo->handles[0] ); if ( apiInfo->handles[1] ) snd_pcm_close( apiInfo->handles[1] ); delete apiInfo; stream_.apiHandle = 0; }
7673 Если ( phandle)
7673   Вызывает snd_pcm_close( phandle )
7675 Цикл — for ( int i=0; i<2; i++ )
7676   Если ( stream_.userBuffer[i] )
7677     Вызывает free( stream_.userBuffer[i] )
7678     Записывает в stream_.userBuffer[i] значение 0
7682 Если ( stream_.deviceBuffer )
7683   Вызывает free( stream_.deviceBuffer )
7684   Записывает в stream_.deviceBuffer значение 0
7687 Записывает в stream_.state значение STREAM_CLOSED
7688 Возвращает FAILURE
```

<a id="sym-1177942"></a>

## RtApiAlsa::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7691 · function

```
void RtApiAlsa::closeStream()
```

AST · строки 7691–7739

```
7693 Если ( stream_.state == STREAM_CLOSED )
7694   Записывает в errorText_ значение "RtApiAlsa::closeStream(): no open stream to close!"
7695   Вызывает error( RtAudioError::WARNING )
7696   Завершает вызов без значения
7699 Объявляет — AlsaHandle *apiInfo = (AlsaHandle *) stream_.apiHandle;
7700 Записывает в stream_.callbackInfo.isRunning значение false
7701 Вызывает MUTEX_LOCK( &stream_.mutex )
7702 Если ( stream_.state == STREAM_STOPPED )
7703   Записывает в apiInfo->runnable значение true
7704   Вызывает pthread_cond_signal( &apiInfo->runnable_cv )
7706 Вызывает MUTEX_UNLOCK( &stream_.mutex )
7707 Вызывает pthread_join( stream_.callbackInfo.thread, NULL )
7709 Если ( stream_.state == STREAM_RUNNING )
7710   Записывает в stream_.state значение STREAM_STOPPED
7711   Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
7712     Вызывает snd_pcm_drop( apiInfo->handles[0] )
7713   Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
7714     Вызывает snd_pcm_drop( apiInfo->handles[1] )
7717 Если ( apiInfo )
7718   Вызывает pthread_cond_destroy( &apiInfo->runnable_cv )
7719   Если ( apiInfo->handles[0] )
7719     Вызывает snd_pcm_close( apiInfo->handles[0] )
7720   Если ( apiInfo->handles[1] )
7720     Вызывает snd_pcm_close( apiInfo->handles[1] )
7721   Операция — delete apiInfo
7722   Записывает в stream_.apiHandle значение 0
7725 Цикл — for ( int i=0; i<2; i++ )
7726   Если ( stream_.userBuffer[i] )
7727     Вызывает free( stream_.userBuffer[i] )
7728     Записывает в stream_.userBuffer[i] значение 0
7732 Если ( stream_.deviceBuffer )
7733   Вызывает free( stream_.deviceBuffer )
7734   Записывает в stream_.deviceBuffer значение 0
7737 Записывает в stream_.mode значение UNINITIALIZED
7738 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177943"></a>

## RtApiAlsa::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7741 · function

```
void RtApiAlsa::startStream()
```

AST · строки 7741–7792

```
7745 Вызывает verifyStream()
7746 Если ( stream_.state == STREAM_RUNNING )
7747   Записывает в errorText_ значение "RtApiAlsa::startStream(): the stream is already running!"
7748   Вызывает error( RtAudioError::WARNING )
7749   Завершает вызов без значения
7752 Вызывает MUTEX_LOCK( &stream_.mutex )
7754 Объявляет — int result = 0;
7755 Объявляет — snd_pcm_state_t state;
7756 Объявляет — AlsaHandle *apiInfo = (AlsaHandle *) stream_.apiHandle;
7757 Объявляет — snd_pcm_t **handle = (snd_pcm_t **) apiInfo->handles;
7758 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
7759   Записывает в state значение snd_pcm_state( handle[0] )
7760   Если ( state != SND_PCM_STATE_PREPARED )
7761     Записывает в result значение snd_pcm_prepare( handle[0] )
7762     Если ( result < 0 )
7763       Операция — errorStream_ << "RtApiAlsa::startStream: error preparing output pcm device, " << snd_strerror( result ) << "."
7764       Записывает в errorText_ значение errorStream_.str()
7765       Переходит к метке — goto unlock;
7770 Если ( ( stream_.mode == INPUT || stream_.mode == DUPLEX ) && !apiInfo->synchronized )
7771   Записывает в result значение snd_pcm_drop(handle[1])
7772   Записывает в state значение snd_pcm_state( handle[1] )
7773   Если ( state != SND_PCM_STATE_PREPARED )
7774     Записывает в result значение snd_pcm_prepare( handle[1] )
7775     Если ( result < 0 )
7776       Операция — errorStream_ << "RtApiAlsa::startStream: error preparing input pcm device, " << snd_strerror( result ) << "."
7777       Записывает в errorText_ значение errorStream_.str()
7778       Переходит к метке — goto unlock;
7783 Записывает в stream_.state значение STREAM_RUNNING
7785 Операция — unlock: apiInfo->runnable = true;
7787 Вызывает pthread_cond_signal( &apiInfo->runnable_cv )
7788 Вызывает MUTEX_UNLOCK( &stream_.mutex )
7790 Если ( result >= 0 )
7790   Завершает вызов без значения
7791 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177944"></a>

## RtApiAlsa::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7794 · function

```
void RtApiAlsa::stopStream()
```

AST · строки 7794–7836

```
7796 Вызывает verifyStream()
7797 Если ( stream_.state == STREAM_STOPPED )
7798   Записывает в errorText_ значение "RtApiAlsa::stopStream(): the stream is already stopped!"
7799   Вызывает error( RtAudioError::WARNING )
7800   Завершает вызов без значения
7803 Записывает в stream_.state значение STREAM_STOPPED
7804 Вызывает MUTEX_LOCK( &stream_.mutex )
7806 Объявляет — int result = 0;
7807 Объявляет — AlsaHandle *apiInfo = (AlsaHandle *) stream_.apiHandle;
7808 Объявляет — snd_pcm_t **handle = (snd_pcm_t **) apiInfo->handles;
7809 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
7810   Если ( apiInfo->synchronized )
7811     Записывает в result значение snd_pcm_drop( handle[0] )
7812   Иначе
7813     Записывает в result значение snd_pcm_drain( handle[0] )
7814   Если ( result < 0 )
7815     Операция — errorStream_ << "RtApiAlsa::stopStream: error draining output pcm device, " << snd_strerror( result ) << "."
7816     Записывает в errorText_ значение errorStream_.str()
7817     Переходит к метке — goto unlock;
7821 Если ( ( stream_.mode == INPUT || stream_.mode == DUPLEX ) && !apiInfo->synchronized )
7822   Записывает в result значение snd_pcm_drop( handle[1] )
7823   Если ( result < 0 )
7824     Операция — errorStream_ << "RtApiAlsa::stopStream: error stopping input pcm device, " << snd_strerror( result ) << "."
7825     Записывает в errorText_ значение errorStream_.str()
7826     Переходит к метке — goto unlock;
7830 Операция — unlock: apiInfo->runnable = false;
7832 Вызывает MUTEX_UNLOCK( &stream_.mutex )
7834 Если ( result >= 0 )
7834   Завершает вызов без значения
7835 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177945"></a>

## RtApiAlsa::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7838 · function

```
void RtApiAlsa::abortStream()
```

AST · строки 7838–7877

```
7840 Вызывает verifyStream()
7841 Если ( stream_.state == STREAM_STOPPED )
7842   Записывает в errorText_ значение "RtApiAlsa::abortStream(): the stream is already stopped!"
7843   Вызывает error( RtAudioError::WARNING )
7844   Завершает вызов без значения
7847 Записывает в stream_.state значение STREAM_STOPPED
7848 Вызывает MUTEX_LOCK( &stream_.mutex )
7850 Объявляет — int result = 0;
7851 Объявляет — AlsaHandle *apiInfo = (AlsaHandle *) stream_.apiHandle;
7852 Объявляет — snd_pcm_t **handle = (snd_pcm_t **) apiInfo->handles;
7853 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
7854   Записывает в result значение snd_pcm_drop( handle[0] )
7855   Если ( result < 0 )
7856     Операция — errorStream_ << "RtApiAlsa::abortStream: error aborting output pcm device, " << snd_strerror( result ) << "."
7857     Записывает в errorText_ значение errorStream_.str()
7858     Переходит к метке — goto unlock;
7862 Если ( ( stream_.mode == INPUT || stream_.mode == DUPLEX ) && !apiInfo->synchronized )
7863   Записывает в result значение snd_pcm_drop( handle[1] )
7864   Если ( result < 0 )
7865     Операция — errorStream_ << "RtApiAlsa::abortStream: error aborting input pcm device, " << snd_strerror( result ) << "."
7866     Записывает в errorText_ значение errorStream_.str()
7867     Переходит к метке — goto unlock;
7871 Операция — unlock: apiInfo->runnable = false;
7873 Вызывает MUTEX_UNLOCK( &stream_.mutex )
7875 Если ( result >= 0 )
7875   Завершает вызов без значения
7876 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177946"></a>

## RtApiAlsa::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 7879 · function

```
void RtApiAlsa::callbackEvent()
```

AST · строки 7879–8065

```
7881 Объявляет — AlsaHandle *apiInfo = (AlsaHandle *) stream_.apiHandle;
7882 Если ( stream_.state == STREAM_STOPPED )
7883   Вызывает MUTEX_LOCK( &stream_.mutex )
7884   Цикл с условием — while ( !apiInfo->runnable )
7885     Вызывает pthread_cond_wait( &apiInfo->runnable_cv, &stream_.mutex )
7887   Если ( stream_.state != STREAM_RUNNING )
7888     Вызывает MUTEX_UNLOCK( &stream_.mutex )
7889     Завершает вызов без значения
7891   Вызывает MUTEX_UNLOCK( &stream_.mutex )
7894 Если ( stream_.state == STREAM_CLOSED )
7895   Записывает в errorText_ значение "RtApiAlsa::callbackEvent(): the stream is closed ... this shouldn't happen!"
7896   Вызывает error( RtAudioError::WARNING )
7897   Завершает вызов без значения
7900 Объявляет — int doStopStream = 0;
7901 Объявляет — RtAudioCallback callback = (RtAudioCallback) stream_.callbackInfo.callback;
7902 Объявляет — double streamTime = getStreamTime();
7903 Объявляет — RtAudioStreamStatus status = 0;
7904 Если ( stream_.mode != INPUT && apiInfo->xrun[0] == true )
7905   Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
7906   Записывает в apiInfo->xrun[0] значение false
7908 Если ( stream_.mode != OUTPUT && apiInfo->xrun[1] == true )
7909   Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
7910   Записывает в apiInfo->xrun[1] значение false
7912 Записывает в doStopStream значение callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, stream_.callbackInfo.userData )
7915 Если ( doStopStream == 2 )
7916   Вызывает abortStream()
7917   Завершает вызов без значения
7920 Вызывает MUTEX_LOCK( &stream_.mutex )
7923 Если ( stream_.state == STREAM_STOPPED )
7923   Переходит к метке — goto unlock;
7925 Объявляет — int result;
7926 Объявляет — char *buffer;
7927 Объявляет — int channels;
7928 Объявляет — snd_pcm_t **handle;
7929 Объявляет — snd_pcm_sframes_t frames;
7930 Объявляет — RtAudioFormat format;
7931 Записывает в handle значение (snd_pcm_t **) apiInfo->handles
7933 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
7936   Если ( stream_.doConvertBuffer[1] )
7937     Записывает в buffer значение stream_.deviceBuffer
7938     Записывает в channels значение stream_.nDeviceChannels[1]
7939     Записывает в format значение stream_.deviceFormat[1]
7941   Иначе
7942     Записывает в buffer значение stream_.userBuffer[1]
7943     Записывает в channels значение stream_.nUserChannels[1]
7944     Записывает в format значение stream_.userFormat
7948   Если ( stream_.deviceInterleaved[1] )
7949     Записывает в result значение snd_pcm_readi( handle[1], buffer, stream_.bufferSize )
7950   Иначе
7951     Объявляет — void *bufs[channels];
7952     Объявляет — size_t offset = stream_.bufferSize * formatBytes( format );
7953     Цикл — for ( int i=0; i<channels; i++ )
7954       Записывает в bufs[i] значение (void *) (buffer + (i * offset))
7955     Записывает в result значение snd_pcm_readn( handle[1], bufs, stream_.bufferSize )
7958   Если ( result < (int) stream_.bufferSize )
7960     Если ( result == -EPIPE )
7961       Объявляет — snd_pcm_state_t state = snd_pcm_state( handle[1] );
7962       Если ( state == SND_PCM_STATE_XRUN )
7963         Записывает в apiInfo->xrun[1] значение true
7964         Записывает в result значение snd_pcm_prepare( handle[1] )
7965         Если ( result < 0 )
7966           Операция — errorStream_ << "RtApiAlsa::callbackEvent: error preparing device after overrun, " << snd_strerror( result ) << "."
7967           Записывает в errorText_ значение errorStream_.str()
7970       Иначе
7971         Операция — errorStream_ << "RtApiAlsa::callbackEvent: error, current state is " << snd_pcm_state_name( state ) << ", " << snd_strerror( result ) << "."
7972         Записывает в errorText_ значение errorStream_.str()
7975     Иначе
7976       Операция — errorStream_ << "RtApiAlsa::callbackEvent: audio read error, " << snd_strerror( result ) << "."
7977       Записывает в errorText_ значение errorStream_.str()
7979     Вызывает error( RtAudioError::WARNING )
7980     Переходит к метке — goto tryOutput;
7984   Если ( stream_.doByteSwap[1] )
7985     Вызывает byteSwapBuffer( buffer, stream_.bufferSize * channels, format )
7988   Если ( stream_.doConvertBuffer[1] )
7989     Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
7992   Записывает в result значение snd_pcm_delay( handle[1], &frames )
7993   Если ( result == 0 && frames > 0 )
7993     Записывает в stream_.latency[1] значение frames
7996 Операция — tryOutput: if ( stream_.mode == OUTPUT || stream_.mode == DUPLEX ) { // Setup parameters and do buffer conversion if necessary. if ( stream_.doConvertBuffer[0] ) { buffer = stream_.deviceBuffer; convertBuffer( buffer, stream_.userBuffer[0], stream_.convertInfo[0] ); channels = stream_.nDeviceChannels[0]; format = stream_.deviceFormat[0]; } else { buffer = stream_.userBuffer[0]; channels = stream_.nUserChannels[0]; format = stream_.userFormat; } // Do byte swapping if necessary. if ( stream_.doByteSwap[0] ) byteSwapBuffer(buffer, stream_.bufferSize * channels, format); // Write samples to device in interleaved/non-interleaved format. if ( stream_.deviceInterleaved[0] ) result = snd_pcm_writei( handle[0], buffer, stream_.bufferSize ); else { void *bufs[channels]; size_t offset = stream_.bufferSize * formatBytes( format ); for ( int i=0; i<channels; i++ ) bufs[i] = (void *) (buffer + (i * offset)); result = snd_pcm_writen( handle[0], bufs, stream_.bufferSize ); } if ( result < (int) stream_.bufferSize ) { // Either an error or underrun occured. if ( result == -EPIPE ) { snd_pcm_state_t state = snd_pcm_state( handle[0] ); if ( state == SND_PCM_STATE_XRUN ) { apiInfo->xrun[0] = true; result = snd_pcm_prepare( handle[0] ); if ( result < 0 ) { errorStream_ << "RtApiAlsa::callbackEvent: error preparing device after underrun, " << snd_strerror( result ) << "."; errorText_ = errorStream_.str(); } else errorText_ = "RtApiAlsa::callbackEvent: audio write error, underrun."; } else { errorStream_ << "RtApiAlsa::callbackEvent: error, current state is " << snd_pcm_state_name( state ) << ", " << snd_strerror( result ) << "."; errorText_ = errorStream_.str(); } } else { errorStream_ << "RtApiAlsa::callbackEvent: audio write error, " << snd_strerror( result ) << "."; errorText_ = errorStream_.str(); } error( RtAudioError::WARNING ); goto unlock; } // Check stream latency result = snd_pcm_delay( handle[0], &frames ); if ( result == 0 && frames > 0 ) stream_.latency[0] = frames; }
8060 Операция — unlock: MUTEX_UNLOCK( &stream_.mutex );
8063 Вызывает RtApi::tickStreamTime()
8064 Если ( doStopStream == 1 )
8064   Вызывает this->stopStream()
```

<a id="sym-1177947"></a>

## alsaCallbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8067 · function

```
void * alsaCallbackHandler(void * ptr)
```

AST · строки 8067–8087

```
8069 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
8070 Объявляет — RtApiAlsa *object = (RtApiAlsa *) info->object;
8071 Объявляет — bool *isRunning = &info->isRunning;
8073 Ветка препроцессора — #ifdef SCHED_RR // Undefined with some OSes (eg: NetBSD 1.6.x with GNU Pthread)
8074   Если ( info->doRealtime )
8075     Объявляет — pthread_t tID = pthread_self();
8076     Объявляет — sched_param prio = { info->priority };
8077     Вызывает pthread_setschedparam( tID, SCHED_RR, &prio )
8081 Цикл с условием — while ( *isRunning == true )
8082   Вызывает pthread_testcancel()
8083   Вызывает object->callbackEvent()
8086 Вызывает pthread_exit( NULL )
```

<a id="sym-1177948"></a>

## PulseAudioHandle::PulseAudioHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8121 · function

```
PulseAudioHandle::PulseAudioHandle()
```

AST · строки 8121–8121

```
8121 Инициализирует — : s_play(0), s_rec(0), runnable(false)
8121 Пустое тело функции.
```

<a id="sym-1177949"></a>

## RtApiPulse::~RtApiPulse

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8124 · function

```
RtApiPulse::~RtApiPulse()
```

AST · строки 8124–8128

```
8126 Если ( stream_.state != STREAM_CLOSED )
8127   Вызывает closeStream()
```

<a id="sym-1177950"></a>

## RtApiPulse::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8130 · function

```
unsigned int RtApiPulse::getDeviceCount(void)
```

AST · строки 8130–8133

```
8132 Возвращает 1
```

<a id="sym-1177951"></a>

## RtApiPulse::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8135 · function

```
RtAudio::DeviceInfo RtApiPulse::getDeviceInfo(unsigned int)
```

AST · строки 8135–8153

```
8137 Объявляет — RtAudio::DeviceInfo info;
8138 Записывает в info.probed значение true
8139 Записывает в info.name значение "PulseAudio"
8140 Записывает в info.outputChannels значение 2
8141 Записывает в info.inputChannels значение 2
8142 Записывает в info.duplexChannels значение 2
8143 Записывает в info.isDefaultOutput значение true
8144 Записывает в info.isDefaultInput значение true
8146 Цикл — for ( const unsigned int *sr = SUPPORTED_SAMPLERATES; *sr; ++sr )
8147   Вызывает info.sampleRates.push_back( *sr )
8149 Записывает в info.preferredSampleRate значение 48000
8150 Записывает в info.nativeFormats значение RTAUDIO_SINT16 | RTAUDIO_SINT32 | RTAUDIO_FLOAT32
8152 Возвращает info
```

<a id="sym-1177952"></a>

## pulseaudio_callback

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8155 · function

```
void * pulseaudio_callback(void * user)
```

AST · строки 8155–8167

```
8157 Объявляет — CallbackInfo *cbi = static_cast<CallbackInfo *>( user );
8158 Объявляет — RtApiPulse *context = static_cast<RtApiPulse *>( cbi->object );
8159 Объявляет — volatile bool *isRunning = &cbi->isRunning;
8161 Цикл с условием — while ( *isRunning )
8162   Вызывает pthread_testcancel()
8163   Вызывает context->callbackEvent()
8166 Вызывает pthread_exit( NULL )
```

<a id="sym-1177953"></a>

## RtApiPulse::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8169 · function

```
void RtApiPulse::closeStream(void)
```

AST · строки 8169–8206

```
8171 Объявляет — PulseAudioHandle *pah = static_cast<PulseAudioHandle *>( stream_.apiHandle );
8173 Записывает в stream_.callbackInfo.isRunning значение false
8174 Если ( pah )
8175   Вызывает MUTEX_LOCK( &stream_.mutex )
8176   Если ( stream_.state == STREAM_STOPPED )
8177     Записывает в pah->runnable значение true
8178     Вызывает pthread_cond_signal( &pah->runnable_cv )
8180   Вызывает MUTEX_UNLOCK( &stream_.mutex )
8182   Вызывает pthread_join( pah->thread, 0 )
8183   Если ( pah->s_play )
8184     Вызывает pa_simple_flush( pah->s_play, NULL )
8185     Вызывает pa_simple_free( pah->s_play )
8187   Если ( pah->s_rec )
8188     Вызывает pa_simple_free( pah->s_rec )
8190   Вызывает pthread_cond_destroy( &pah->runnable_cv )
8191   Операция — delete pah
8192   Записывает в stream_.apiHandle значение 0
8195 Если ( stream_.userBuffer[0] )
8196   Вызывает free( stream_.userBuffer[0] )
8197   Записывает в stream_.userBuffer[0] значение 0
8199 Если ( stream_.userBuffer[1] )
8200   Вызывает free( stream_.userBuffer[1] )
8201   Записывает в stream_.userBuffer[1] значение 0
8204 Записывает в stream_.state значение STREAM_CLOSED
8205 Записывает в stream_.mode значение UNINITIALIZED
```

<a id="sym-1177954"></a>

## RtApiPulse::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8208 · function

```
void RtApiPulse::callbackEvent(void)
```

AST · строки 8208–8298

```
8210 Объявляет — PulseAudioHandle *pah = static_cast<PulseAudioHandle *>( stream_.apiHandle );
8212 Если ( stream_.state == STREAM_STOPPED )
8213   Вызывает MUTEX_LOCK( &stream_.mutex )
8214   Цикл с условием — while ( !pah->runnable )
8215     Вызывает pthread_cond_wait( &pah->runnable_cv, &stream_.mutex )
8217   Если ( stream_.state != STREAM_RUNNING )
8218     Вызывает MUTEX_UNLOCK( &stream_.mutex )
8219     Завершает вызов без значения
8221   Вызывает MUTEX_UNLOCK( &stream_.mutex )
8224 Если ( stream_.state == STREAM_CLOSED )
8225   Записывает в errorText_ значение "RtApiPulse::callbackEvent(): the stream is closed ... " "this shouldn't happen!"
8227   Вызывает error( RtAudioError::WARNING )
8228   Завершает вызов без значения
8231 Объявляет — RtAudioCallback callback = (RtAudioCallback) stream_.callbackInfo.callback;
8232 Объявляет — double streamTime = getStreamTime();
8233 Объявляет — RtAudioStreamStatus status = 0;
8234 Объявляет — int doStopStream = callback( stream_.userBuffer[OUTPUT], stream_.userBuffer[INPUT], stream_.bufferSize, streamTime, status, stream_.callbackInfo.userData );
8238 Если ( doStopStream == 2 )
8239   Вызывает abortStream()
8240   Завершает вызов без значения
8243 Вызывает MUTEX_LOCK( &stream_.mutex )
8244 Объявляет — void *pulse_in = stream_.doConvertBuffer[INPUT] ? stream_.deviceBuffer : stream_.userBuffer[INPUT];
8245 Объявляет — void *pulse_out = stream_.doConvertBuffer[OUTPUT] ? stream_.deviceBuffer : stream_.userBuffer[OUTPUT];
8247 Если ( stream_.state != STREAM_RUNNING )
8248   Переходит к метке — goto unlock;
8250 Объявляет — int pa_error;
8251 Объявляет — size_t bytes;
8252 Если (stream_.mode == OUTPUT || stream_.mode == DUPLEX )
8253   Если ( stream_.doConvertBuffer[OUTPUT] )
8254     Вызывает convertBuffer( stream_.deviceBuffer, stream_.userBuffer[OUTPUT], stream_.convertInfo[OUTPUT] )
8257     Записывает в bytes значение stream_.nDeviceChannels[OUTPUT] * stream_.bufferSize * formatBytes( stream_.deviceFormat[OUTPUT] )
8259   Иначе
8260     Записывает в bytes значение stream_.nUserChannels[OUTPUT] * stream_.bufferSize * formatBytes( stream_.userFormat )
8263   Если ( pa_simple_write( pah->s_play, pulse_out, bytes, &pa_error ) < 0 )
8264     Операция — errorStream_ << "RtApiPulse::callbackEvent: audio write error, " << pa_strerror( pa_error ) << "."
8266     Записывает в errorText_ значение errorStream_.str()
8267     Вызывает error( RtAudioError::WARNING )
8271 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX)
8272   Если ( stream_.doConvertBuffer[INPUT] )
8273     Записывает в bytes значение stream_.nDeviceChannels[INPUT] * stream_.bufferSize * formatBytes( stream_.deviceFormat[INPUT] )
8275   Иначе
8276     Записывает в bytes значение stream_.nUserChannels[INPUT] * stream_.bufferSize * formatBytes( stream_.userFormat )
8279   Если ( pa_simple_read( pah->s_rec, pulse_in, bytes, &pa_error ) < 0 )
8280     Операция — errorStream_ << "RtApiPulse::callbackEvent: audio read error, " << pa_strerror( pa_error ) << "."
8282     Записывает в errorText_ значение errorStream_.str()
8283     Вызывает error( RtAudioError::WARNING )
8285   Если ( stream_.doConvertBuffer[INPUT] )
8286     Вызывает convertBuffer( stream_.userBuffer[INPUT], stream_.deviceBuffer, stream_.convertInfo[INPUT] )
8292 Операция — unlock: MUTEX_UNLOCK( &stream_.mutex );
8294 Вызывает RtApi::tickStreamTime()
8296 Если ( doStopStream == 1 )
8297   Вызывает stopStream()
```

<a id="sym-1177955"></a>

## RtApiPulse::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8300 · function

```
void RtApiPulse::startStream(void)
```

AST · строки 8300–8322

```
8302 Объявляет — PulseAudioHandle *pah = static_cast<PulseAudioHandle *>( stream_.apiHandle );
8304 Если ( stream_.state == STREAM_CLOSED )
8305   Записывает в errorText_ значение "RtApiPulse::startStream(): the stream is not open!"
8306   Вызывает error( RtAudioError::INVALID_USE )
8307   Завершает вызов без значения
8309 Если ( stream_.state == STREAM_RUNNING )
8310   Записывает в errorText_ значение "RtApiPulse::startStream(): the stream is already running!"
8311   Вызывает error( RtAudioError::WARNING )
8312   Завершает вызов без значения
8315 Вызывает MUTEX_LOCK( &stream_.mutex )
8317 Записывает в stream_.state значение STREAM_RUNNING
8319 Записывает в pah->runnable значение true
8320 Вызывает pthread_cond_signal( &pah->runnable_cv )
8321 Вызывает MUTEX_UNLOCK( &stream_.mutex )
```

<a id="sym-1177956"></a>

## RtApiPulse::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8324 · function

```
void RtApiPulse::stopStream(void)
```

AST · строки 8324–8356

```
8326 Объявляет — PulseAudioHandle *pah = static_cast<PulseAudioHandle *>( stream_.apiHandle );
8328 Если ( stream_.state == STREAM_CLOSED )
8329   Записывает в errorText_ значение "RtApiPulse::stopStream(): the stream is not open!"
8330   Вызывает error( RtAudioError::INVALID_USE )
8331   Завершает вызов без значения
8333 Если ( stream_.state == STREAM_STOPPED )
8334   Записывает в errorText_ значение "RtApiPulse::stopStream(): the stream is already stopped!"
8335   Вызывает error( RtAudioError::WARNING )
8336   Завершает вызов без значения
8339 Записывает в stream_.state значение STREAM_STOPPED
8340 Вызывает MUTEX_LOCK( &stream_.mutex )
8342 Если ( pah && pah->s_play )
8343   Объявляет — int pa_error;
8344   Если ( pa_simple_drain( pah->s_play, &pa_error ) < 0 )
8345     Операция — errorStream_ << "RtApiPulse::stopStream: error draining output device, " << pa_strerror( pa_error ) << "."
8347     Записывает в errorText_ значение errorStream_.str()
8348     Вызывает MUTEX_UNLOCK( &stream_.mutex )
8349     Вызывает error( RtAudioError::SYSTEM_ERROR )
8350     Завершает вызов без значения
8354 Записывает в stream_.state значение STREAM_STOPPED
8355 Вызывает MUTEX_UNLOCK( &stream_.mutex )
```

<a id="sym-1177957"></a>

## RtApiPulse::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8358 · function

```
void RtApiPulse::abortStream(void)
```

AST · строки 8358–8390

```
8360 Объявляет — PulseAudioHandle *pah = static_cast<PulseAudioHandle*>( stream_.apiHandle );
8362 Если ( stream_.state == STREAM_CLOSED )
8363   Записывает в errorText_ значение "RtApiPulse::abortStream(): the stream is not open!"
8364   Вызывает error( RtAudioError::INVALID_USE )
8365   Завершает вызов без значения
8367 Если ( stream_.state == STREAM_STOPPED )
8368   Записывает в errorText_ значение "RtApiPulse::abortStream(): the stream is already stopped!"
8369   Вызывает error( RtAudioError::WARNING )
8370   Завершает вызов без значения
8373 Записывает в stream_.state значение STREAM_STOPPED
8374 Вызывает MUTEX_LOCK( &stream_.mutex )
8376 Если ( pah && pah->s_play )
8377   Объявляет — int pa_error;
8378   Если ( pa_simple_flush( pah->s_play, &pa_error ) < 0 )
8379     Операция — errorStream_ << "RtApiPulse::abortStream: error flushing output device, " << pa_strerror( pa_error ) << "."
8381     Записывает в errorText_ значение errorStream_.str()
8382     Вызывает MUTEX_UNLOCK( &stream_.mutex )
8383     Вызывает error( RtAudioError::SYSTEM_ERROR )
8384     Завершает вызов без значения
8388 Записывает в stream_.state значение STREAM_STOPPED
8389 Вызывает MUTEX_UNLOCK( &stream_.mutex )
```

<a id="sym-1177958"></a>

## RtApiPulse::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8392 · function

```
bool RtApiPulse::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 8392–8575

```
8397 Объявляет — PulseAudioHandle *pah = 0;
8398 Объявляет — unsigned long bufferBytes = 0;
8399 Объявляет — pa_sample_spec ss;
8401 Если ( device != 0 )
8401   Возвращает false
8402 Если ( mode != INPUT && mode != OUTPUT )
8402   Возвращает false
8403 Если ( channels != 1 && channels != 2 )
8404   Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: unsupported number of channels."
8405   Возвращает false
8407 Записывает в ss.channels значение channels
8409 Если ( firstChannel != 0 )
8409   Возвращает false
8411 Объявляет — bool sr_found = false;
8412 Цикл — for ( const unsigned int *sr = SUPPORTED_SAMPLERATES; *sr; ++sr )
8413   Если ( sampleRate == *sr )
8414     Записывает в sr_found значение true
8415     Записывает в stream_.sampleRate значение sampleRate
8416     Записывает в ss.rate значение sampleRate
8417     Выходит из ближайшего цикла или switch — break;
8420 Если ( !sr_found )
8421   Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: unsupported sample rate."
8422   Возвращает false
8425 Объявляет — bool sf_found = 0;
8426 Цикл — for ( const rtaudio_pa_format_mapping_t *sf = supported_sampleformats; sf->rtaudio_format && sf->pa_format != PA_SAMPLE_INVALID; ++sf )
8428   Если ( format == sf->rtaudio_format )
8429     Записывает в sf_found значение true
8430     Записывает в stream_.userFormat значение sf->rtaudio_format
8431     Записывает в stream_.deviceFormat[mode] значение stream_.userFormat
8432     Записывает в ss.format значение sf->pa_format
8433     Выходит из ближайшего цикла или switch — break;
8436 Если ( !sf_found )
8437   Записывает в stream_.userFormat значение format
8438   Записывает в stream_.deviceFormat[mode] значение RTAUDIO_FLOAT32
8439   Записывает в ss.format значение PA_SAMPLE_FLOAT32LE
8443 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
8443   Записывает в stream_.userInterleaved значение false
8444 Иначе
8444   Записывает в stream_.userInterleaved значение true
8445 Записывает в stream_.deviceInterleaved[mode] значение true
8446 Записывает в stream_.nBuffers значение 1
8447 Записывает в stream_.doByteSwap[mode] значение false
8448 Записывает в stream_.nUserChannels[mode] значение channels
8449 Записывает в stream_.nDeviceChannels[mode] значение channels + firstChannel
8450 Записывает в stream_.channelOffset[mode] значение 0
8451 Объявляет — std::string streamName = "RtAudio";
8454 Записывает в stream_.doConvertBuffer[mode] значение false
8455 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
8456   Записывает в stream_.doConvertBuffer[mode] значение true
8457 Если ( stream_.nUserChannels[mode] < stream_.nDeviceChannels[mode] )
8458   Записывает в stream_.doConvertBuffer[mode] значение true
8461 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
8462 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
8463 Если ( stream_.userBuffer[mode] == NULL )
8464   Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error allocating user buffer memory."
8465   Переходит к метке — goto error;
8467 Записывает в stream_.bufferSize значение *bufferSize
8469 Если ( stream_.doConvertBuffer[mode] )
8471   Объявляет — bool makeBuffer = true;
8472   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
8473   Если ( mode == INPUT )
8474     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
8475       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
8476       Если ( bufferBytes <= bytesOut )
8476         Записывает в makeBuffer значение false
8480   Если ( makeBuffer )
8481     Обновляет bufferBytes операцией *= с *bufferSize
8482     Если ( stream_.deviceBuffer )
8482       Вызывает free( stream_.deviceBuffer )
8483     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
8484     Если ( stream_.deviceBuffer == NULL )
8485       Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error allocating device buffer memory."
8486       Переходит к метке — goto error;
8491 Записывает в stream_.device[mode] значение device
8494 Если ( stream_.doConvertBuffer[mode] )
8494   Вызывает setConvertInfo( mode, firstChannel )
8496 Если ( !stream_.apiHandle )
8497   Объявляет — PulseAudioHandle *pah = new PulseAudioHandle;
8498   Если ( !pah )
8499     Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error allocating memory for handle."
8500     Переходит к метке — goto error;
8503   Записывает в stream_.apiHandle значение pah
8504   Если ( pthread_cond_init( &pah->runnable_cv, NULL ) != 0 )
8505     Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error creating condition variable."
8506     Переходит к метке — goto error;
8509 Записывает в pah значение static_cast<PulseAudioHandle *>( stream_.apiHandle )
8511 Объявляет — int error;
8512 Если ( options && !options->streamName.empty() )
8512   Записывает в streamName значение options->streamName
8513 Выбор ветви — switch ( mode )
8514   Ветка INPUT
8515     Объявляет — pa_buffer_attr buffer_attr;
8516     Записывает в buffer_attr.fragsize значение bufferBytes
8517     Записывает в buffer_attr.maxlength значение -1
8519     Записывает в pah->s_rec значение pa_simple_new( NULL, streamName.c_str(), PA_STREAM_RECORD, NULL, "Record", &ss, NULL, &buffer_attr, &error )
8520     Если ( !pah->s_rec )
8521       Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error connecting input to PulseAudio server."
8522       Переходит к метке — goto error;
8524     Выходит из ближайшего цикла или switch — break;
8525   Ветка OUTPUT
8526     Записывает в pah->s_play значение pa_simple_new( NULL, streamName.c_str(), PA_STREAM_PLAYBACK, NULL, "Playback", &ss, NULL, NULL, &error )
8527     Если ( !pah->s_play )
8528       Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error connecting output to PulseAudio server."
8529       Переходит к метке — goto error;
8531     Выходит из ближайшего цикла или switch — break;
8532   Ветка default
8533     Переходит к метке — goto error;
8536 Если ( stream_.mode == UNINITIALIZED )
8537   Записывает в stream_.mode значение mode
8538 Иначе
8538   Если ( stream_.mode == mode )
8539     Переходит к метке — goto error;
8540   Иначе
8541     Записывает в stream_.mode значение DUPLEX
8543 Если ( !stream_.callbackInfo.isRunning )
8544   Записывает в stream_.callbackInfo.object значение this
8545   Записывает в stream_.callbackInfo.isRunning значение true
8546   Если ( pthread_create( &pah->thread, NULL, pulseaudio_callback, (void *)&stream_.callbackInfo) != 0 )
8547     Записывает в errorText_ значение "RtApiPulse::probeDeviceOpen: error creating thread."
8548     Переходит к метке — goto error;
8552 Записывает в stream_.state значение STREAM_STOPPED
8553 Возвращает true
8555 Операция — error: if ( pah && stream_.callbackInfo.isRunning ) { pthread_cond_destroy( &pah->runnable_cv ); delete pah; stream_.apiHandle = 0; }
8562 Цикл — for ( int i=0; i<2; i++ )
8563   Если ( stream_.userBuffer[i] )
8564     Вызывает free( stream_.userBuffer[i] )
8565     Записывает в stream_.userBuffer[i] значение 0
8569 Если ( stream_.deviceBuffer )
8570   Вызывает free( stream_.deviceBuffer )
8571   Записывает в stream_.deviceBuffer значение 0
8574 Возвращает FAILURE
```

<a id="sym-1177959"></a>

## ossCallbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8590 · prototype

```
void * ossCallbackHandler(void * ptr)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177971)

<a id="sym-1177960"></a>

## OssHandle::OssHandle

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8600 · function

```
OssHandle::OssHandle()
```

AST · строки 8600–8601

```
8601 Инициализирует — :triggered(false)
8601 Записывает в id[0] значение 0
8601 Записывает в id[1] значение 0
8601 Записывает в xrun[0] значение false
8601 Записывает в xrun[1] значение false
```

<a id="sym-1177961"></a>

## RtApiOss::RtApiOss

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8604 · function

```
RtApiOss::RtApiOss()
```

AST · строки 8604–8607

```
8605 Пустое тело функции.
```

<a id="sym-1177962"></a>

## RtApiOss::~RtApiOss

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8609 · function

```
RtApiOss::~RtApiOss()
```

AST · строки 8609–8612

```
8611 Если ( stream_.state != STREAM_CLOSED )
8611   Вызывает closeStream()
```

<a id="sym-1177963"></a>

## RtApiOss::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8614 · function

```
unsigned int RtApiOss::getDeviceCount(void)
```

AST · строки 8614–8633

```
8616 Объявляет — int mixerfd = open( "/dev/mixer", O_RDWR, 0 );
8617 Если ( mixerfd == -1 )
8618   Записывает в errorText_ значение "RtApiOss::getDeviceCount: error opening '/dev/mixer'."
8619   Вызывает error( RtAudioError::WARNING )
8620   Возвращает 0
8623 Объявляет — oss_sysinfo sysinfo;
8624 Если ( ioctl( mixerfd, SNDCTL_SYSINFO, &sysinfo ) == -1 )
8625   Вызывает close( mixerfd )
8626   Записывает в errorText_ значение "RtApiOss::getDeviceCount: error getting sysinfo, OSS version >= 4.0 is required."
8627   Вызывает error( RtAudioError::WARNING )
8628   Возвращает 0
8631 Вызывает close( mixerfd )
8632 Возвращает sysinfo.numaudios
```

<a id="sym-1177964"></a>

## RtApiOss::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8635 · function

```
RtAudio::DeviceInfo RtApiOss::getDeviceInfo(unsigned int device)
```

AST · строки 8635–8752

```
8637 Объявляет — RtAudio::DeviceInfo info;
8638 Записывает в info.probed значение false
8640 Объявляет — int mixerfd = open( "/dev/mixer", O_RDWR, 0 );
8641 Если ( mixerfd == -1 )
8642   Записывает в errorText_ значение "RtApiOss::getDeviceInfo: error opening '/dev/mixer'."
8643   Вызывает error( RtAudioError::WARNING )
8644   Возвращает info
8647 Объявляет — oss_sysinfo sysinfo;
8648 Объявляет — int result = ioctl( mixerfd, SNDCTL_SYSINFO, &sysinfo );
8649 Если ( result == -1 )
8650   Вызывает close( mixerfd )
8651   Записывает в errorText_ значение "RtApiOss::getDeviceInfo: error getting sysinfo, OSS version >= 4.0 is required."
8652   Вызывает error( RtAudioError::WARNING )
8653   Возвращает info
8656 Объявляет — unsigned nDevices = sysinfo.numaudios;
8657 Если ( nDevices == 0 )
8658   Вызывает close( mixerfd )
8659   Записывает в errorText_ значение "RtApiOss::getDeviceInfo: no devices found!"
8660   Вызывает error( RtAudioError::INVALID_USE )
8661   Возвращает info
8664 Если ( device >= nDevices )
8665   Вызывает close( mixerfd )
8666   Записывает в errorText_ значение "RtApiOss::getDeviceInfo: device ID is invalid!"
8667   Вызывает error( RtAudioError::INVALID_USE )
8668   Возвращает info
8671 Объявляет — oss_audioinfo ainfo;
8672 Записывает в ainfo.dev значение device
8673 Записывает в result значение ioctl( mixerfd, SNDCTL_AUDIOINFO, &ainfo )
8674 Вызывает close( mixerfd )
8675 Если ( result == -1 )
8676   Операция — errorStream_ << "RtApiOss::getDeviceInfo: error getting device (" << ainfo.name << ") info."
8677   Записывает в errorText_ значение errorStream_.str()
8678   Вызывает error( RtAudioError::WARNING )
8679   Возвращает info
8683 Если ( ainfo.caps & PCM_CAP_OUTPUT )
8683   Записывает в info.outputChannels значение ainfo.max_channels
8684 Если ( ainfo.caps & PCM_CAP_INPUT )
8684   Записывает в info.inputChannels значение ainfo.max_channels
8685 Если ( ainfo.caps & PCM_CAP_DUPLEX )
8686   Если ( info.outputChannels > 0 && info.inputChannels > 0 && ainfo.caps & PCM_CAP_DUPLEX )
8687     Записывает в info.duplexChannels значение (info.outputChannels > info.inputChannels) ? info.inputChannels : info.outputChannels
8691 Объявляет — unsigned long mask = ainfo.iformats;
8692 Если ( mask & AFMT_S16_LE || mask & AFMT_S16_BE )
8693   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT16
8694 Если ( mask & AFMT_S8 )
8695   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT8
8696 Если ( mask & AFMT_S32_LE || mask & AFMT_S32_BE )
8697   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT32
8698 Ветка препроцессора — #ifdef AFMT_FLOAT
8699   Если ( mask & AFMT_FLOAT )
8700     Обновляет info.nativeFormats операцией |= с RTAUDIO_FLOAT32
8702 Если ( mask & AFMT_S24_LE || mask & AFMT_S24_BE )
8703   Обновляет info.nativeFormats операцией |= с RTAUDIO_SINT24
8706 Если ( info.nativeFormats == 0 )
8707   Операция — errorStream_ << "RtApiOss::getDeviceInfo: device (" << ainfo.name << ") data format not supported by RtAudio."
8708   Записывает в errorText_ значение errorStream_.str()
8709   Вызывает error( RtAudioError::WARNING )
8710   Возвращает info
8714 Вызывает info.sampleRates.clear()
8715 Если ( ainfo.nrates )
8716   Цикл — for ( unsigned int i=0; i<ainfo.nrates; i++ )
8717     Цикл — for ( unsigned int k=0; k<MAX_SAMPLE_RATES; k++ )
8718       Если ( ainfo.rates[i] == SAMPLE_RATES[k] )
8719         Вызывает info.sampleRates.push_back( SAMPLE_RATES[k] )
8721         Если ( !info.preferredSampleRate || ( SAMPLE_RATES[k] <= 48000 && SAMPLE_RATES[k] > info.preferredSampleRate ) )
8722           Записывает в info.preferredSampleRate значение SAMPLE_RATES[k]
8724         Выходит из ближайшего цикла или switch — break;
8729 Иначе
8731   Цикл — for ( unsigned int k=0; k<MAX_SAMPLE_RATES; k++ )
8732     Если ( ainfo.min_rate <= (int) SAMPLE_RATES[k] && ainfo.max_rate >= (int) SAMPLE_RATES[k] )
8733       Вызывает info.sampleRates.push_back( SAMPLE_RATES[k] )
8735       Если ( !info.preferredSampleRate || ( SAMPLE_RATES[k] <= 48000 && SAMPLE_RATES[k] > info.preferredSampleRate ) )
8736         Записывает в info.preferredSampleRate значение SAMPLE_RATES[k]
8741 Если ( info.sampleRates.size() == 0 )
8742   Операция — errorStream_ << "RtApiOss::getDeviceInfo: no supported sample rates found for device (" << ainfo.name << ")."
8743   Записывает в errorText_ значение errorStream_.str()
8744   Вызывает error( RtAudioError::WARNING )
8746 Иначе
8747   Записывает в info.probed значение true
8748   Записывает в info.name значение ainfo.name
8751 Возвращает info
```

<a id="sym-1177965"></a>

## RtApiOss::probeDeviceOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 8755 · function

```
bool RtApiOss::probeDeviceOpen(unsigned int device,StreamMode mode,unsigned int channels,unsigned int firstChannel,unsigned int sampleRate,RtAudioFormat format,unsigned int * bufferSize,RtAudio::StreamOptions * options)
```

AST · строки 8755–9187

```
8760 Объявляет — int mixerfd = open( "/dev/mixer", O_RDWR, 0 );
8761 Если ( mixerfd == -1 )
8762   Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error opening '/dev/mixer'."
8763   Возвращает FAILURE
8766 Объявляет — oss_sysinfo sysinfo;
8767 Объявляет — int result = ioctl( mixerfd, SNDCTL_SYSINFO, &sysinfo );
8768 Если ( result == -1 )
8769   Вызывает close( mixerfd )
8770   Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error getting sysinfo, OSS version >= 4.0 is required."
8771   Возвращает FAILURE
8774 Объявляет — unsigned nDevices = sysinfo.numaudios;
8775 Если ( nDevices == 0 )
8777   Вызывает close( mixerfd )
8778   Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: no devices found!"
8779   Возвращает FAILURE
8782 Если ( device >= nDevices )
8784   Вызывает close( mixerfd )
8785   Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: device ID is invalid!"
8786   Возвращает FAILURE
8789 Объявляет — oss_audioinfo ainfo;
8790 Записывает в ainfo.dev значение device
8791 Записывает в result значение ioctl( mixerfd, SNDCTL_AUDIOINFO, &ainfo )
8792 Вызывает close( mixerfd )
8793 Если ( result == -1 )
8794   Операция — errorStream_ << "RtApiOss::getDeviceInfo: error getting device (" << ainfo.name << ") info."
8795   Записывает в errorText_ значение errorStream_.str()
8796   Возвращает FAILURE
8800 Если ( ( mode == OUTPUT && !( ainfo.caps & PCM_CAP_OUTPUT ) ) || ( mode == INPUT && !( ainfo.caps & PCM_CAP_INPUT ) ) )
8802   Если ( mode == OUTPUT )
8803     Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") does not support output."
8804   Иначе
8805     Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") does not support input."
8806   Записывает в errorText_ значение errorStream_.str()
8807   Возвращает FAILURE
8810 Объявляет — int flags = 0;
8811 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
8812 Если ( mode == OUTPUT )
8813   Обновляет flags операцией |= с O_WRONLY
8814 Иначе
8815   Если (stream_.mode == OUTPUT && stream_.device[0] == device)
8817     Вызывает close( handle->id[0] )
8818     Записывает в handle->id[0] значение 0
8819     Если ( !( ainfo.caps & PCM_CAP_DUPLEX ) )
8820       Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") does not support duplex mode."
8821       Записывает в errorText_ значение errorStream_.str()
8822       Возвращает FAILURE
8825     Если ( stream_.nUserChannels[0] != channels )
8826       Операция — errorStream_ << "RtApiOss::probeDeviceOpen: input/output channels must be equal for OSS duplex device (" << ainfo.name << ")."
8827       Записывает в errorText_ значение errorStream_.str()
8828       Возвращает FAILURE
8830     Обновляет flags операцией |= с O_RDWR
8832   Иначе
8833     Обновляет flags операцией |= с O_RDONLY
8837 Если ( options && options->flags & RTAUDIO_HOG_DEVICE )
8837   Обновляет flags операцией |= с O_EXCL
8840 Объявляет — int fd;
8841 Записывает в fd значение open( ainfo.devnode, flags, 0 )
8842 Если ( fd == -1 )
8843   Если ( errno == EBUSY )
8844     Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") is busy."
8845   Иначе
8846     Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error opening device (" << ainfo.name << ")."
8847   Записывает в errorText_ значение errorStream_.str()
8848   Возвращает FAILURE
8864 Записывает в stream_.nUserChannels[mode] значение channels
8865 Если ( ainfo.max_channels < (int)(channels + firstChannel) )
8866   Вызывает close( fd )
8867   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: the device (" << ainfo.name << ") does not support requested channel parameters."
8868   Записывает в errorText_ значение errorStream_.str()
8869   Возвращает FAILURE
8873 Объявляет — int deviceChannels = channels + firstChannel;
8874 Записывает в result значение ioctl( fd, SNDCTL_DSP_CHANNELS, &deviceChannels )
8875 Если ( result == -1 || deviceChannels < (int)(channels + firstChannel) )
8876   Вызывает close( fd )
8877   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error setting channel parameters on device (" << ainfo.name << ")."
8878   Записывает в errorText_ значение errorStream_.str()
8879   Возвращает FAILURE
8881 Записывает в stream_.nDeviceChannels[mode] значение deviceChannels
8884 Объявляет — int mask;
8885 Записывает в result значение ioctl( fd, SNDCTL_DSP_GETFMTS, &mask )
8886 Если ( result == -1 )
8887   Вызывает close( fd )
8888   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error getting device (" << ainfo.name << ") data formats."
8889   Записывает в errorText_ значение errorStream_.str()
8890   Возвращает FAILURE
8894 Записывает в stream_.userFormat значение format
8895 Объявляет — int deviceFormat = -1;
8896 Записывает в stream_.doByteSwap[mode] значение false
8897 Если ( format == RTAUDIO_SINT8 )
8898   Если ( mask & AFMT_S8 )
8899     Записывает в deviceFormat значение AFMT_S8
8900     Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
8903 Иначе
8903   Если ( format == RTAUDIO_SINT16 )
8904     Если ( mask & AFMT_S16_NE )
8905       Записывает в deviceFormat значение AFMT_S16_NE
8906       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
8908     Иначе
8908       Если ( mask & AFMT_S16_OE )
8909         Записывает в deviceFormat значение AFMT_S16_OE
8910         Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
8911         Записывает в stream_.doByteSwap[mode] значение true
8914   Иначе
8914     Если ( format == RTAUDIO_SINT24 )
8915       Если ( mask & AFMT_S24_NE )
8916         Записывает в deviceFormat значение AFMT_S24_NE
8917         Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
8919       Иначе
8919         Если ( mask & AFMT_S24_OE )
8920           Записывает в deviceFormat значение AFMT_S24_OE
8921           Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
8922           Записывает в stream_.doByteSwap[mode] значение true
8925     Иначе
8925       Если ( format == RTAUDIO_SINT32 )
8926         Если ( mask & AFMT_S32_NE )
8927           Записывает в deviceFormat значение AFMT_S32_NE
8928           Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
8930         Иначе
8930           Если ( mask & AFMT_S32_OE )
8931             Записывает в deviceFormat значение AFMT_S32_OE
8932             Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
8933             Записывает в stream_.doByteSwap[mode] значение true
8937 Если ( deviceFormat == -1 )
8939   Если ( mask & AFMT_S16_NE )
8940     Записывает в deviceFormat значение AFMT_S16_NE
8941     Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
8943   Иначе
8943     Если ( mask & AFMT_S32_NE )
8944       Записывает в deviceFormat значение AFMT_S32_NE
8945       Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
8947     Иначе
8947       Если ( mask & AFMT_S24_NE )
8948         Записывает в deviceFormat значение AFMT_S24_NE
8949         Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
8951       Иначе
8951         Если ( mask & AFMT_S16_OE )
8952           Записывает в deviceFormat значение AFMT_S16_OE
8953           Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT16
8954           Записывает в stream_.doByteSwap[mode] значение true
8956         Иначе
8956           Если ( mask & AFMT_S32_OE )
8957             Записывает в deviceFormat значение AFMT_S32_OE
8958             Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT32
8959             Записывает в stream_.doByteSwap[mode] значение true
8961           Иначе
8961             Если ( mask & AFMT_S24_OE )
8962               Записывает в deviceFormat значение AFMT_S24_OE
8963               Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT24
8964               Записывает в stream_.doByteSwap[mode] значение true
8966             Иначе
8966               Если ( mask & AFMT_S8)
8967                 Записывает в deviceFormat значение AFMT_S8
8968                 Записывает в stream_.deviceFormat[mode] значение RTAUDIO_SINT8
8972 Если ( stream_.deviceFormat[mode] == 0 )
8974   Вызывает close( fd )
8975   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") data format not supported by RtAudio."
8976   Записывает в errorText_ значение errorStream_.str()
8977   Возвращает FAILURE
8981 Объявляет — int temp = deviceFormat;
8982 Записывает в result значение ioctl( fd, SNDCTL_DSP_SETFMT, &deviceFormat )
8983 Если ( result == -1 || deviceFormat != temp )
8984   Вызывает close( fd )
8985   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error setting data format on device (" << ainfo.name << ")."
8986   Записывает в errorText_ значение errorStream_.str()
8987   Возвращает FAILURE
8997 Объявляет — int ossBufferBytes = *bufferSize * formatBytes( stream_.deviceFormat[mode] ) * deviceChannels;
8998 Если ( ossBufferBytes < 16 )
8998   Записывает в ossBufferBytes значение 16
8999 Объявляет — int buffers = 0;
9000 Если ( options )
9000   Записывает в buffers значение options->numberOfBuffers
9001 Если ( options && options->flags & RTAUDIO_MINIMIZE_LATENCY )
9001   Записывает в buffers значение 2
9002 Если ( buffers < 2 )
9002   Записывает в buffers значение 3
9003 Записывает в temp значение ((int) buffers << 16) + (int)( log10( (double)ossBufferBytes ) / log10( 2.0 ) )
9004 Записывает в result значение ioctl( fd, SNDCTL_DSP_SETFRAGMENT, &temp )
9005 Если ( result == -1 )
9006   Вызывает close( fd )
9007   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error setting buffer size on device (" << ainfo.name << ")."
9008   Записывает в errorText_ значение errorStream_.str()
9009   Возвращает FAILURE
9011 Записывает в stream_.nBuffers значение buffers
9014 Записывает в *bufferSize значение ossBufferBytes / ( formatBytes(stream_.deviceFormat[mode]) * deviceChannels )
9015 Записывает в stream_.bufferSize значение *bufferSize
9018 Объявляет — int srate = sampleRate;
9019 Записывает в result значение ioctl( fd, SNDCTL_DSP_SPEED, &srate )
9020 Если ( result == -1 )
9021   Вызывает close( fd )
9022   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: error setting sample rate (" << sampleRate << ") on device (" << ainfo.name << ")."
9023   Записывает в errorText_ значение errorStream_.str()
9024   Возвращает FAILURE
9028 Если ( abs( srate - (int)sampleRate ) > 100 )
9029   Вызывает close( fd )
9030   Операция — errorStream_ << "RtApiOss::probeDeviceOpen: device (" << ainfo.name << ") does not support sample rate (" << sampleRate << ")."
9031   Записывает в errorText_ значение errorStream_.str()
9032   Возвращает FAILURE
9034 Записывает в stream_.sampleRate значение sampleRate
9036 Если ( mode == INPUT && stream_.mode == OUTPUT && stream_.device[0] == device)
9038   Записывает в stream_.deviceFormat[0] значение stream_.deviceFormat[1]
9039   Записывает в stream_.nDeviceChannels[0] значение deviceChannels
9043 Записывает в stream_.userInterleaved значение true
9044 Записывает в stream_.deviceInterleaved[mode] значение true
9045 Если ( options && options->flags & RTAUDIO_NONINTERLEAVED )
9046   Записывает в stream_.userInterleaved значение false
9049 Записывает в stream_.doConvertBuffer[mode] значение false
9050 Если ( stream_.userFormat != stream_.deviceFormat[mode] )
9051   Записывает в stream_.doConvertBuffer[mode] значение true
9052 Если ( stream_.nUserChannels[mode] < stream_.nDeviceChannels[mode] )
9053   Записывает в stream_.doConvertBuffer[mode] значение true
9054 Если ( stream_.userInterleaved != stream_.deviceInterleaved[mode] && stream_.nUserChannels[mode] > 1 )
9056   Записывает в stream_.doConvertBuffer[mode] значение true
9059 Если ( stream_.apiHandle == 0 )
9060   Защищённый блок — try
9061     Записывает в handle значение new OssHandle
9063     Обработчик исключения — catch ( std::bad_alloc& )
9064       Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error allocating OssHandle memory."
9065       Переходит к метке — goto error;
9068   Если ( pthread_cond_init( &handle->runnable, NULL ) )
9069     Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error initializing pthread condition variable."
9070     Переходит к метке — goto error;
9073   Записывает в stream_.apiHandle значение (void *) handle
9075 Иначе
9076   Записывает в handle значение (OssHandle *) stream_.apiHandle
9078 Записывает в handle->id[mode] значение fd
9081 Объявляет — unsigned long bufferBytes;
9082 Записывает в bufferBytes значение stream_.nUserChannels[mode] * *bufferSize * formatBytes( stream_.userFormat )
9083 Записывает в stream_.userBuffer[mode] значение (char *) calloc( bufferBytes, 1 )
9084 Если ( stream_.userBuffer[mode] == NULL )
9085   Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error allocating user buffer memory."
9086   Переходит к метке — goto error;
9089 Если ( stream_.doConvertBuffer[mode] )
9091   Объявляет — bool makeBuffer = true;
9092   Записывает в bufferBytes значение stream_.nDeviceChannels[mode] * formatBytes( stream_.deviceFormat[mode] )
9093   Если ( mode == INPUT )
9094     Если ( stream_.mode == OUTPUT && stream_.deviceBuffer )
9095       Объявляет — unsigned long bytesOut = stream_.nDeviceChannels[0] * formatBytes( stream_.deviceFormat[0] );
9096       Если ( bufferBytes <= bytesOut )
9096         Записывает в makeBuffer значение false
9100   Если ( makeBuffer )
9101     Обновляет bufferBytes операцией *= с *bufferSize
9102     Если ( stream_.deviceBuffer )
9102       Вызывает free( stream_.deviceBuffer )
9103     Записывает в stream_.deviceBuffer значение (char *) calloc( bufferBytes, 1 )
9104     Если ( stream_.deviceBuffer == NULL )
9105       Записывает в errorText_ значение "RtApiOss::probeDeviceOpen: error allocating device buffer memory."
9106       Переходит к метке — goto error;
9111 Записывает в stream_.device[mode] значение device
9112 Записывает в stream_.state значение STREAM_STOPPED
9115 Если ( stream_.doConvertBuffer[mode] )
9115   Вызывает setConvertInfo( mode, firstChannel )
9118 Если ( stream_.mode == OUTPUT && mode == INPUT )
9120   Записывает в stream_.mode значение DUPLEX
9121   Если ( stream_.device[0] == device )
9121     Записывает в handle->id[0] значение fd
9123 Иначе
9124   Записывает в stream_.mode значение mode
9127   Записывает в stream_.callbackInfo.object значение (void *) this
9132   Объявляет — pthread_attr_t attr;
9133   Вызывает pthread_attr_init( &attr )
9134   Вызывает pthread_attr_setdetachstate( &attr, PTHREAD_CREATE_JOINABLE )
9135   Ветка препроцессора — #ifdef SCHED_RR // Undefined with some OSes (eg: NetBSD 1.6.x with GNU Pthread)
9136     Если ( options && options->flags & RTAUDIO_SCHEDULE_REALTIME )
9137       Объявляет — struct sched_param param;
9138       Объявляет — int priority = options->priority;
9139       Объявляет — int min = sched_get_priority_min( SCHED_RR );
9140       Объявляет — int max = sched_get_priority_max( SCHED_RR );
9141       Если ( priority < min )
9141         Записывает в priority значение min
9142       Иначе
9142         Если ( priority > max )
9142           Записывает в priority значение max
9143       Записывает в param.sched_priority значение priority
9144       Вызывает pthread_attr_setschedparam( &attr, &param )
9145       Вызывает pthread_attr_setschedpolicy( &attr, SCHED_RR )
9147     Иначе
9148       Вызывает pthread_attr_setschedpolicy( &attr, SCHED_OTHER )
9149     Ветка препроцессора — #else
9150       Вызывает pthread_attr_setschedpolicy( &attr, SCHED_OTHER )
9153   Записывает в stream_.callbackInfo.isRunning значение true
9154   Записывает в result значение pthread_create( &stream_.callbackInfo.thread, &attr, ossCallbackHandler, &stream_.callbackInfo )
9155   Вызывает pthread_attr_destroy( &attr )
9156   Если ( result )
9157     Записывает в stream_.callbackInfo.isRunning значение false
9158     Записывает в errorText_ значение "RtApiOss::error creating callback thread!"
9159     Переходит к метке — goto error;
9163 Возвращает SUCCESS
9165 Операция — error: if ( handle ) { pthread_cond_destroy( &handle->runnable ); if ( handle->id[0] ) close( handle->id[0] ); if ( handle->id[1] ) close( handle->id[1] ); delete handle; stream_.apiHandle = 0; }
9174 Цикл — for ( int i=0; i<2; i++ )
9175   Если ( stream_.userBuffer[i] )
9176     Вызывает free( stream_.userBuffer[i] )
9177     Записывает в stream_.userBuffer[i] значение 0
9181 Если ( stream_.deviceBuffer )
9182   Вызывает free( stream_.deviceBuffer )
9183   Записывает в stream_.deviceBuffer значение 0
9186 Возвращает FAILURE
```

<a id="sym-1177966"></a>

## RtApiOss::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9189 · function

```
void RtApiOss::closeStream()
```

AST · строки 9189–9235

```
9191 Если ( stream_.state == STREAM_CLOSED )
9192   Записывает в errorText_ значение "RtApiOss::closeStream(): no open stream to close!"
9193   Вызывает error( RtAudioError::WARNING )
9194   Завершает вызов без значения
9197 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
9198 Записывает в stream_.callbackInfo.isRunning значение false
9199 Вызывает MUTEX_LOCK( &stream_.mutex )
9200 Если ( stream_.state == STREAM_STOPPED )
9201   Вызывает pthread_cond_signal( &handle->runnable )
9202 Вызывает MUTEX_UNLOCK( &stream_.mutex )
9203 Вызывает pthread_join( stream_.callbackInfo.thread, NULL )
9205 Если ( stream_.state == STREAM_RUNNING )
9206   Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
9207     Вызывает ioctl( handle->id[0], SNDCTL_DSP_HALT, 0 )
9208   Иначе
9209     Вызывает ioctl( handle->id[1], SNDCTL_DSP_HALT, 0 )
9210   Записывает в stream_.state значение STREAM_STOPPED
9213 Если ( handle )
9214   Вызывает pthread_cond_destroy( &handle->runnable )
9215   Если ( handle->id[0] )
9215     Вызывает close( handle->id[0] )
9216   Если ( handle->id[1] )
9216     Вызывает close( handle->id[1] )
9217   Операция — delete handle
9218   Записывает в stream_.apiHandle значение 0
9221 Цикл — for ( int i=0; i<2; i++ )
9222   Если ( stream_.userBuffer[i] )
9223     Вызывает free( stream_.userBuffer[i] )
9224     Записывает в stream_.userBuffer[i] значение 0
9228 Если ( stream_.deviceBuffer )
9229   Вызывает free( stream_.deviceBuffer )
9230   Записывает в stream_.deviceBuffer значение 0
9233 Записывает в stream_.mode значение UNINITIALIZED
9234 Записывает в stream_.state значение STREAM_CLOSED
```

<a id="sym-1177967"></a>

## RtApiOss::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9237 · function

```
void RtApiOss::startStream()
```

AST · строки 9237–9257

```
9239 Вызывает verifyStream()
9240 Если ( stream_.state == STREAM_RUNNING )
9241   Записывает в errorText_ значение "RtApiOss::startStream(): the stream is already running!"
9242   Вызывает error( RtAudioError::WARNING )
9243   Завершает вызов без значения
9246 Вызывает MUTEX_LOCK( &stream_.mutex )
9248 Записывает в stream_.state значение STREAM_RUNNING
9253 Вызывает MUTEX_UNLOCK( &stream_.mutex )
9255 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
9256 Вызывает pthread_cond_signal( &handle->runnable )
```

<a id="sym-1177968"></a>

## RtApiOss::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9259 · function

```
void RtApiOss::stopStream()
```

AST · строки 9259–9329

```
9261 Вызывает verifyStream()
9262 Если ( stream_.state == STREAM_STOPPED )
9263   Записывает в errorText_ значение "RtApiOss::stopStream(): the stream is already stopped!"
9264   Вызывает error( RtAudioError::WARNING )
9265   Завершает вызов без значения
9268 Вызывает MUTEX_LOCK( &stream_.mutex )
9271 Если ( stream_.state == STREAM_STOPPED )
9272   Вызывает MUTEX_UNLOCK( &stream_.mutex )
9273   Завершает вызов без значения
9276 Объявляет — int result = 0;
9277 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
9278 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
9281   Объявляет — char *buffer;
9282   Объявляет — int samples;
9283   Объявляет — RtAudioFormat format;
9285   Если ( stream_.doConvertBuffer[0] )
9286     Записывает в buffer значение stream_.deviceBuffer
9287     Записывает в samples значение stream_.bufferSize * stream_.nDeviceChannels[0]
9288     Записывает в format значение stream_.deviceFormat[0]
9290   Иначе
9291     Записывает в buffer значение stream_.userBuffer[0]
9292     Записывает в samples значение stream_.bufferSize * stream_.nUserChannels[0]
9293     Записывает в format значение stream_.userFormat
9296   Вызывает memset( buffer, 0, samples * formatBytes(format) )
9297   Цикл — for ( unsigned int i=0; i<stream_.nBuffers+1; i++ )
9298     Записывает в result значение write( handle->id[0], buffer, samples * formatBytes(format) )
9299     Если ( result == -1 )
9300       Записывает в errorText_ значение "RtApiOss::stopStream: audio write error."
9301       Вызывает error( RtAudioError::WARNING )
9305   Записывает в result значение ioctl( handle->id[0], SNDCTL_DSP_HALT, 0 )
9306   Если ( result == -1 )
9307     Операция — errorStream_ << "RtApiOss::stopStream: system error stopping callback procedure on device (" << stream_.device[0] << ")."
9308     Записывает в errorText_ значение errorStream_.str()
9309     Переходит к метке — goto unlock;
9311   Записывает в handle->triggered значение false
9314 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && handle->id[0] != handle->id[1] ) )
9315   Записывает в result значение ioctl( handle->id[1], SNDCTL_DSP_HALT, 0 )
9316   Если ( result == -1 )
9317     Операция — errorStream_ << "RtApiOss::stopStream: system error stopping input callback procedure on device (" << stream_.device[0] << ")."
9318     Записывает в errorText_ значение errorStream_.str()
9319     Переходит к метке — goto unlock;
9323 Операция — unlock: stream_.state = STREAM_STOPPED;
9325 Вызывает MUTEX_UNLOCK( &stream_.mutex )
9327 Если ( result != -1 )
9327   Завершает вызов без значения
9328 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177969"></a>

## RtApiOss::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9331 · function

```
void RtApiOss::abortStream()
```

AST · строки 9331–9375

```
9333 Вызывает verifyStream()
9334 Если ( stream_.state == STREAM_STOPPED )
9335   Записывает в errorText_ значение "RtApiOss::abortStream(): the stream is already stopped!"
9336   Вызывает error( RtAudioError::WARNING )
9337   Завершает вызов без значения
9340 Вызывает MUTEX_LOCK( &stream_.mutex )
9343 Если ( stream_.state == STREAM_STOPPED )
9344   Вызывает MUTEX_UNLOCK( &stream_.mutex )
9345   Завершает вызов без значения
9348 Объявляет — int result = 0;
9349 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
9350 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
9351   Записывает в result значение ioctl( handle->id[0], SNDCTL_DSP_HALT, 0 )
9352   Если ( result == -1 )
9353     Операция — errorStream_ << "RtApiOss::abortStream: system error stopping callback procedure on device (" << stream_.device[0] << ")."
9354     Записывает в errorText_ значение errorStream_.str()
9355     Переходит к метке — goto unlock;
9357   Записывает в handle->triggered значение false
9360 Если ( stream_.mode == INPUT || ( stream_.mode == DUPLEX && handle->id[0] != handle->id[1] ) )
9361   Записывает в result значение ioctl( handle->id[1], SNDCTL_DSP_HALT, 0 )
9362   Если ( result == -1 )
9363     Операция — errorStream_ << "RtApiOss::abortStream: system error stopping input callback procedure on device (" << stream_.device[0] << ")."
9364     Записывает в errorText_ значение errorStream_.str()
9365     Переходит к метке — goto unlock;
9369 Операция — unlock: stream_.state = STREAM_STOPPED;
9371 Вызывает MUTEX_UNLOCK( &stream_.mutex )
9373 Если ( result != -1 )
9373   Завершает вызов без значения
9374 Вызывает error( RtAudioError::SYSTEM_ERROR )
```

<a id="sym-1177970"></a>

## RtApiOss::callbackEvent

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9377 · function

```
void RtApiOss::callbackEvent()
```

AST · строки 9377–9507

```
9379 Объявляет — OssHandle *handle = (OssHandle *) stream_.apiHandle;
9380 Если ( stream_.state == STREAM_STOPPED )
9381   Вызывает MUTEX_LOCK( &stream_.mutex )
9382   Вызывает pthread_cond_wait( &handle->runnable, &stream_.mutex )
9383   Если ( stream_.state != STREAM_RUNNING )
9384     Вызывает MUTEX_UNLOCK( &stream_.mutex )
9385     Завершает вызов без значения
9387   Вызывает MUTEX_UNLOCK( &stream_.mutex )
9390 Если ( stream_.state == STREAM_CLOSED )
9391   Записывает в errorText_ значение "RtApiOss::callbackEvent(): the stream is closed ... this shouldn't happen!"
9392   Вызывает error( RtAudioError::WARNING )
9393   Завершает вызов без значения
9397 Объявляет — int doStopStream = 0;
9398 Объявляет — RtAudioCallback callback = (RtAudioCallback) stream_.callbackInfo.callback;
9399 Объявляет — double streamTime = getStreamTime();
9400 Объявляет — RtAudioStreamStatus status = 0;
9401 Если ( stream_.mode != INPUT && handle->xrun[0] == true )
9402   Обновляет status операцией |= с RTAUDIO_OUTPUT_UNDERFLOW
9403   Записывает в handle->xrun[0] значение false
9405 Если ( stream_.mode != OUTPUT && handle->xrun[1] == true )
9406   Обновляет status операцией |= с RTAUDIO_INPUT_OVERFLOW
9407   Записывает в handle->xrun[1] значение false
9409 Записывает в doStopStream значение callback( stream_.userBuffer[0], stream_.userBuffer[1], stream_.bufferSize, streamTime, status, stream_.callbackInfo.userData )
9411 Если ( doStopStream == 2 )
9412   Вызывает this->abortStream()
9413   Завершает вызов без значения
9416 Вызывает MUTEX_LOCK( &stream_.mutex )
9419 Если ( stream_.state == STREAM_STOPPED )
9419   Переходит к метке — goto unlock;
9421 Объявляет — int result;
9422 Объявляет — char *buffer;
9423 Объявляет — int samples;
9424 Объявляет — RtAudioFormat format;
9426 Если ( stream_.mode == OUTPUT || stream_.mode == DUPLEX )
9429   Если ( stream_.doConvertBuffer[0] )
9430     Записывает в buffer значение stream_.deviceBuffer
9431     Вызывает convertBuffer( buffer, stream_.userBuffer[0], stream_.convertInfo[0] )
9432     Записывает в samples значение stream_.bufferSize * stream_.nDeviceChannels[0]
9433     Записывает в format значение stream_.deviceFormat[0]
9435   Иначе
9436     Записывает в buffer значение stream_.userBuffer[0]
9437     Записывает в samples значение stream_.bufferSize * stream_.nUserChannels[0]
9438     Записывает в format значение stream_.userFormat
9442   Если ( stream_.doByteSwap[0] )
9443     Вызывает byteSwapBuffer( buffer, samples, format )
9445   Если ( stream_.mode == DUPLEX && handle->triggered == false )
9446     Объявляет — int trig = 0;
9447     Вызывает ioctl( handle->id[0], SNDCTL_DSP_SETTRIGGER, &trig )
9448     Записывает в result значение write( handle->id[0], buffer, samples * formatBytes(format) )
9449     Записывает в trig значение PCM_ENABLE_INPUT|PCM_ENABLE_OUTPUT
9450     Вызывает ioctl( handle->id[0], SNDCTL_DSP_SETTRIGGER, &trig )
9451     Записывает в handle->triggered значение true
9453   Иначе
9455     Записывает в result значение write( handle->id[0], buffer, samples * formatBytes(format) )
9457   Если ( result == -1 )
9460     Записывает в handle->xrun[0] значение true
9461     Записывает в errorText_ значение "RtApiOss::callbackEvent: audio write error."
9462     Вызывает error( RtAudioError::WARNING )
9467 Если ( stream_.mode == INPUT || stream_.mode == DUPLEX )
9470   Если ( stream_.doConvertBuffer[1] )
9471     Записывает в buffer значение stream_.deviceBuffer
9472     Записывает в samples значение stream_.bufferSize * stream_.nDeviceChannels[1]
9473     Записывает в format значение stream_.deviceFormat[1]
9475   Иначе
9476     Записывает в buffer значение stream_.userBuffer[1]
9477     Записывает в samples значение stream_.bufferSize * stream_.nUserChannels[1]
9478     Записывает в format значение stream_.userFormat
9482   Записывает в result значение read( handle->id[1], buffer, samples * formatBytes(format) )
9484   Если ( result == -1 )
9487     Записывает в handle->xrun[1] значение true
9488     Записывает в errorText_ значение "RtApiOss::callbackEvent: audio read error."
9489     Вызывает error( RtAudioError::WARNING )
9490     Переходит к метке — goto unlock;
9494   Если ( stream_.doByteSwap[1] )
9495     Вызывает byteSwapBuffer( buffer, samples, format )
9498   Если ( stream_.doConvertBuffer[1] )
9499     Вызывает convertBuffer( stream_.userBuffer[1], stream_.deviceBuffer, stream_.convertInfo[1] )
9502 Операция — unlock: MUTEX_UNLOCK( &stream_.mutex );
9505 Вызывает RtApi::tickStreamTime()
9506 Если ( doStopStream == 1 )
9506   Вызывает this->stopStream()
```

<a id="sym-1177971"></a>

## ossCallbackHandler

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9509 · function

```
void * ossCallbackHandler(void * ptr)
```

AST · строки 9509–9521

```
9511 Объявляет — CallbackInfo *info = (CallbackInfo *) ptr;
9512 Объявляет — RtApiOss *object = (RtApiOss *) info->object;
9513 Объявляет — bool *isRunning = &info->isRunning;
9515 Цикл с условием — while ( *isRunning == true )
9516   Вызывает pthread_testcancel()
9517   Вызывает object->callbackEvent()
9520 Вызывает pthread_exit( NULL )
```

<a id="sym-1177972"></a>

## RtApi::error

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9535 · function

```
void RtApi::error(RtAudioError::Type type)
```

AST · строки 9535–9564

```
9537 Вызывает errorStream_.str("")
9539 Объявляет — RtAudioErrorCallback errorCallback = (RtAudioErrorCallback) stream_.callbackInfo.errorCallback;
9540 Если ( errorCallback )
9543   Если ( firstErrorOccurred_ )
9544     Завершает вызов без значения
9546   Записывает в firstErrorOccurred_ значение true
9547   Объявляет — const std::string errorMessage = errorText_;
9549   Если ( type != RtAudioError::WARNING && stream_.state != STREAM_STOPPED)
9550     Записывает в stream_.callbackInfo.isRunning значение false
9551     Вызывает abortStream()
9554   Вызывает errorCallback( type, errorMessage )
9555   Записывает в firstErrorOccurred_ значение false
9556   Завершает вызов без значения
9559 Если ( type == RtAudioError::WARNING && showWarnings_ == true )
9560   Операция — std::cerr << '\n' << errorText_ << "\n\n"
```

<a id="sym-1177973"></a>

## RtApi::verifyStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9566 · function

```
void RtApi::verifyStream()
```

AST · строки 9566–9572

```
9568 Если ( stream_.state == STREAM_CLOSED )
9569   Записывает в errorText_ значение "RtApi:: a stream is not open!"
9570   Вызывает error( RtAudioError::INVALID_USE )
```

<a id="sym-1177974"></a>

## RtApi::clearStreamInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9574 · function

```
void RtApi::clearStreamInfo()
```

AST · строки 9574–9609

```
9576 Записывает в stream_.mode значение UNINITIALIZED
9577 Записывает в stream_.state значение STREAM_CLOSED
9578 Записывает в stream_.sampleRate значение 0
9579 Записывает в stream_.bufferSize значение 0
9580 Записывает в stream_.nBuffers значение 0
9581 Записывает в stream_.userFormat значение 0
9582 Записывает в stream_.userInterleaved значение true
9583 Записывает в stream_.streamTime значение 0.0
9584 Записывает в stream_.apiHandle значение 0
9585 Записывает в stream_.deviceBuffer значение 0
9586 Записывает в stream_.callbackInfo.callback значение 0
9587 Записывает в stream_.callbackInfo.userData значение 0
9588 Записывает в stream_.callbackInfo.isRunning значение false
9589 Записывает в stream_.callbackInfo.errorCallback значение 0
9590 Цикл — for ( int i=0; i<2; i++ )
9591   Записывает в stream_.device[i] значение 11111
9592   Записывает в stream_.doConvertBuffer[i] значение false
9593   Записывает в stream_.deviceInterleaved[i] значение true
9594   Записывает в stream_.doByteSwap[i] значение false
9595   Записывает в stream_.nUserChannels[i] значение 0
9596   Записывает в stream_.nDeviceChannels[i] значение 0
9597   Записывает в stream_.channelOffset[i] значение 0
9598   Записывает в stream_.deviceFormat[i] значение 0
9599   Записывает в stream_.latency[i] значение 0
9600   Записывает в stream_.userBuffer[i] значение 0
9601   Записывает в stream_.convertInfo[i].channels значение 0
9602   Записывает в stream_.convertInfo[i].inJump значение 0
9603   Записывает в stream_.convertInfo[i].outJump значение 0
9604   Записывает в stream_.convertInfo[i].inFormat значение 0
9605   Записывает в stream_.convertInfo[i].outFormat значение 0
9606   Вызывает stream_.convertInfo[i].inOffset.clear()
9607   Вызывает stream_.convertInfo[i].outOffset.clear()
```

<a id="sym-1177975"></a>

## RtApi::formatBytes

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9611 · function

```
unsigned int RtApi::formatBytes(RtAudioFormat format)
```

AST · строки 9611–9628

```
9613 Если ( format == RTAUDIO_SINT16 )
9614   Возвращает 2
9615 Иначе
9615   Если ( format == RTAUDIO_SINT32 || format == RTAUDIO_FLOAT32 )
9616     Возвращает 4
9617   Иначе
9617     Если ( format == RTAUDIO_FLOAT64 )
9618       Возвращает 8
9619     Иначе
9619       Если ( format == RTAUDIO_SINT24 )
9620         Возвращает 3
9621       Иначе
9621         Если ( format == RTAUDIO_SINT8 )
9622           Возвращает 1
9624 Записывает в errorText_ значение "RtApi::formatBytes: undefined format."
9625 Вызывает error( RtAudioError::WARNING )
9627 Возвращает 0
```

<a id="sym-1177976"></a>

## RtApi::setConvertInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9630 · function

```
void RtApi::setConvertInfo(StreamMode mode,unsigned int firstChannel)
```

AST · строки 9630–9708

```
9632 Если ( mode == INPUT )
9633   Записывает в stream_.convertInfo[mode].inJump значение stream_.nDeviceChannels[1]
9634   Записывает в stream_.convertInfo[mode].outJump значение stream_.nUserChannels[1]
9635   Записывает в stream_.convertInfo[mode].inFormat значение stream_.deviceFormat[1]
9636   Записывает в stream_.convertInfo[mode].outFormat значение stream_.userFormat
9638 Иначе
9639   Записывает в stream_.convertInfo[mode].inJump значение stream_.nUserChannels[0]
9640   Записывает в stream_.convertInfo[mode].outJump значение stream_.nDeviceChannels[0]
9641   Записывает в stream_.convertInfo[mode].inFormat значение stream_.userFormat
9642   Записывает в stream_.convertInfo[mode].outFormat значение stream_.deviceFormat[0]
9645 Если ( stream_.convertInfo[mode].inJump < stream_.convertInfo[mode].outJump )
9646   Записывает в stream_.convertInfo[mode].channels значение stream_.convertInfo[mode].inJump
9647 Иначе
9648   Записывает в stream_.convertInfo[mode].channels значение stream_.convertInfo[mode].outJump
9651 Если ( stream_.deviceInterleaved[mode] != stream_.userInterleaved )
9652   Если ( ( mode == OUTPUT && stream_.deviceInterleaved[mode] ) || ( mode == INPUT && stream_.userInterleaved ) )
9654     Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9655       Вызывает stream_.convertInfo[mode].inOffset.push_back( k * stream_.bufferSize )
9656       Вызывает stream_.convertInfo[mode].outOffset.push_back( k )
9657       Записывает в stream_.convertInfo[mode].inJump значение 1
9660   Иначе
9661     Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9662       Вызывает stream_.convertInfo[mode].inOffset.push_back( k )
9663       Вызывает stream_.convertInfo[mode].outOffset.push_back( k * stream_.bufferSize )
9664       Записывает в stream_.convertInfo[mode].outJump значение 1
9668 Иначе
9669   Если ( stream_.userInterleaved )
9670     Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9671       Вызывает stream_.convertInfo[mode].inOffset.push_back( k )
9672       Вызывает stream_.convertInfo[mode].outOffset.push_back( k )
9675   Иначе
9676     Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9677       Вызывает stream_.convertInfo[mode].inOffset.push_back( k * stream_.bufferSize )
9678       Вызывает stream_.convertInfo[mode].outOffset.push_back( k * stream_.bufferSize )
9679       Записывает в stream_.convertInfo[mode].inJump значение 1
9680       Записывает в stream_.convertInfo[mode].outJump значение 1
9686 Если ( firstChannel > 0 )
9687   Если ( stream_.deviceInterleaved[mode] )
9688     Если ( mode == OUTPUT )
9689       Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9690         Обновляет stream_.convertInfo[mode].outOffset[k] операцией += с firstChannel
9692     Иначе
9693       Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9694         Обновляет stream_.convertInfo[mode].inOffset[k] операцией += с firstChannel
9697   Иначе
9698     Если ( mode == OUTPUT )
9699       Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9700         Обновляет stream_.convertInfo[mode].outOffset[k] операцией += с ( firstChannel * stream_.bufferSize )
9702     Иначе
9703       Цикл — for ( int k=0; k<stream_.convertInfo[mode].channels; k++ )
9704         Обновляет stream_.convertInfo[mode].inOffset[k] операцией += с ( firstChannel * stream_.bufferSize )
```

<a id="sym-1177977"></a>

## RtApi::convertBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 9710 · function

```
void RtApi::convertBuffer(char * outBuffer,char * inBuffer,ConvertInfo & info)
```

AST · строки 9710–10141

```
9717 Если ( outBuffer == stream_.deviceBuffer && stream_.mode == DUPLEX && ( stream_.nDeviceChannels[0] < stream_.nDeviceChannels[1] ) )
9719   Вызывает memset( outBuffer, 0, stream_.bufferSize * info.outJump * formatBytes( info.outFormat ) )
9721 Объявляет — int j;
9722 Если (info.outFormat == RTAUDIO_FLOAT64)
9723   Объявляет — Float64 scale;
9724   Объявляет — Float64 *out = (Float64 *)outBuffer;
9726   Если (info.inFormat == RTAUDIO_SINT8)
9727     Объявляет — signed char *in = (signed char *)inBuffer;
9728     Записывает в scale значение 1.0 / 127.5
9729     Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9730       Цикл — for (j=0; j<info.channels; j++)
9731         Записывает в out[info.outOffset[j]] значение (Float64) in[info.inOffset[j]]
9732         Обновляет out[info.outOffset[j]] операцией += с 0.5
9733         Обновляет out[info.outOffset[j]] операцией *= с scale
9735       Обновляет in операцией += с info.inJump
9736       Обновляет out операцией += с info.outJump
9739   Иначе
9739     Если (info.inFormat == RTAUDIO_SINT16)
9740       Объявляет — Int16 *in = (Int16 *)inBuffer;
9741       Записывает в scale значение 1.0 / 32767.5
9742       Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9743         Цикл — for (j=0; j<info.channels; j++)
9744           Записывает в out[info.outOffset[j]] значение (Float64) in[info.inOffset[j]]
9745           Обновляет out[info.outOffset[j]] операцией += с 0.5
9746           Обновляет out[info.outOffset[j]] операцией *= с scale
9748         Обновляет in операцией += с info.inJump
9749         Обновляет out операцией += с info.outJump
9752     Иначе
9752       Если (info.inFormat == RTAUDIO_SINT24)
9753         Объявляет — Int24 *in = (Int24 *)inBuffer;
9754         Записывает в scale значение 1.0 / 8388607.5
9755         Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9756           Цикл — for (j=0; j<info.channels; j++)
9757             Записывает в out[info.outOffset[j]] значение (Float64) (in[info.inOffset[j]].asInt())
9758             Обновляет out[info.outOffset[j]] операцией += с 0.5
9759             Обновляет out[info.outOffset[j]] операцией *= с scale
9761           Обновляет in операцией += с info.inJump
9762           Обновляет out операцией += с info.outJump
9765       Иначе
9765         Если (info.inFormat == RTAUDIO_SINT32)
9766           Объявляет — Int32 *in = (Int32 *)inBuffer;
9767           Записывает в scale значение 1.0 / 2147483647.5
9768           Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9769             Цикл — for (j=0; j<info.channels; j++)
9770               Записывает в out[info.outOffset[j]] значение (Float64) in[info.inOffset[j]]
9771               Обновляет out[info.outOffset[j]] операцией += с 0.5
9772               Обновляет out[info.outOffset[j]] операцией *= с scale
9774             Обновляет in операцией += с info.inJump
9775             Обновляет out операцией += с info.outJump
9778         Иначе
9778           Если (info.inFormat == RTAUDIO_FLOAT32)
9779             Объявляет — Float32 *in = (Float32 *)inBuffer;
9780             Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9781               Цикл — for (j=0; j<info.channels; j++)
9782                 Записывает в out[info.outOffset[j]] значение (Float64) in[info.inOffset[j]]
9784               Обновляет in операцией += с info.inJump
9785               Обновляет out операцией += с info.outJump
9788           Иначе
9788             Если (info.inFormat == RTAUDIO_FLOAT64)
9790               Объявляет — Float64 *in = (Float64 *)inBuffer;
9791               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9792                 Цикл — for (j=0; j<info.channels; j++)
9793                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
9795                 Обновляет in операцией += с info.inJump
9796                 Обновляет out операцией += с info.outJump
9800 Иначе
9800   Если (info.outFormat == RTAUDIO_FLOAT32)
9801     Объявляет — Float32 scale;
9802     Объявляет — Float32 *out = (Float32 *)outBuffer;
9804     Если (info.inFormat == RTAUDIO_SINT8)
9805       Объявляет — signed char *in = (signed char *)inBuffer;
9806       Записывает в scale значение (Float32) ( 1.0 / 127.5 )
9807       Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9808         Цикл — for (j=0; j<info.channels; j++)
9809           Записывает в out[info.outOffset[j]] значение (Float32) in[info.inOffset[j]]
9810           Обновляет out[info.outOffset[j]] операцией += с 0.5
9811           Обновляет out[info.outOffset[j]] операцией *= с scale
9813         Обновляет in операцией += с info.inJump
9814         Обновляет out операцией += с info.outJump
9817     Иначе
9817       Если (info.inFormat == RTAUDIO_SINT16)
9818         Объявляет — Int16 *in = (Int16 *)inBuffer;
9819         Записывает в scale значение (Float32) ( 1.0 / 32767.5 )
9820         Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9821           Цикл — for (j=0; j<info.channels; j++)
9822             Записывает в out[info.outOffset[j]] значение (Float32) in[info.inOffset[j]]
9823             Обновляет out[info.outOffset[j]] операцией += с 0.5
9824             Обновляет out[info.outOffset[j]] операцией *= с scale
9826           Обновляет in операцией += с info.inJump
9827           Обновляет out операцией += с info.outJump
9830       Иначе
9830         Если (info.inFormat == RTAUDIO_SINT24)
9831           Объявляет — Int24 *in = (Int24 *)inBuffer;
9832           Записывает в scale значение (Float32) ( 1.0 / 8388607.5 )
9833           Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9834             Цикл — for (j=0; j<info.channels; j++)
9835               Записывает в out[info.outOffset[j]] значение (Float32) (in[info.inOffset[j]].asInt())
9836               Обновляет out[info.outOffset[j]] операцией += с 0.5
9837               Обновляет out[info.outOffset[j]] операцией *= с scale
9839             Обновляет in операцией += с info.inJump
9840             Обновляет out операцией += с info.outJump
9843         Иначе
9843           Если (info.inFormat == RTAUDIO_SINT32)
9844             Объявляет — Int32 *in = (Int32 *)inBuffer;
9845             Записывает в scale значение (Float32) ( 1.0 / 2147483647.5 )
9846             Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9847               Цикл — for (j=0; j<info.channels; j++)
9848                 Записывает в out[info.outOffset[j]] значение (Float32) in[info.inOffset[j]]
9849                 Обновляет out[info.outOffset[j]] операцией += с 0.5
9850                 Обновляет out[info.outOffset[j]] операцией *= с scale
9852               Обновляет in операцией += с info.inJump
9853               Обновляет out операцией += с info.outJump
9856           Иначе
9856             Если (info.inFormat == RTAUDIO_FLOAT32)
9858               Объявляет — Float32 *in = (Float32 *)inBuffer;
9859               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9860                 Цикл — for (j=0; j<info.channels; j++)
9861                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
9863                 Обновляет in операцией += с info.inJump
9864                 Обновляет out операцией += с info.outJump
9867             Иначе
9867               Если (info.inFormat == RTAUDIO_FLOAT64)
9868                 Объявляет — Float64 *in = (Float64 *)inBuffer;
9869                 Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9870                   Цикл — for (j=0; j<info.channels; j++)
9871                     Записывает в out[info.outOffset[j]] значение (Float32) in[info.inOffset[j]]
9873                   Обновляет in операцией += с info.inJump
9874                   Обновляет out операцией += с info.outJump
9878   Иначе
9878     Если (info.outFormat == RTAUDIO_SINT32)
9879       Объявляет — Int32 *out = (Int32 *)outBuffer;
9880       Если (info.inFormat == RTAUDIO_SINT8)
9881         Объявляет — signed char *in = (signed char *)inBuffer;
9882         Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9883           Цикл — for (j=0; j<info.channels; j++)
9884             Записывает в out[info.outOffset[j]] значение (Int32) in[info.inOffset[j]]
9885             Обновляет out[info.outOffset[j]] операцией <<= с 24
9887           Обновляет in операцией += с info.inJump
9888           Обновляет out операцией += с info.outJump
9891       Иначе
9891         Если (info.inFormat == RTAUDIO_SINT16)
9892           Объявляет — Int16 *in = (Int16 *)inBuffer;
9893           Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9894             Цикл — for (j=0; j<info.channels; j++)
9895               Записывает в out[info.outOffset[j]] значение (Int32) in[info.inOffset[j]]
9896               Обновляет out[info.outOffset[j]] операцией <<= с 16
9898             Обновляет in операцией += с info.inJump
9899             Обновляет out операцией += с info.outJump
9902         Иначе
9902           Если (info.inFormat == RTAUDIO_SINT24)
9903             Объявляет — Int24 *in = (Int24 *)inBuffer;
9904             Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9905               Цикл — for (j=0; j<info.channels; j++)
9906                 Записывает в out[info.outOffset[j]] значение (Int32) in[info.inOffset[j]].asInt()
9907                 Обновляет out[info.outOffset[j]] операцией <<= с 8
9909               Обновляет in операцией += с info.inJump
9910               Обновляет out операцией += с info.outJump
9913           Иначе
9913             Если (info.inFormat == RTAUDIO_SINT32)
9915               Объявляет — Int32 *in = (Int32 *)inBuffer;
9916               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9917                 Цикл — for (j=0; j<info.channels; j++)
9918                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
9920                 Обновляет in операцией += с info.inJump
9921                 Обновляет out операцией += с info.outJump
9924             Иначе
9924               Если (info.inFormat == RTAUDIO_FLOAT32)
9925                 Объявляет — Float32 *in = (Float32 *)inBuffer;
9926                 Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9927                   Цикл — for (j=0; j<info.channels; j++)
9928                     Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] * 2147483647.5 - 0.5)
9930                   Обновляет in операцией += с info.inJump
9931                   Обновляет out операцией += с info.outJump
9934               Иначе
9934                 Если (info.inFormat == RTAUDIO_FLOAT64)
9935                   Объявляет — Float64 *in = (Float64 *)inBuffer;
9936                   Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9937                     Цикл — for (j=0; j<info.channels; j++)
9938                       Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] * 2147483647.5 - 0.5)
9940                     Обновляет in операцией += с info.inJump
9941                     Обновляет out операцией += с info.outJump
9945     Иначе
9945       Если (info.outFormat == RTAUDIO_SINT24)
9946         Объявляет — Int24 *out = (Int24 *)outBuffer;
9947         Если (info.inFormat == RTAUDIO_SINT8)
9948           Объявляет — signed char *in = (signed char *)inBuffer;
9949           Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9950             Цикл — for (j=0; j<info.channels; j++)
9951               Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] << 16)
9954             Обновляет in операцией += с info.inJump
9955             Обновляет out операцией += с info.outJump
9958         Иначе
9958           Если (info.inFormat == RTAUDIO_SINT16)
9959             Объявляет — Int16 *in = (Int16 *)inBuffer;
9960             Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9961               Цикл — for (j=0; j<info.channels; j++)
9962                 Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] << 8)
9965               Обновляет in операцией += с info.inJump
9966               Обновляет out операцией += с info.outJump
9969           Иначе
9969             Если (info.inFormat == RTAUDIO_SINT24)
9971               Объявляет — Int24 *in = (Int24 *)inBuffer;
9972               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9973                 Цикл — for (j=0; j<info.channels; j++)
9974                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
9976                 Обновляет in операцией += с info.inJump
9977                 Обновляет out операцией += с info.outJump
9980             Иначе
9980               Если (info.inFormat == RTAUDIO_SINT32)
9981                 Объявляет — Int32 *in = (Int32 *)inBuffer;
9982                 Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9983                   Цикл — for (j=0; j<info.channels; j++)
9984                     Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] >> 8)
9987                   Обновляет in операцией += с info.inJump
9988                   Обновляет out операцией += с info.outJump
9991               Иначе
9991                 Если (info.inFormat == RTAUDIO_FLOAT32)
9992                   Объявляет — Float32 *in = (Float32 *)inBuffer;
9993                   Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
9994                     Цикл — for (j=0; j<info.channels; j++)
9995                       Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] * 8388607.5 - 0.5)
9997                     Обновляет in операцией += с info.inJump
9998                     Обновляет out операцией += с info.outJump
10001                 Иначе
10001                   Если (info.inFormat == RTAUDIO_FLOAT64)
10002                     Объявляет — Float64 *in = (Float64 *)inBuffer;
10003                     Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10004                       Цикл — for (j=0; j<info.channels; j++)
10005                         Записывает в out[info.outOffset[j]] значение (Int32) (in[info.inOffset[j]] * 8388607.5 - 0.5)
10007                       Обновляет in операцией += с info.inJump
10008                       Обновляет out операцией += с info.outJump
10012       Иначе
10012         Если (info.outFormat == RTAUDIO_SINT16)
10013           Объявляет — Int16 *out = (Int16 *)outBuffer;
10014           Если (info.inFormat == RTAUDIO_SINT8)
10015             Объявляет — signed char *in = (signed char *)inBuffer;
10016             Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10017               Цикл — for (j=0; j<info.channels; j++)
10018                 Записывает в out[info.outOffset[j]] значение (Int16) in[info.inOffset[j]]
10019                 Обновляет out[info.outOffset[j]] операцией <<= с 8
10021               Обновляет in операцией += с info.inJump
10022               Обновляет out операцией += с info.outJump
10025           Иначе
10025             Если (info.inFormat == RTAUDIO_SINT16)
10027               Объявляет — Int16 *in = (Int16 *)inBuffer;
10028               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10029                 Цикл — for (j=0; j<info.channels; j++)
10030                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
10032                 Обновляет in операцией += с info.inJump
10033                 Обновляет out операцией += с info.outJump
10036             Иначе
10036               Если (info.inFormat == RTAUDIO_SINT24)
10037                 Объявляет — Int24 *in = (Int24 *)inBuffer;
10038                 Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10039                   Цикл — for (j=0; j<info.channels; j++)
10040                     Записывает в out[info.outOffset[j]] значение (Int16) (in[info.inOffset[j]].asInt() >> 8)
10042                   Обновляет in операцией += с info.inJump
10043                   Обновляет out операцией += с info.outJump
10046               Иначе
10046                 Если (info.inFormat == RTAUDIO_SINT32)
10047                   Объявляет — Int32 *in = (Int32 *)inBuffer;
10048                   Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10049                     Цикл — for (j=0; j<info.channels; j++)
10050                       Записывает в out[info.outOffset[j]] значение (Int16) ((in[info.inOffset[j]] >> 16) & 0x0000ffff)
10052                     Обновляет in операцией += с info.inJump
10053                     Обновляет out операцией += с info.outJump
10056                 Иначе
10056                   Если (info.inFormat == RTAUDIO_FLOAT32)
10057                     Объявляет — Float32 *in = (Float32 *)inBuffer;
10058                     Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10059                       Цикл — for (j=0; j<info.channels; j++)
10060                         Записывает в out[info.outOffset[j]] значение (Int16) (in[info.inOffset[j]] * 32767.5 - 0.5)
10062                       Обновляет in операцией += с info.inJump
10063                       Обновляет out операцией += с info.outJump
10066                   Иначе
10066                     Если (info.inFormat == RTAUDIO_FLOAT64)
10067                       Объявляет — Float64 *in = (Float64 *)inBuffer;
10068                       Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10069                         Цикл — for (j=0; j<info.channels; j++)
10070                           Записывает в out[info.outOffset[j]] значение (Int16) (in[info.inOffset[j]] * 32767.5 - 0.5)
10072                         Обновляет in операцией += с info.inJump
10073                         Обновляет out операцией += с info.outJump
10077         Иначе
10077           Если (info.outFormat == RTAUDIO_SINT8)
10078             Объявляет — signed char *out = (signed char *)outBuffer;
10079             Если (info.inFormat == RTAUDIO_SINT8)
10081               Объявляет — signed char *in = (signed char *)inBuffer;
10082               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10083                 Цикл — for (j=0; j<info.channels; j++)
10084                   Записывает в out[info.outOffset[j]] значение in[info.inOffset[j]]
10086                 Обновляет in операцией += с info.inJump
10087                 Обновляет out операцией += с info.outJump
10090             Если (info.inFormat == RTAUDIO_SINT16)
10091               Объявляет — Int16 *in = (Int16 *)inBuffer;
10092               Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10093                 Цикл — for (j=0; j<info.channels; j++)
10094                   Записывает в out[info.outOffset[j]] значение (signed char) ((in[info.inOffset[j]] >> 8) & 0x00ff)
10096                 Обновляет in операцией += с info.inJump
10097                 Обновляет out операцией += с info.outJump
10100             Иначе
10100               Если (info.inFormat == RTAUDIO_SINT24)
10101                 Объявляет — Int24 *in = (Int24 *)inBuffer;
10102                 Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10103                   Цикл — for (j=0; j<info.channels; j++)
10104                     Записывает в out[info.outOffset[j]] значение (signed char) (in[info.inOffset[j]].asInt() >> 16)
10106                   Обновляет in операцией += с info.inJump
10107                   Обновляет out операцией += с info.outJump
10110               Иначе
10110                 Если (info.inFormat == RTAUDIO_SINT32)
10111                   Объявляет — Int32 *in = (Int32 *)inBuffer;
10112                   Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10113                     Цикл — for (j=0; j<info.channels; j++)
10114                       Записывает в out[info.outOffset[j]] значение (signed char) ((in[info.inOffset[j]] >> 24) & 0x000000ff)
10116                     Обновляет in операцией += с info.inJump
10117                     Обновляет out операцией += с info.outJump
10120                 Иначе
10120                   Если (info.inFormat == RTAUDIO_FLOAT32)
10121                     Объявляет — Float32 *in = (Float32 *)inBuffer;
10122                     Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10123                       Цикл — for (j=0; j<info.channels; j++)
10124                         Записывает в out[info.outOffset[j]] значение (signed char) (in[info.inOffset[j]] * 127.5 - 0.5)
10126                       Обновляет in операцией += с info.inJump
10127                       Обновляет out операцией += с info.outJump
10130                   Иначе
10130                     Если (info.inFormat == RTAUDIO_FLOAT64)
10131                       Объявляет — Float64 *in = (Float64 *)inBuffer;
10132                       Цикл — for (unsigned int i=0; i<stream_.bufferSize; i++)
10133                         Цикл — for (j=0; j<info.channels; j++)
10134                           Записывает в out[info.outOffset[j]] значение (signed char) (in[info.inOffset[j]] * 127.5 - 0.5)
10136                         Обновляет in операцией += с info.inJump
10137                         Обновляет out операцией += с info.outJump
```

<a id="sym-1177978"></a>

## RtApi::byteSwapBuffer

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.cpp, строка 10147 · function

```
void RtApi::byteSwapBuffer(char * buffer,unsigned int samples,RtAudioFormat format)
```

AST · строки 10147–10222

```
10149 Объявляет — char val;
10150 Объявляет — char *ptr;
10152 Записывает в ptr значение buffer
10153 Если ( format == RTAUDIO_SINT16 )
10154   Цикл — for ( unsigned int i=0; i<samples; i++ )
10156     Записывает в val значение *(ptr)
10157     Записывает в *(ptr) значение *(ptr+1)
10158     Записывает в *(ptr+1) значение val
10161     Обновляет ptr операцией += с 2
10164 Иначе
10164   Если ( format == RTAUDIO_SINT32 || format == RTAUDIO_FLOAT32 )
10166     Цикл — for ( unsigned int i=0; i<samples; i++ )
10168       Записывает в val значение *(ptr)
10169       Записывает в *(ptr) значение *(ptr+3)
10170       Записывает в *(ptr+3) значение val
10173       Обновляет ptr операцией += с 1
10174       Записывает в val значение *(ptr)
10175       Записывает в *(ptr) значение *(ptr+1)
10176       Записывает в *(ptr+1) значение val
10179       Обновляет ptr операцией += с 3
10182   Иначе
10182     Если ( format == RTAUDIO_SINT24 )
10183       Цикл — for ( unsigned int i=0; i<samples; i++ )
10185         Записывает в val значение *(ptr)
10186         Записывает в *(ptr) значение *(ptr+2)
10187         Записывает в *(ptr+2) значение val
10190         Обновляет ptr операцией += с 2
10193     Иначе
10193       Если ( format == RTAUDIO_FLOAT64 )
10194         Цикл — for ( unsigned int i=0; i<samples; i++ )
10196           Записывает в val значение *(ptr)
10197           Записывает в *(ptr) значение *(ptr+7)
10198           Записывает в *(ptr+7) значение val
10201           Обновляет ptr операцией += с 1
10202           Записывает в val значение *(ptr)
10203           Записывает в *(ptr) значение *(ptr+5)
10204           Записывает в *(ptr+5) значение val
10207           Обновляет ptr операцией += с 1
10208           Записывает в val значение *(ptr)
10209           Записывает в *(ptr) значение *(ptr+3)
10210           Записывает в *(ptr+3) значение val
10213           Обновляет ptr операцией += с 1
10214           Записывает в val значение *(ptr)
10215           Записывает в *(ptr) значение *(ptr+1)
10216           Записывает в *(ptr+1) значение val
10219           Обновляет ptr операцией += с 5
```

<a id="sym-1177979"></a>

## RtAudioError::RtAudioError

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 271 · function

```
RtAudioError::RtAudioError(const std::string & message,Type type=RtAudioError::UNSPECIFIED)
```

AST · строки 271–273

```
273 Инициализирует — : std::runtime_error(message), type_(type)
273 Пустое тело функции.
```

<a id="sym-1177980"></a>

## RtAudioError::printMessage

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 276 · function

```
void RtAudioError::printMessage(void) const
```

AST · строки 276–277

```
277 Операция — std::cerr << '\n' << what() << "\n\n"
```

<a id="sym-1177981"></a>

## RtAudioError::getType

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 280 · function

```
const Type & RtAudioError::getType(void) const
```

Границы Ctags · строки 280–280

```
280 Возвращает type_
```

<a id="sym-1177982"></a>

## RtAudioError::getMessage

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 283 · function

```
const std::string RtAudioError::getMessage(void) const
```

AST · строки 283–284

```
284 Возвращает std::string(what())
```

<a id="sym-1177983"></a>

## RtAudio::DeviceInfo::DeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 345 · function

```
RtAudio::DeviceInfo::DeviceInfo()
```

AST · строки 345–347

```
346 Инициализирует — :probed(false), outputChannels(0), inputChannels(0), duplexChannels(0), isDefaultOutput(false), isDefaultInput(false), preferredSampleRate(0), nativeFormats(0)
347 Пустое тело функции.
```

<a id="sym-1177984"></a>

## RtAudio::StreamParameters::StreamParameters

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 357 · function

```
RtAudio::StreamParameters::StreamParameters()
```

AST · строки 357–358

```
358 Инициализирует — : deviceId(0), nChannels(0), firstChannel(0)
358 Пустое тело функции.
```

<a id="sym-1177985"></a>

## RtAudio::StreamOptions::StreamOptions

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 425 · function

```
RtAudio::StreamOptions::StreamOptions()
```

AST · строки 425–426

```
426 Инициализирует — : flags(0), numberOfBuffers(0), priority(0)
426 Пустое тело функции.
```

<a id="sym-1177986"></a>

## RtAudio::getVersion

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 430 · prototype

```
std::string RtAudio::getVersion(void)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177819)

Комментарий исходника

```
! A static function to determine the current RtAudio version.
```

<a id="sym-1177987"></a>

## RtAudio::getCompiledApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 438 · prototype

```
void RtAudio::getCompiledApi(std::vector<RtAudio::Api> & apis)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177820)

Комментарий исходника

```
!
The values returned in the std::vector can be compared against
the enumerated list values.  Note that there can be more than one
API compiled for certain operating systems.
```

<a id="sym-1177988"></a>

## RtAudio::RtAudio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 449 · prototype

```
RtAudio::RtAudio(RtAudio::Api api=UNSPECIFIED)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177822)

Комментарий исходника

```
!
The constructor performs minor initialization tasks.  An exception
can be thrown if no API support is compiled.

If no API argument is specified and multiple API support has been
compiled, the default order of use is JACK, ALSA, OSS (Linux
systems) and ASIO, DS (Windows systems).
```

<a id="sym-1177989"></a>

## RtAudio::~RtAudio

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 456 · prototype

```
RtAudio::~RtAudio()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177823)

Комментарий исходника

```
!
If a stream is running or open, it will be stopped and closed
automatically.
```

<a id="sym-1177990"></a>

## RtAudio::getCurrentApi

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 459 · prototype

```
RtAudio::Api RtAudio::getCurrentApi(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178046)

Комментарий исходника

```
! Returns the audio API specifier for the current instance of RtAudio.
```

<a id="sym-1177991"></a>

## RtAudio::getDeviceCount

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 467 · prototype

```
unsigned int RtAudio::getDeviceCount(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178047)

Комментарий исходника

```
!
This function performs a system query of available devices each time it
is called, thus supporting devices connected \e after instantiation. If
a system error occurs during processing, a warning will be issued.
```

<a id="sym-1177992"></a>

## RtAudio::getDeviceInfo

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 480 · prototype

```
RtAudio::DeviceInfo RtAudio::getDeviceInfo(unsigned int device)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178048)

Комментарий исходника

```
!

Any device integer between 0 and getDeviceCount() - 1 is valid.
If an invalid argument is provided, an RtAudioError (type = INVALID_USE)
will be thrown.  If a device is busy or otherwise unavailable, the
structure member "probed" will have a value of "false" and all
other members are undefined.  If the specified device is the
current default input or output device, the corresponding
"isDefault" member will have a value of "true".
```

<a id="sym-1177993"></a>

## RtAudio::getDefaultOutputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 490 · prototype

```
unsigned int RtAudio::getDefaultOutputDevice(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178050)

Комментарий исходника

```
!
If the underlying audio API does not provide a "default
device", or if no devices are available, the return value will be
0.  Note that this is a valid device identifier and it is the
client's responsibility to verify that a device is available
before attempting to open a stream.
```

<a id="sym-1177994"></a>

## RtAudio::getDefaultInputDevice

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 500 · prototype

```
unsigned int RtAudio::getDefaultInputDevice(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178049)

Комментарий исходника

```
!
If the underlying audio API does not provide a "default
device", or if no devices are available, the return value will be
0.  Note that this is a valid device identifier and it is the
client's responsibility to verify that a device is available
before attempting to open a stream.
```

<a id="sym-1177995"></a>

## RtAudio::openStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 542 · prototype

```
void RtAudio::openStream(RtAudio::StreamParameters * outputParameters,RtAudio::StreamParameters * inputParameters,RtAudioFormat format,unsigned int sampleRate,unsigned int * bufferFrames,RtAudioCallback callback,void * userData=NULL,RtAudio::StreamOptions * options=NULL,RtAudioErrorCallback errorCallback=NULL)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177824)

Комментарий исходника

```
!
An RtAudioError (type = SYSTEM_ERROR) is thrown if a stream cannot be
opened with the specified parameters or an error occurs during
processing.  An RtAudioError (type = INVALID_USE) is thrown if any
invalid device ID or channel number parameters are specified.

\param outputParameters Specifies output stream parameters to use
when opening a stream, including a device ID, number of channels,
and starting channel number.  For input-only streams, this
argument should be NULL.  The device ID is an index value between
0 and getDeviceCount() - 1.
\param inputParameters Specifies input stream parameters to use
when opening a stream, including a device ID, number of channels,
and starting channel number.  For output-only streams, this
argument should be NULL.  The device ID is an index value between
0 and getDeviceCount() - 1.
\param format An RtAudioFormat specifying the desired sample data format.
\param sampleRate The desired sample rate (sample frames per second).
\param *bufferFrames A pointer to a value indicating the desired
internal buffer size in sample frames.  The actual value
used by the device is returned via the same pointer.  A
value of zero can be specified, in which case the lowest
allowable value is determined.
\param callback A client-defined function that will be invoked
when input data is available and/or output data is needed.
\param userData An optional pointer to data that can be accessed
from within the callback function.
\param options An optional pointer to a structure containing various
global stream options, including a list of OR'ed RtAudioStreamFlags
and a suggested number of stream buffers that can be used to 
control stream latency.  More buffers typically result in more
robust performance, though at a cost of greater latency.  If a
value of zero is specified, a system-specific median value is
chosen.  If the RTAUDIO_MINIMIZE_LATENCY flag bit is set, the
lowest allowable value is used.  The actual value used is
returned via the structure argument.  The parameter is API dependent.
\param errorCallback A client-defined function that will be invoked
when an error has occured.
```

<a id="sym-1177996"></a>

## RtAudio::closeStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 553 · prototype

```
void RtAudio::closeStream(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178051)

Комментарий исходника

```
!
If a stream is not open, this function issues a warning and
returns (no exception is thrown).
```

<a id="sym-1177997"></a>

## RtAudio::startStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 562 · prototype

```
void RtAudio::startStream(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178052)

Комментарий исходника

```
!
An RtAudioError (type = SYSTEM_ERROR) is thrown if an error occurs
during processing.  An RtAudioError (type = INVALID_USE) is thrown if a
stream is not open.  A warning is issued if the stream is already
running.
```

<a id="sym-1177998"></a>

## RtAudio::stopStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 571 · prototype

```
void RtAudio::stopStream(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178053)

Комментарий исходника

```
!
An RtAudioError (type = SYSTEM_ERROR) is thrown if an error occurs
during processing.  An RtAudioError (type = INVALID_USE) is thrown if a
stream is not open.  A warning is issued if the stream is already
stopped.
```

<a id="sym-1177999"></a>

## RtAudio::abortStream

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 580 · prototype

```
void RtAudio::abortStream(void)
```

[Разбор связанной реализации](symbols-1179.md#sym-1178054)

Комментарий исходника

```
!
An RtAudioError (type = SYSTEM_ERROR) is thrown if an error occurs
during processing.  An RtAudioError (type = INVALID_USE) is thrown if a
stream is not open.  A warning is issued if the stream is already
stopped.
```

<a id="sym-1178000"></a>

## RtAudio::isStreamOpen

Source/Runtime/AudioCaptureImplementations/AudioCaptureRtAudio/Private/RtAudio.h, строка 583 · prototype

```
bool RtAudio::isStreamOpen(void) const
```

[Разбор связанной реализации](symbols-1179.md#sym-1178055)

Комментарий исходника

```
! Returns true if a stream is open and false if not.
```

