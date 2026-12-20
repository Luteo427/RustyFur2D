# Записи 1238001–1239000

[По модулям](README.md) · [Предыдущий том](symbols-1238.md) · [Следующий том](symbols-1240.md)

<a id="sym-1238001"></a>

## UE::Online::NestedVariant::TRecursionScope::Enter

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 315 · function

```
void UE::Online::NestedVariant::TRecursionScope::Enter()
```

AST · строки 315–331

```
318 Если (Visited.Num() >= MaxDepth)
320   Завершает вызов без значения
324 Если (ContainsID(Visited, ID))
326   Завершает вызов без значения
330 Записывает в bSuccess значение Visited.Add(ID).IsValidId()
```

<a id="sym-1238002"></a>

## UE::Online::NestedVariant::Compare

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 336 · function

```
bool UE::Online::NestedVariant::Compare(const T & Lhs,const T & Rhs,FDualVisit &)
```

Результат определяет оператор == для левого операнда Lhs и правого операнда Rhs.

AST · строки 336–339

```
338 Возвращает Lhs == Rhs
```

<a id="sym-1238003"></a>

## UE::Online::NestedVariant::CompareVariants

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 343 · prototype

```
bool UE::Online::NestedVariant::CompareVariants(const FNestedVariantValue<KeyType,ValueTypes...> & Lhs,const FNestedVariantValue<KeyType,ValueTypes...> & Rhs,FDualVisit & VisitedSet)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238008)

Комментарий исходника

```
Forward declaration for use in various Compare functions.
```

<a id="sym-1238004"></a>

## UE::Online::NestedVariant::Compare

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 347 · function

```
bool UE::Online::NestedVariant::Compare(const TNestedVariantArray<KeyType,ValueTypes...> & Lhs,const TNestedVariantArray<KeyType,ValueTypes...> & Rhs,FDualVisit & Visited)
```

AST · строки 347–382

```
349 Операция — using ThisType = TVariantArray<ValueTypes..., TNestedVariantArrayRef<KeyType, ValueTypes...>, TNestedVariantMapRef<KeyType, ValueTypes...>>;
350 Объявляет — const ThisType& LeftTyped = static_cast<const ThisType&>(Lhs);
351 Объявляет — const ThisType& RightTyped = static_cast<const ThisType&>(Rhs);
354 Если (&Lhs == &Rhs)
356   Возвращает true
360 Если (LeftTyped.Num() != RightTyped.Num())
362   Возвращает false
366 Объявляет — const TRecursionScope<FDualType, MaxDepth> Scope(Visited, &Lhs, &Rhs);
367 Если (!Scope)
369   Возвращает false
372 Цикл — for (int32 Index = 0; Index < LeftTyped.Num(); ++Index)
375   Если (!CompareVariants<MaxDepth, KeyType, ValueTypes...>(LeftTyped[Index], RightTyped[Index], Visited))
377     Возвращает false
381 Возвращает true
```

<a id="sym-1238005"></a>

## UE::Online::NestedVariant::Compare

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 386 · function

```
bool UE::Online::NestedVariant::Compare(const TNestedVariantArrayRef<KeyType,ValueTypes...> & Lhs,const TNestedVariantArrayRef<KeyType,ValueTypes...> & Rhs,FDualVisit & Visited)
```

AST · строки 386–389

```
388 Возвращает Compare<MaxDepth, KeyType, ValueTypes...>(*Lhs, *Rhs, Visited)
```

<a id="sym-1238006"></a>

## UE::Online::NestedVariant::Compare

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 393 · function

```
bool UE::Online::NestedVariant::Compare(const TNestedVariantMap<KeyType,ValueTypes...> & Lhs,const TNestedVariantMap<KeyType,ValueTypes...> & Rhs,FDualVisit & Visited)
```

AST · строки 393–439

```
395 Операция — using ThisType = TVariantMap<KeyType, ValueTypes..., TNestedVariantArrayRef<KeyType, ValueTypes...>, TNestedVariantMapRef<KeyType, ValueTypes...>>;
396 Операция — using MapType = typename ThisType::MapType;
397 Операция — using VariantType = typename ThisType::VariantType;
399 Объявляет — const MapType& LeftTyped = static_cast<const MapType&>(Lhs);
400 Объявляет — const MapType& RightTyped = static_cast<const MapType&>(Rhs);
403 Если (&Lhs == &Rhs)
405   Возвращает true
409 Если (LeftTyped.Num() != RightTyped.Num())
411   Возвращает false
415 Объявляет — const TRecursionScope<FDualType, MaxDepth> Scope(Visited, &Lhs, &Rhs);
416 Если (!Scope)
418   Возвращает false
422 Перебор — for (const TPair<KeyType, VariantType>& Pair : LeftTyped)
425   Объявляет — const VariantType* RightVal = RightTyped.Find(Pair.Key);
426   Если (!RightVal)
428     Возвращает false
432   Если (!CompareVariants<MaxDepth, KeyType, ValueTypes...>(Pair.Value, *RightVal, Visited))
434     Возвращает false
438 Возвращает true
```

<a id="sym-1238007"></a>

## UE::Online::NestedVariant::Compare

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 443 · function

```
bool UE::Online::NestedVariant::Compare(const TNestedVariantMapRef<KeyType,ValueTypes...> & Lhs,const TNestedVariantMapRef<KeyType,ValueTypes...> & Rhs,FDualVisit & Visited)
```

AST · строки 443–446

```
445 Возвращает Compare<MaxDepth, KeyType, ValueTypes...>(*Lhs, *Rhs, Visited)
```

<a id="sym-1238008"></a>

## UE::Online::NestedVariant::CompareVariants

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 449 · function

```
bool UE::Online::NestedVariant::CompareVariants(const FNestedVariantValue<KeyType,ValueTypes...> & Lhs,const FNestedVariantValue<KeyType,ValueTypes...> & Rhs,FDualVisit & VisitedSet)
```

AST · строки 449–464

```
451 Возвращает ::Visit([&VisitedSet](auto const& LVisited, auto const& RVisited) { using LeftDecayed = std::decay_t<decltype(LVisited)>; using RightDecayed = std::decay_t<decltype(RVisited)>; if constexpr (!std::is_same_v<LeftDecayed, RightDecayed>) { return false; } else { return Compare<MaxDepth, KeyType, ValueTypes...>(LVisited, RVisited, VisitedSet); } }, Lhs, Rhs)
```

<a id="sym-1238009"></a>

## UE::Online::NestedVariant::CompareVariants::__anon7a9b99250102

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 452 · function

```
UE::Online::NestedVariant::CompareVariants::__anon7a9b99250102(auto const& LVisited, auto const& RVisited)
```

Лямбда AST · строки 452–463

```
451 Захват лямбды — [&VisitedSet]
453 Операция — using LeftDecayed = std::decay_t<decltype(LVisited)>;
454 Операция — using RightDecayed = std::decay_t<decltype(RVisited)>;
455 Если (!std::is_same_v<LeftDecayed, RightDecayed>)
457   Возвращает false
459 Иначе
461   Возвращает Compare<MaxDepth, KeyType, ValueTypes...>(LVisited, RVisited, VisitedSet)
```

<a id="sym-1238010"></a>

## UE::Online::NestedVariant::AppendIndent

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 467 · function

```
void UE::Online::NestedVariant::AppendIndent(FString & OutString,int32 TabDepth)
```

AST · строки 467–473

```
469 Цикл — for (int32 i = 0; i < TabDepth; ++i)
471   Вызывает OutString.AppendChar(TEXT('\t'))
```

<a id="sym-1238011"></a>

## UE::Online::NestedVariant::AppendArray

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 477 · prototype

```
void UE::Online::NestedVariant::AppendArray(const TNestedVariantArray<KeyType,ValueTypes...> & Array,FString & OutString,FSingleVisit & Visited)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238018)

Комментарий исходника

```
Forward declarations used in AppendVariant.
```

<a id="sym-1238012"></a>

## UE::Online::NestedVariant::AppendMap

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 480 · prototype

```
void UE::Online::NestedVariant::AppendMap(const TNestedVariantMap<KeyType,ValueTypes...> & Map,FString & OutString,FSingleVisit & Visited)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238019)

<a id="sym-1238013"></a>

## UE::Online::NestedVariant::AppendValue

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 483 · function

```
void UE::Online::NestedVariant::AppendValue(FString & OutString,const T & V)
```

AST · строки 483–486

```
485 Обновляет OutString операцией += с ::LexToString(V)
```

<a id="sym-1238014"></a>

## UE::Online::NestedVariant::AppendValue

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 488 · function

```
void UE::Online::NestedVariant::AppendValue(FString & OutString,const FString & S)
```

AST · строки 488–491

```
490 Обновляет OutString операцией += с S
```

<a id="sym-1238015"></a>

## UE::Online::NestedVariant::AppendValue

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 493 · function

```
void UE::Online::NestedVariant::AppendValue(FString & OutString,double Double,int32 Precision)
```

AST · строки 493–496

```
495 Обновляет OutString операцией += с FString::Printf(TEXT("%.*f"), Precision, Double)
```

<a id="sym-1238016"></a>

## UE::Online::NestedVariant::AppendVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 499 · function

```
void UE::Online::NestedVariant::AppendVariant(const FNestedVariantValue<KeyType,ValueTypes...> & Variant,FString & OutString,FSingleVisit & VisitedSet)
```

AST · строки 499–547

```
501 Вызывает ::Visit([&VisitedSet, &OutString](auto const& Visited) { using DecayedType = std::decay_t<decltype(Visited)>; if constexpr (std::is_same_v<DecayedType, TNestedVariantArrayRef<KeyType, ValueTypes...>>) { // If we printed a map with a Key: in the log. if constexpr (bAfterKey) { OutString.AppendChar(TEXT('\n')); } AppendArray<MaxDepth, TabOffset, KeyType, ValueTypes...>(*Visited, OutString, VisitedSet); } else if constexpr (std::is_same_v<DecayedType, TNestedVariantMapRef<KeyType, ValueTypes...>>) { // If we printed a map with a Key: in the log. if constexpr (bAfterKey) { OutString.AppendChar(TEXT('\n')); } AppendMap<MaxDepth, TabOffset, KeyType, ValueTypes...>(*Visited, OutString, VisitedSet); } else if constexpr (std::is_floating_point_v<DecayedType>) { // If we're not after a key then we're on our own line and need indentation. if constexpr (!bAfterKey) { AppendIndent(OutString, TabOffset + VisitedSet.Num()); } AppendValue(OutString, static_cast<double>(Visited), 2); OutString.AppendChar(TEXT('\n')); } else { // If we're not after a key then we're on our own line and need indentation. if constexpr (!bAfterKey) { AppendIndent(OutString, TabOffset + VisitedSet.Num()); } AppendValue(OutString, Visited); OutString.AppendChar(TEXT('\n')); } }, Variant)
```

<a id="sym-1238017"></a>

## UE::Online::NestedVariant::AppendVariant::__anon7a9b99250202

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 502 · function

```
UE::Online::NestedVariant::AppendVariant::__anon7a9b99250202(auto const& Visited)
```

Лямбда AST · строки 502–546

```
501 Захват лямбды — [&VisitedSet, &OutString]
503 Операция — using DecayedType = std::decay_t<decltype(Visited)>;
504 Если (std::is_same_v<DecayedType, TNestedVariantArrayRef<KeyType, ValueTypes...>>)
507   Если (bAfterKey)
509     Вызывает OutString.AppendChar(TEXT('\n'))
512   Вызывает AppendArray<MaxDepth, TabOffset, KeyType, ValueTypes...>(*Visited, OutString, VisitedSet)
514 Иначе
514   Если (std::is_same_v<DecayedType, TNestedVariantMapRef<KeyType, ValueTypes...>>)
517     Если (bAfterKey)
519       Вызывает OutString.AppendChar(TEXT('\n'))
522     Вызывает AppendMap<MaxDepth, TabOffset, KeyType, ValueTypes...>(*Visited, OutString, VisitedSet)
524   Иначе
524     Если (std::is_floating_point_v<DecayedType>)
527       Если (!bAfterKey)
529         Вызывает AppendIndent(OutString, TabOffset + VisitedSet.Num())
532       Вызывает AppendValue(OutString, static_cast<double>(Visited), 2)
533       Вызывает OutString.AppendChar(TEXT('\n'))
535     Иначе
538       Если (!bAfterKey)
540         Вызывает AppendIndent(OutString, TabOffset + VisitedSet.Num())
543       Вызывает AppendValue(OutString, Visited)
544       Вызывает OutString.AppendChar(TEXT('\n'))
```

<a id="sym-1238018"></a>

## UE::Online::NestedVariant::AppendArray

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 550 · function

```
void UE::Online::NestedVariant::AppendArray(const TNestedVariantArray<KeyType,ValueTypes...> & Array,FString & OutString,FSingleVisit & Visited)
```

AST · строки 550–581

```
552 Объявляет — const int32 TabDepth = Visited.Num() + TabOffset;
555 Объявляет — const TRecursionScope<FSingleType, MaxDepth> Scope(Visited, &Array);
556 Если (!Scope)
558   Вызывает AppendIndent(OutString, TabDepth)
559   Обновляет OutString операцией += с Scope.GetError()
560   Вызывает OutString.AppendChar(TEXT('\n'))
561   Завершает вызов без значения
564 Вызывает AppendIndent(OutString, TabDepth)
565 Обновляет OutString операцией += с TEXT("[\n")
567 Объявляет — const int32 ArrayNum = Array.Num();
568 Если (ArrayNum > 0)
571   Объявляет — constexpr bool bAfterKey = false;
573   Цикл — for (int32 i = 0; i < ArrayNum; ++i)
575     Вызывает AppendVariant<MaxDepth, TabOffset, bAfterKey, KeyType, ValueTypes...>(Array[i], OutString, Visited)
579 Вызывает AppendIndent(OutString, TabDepth)
580 Обновляет OutString операцией += с TEXT("]\n")
```

<a id="sym-1238019"></a>

## UE::Online::NestedVariant::AppendMap

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 584 · function

```
void UE::Online::NestedVariant::AppendMap(const TNestedVariantMap<KeyType,ValueTypes...> & Map,FString & OutString,FSingleVisit & Visited)
```

AST · строки 584–621

```
586 Операция — using ThisType = TVariantMap<KeyType, ValueTypes..., TNestedVariantArrayRef<KeyType, ValueTypes...>, TNestedVariantMapRef <KeyType, ValueTypes...>>;
587 Операция — using MapType = typename ThisType::MapType;
588 Операция — using VariantType = FNestedVariantValue<KeyType, ValueTypes...>;
590 Объявляет — const MapType& MapBase = static_cast<const MapType&>(Map);
592 Объявляет — const int32 TabDepth = Visited.Num() + TabOffset;
595 Объявляет — const TRecursionScope<FSingleType, MaxDepth> Scope(Visited, &Map);
596 Если (!Scope)
598   Вызывает AppendIndent(OutString, TabDepth)
599   Обновляет OutString операцией += с Scope.GetError()
600   Вызывает OutString.AppendChar(TEXT('\n'))
601   Завершает вызов без значения
604 Вызывает AppendIndent(OutString, TabDepth)
605 Обновляет OutString операцией += с TEXT("{\n")
608 Объявляет — constexpr bool bAfterKey = true;
610 Перебор — for (const TPair<KeyType, VariantType>& Pair : MapBase)
612   Вызывает AppendIndent(OutString, TabDepth + 1)
613   Обновляет OutString операцией += с ::LexToString(Pair.Key)
614   Обновляет OutString операцией += с TEXT(": ")
616   Вызывает AppendVariant<MaxDepth, TabOffset, bAfterKey, KeyType, ValueTypes...>(Pair.Value, OutString, Visited)
619 Вызывает AppendIndent(OutString, TabDepth)
620 Обновляет OutString операцией += с TEXT("}\n")
```

<a id="sym-1238020"></a>

## TNestedVariantArray::CreateVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 630 · function

```
TNestedVariantArrayRef<KeyType,ValueTypes...> TNestedVariantArray::CreateVariant()
```

AST · строки 630–632

```
631 Возвращает MakeShared<TNestedVariantArray<KeyType, ValueTypes...>>()
```

<a id="sym-1238021"></a>

## TNestedVariantArray::operator ==

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 634 · function

```
bool TNestedVariantArray::operator ==(const TNestedVariantArray & Other) const
```

AST · строки 634–639

```
636 Объявляет — constexpr int32 MaxDepth = 64;
637 Объявляет — UE::Online::NestedVariant::FDualVisit Visited;
638 Возвращает UE::Online::NestedVariant::Compare<MaxDepth>(*this, Other, Visited)
```

<a id="sym-1238022"></a>

## TNestedVariantArray::operator !=

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 641 · function

```
bool TNestedVariantArray::operator !=(const TNestedVariantArray & Other) const
```

AST · строки 641–644

```
643 Возвращает !(*this == Other)
```

<a id="sym-1238023"></a>

## TNestedVariantArray::ToDebugString

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 647 · function

```
void TNestedVariantArray::ToDebugString(FString & OutString) const
```

AST · строки 647–656

```
649 Вызывает OutString.Reset(256)
651 Объявляет — UE::Online::NestedVariant::FSingleVisit Visited;
652 Вызывает UE::Online::NestedVariant::AppendArray<MaxDepth, TabOffset>(*this, OutString, Visited)
655 Вызывает OutString.RemoveFromEnd(TEXT("\n"))
```

<a id="sym-1238024"></a>

## TNestedVariantMap::CreateVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 664 · function

```
TNestedVariantMapRef<KeyType,ValueTypes...> TNestedVariantMap::CreateVariant()
```

AST · строки 664–666

```
665 Возвращает MakeShared<TNestedVariantMap<KeyType, ValueTypes...>>()
```

<a id="sym-1238025"></a>

## TNestedVariantMap::operator ==

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 668 · function

```
bool TNestedVariantMap::operator ==(const TNestedVariantMap & Other) const
```

AST · строки 668–673

```
670 Объявляет — constexpr int32 MaxDepth = 64;
671 Объявляет — UE::Online::NestedVariant::FDualVisit Visited;
672 Возвращает UE::Online::NestedVariant::Compare<MaxDepth>(*this, Other, Visited)
```

<a id="sym-1238026"></a>

## TNestedVariantMap::operator !=

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 675 · function

```
bool TNestedVariantMap::operator !=(const TNestedVariantMap & Other) const
```

AST · строки 675–678

```
677 Возвращает !(*this == Other)
```

<a id="sym-1238027"></a>

## TNestedVariantMap::ToDebugString

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 681 · function

```
void TNestedVariantMap::ToDebugString(FString & OutString) const
```

AST · строки 681–690

```
683 Вызывает OutString.Reset(256)
685 Объявляет — UE::Online::NestedVariant::FSingleVisit Visited;
686 Вызывает UE::Online::NestedVariant::AppendMap<MaxDepth, TabOffset>(*this, OutString, Visited)
689 Вызывает OutString.RemoveFromEnd(TEXT("\n"))
```

<a id="sym-1238028"></a>

## NestedVariantToJson

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 17 · prototype

```
FString NestedVariantToJson(const FNestedVariantJson::FMapPtr & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237843)

<a id="sym-1238029"></a>

## NestedVariantToJsonObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 18 · prototype

```
TSharedRef<FJsonObject> NestedVariantToJsonObject(const FNestedVariantJson::FMapRef & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237844)

<a id="sym-1238030"></a>

## NestedVariantToJsonObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 19 · prototype

```
TSharedRef<FJsonObject> NestedVariantToJsonObject(const FNestedVariantJson::FMap & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237845)

<a id="sym-1238031"></a>

## NestedVariantFromJson

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 21 · prototype

```
void NestedVariantFromJson(const char * InJson,FNestedVariantJson::FMapRef & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237846)

<a id="sym-1238032"></a>

## NestedVariantFromJson

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 22 · prototype

```
void NestedVariantFromJson(const char * InJson,FNestedVariantJson::FMap & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237847)

<a id="sym-1238033"></a>

## NestedVariantFromJsonObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 23 · prototype

```
void NestedVariantFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,FNestedVariantJson::FMapRef & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237848)

<a id="sym-1238034"></a>

## NestedVariantFromJsonObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 24 · prototype

```
void NestedVariantFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,FNestedVariantJson::FMap & Map)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237849)

<a id="sym-1238035"></a>

## LexFromString

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 26 · prototype

```
void LexFromString(FNestedVariantJson::FMap & OutValue,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237850)

<a id="sym-1238036"></a>

## FJsonSerializerPolicy_NestedVariant::FStackState::FStackState

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 40 · prototype

```
FJsonSerializerPolicy_NestedVariant::FStackState::FStackState()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238037"></a>

## FJsonSerializerPolicy_NestedVariant::FStackState::FStackState

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 41 · function

```
FJsonSerializerPolicy_NestedVariant::FStackState::FStackState(const FGlobalState &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1238038"></a>

## FJsonSerializerPolicy_NestedVariant::FElement::FElement

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 51 · function

```
FJsonSerializerPolicy_NestedVariant::FElement::FElement(const FValue & InValue)
```

AST · строки 51–54

```
52 Инициализирует — : Identifier() , Value(InValue)
54 Пустое тело функции.
```

<a id="sym-1238039"></a>

## FJsonSerializerPolicy_NestedVariant::FElement::FElement

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 56 · function

```
FJsonSerializerPolicy_NestedVariant::FElement::FElement(const FMapOfValues & Object)
```

AST · строки 56–60

```
57 Инициализирует — : Identifier()
59 Вызывает Value.Set<FNestedVariantJson::FMapRef>(StaticCastSharedRef<FNestedVariantJson::FMap>(Object->AsShared()))
```

<a id="sym-1238040"></a>

## FJsonSerializerPolicy_NestedVariant::FElement::FElement

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 62 · function

```
FJsonSerializerPolicy_NestedVariant::FElement::FElement(const FArrayOfValues & Array)
```

AST · строки 62–66

```
63 Инициализирует — : Identifier()
65 Вызывает Value.Set<FNestedVariantJson::FArrayRef>(StaticCastSharedRef<FNestedVariantJson::FArray>(Array->AsShared()))
```

<a id="sym-1238041"></a>

## FJsonSerializerPolicy_NestedVariant::FElement::FElement

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 68 · function

```
FJsonSerializerPolicy_NestedVariant::FElement::FElement(const FString & InIdentifier,const FValue & InValue)
```

AST · строки 68–72

```
69 Инициализирует — : Identifier( InIdentifier ) , Value( InValue ) , bIsKeyValuePair( true )
72 Пустое тело функции.
```

<a id="sym-1238042"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 80 · prototype

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237851)

<a id="sym-1238043"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 81 · prototype

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FArrayOfValues & OutArray)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237852)

<a id="sym-1238044"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 82 · prototype

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FMapOfValues & OutMap)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237853)

<a id="sym-1238045"></a>

## FJsonSerializerPolicy_NestedVariant::ResetValue

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 83 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ResetValue(FValue & OutValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237854)

<a id="sym-1238046"></a>

## FJsonSerializerPolicy_NestedVariant::ReadObjectStart

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 84 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ReadObjectStart(FStackState & State)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237855)

<a id="sym-1238047"></a>

## FJsonSerializerPolicy_NestedVariant::ReadObjectEnd

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 85 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ReadObjectEnd(FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237856)

<a id="sym-1238048"></a>

## FJsonSerializerPolicy_NestedVariant::ReadArrayStart

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 86 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ReadArrayStart(FStackState & State)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237857)

<a id="sym-1238049"></a>

## FJsonSerializerPolicy_NestedVariant::ReadArrayEnd

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 87 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ReadArrayEnd(FStackState & State,FValue & OutValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237858)

<a id="sym-1238050"></a>

## FJsonSerializerPolicy_NestedVariant::ReadBoolean

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 90 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadBoolean(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 90–93

```
92 Вызывает OutValue.template Emplace<bool>(Reader.GetValueAsBoolean())
```

<a id="sym-1238051"></a>

## FJsonSerializerPolicy_NestedVariant::ReadString

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 96 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadString(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 96–99

```
98 Вызывает OutValue.template Emplace<FString>(Reader.StealInternalValueAsString())
```

<a id="sym-1238052"></a>

## FJsonSerializerPolicy_NestedVariant::ReadNumberAsString

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 102 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadNumberAsString(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 102–105

```
104 Вызывает OutValue.template Emplace<FString>(Reader.GetValueAsNumberString())
```

<a id="sym-1238053"></a>

## FJsonSerializerPolicy_NestedVariant::IsNumberStringInteger

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 108 · function

```
bool FJsonSerializerPolicy_NestedVariant::IsNumberStringInteger(const CharType * Str)
```

AST · строки 108–130

```
110 Если (*Str == '-' || *Str == '+')
112   Операция — Str++
115 Цикл с условием — while (*Str != '\0')
117   Если (*Str == '.')
119     Возвращает false
121   Иначе
121     Если (!FChar::IsDigit(*Str))
123       Возвращает false
126   Операция — ++Str
129 Возвращает true
```

<a id="sym-1238054"></a>

## FJsonSerializerPolicy_NestedVariant::ReadNumber

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 133 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadNumber(TJsonReader<CharType> & Reader,FValue & OutValue)
```

AST · строки 133–144

```
135 Объявляет — const typename TJsonReader<CharType>::StoredStringType& NumberString = Reader.GetValueAsNumberString();
136 Если (IsNumberStringInteger(*NumberString))
138   Вызывает OutValue.template Emplace<long long>(Reader.GetValueAsNumber())
140 Иначе
142   Вызывает OutValue.template Emplace<double>(Reader.GetValueAsNumber())
```

<a id="sym-1238055"></a>

## FJsonSerializerPolicy_NestedVariant::ReadNull

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 146 · prototype

```
void FJsonSerializerPolicy_NestedVariant::ReadNull(FValue & OutValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237859)

<a id="sym-1238056"></a>

## FJsonSerializerPolicy_NestedVariant::AddValueToObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 147 · prototype

```
void FJsonSerializerPolicy_NestedVariant::AddValueToObject(FStackState & State,const FString & Identifier,FValue & NewValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237860)

<a id="sym-1238057"></a>

## FJsonSerializerPolicy_NestedVariant::AddValueToArray

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 148 · prototype

```
void FJsonSerializerPolicy_NestedVariant::AddValueToArray(FStackState & State,FValue & NewValue)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237861)

<a id="sym-1238058"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfBool

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 151 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfBool(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 151–168

```
153 Если (Element->Value.IsType<bool>())
155   Если (bWriteValueOnly)
157     Вызывает Writer.WriteValue(Element->Value.Get<bool>())
159   Иначе
161     Вызывает Writer.WriteValue(Element->Identifier, Element->Value.Get<bool>())
164   Возвращает true
167 Возвращает false
```

<a id="sym-1238059"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfNumber

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 171 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfNumber(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 171–201

```
173 Если (Element->Value.IsType<long long>())
175   Если (bWriteValueOnly)
177     Вызывает Writer.WriteValue(Element->Value.Get<long long>())
179   Иначе
181     Вызывает Writer.WriteValue(Element->Identifier, Element->Value.Get<long long>())
184   Возвращает true
186 Иначе
186   Если (Element->Value.IsType<double>())
188     Если (bWriteValueOnly)
190       Вызывает Writer.WriteValue(Element->Value.Get<double>())
192     Иначе
194       Вызывает Writer.WriteValue(Element->Identifier, Element->Value.Get<double>())
197     Возвращает true
200 Возвращает false
```

<a id="sym-1238060"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfString

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 204 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfString(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 204–221

```
206 Если (Element->Value.IsType<FString>())
208   Если (bWriteValueOnly)
210     Вызывает Writer.WriteValue(Element->Value.Get<FString>())
212   Иначе
214     Вызывает Writer.WriteValue(Element->Identifier, Element->Value.Get<FString>())
217   Возвращает true
220 Возвращает false
```

<a id="sym-1238061"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfNull

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 224 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfNull(TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–227

```
226 Возвращает false
```

<a id="sym-1238062"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfArray

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 230 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfArray(TArray<TSharedRef<FElement>> & ElementStack,TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 230–264

```
232 Если (Element->Value.IsType<FNestedVariantJson::FArrayRef>())
234   Если (Element->bHasBeenProcessed)
236     Вызывает Writer.WriteArrayEnd()
238   Иначе
240     Записывает в Element->bHasBeenProcessed значение true
241     Вызывает ElementStack.Push(Element)
243     Если (bWriteValueOnly)
245       Вызывает Writer.WriteArrayStart()
247     Иначе
249       Вызывает Writer.WriteArrayStart(Element->Identifier)
252     Объявляет — FArrayOfValues Values = StaticCastSharedPtr<FNestedVariantJson::FArray>(Element->Value.Get<FNestedVariantJson::FArrayRef>().ToSharedPtr());
254     Цикл — for (int Index = Values->Num() - 1; Index >= 0; --Index)
256       Вызывает ElementStack.Push(MakeShared<FElement>((*Values)[Index]))
260   Возвращает true
263 Возвращает false
```

<a id="sym-1238063"></a>

## FJsonSerializerPolicy_NestedVariant::SerializeIfObject

Source/Runtime/CoreOnline/Public/Online/NestedVariantJson.h, строка 267 · function

```
bool FJsonSerializerPolicy_NestedVariant::SerializeIfObject(TArray<TSharedRef<FElement>> & ElementStack,TSharedRef<FElement> & Element,TJsonWriter<CharType,PrintPolicy> & Writer,bool bWriteValueOnly)
```

AST · строки 267–311

```
269 Если (Element->Value.IsType<FNestedVariantJson::FMapRef>())
271   Если (Element->bHasBeenProcessed)
273     Вызывает Writer.WriteObjectEnd()
275   Иначе
277     Записывает в Element->bHasBeenProcessed значение true
278     Вызывает ElementStack.Push(Element)
280     Если (bWriteValueOnly)
282       Вызывает Writer.WriteObjectStart()
284     Иначе
286       Вызывает Writer.WriteObjectStart(Element->Identifier)
289     Объявляет — TArray<FString> Keys;
290     Объявляет — TArray<FValue> Values;
291     Объявляет — FMapOfValues ElementMap = StaticCastSharedPtr<FNestedVariantJson::FMap>(Element->Value.Get<FNestedVariantJson::FMapRef>().ToSharedPtr());
292     Перебор — for (const FNestedVariantJson::FMap::ElementType& Entry : *ElementMap)
294       Вызывает Keys.Add(Entry.Key)
296       Вызывает Values.Add(Entry.Value)
299     Вызывает check(Keys.Num() == Values.Num())
301     Цикл — for (int Index = Values.Num() - 1; Index >= 0; --Index)
303       Вызывает ElementStack.Push(MakeShared<FElement>(Keys[Index], Values[Index]))
307   Возвращает true
310 Возвращает false
```

<a id="sym-1238064"></a>

## UE::PreciseFPEqual

Source/Runtime/CorePreciseFP/Internal/Math/PreciseFP.h, строка 9 · prototype

```
bool UE::PreciseFPEqual(float Lhs,float Rhs)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238068)

<a id="sym-1238065"></a>

## UE::PreciseFPEqual

Source/Runtime/CorePreciseFP/Internal/Math/PreciseFP.h, строка 10 · prototype

```
bool UE::PreciseFPEqual(double Lhs,double Rhs)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238069)

<a id="sym-1238066"></a>

## UE::PreciseFPHash

Source/Runtime/CorePreciseFP/Internal/Math/PreciseFP.h, строка 12 · prototype

```
uint32 UE::PreciseFPHash(float)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238070)

<a id="sym-1238067"></a>

## UE::PreciseFPHash

Source/Runtime/CorePreciseFP/Internal/Math/PreciseFP.h, строка 13 · prototype

```
uint32 UE::PreciseFPHash(double)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238071)

<a id="sym-1238068"></a>

## UE::PreciseFPEqual

Source/Runtime/CorePreciseFP/Private/Math/PreciseFP.cpp, строка 10 · function

```
bool UE::PreciseFPEqual(float Lhs,float Rhs)
```

AST · строки 10–18

```
13 Если (std::isnan(Lhs))
15   Возвращает std::isnan(Rhs)
17 Возвращает Lhs == Rhs
```

<a id="sym-1238069"></a>

## UE::PreciseFPEqual

Source/Runtime/CorePreciseFP/Private/Math/PreciseFP.cpp, строка 20 · function

```
bool UE::PreciseFPEqual(double Lhs,double Rhs)
```

AST · строки 20–28

```
23 Если (std::isnan(Lhs))
25   Возвращает std::isnan(Rhs)
27 Возвращает Lhs == Rhs
```

<a id="sym-1238070"></a>

## UE::PreciseFPHash

Source/Runtime/CorePreciseFP/Private/Math/PreciseFP.cpp, строка 30 · function

```
uint32 UE::PreciseFPHash(float F)
```

AST · строки 30–39

```
33 Если (std::isnan(F) || F == 0.0f)
35   Возвращает 0
38 Возвращает ::GetTypeHash(BitCast<uint32>(F))
```

<a id="sym-1238071"></a>

## UE::PreciseFPHash

Source/Runtime/CorePreciseFP/Private/Math/PreciseFP.cpp, строка 41 · function

```
uint32 UE::PreciseFPHash(double D)
```

AST · строки 41–50

```
44 Если (std::isnan(D) || D == 0.0)
46   Возвращает 0
49 Возвращает ::GetTypeHash(BitCast<uint64>(D))
```

<a id="sym-1238072"></a>

## Verse::VFloat::Purify

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 11 · function

```
VFloat Verse::VFloat::Purify() const
```

AST · строки 11–15

```
14 Возвращает IsNaN() ? NaN() : *this
```

<a id="sym-1238073"></a>

## Verse::operator -

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 17 · function

```
VFloat Verse::operator -(VFloat Operand)
```

Возвращает результат VFloat с аргументами -Operand.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает VFloat(-Operand.Value)
```

<a id="sym-1238074"></a>

## Verse::operator +

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 22 · function

```
VFloat Verse::operator +(VFloat Left,VFloat Right)
```

Возвращает результат VFloat с аргументами Left.Value + Right.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает VFloat(Left.Value + Right.Value)
```

<a id="sym-1238075"></a>

## Verse::operator -

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 27 · function

```
VFloat Verse::operator -(VFloat Left,VFloat Right)
```

Возвращает результат VFloat с аргументами Left.Value - Right.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает VFloat(Left.Value - Right.Value)
```

<a id="sym-1238076"></a>

## Verse::operator *

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 32 · function

```
VFloat Verse::operator *(VFloat Left,VFloat Right)
```

Возвращает результат VFloat с аргументами Left.Value * Right.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает VFloat(Left.Value * Right.Value)
```

<a id="sym-1238077"></a>

## Verse::operator /

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 37 · function

```
VFloat Verse::operator /(VFloat Left,VFloat Right)
```

AST · строки 37–42

```
41 Возвращает VFloat(Left.Value / Right.NormalizeSignedZero().Value)
```

<a id="sym-1238078"></a>

## Verse::VFloat::IsFinite

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 44 · function

```
bool Verse::VFloat::IsFinite() const
```

AST · строки 44–47

```
46 Возвращает Value >= -DBL_MAX && Value <= DBL_MAX
```

<a id="sym-1238079"></a>

## Verse::VFloat::IsInfinite

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 49 · function

```
bool Verse::VFloat::IsInfinite() const
```

AST · строки 49–52

```
51 Возвращает Value == Infinity().Value || Value == -Infinity().Value
```

<a id="sym-1238080"></a>

## Verse::VFloat::IsNaN

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 58 · function

```
bool Verse::VFloat::IsNaN() const
```

Результат определяет оператор != для левого операнда Value и правого операнда Value.

AST · строки 58–62

```
61 Возвращает Value != Value
```

<a id="sym-1238081"></a>

## Verse::VFloat::NormalizeSignedZero

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 67 · function

```
VFloat Verse::VFloat::NormalizeSignedZero() const
```

Возвращает результат VFloat с аргументами Value + 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает VFloat(Value + 0.0)
```

<a id="sym-1238082"></a>

## Verse::operator ==

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 81 · function

```
bool Verse::operator ==(VFloat Left,VFloat Right)
```

AST · строки 81–92

```
83 Если (Left.IsNaN())
85   Возвращает Right.IsNaN()
91 Возвращает Left.Value == Right.Value
```

<a id="sym-1238083"></a>

## Verse::operator <

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 94 · function

```
bool Verse::operator <(VFloat Left,VFloat Right)
```

Результат определяет оператор < для левого операнда Left.Value и правого операнда Right.Value.

AST · строки 94–100

```
99 Возвращает Left.Value < Right.Value
```

<a id="sym-1238084"></a>

## Verse::operator <=

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 102 · function

```
bool Verse::operator <=(VFloat Left,VFloat Right)
```

AST · строки 102–116

```
106 Если (Left.IsNaN())
108   Возвращает Right.IsNaN()
115 Возвращает Left.Value <= Right.Value
```

<a id="sym-1238085"></a>

## Verse::VFloat::Ranking

Source/Runtime/CorePreciseFP/Private/VerseVM/VVMFloat.cpp, строка 118 · function

```
int64 Verse::VFloat::Ranking() const
```

AST · строки 118–144

```
121 Если (IsNaN())
123   Возвращает INT64_MAX
127 Объявляет — int64 FloatBits;
128 Операция — static_assert(sizeof(Value) == sizeof(FloatBits), "Double size should match int64_t");
129 Вызывает memcpy(&FloatBits, &Value, sizeof(Value))
134 Если (FloatBits >= 0)
136   Возвращает FloatBits
138 Иначе
142   Возвращает (FloatBits ^ 0x7fff'ffff'ffff'ffff) + 1
```

<a id="sym-1238086"></a>

## Verse::VFloat::VFloat

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 26 · function

```
Verse::VFloat::VFloat()
```

AST · строки 26–29

```
27 Инициализирует — : Value(0.0)
28 Пустое тело функции.
```

<a id="sym-1238087"></a>

## Verse::VFloat::VFloat

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 31 · function

```
Verse::VFloat::VFloat(double InValue)
```

AST · строки 31–34

```
32 Инициализирует — : Value(InValue)
33 Пустое тело функции.
```

<a id="sym-1238088"></a>

## Verse::VFloat::NaN

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 36 · function

```
VFloat Verse::VFloat::NaN()
```

AST · строки 36–39

```
38 Возвращает BitCast<VFloat>(0x7ff8'0000'0000'0000)
```

<a id="sym-1238089"></a>

## Verse::VFloat::Infinity

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 41 · function

```
VFloat Verse::VFloat::Infinity()
```

AST · строки 41–44

```
43 Возвращает BitCast<VFloat>(0x7ff0'0000'0000'0000)
```

<a id="sym-1238090"></a>

## Verse::VFloat::AsDouble

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 46 · function

```
double Verse::VFloat::AsDouble() const
```

AST · строки 46–49

```
48 Возвращает NormalizeSignedZero().Value
```

<a id="sym-1238091"></a>

## Verse::VFloat::ReinterpretAsUInt64

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 51 · function

```
uint64 Verse::VFloat::ReinterpretAsUInt64() const
```

AST · строки 51–54

```
53 Возвращает BitCast<uint64>(Value)
```

<a id="sym-1238092"></a>

## Verse::VFloat::Purify

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 57 · prototype

```
VFloat Verse::VFloat::Purify() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238072)

Комментарий исходника

```
Purify a potentially impure float (as defined by VValue).
```

<a id="sym-1238093"></a>

## Verse::VFloat::IsFinite

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 60 · prototype

```
bool Verse::VFloat::IsFinite() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238078)

Комментарий исходника

```
Predicates for different FP specials.
```

<a id="sym-1238094"></a>

## Verse::VFloat::IsInfinite

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 61 · prototype

```
bool Verse::VFloat::IsInfinite() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238079)

<a id="sym-1238095"></a>

## Verse::VFloat::IsNaN

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 62 · prototype

```
bool Verse::VFloat::IsNaN() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238080)

<a id="sym-1238096"></a>

## Verse::operator +

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 67 · function

```
VFloat Verse::operator +(VFloat Operand)
```

AST · строки 67–70

```
69 Возвращает Operand
```

<a id="sym-1238097"></a>

## Verse::VFloat::operator +=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 77 · function

```
VFloat & Verse::VFloat::operator +=(VFloat Right)
```

Границы Ctags · строки 77–80

```
79 Возвращает *this = *this + Right
```

<a id="sym-1238098"></a>

## Verse::VFloat::operator -=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 81 · function

```
VFloat & Verse::VFloat::operator -=(VFloat Right)
```

Границы Ctags · строки 81–84

```
83 Возвращает *this = *this - Right
```

<a id="sym-1238099"></a>

## Verse::VFloat::operator *=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 85 · function

```
VFloat & Verse::VFloat::operator *=(VFloat Right)
```

Границы Ctags · строки 85–88

```
87 Возвращает *this = *this * Right
```

<a id="sym-1238100"></a>

## Verse::VFloat::operator /=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 89 · function

```
VFloat & Verse::VFloat::operator /=(VFloat Right)
```

Границы Ctags · строки 89–92

```
91 Возвращает *this = *this / Right
```

<a id="sym-1238101"></a>

## Verse::operator !=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 102 · function

```
bool Verse::operator !=(VFloat Left,VFloat Right)
```

AST · строки 102–105

```
104 Возвращает !(Left == Right)
```

<a id="sym-1238102"></a>

## Verse::operator >

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 107 · function

```
bool Verse::operator >(VFloat Left,VFloat Right)
```

Результат определяет оператор < для левого операнда Right и правого операнда Left.

AST · строки 107–110

```
109 Возвращает Right < Left
```

<a id="sym-1238103"></a>

## Verse::operator >=

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 112 · function

```
bool Verse::operator >=(VFloat Left,VFloat Right)
```

Результат определяет оператор <= для левого операнда Right и правого операнда Left.

AST · строки 112–115

```
114 Возвращает Right <= Left
```

<a id="sym-1238104"></a>

## Verse::VFloat::Ranking

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 130 · prototype

```
int64 Verse::VFloat::Ranking() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238085)

Комментарий исходника

```
Ranking function that turns a double into an int64 that defines a total order
compatible with the ordering implied for floats, to be precise

a <  b  =>  Ranking(a) <  Ranking(b)
a == b  <=> Ranking(a) == Ranking(b)

For Less(a,b), we only have implication in one direction because when a single
NaN is involved, the strict "less" ordering relationship is partial. In the total
order implied by Ranking, NaN compares larger than all other floats. Unlike
normal IEEE semantics, NaNs compare equal to each other in our ordering, so for
Equal we have full equivalence.

Ranking can be used directly or as a key for sorted maps and hashes.
```

<a id="sym-1238105"></a>

## Verse::VFloat::NormalizeSignedZero

Source/Runtime/CorePreciseFP/Public/VerseVM/VVMFloat.h, строка 135 · prototype

```
VFloat Verse::VFloat::NormalizeSignedZero() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238081)

<a id="sym-1238106"></a>

## TFileRegionArchive::GetFileRegions

Source/Runtime/CoreUObject/Internal/Serialization/FileRegionArchive.h, строка 17 · function

```
const TArray<FFileRegion> & TFileRegionArchive::GetFileRegions() const
```

Границы Ctags · строки 17–20

```
19 Возвращает FileRegions
```

<a id="sym-1238107"></a>

## TFileRegionArchive::PushFileRegionType

Source/Runtime/CoreUObject/Internal/Serialization/FileRegionArchive.h, строка 22 · function

```
void TFileRegionArchive::PushFileRegionType(EFileRegionType Type)
```

AST · строки 22–27

```
24 Вызывает check(CurrentRegion.Offset == 0)
25 Записывает в CurrentRegion.Offset значение Tell()
26 Записывает в CurrentRegion.Type значение Type
```

<a id="sym-1238108"></a>

## TFileRegionArchive::PopFileRegionType

Source/Runtime/CoreUObject/Internal/Serialization/FileRegionArchive.h, строка 29 · function

```
void TFileRegionArchive::PopFileRegionType()
```

AST · строки 29–34

```
31 Записывает в CurrentRegion.Length значение Tell() - CurrentRegion.Offset
32 Вызывает FileRegions.Add(CurrentRegion)
33 Записывает в CurrentRegion значение FFileRegion()
```

<a id="sym-1238109"></a>

## FPackageStoreInternal::IterateBackends

Source/Runtime/CoreUObject/Internal/Serialization/PackageStoreInternal.h, строка 10 · function

```
void FPackageStoreInternal::IterateBackends(FPackageStore & PackageStore,FVisitPackageStoreBackend && Visit)
```

AST · строки 10–13

```
12 Вызывает PackageStore.IterateBackends(MoveTemp(Visit))
```

<a id="sym-1238110"></a>

## FPackageStoreInternal::IterateBackends

Source/Runtime/CoreUObject/Internal/Serialization/PackageStoreInternal.h, строка 15 · function

```
void FPackageStoreInternal::IterateBackends(FVisitPackageStoreBackend && Visit)
```

AST · строки 15–18

```
17 Вызывает IterateBackends(FPackageStore::Get(), MoveTemp(Visit))
```

<a id="sym-1238111"></a>

## FPackageWriterRecords::BeginPackage

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 17 · prototype

```
void FPackageWriterRecords::BeginPackage(FPackage * Record,const IPackageWriter::FBeginPackageInfo & Info)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241408)

<a id="sym-1238112"></a>

## FPackageWriterRecords::WritePackageData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 18 · prototype

```
void FPackageWriterRecords::WritePackageData(const IPackageWriter::FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241409)

<a id="sym-1238113"></a>

## FPackageWriterRecords::WriteBulkData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 20 · prototype

```
void FPackageWriterRecords::WriteBulkData(const IPackageWriter::FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241411)

<a id="sym-1238114"></a>

## FPackageWriterRecords::WriteAdditionalFile

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 22 · prototype

```
void FPackageWriterRecords::WriteAdditionalFile(const IPackageWriter::FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241412)

<a id="sym-1238115"></a>

## FPackageWriterRecords::WriteLinkerAdditionalData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 24 · prototype

```
void FPackageWriterRecords::WriteLinkerAdditionalData(const IPackageWriter::FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241413)

<a id="sym-1238116"></a>

## FPackageWriterRecords::WritePackageTrailer

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 26 · prototype

```
void FPackageWriterRecords::WritePackageTrailer(const IPackageWriter::FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241414)

<a id="sym-1238117"></a>

## FPackageWriterRecords::FPackage::~FPackage

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 59 · prototype

```
FPackageWriterRecords::FPackage::~FPackage()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238118"></a>

## FPackageWriterRecords::FindRecordChecked

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 72 · prototype

```
FPackage & FPackageWriterRecords::FindRecordChecked(FName InPackageName) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241416)

Комментарий исходника

```
Get the Record created by BeginPackage for the given PackageName; assert that it is valid
```

<a id="sym-1238119"></a>

## FPackageWriterRecords::FindAndRemoveRecordChecked

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 74 · prototype

```
TUniquePtr<FPackage> FPackageWriterRecords::FindAndRemoveRecordChecked(FName InPackageName)
```

Комментарий исходника

```
Get the Record created by BeginPackage and remove it; assert that it is valid
```

<a id="sym-1238120"></a>

## FPackageWriterRecords::ValidateCommit

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 76 · prototype

```
void FPackageWriterRecords::ValidateCommit(FPackage & Record,const IPackageWriter::FCommitPackageInfo & Info) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241418)

Комментарий исходника

```
Verify records from all Write functions are valid, and the required ones are present
```

<a id="sym-1238121"></a>

## TPackageWriterToSharedBuffer::BeginPackage

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 102 · function

```
void TPackageWriterToSharedBuffer::BeginPackage(const IPackageWriter::FBeginPackageInfo & Info)
```

AST · строки 102–105

```
104 Вызывает Records.BeginPackage(ConstructRecord(), Info)
```

<a id="sym-1238122"></a>

## TPackageWriterToSharedBuffer::WritePackageData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 106 · function

```
void TPackageWriterToSharedBuffer::WritePackageData(const IPackageWriter::FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

Передаёт управление Records.WritePackageData с аргументами Info, ExportsArchive, FileRegions. Сам вызов записан как отдельная инструкция.

AST · строки 106–110

```
109 Вызывает Records.WritePackageData(Info, ExportsArchive, FileRegions)
```

<a id="sym-1238123"></a>

## TPackageWriterToSharedBuffer::WriteBulkData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 111 · function

```
void TPackageWriterToSharedBuffer::WriteBulkData(const IPackageWriter::FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

Передаёт управление Records.WriteBulkData с аргументами Info, BulkData, FileRegions. Сам вызов записан как отдельная инструкция.

AST · строки 111–115

```
114 Вызывает Records.WriteBulkData(Info, BulkData, FileRegions)
```

<a id="sym-1238124"></a>

## TPackageWriterToSharedBuffer::WriteAdditionalFile

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 116 · function

```
void TPackageWriterToSharedBuffer::WriteAdditionalFile(const IPackageWriter::FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

Передаёт управление Records.WriteAdditionalFile с аргументами Info, FileData. Сам вызов записан как отдельная инструкция.

AST · строки 116–120

```
119 Вызывает Records.WriteAdditionalFile(Info, FileData)
```

<a id="sym-1238125"></a>

## TPackageWriterToSharedBuffer::WriteLinkerAdditionalData

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 121 · function

```
void TPackageWriterToSharedBuffer::WriteLinkerAdditionalData(const IPackageWriter::FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

Передаёт управление Records.WriteLinkerAdditionalData с аргументами Info, Data, FileRegions. Сам вызов записан как отдельная инструкция.

AST · строки 121–125

```
124 Вызывает Records.WriteLinkerAdditionalData(Info, Data, FileRegions)
```

<a id="sym-1238126"></a>

## TPackageWriterToSharedBuffer::WritePackageTrailer

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 126 · function

```
void TPackageWriterToSharedBuffer::WritePackageTrailer(const IPackageWriter::FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

Передаёт управление Records.WritePackageTrailer с аргументами Info, Data. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Records.WritePackageTrailer(Info, Data)
```

<a id="sym-1238127"></a>

## TPackageWriterToSharedBuffer::CommitPackage

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 130 · function

```
void TPackageWriterToSharedBuffer::CommitPackage(IPackageWriter::FCommitPackageInfo && Info)
```

AST · строки 130–135

```
132 Объявляет — TUniquePtr<FPackageRecord> Record = Records.FindAndRemoveRecordChecked(Info.PackageName);
133 Вызывает ValidateCommit(*Record, Info)
134 Вызывает CommitPackageInternal(MoveTemp(*Record), Info)
```

<a id="sym-1238128"></a>

## TPackageWriterToSharedBuffer::CommitPackageInternal

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 138 · prototype

```
void TPackageWriterToSharedBuffer::CommitPackageInternal(FPackageRecord && Record,const IPackageWriter::FCommitPackageInfo & Info)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1238129"></a>

## TPackageWriterToSharedBuffer::ConstructRecord

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 143 · function

```
FPackageWriterRecords::FPackage * TPackageWriterToSharedBuffer::ConstructRecord()
```

AST · строки 143–146

```
145 Возвращает new FPackageWriterRecords::FPackage()
```

<a id="sym-1238130"></a>

## TPackageWriterToSharedBuffer::FindRecordChecked

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 149 · function

```
FPackageRecord & TPackageWriterToSharedBuffer::FindRecordChecked(FName InPackageName)
```

Возвращает результат Records.FindRecordChecked с аргументами InPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–152

```
151 Возвращает Records.FindRecordChecked(InPackageName)
```

<a id="sym-1238131"></a>

## TPackageWriterToSharedBuffer::ValidateCommit

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 154 · function

```
void TPackageWriterToSharedBuffer::ValidateCommit(FPackageRecord & Record,const IPackageWriter::FCommitPackageInfo & Info)
```

Передаёт управление Records.ValidateCommit с аргументами Record, Info. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Records.ValidateCommit(Record, Info)
```

<a id="sym-1238132"></a>

## FPackageWriterToRecord::CommitPackageInternal

Source/Runtime/CoreUObject/Internal/Serialization/PackageWriterToSharedBuffer.h, строка 169 · function

```
void FPackageWriterToRecord::CommitPackageInternal(FPackageWriterRecords::FPackage && Record,const FCommitPackageInfo & Info)
```

AST · строки 169–173

```
172 Записывает в SavedRecord значение MoveTemp(Record)
```

<a id="sym-1238133"></a>

## CanUseUnversionedPropertySerialization

Source/Runtime/CoreUObject/Internal/Serialization/UnversionedPropertySerializationInternal.h, строка 10 · prototype

```
bool CanUseUnversionedPropertySerialization(const ITargetPlatform * Target)
```

Комментарий исходника

```
Check if unversioned property serialization is configured to be used on target platform
```

<a id="sym-1238134"></a>

## FZenPackageHeader::MakeView

Source/Runtime/CoreUObject/Internal/Serialization/ZenPackageHeader.h, строка 34 · prototype

```
FZenPackageHeader FZenPackageHeader::MakeView(FMemoryView Memory)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241637)

<a id="sym-1238135"></a>

## FZenPackageHeader::MakeView

Source/Runtime/CoreUObject/Internal/Serialization/ZenPackageHeader.h, строка 35 · prototype

```
FZenPackageHeader FZenPackageHeader::MakeView(FMemoryView Memory,FString & OutError)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241638)

<a id="sym-1238136"></a>

## FZenPackageHeader::Reset

Source/Runtime/CoreUObject/Internal/Serialization/ZenPackageHeader.h, строка 36 · prototype

```
void FZenPackageHeader::Reset()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241639)

<a id="sym-1238137"></a>

## FCoreRedirectsContext::GetGlobalContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 35 · prototype

```
UE_API FCoreRedirectsContext & FCoreRedirectsContext::GetGlobalContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242851)

Комментарий исходника

```
Returns the global context used by FCoreRedirects when no new context has been provided as an override.
```

<a id="sym-1238138"></a>

## FCoreRedirectsContext::GetThreadContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 41 · prototype

```
UE_API FCoreRedirectsContext & FCoreRedirectsContext::GetThreadContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242852)

Комментарий исходника

```
Returns the current context used by FCoreRedirects for the current thread. If no new context has been applied,
a global context is used for all threads.
```

<a id="sym-1238139"></a>

## FCoreRedirectsContext::SetThreadContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 47 · prototype

```
UE_API void FCoreRedirectsContext::SetThreadContext(FCoreRedirectsContext & NewContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242853)

Комментарий исходника

```
Changes the context for FCoreRedirects calls to use for the current thread. The passed in context must remain
valid until PopThreadContext is called.
```

<a id="sym-1238140"></a>

## FCoreRedirectsContext::InitializeContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 52 · prototype

```
UE_API void FCoreRedirectsContext::InitializeContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242850)

Комментарий исходника

```
Run initialization steps that are needed before any data can be stored from FCoreRedirects calls.
```

<a id="sym-1238141"></a>

## FCoreRedirectsContext::FCoreRedirectsContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 55 · prototype

```
UE_API FCoreRedirectsContext::FCoreRedirectsContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242847)

Комментарий исходника

```
Creates a context with a debug context name
```

<a id="sym-1238142"></a>

## FCoreRedirectsContext::FCoreRedirectsContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 61 · prototype

```
UE_API FCoreRedirectsContext::FCoreRedirectsContext(const FCoreRedirectsContext & OtherContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242848)

Комментарий исходника

```
Creates a  context with a debug context name, and inherits the state from OtherContext.
The state from OtherContext is copied into the new context
```

<a id="sym-1238143"></a>

## FCoreRedirectsContext::IsInitialized

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 64 · prototype

```
const bool FCoreRedirectsContext::IsInitialized() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238169)

Комментарий исходника

```
Get whether this has been initialized
```

<a id="sym-1238144"></a>

## FCoreRedirectsContext::IsInDebugMode

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 67 · prototype

```
const bool FCoreRedirectsContext::IsInDebugMode() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238170)

Комментарий исходника

```
True if we are in debug mode that does extra validation
```

<a id="sym-1238145"></a>

## FCoreRedirectsContext::GetFlags

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 70 · prototype

```
EFlags FCoreRedirectsContext::GetFlags() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238171)

Комментарий исходника

```
Gets the flags for the context
```

<a id="sym-1238146"></a>

## FCoreRedirectsContext::SetFlags

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 73 · prototype

```
void FCoreRedirectsContext::SetFlags(EFlags Flags)
```

Комментарий исходника

```
Sets the flags for the context
```

<a id="sym-1238147"></a>

## FCoreRedirectsContext::HasValidated

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 76 · prototype

```
const bool FCoreRedirectsContext::HasValidated() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238173)

Комментарий исходника

```
True if we have done our initial validation. After initial validation, each change to redirects will validate independently
```

<a id="sym-1238148"></a>

## FCoreRedirectsContext::GetConfigKeyMap

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 79 · prototype

```
TMap<FName,ECoreRedirectFlags> & FCoreRedirectsContext::GetConfigKeyMap()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238175)

Комментарий исходника

```
Map from config name to flag
```

<a id="sym-1238149"></a>

## FCoreRedirectsContext::GetRedirectTypeMap

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 82 · prototype

```
FCoreRedirects::FRedirectTypeMap & FCoreRedirectsContext::GetRedirectTypeMap()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238176)

Комментарий исходника

```
Map from name of thing being mapped to full list. List must be filtered further
```

<a id="sym-1238150"></a>

## FCoreRedirectsContext::GetRedirectionSummary

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 85 · prototype

```
FRedirectionSummary & FCoreRedirectsContext::GetRedirectionSummary()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238177)

<a id="sym-1238151"></a>

## FCoreRedirectsContext::operator =

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 88 · prototype

```
UE_API FCoreRedirectsContext & FCoreRedirectsContext::operator =(const FCoreRedirectsContext & Other)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242849)

<a id="sym-1238152"></a>

## FCoreRedirectsContext::SetHasValidated

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 93 · prototype

```
void FCoreRedirectsContext::SetHasValidated()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238174)

Комментарий исходника

```
Sets that we have done our initial validation. After initial validation, each change to redirects will validate independently
```

<a id="sym-1238153"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadLock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 103 · prototype

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadLock()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242859)

<a id="sym-1238154"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteLock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 105 · prototype

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteLock()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242860)

<a id="sym-1238155"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteUnlock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 107 · prototype

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteUnlock()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242861)

<a id="sym-1238156"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadUnlock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 109 · prototype

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadUnlock()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242862)

<a id="sym-1238157"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::LoadWriteLockOwnerThreadIdRelaxed

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 112 · prototype

```
uint32 FCoreRedirectsContext::FRWLockWithExclusiveRecursion::LoadWriteLockOwnerThreadIdRelaxed() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242857)

<a id="sym-1238158"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::StoreWriteLockOwnerThreadId

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 113 · prototype

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::StoreWriteLockOwnerThreadId(uint32 ThreadId,std::memory_order Order=std::memory_order_seq_cst)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242858)

<a id="sym-1238159"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 135 · prototype

```
ENUM_CLASS_FLAGS(FCoreRedirectsContext::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1238160"></a>

## FScopeCoreRedirectsContext::FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 143 · prototype

```
UE_API FScopeCoreRedirectsContext::FScopeCoreRedirectsContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242854)

<a id="sym-1238161"></a>

## FScopeCoreRedirectsContext::FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 144 · prototype

```
UE_API FScopeCoreRedirectsContext::FScopeCoreRedirectsContext(FCoreRedirectsContext & ContextToCopyFrom)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242855)

<a id="sym-1238162"></a>

## FScopeCoreRedirectsContext::~FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 145 · prototype

```
UE_API FScopeCoreRedirectsContext::~FScopeCoreRedirectsContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242856)

<a id="sym-1238163"></a>

## FScopeCoreRedirectsReadLockedContext::FScopeCoreRedirectsReadLockedContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 158 · function

```
FScopeCoreRedirectsReadLockedContext::FScopeCoreRedirectsReadLockedContext(FCoreRedirectsContext & InContext)
```

AST · строки 158–163

```
159 Инициализирует — : Context(InContext) , NeedsUnlock(true)
162 Вызывает Context.RWLock.ReadLock()
```

<a id="sym-1238164"></a>

## FScopeCoreRedirectsReadLockedContext::~FScopeCoreRedirectsReadLockedContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 165 · function

```
FScopeCoreRedirectsReadLockedContext::~FScopeCoreRedirectsReadLockedContext()
```

AST · строки 165–171

```
167 Если (NeedsUnlock)
169   Вызывает Context.RWLock.ReadUnlock()
```

<a id="sym-1238165"></a>

## FScopeCoreRedirectsReadLockedContext::Get

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 173 · function

```
FCoreRedirectsContext & FScopeCoreRedirectsReadLockedContext::Get()
```

Границы Ctags · строки 173–173

```
173 Возвращает Context
```

<a id="sym-1238166"></a>

## FScopeCoreRedirectsReadLockedContext::FScopeCoreRedirectsReadLockedContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 181 · function

```
FScopeCoreRedirectsReadLockedContext::FScopeCoreRedirectsReadLockedContext(FCoreRedirectsContext & InContext,EInitFlag Unused)
```

AST · строки 181–184

```
182 Инициализирует — : Context(InContext) , NeedsUnlock(false)
184 Пустое тело функции.
```

<a id="sym-1238167"></a>

## FScopeCoreRedirectsWriteLockedContext::FScopeCoreRedirectsWriteLockedContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 196 · function

```
FScopeCoreRedirectsWriteLockedContext::FScopeCoreRedirectsWriteLockedContext(FCoreRedirectsContext & InContext)
```

AST · строки 196–200

```
197 Инициализирует — : FScopeCoreRedirectsReadLockedContext(InContext, EInitFlag::InitFlag)
199 Вызывает Context.RWLock.WriteLock()
```

<a id="sym-1238168"></a>

## FScopeCoreRedirectsWriteLockedContext::~FScopeCoreRedirectsWriteLockedContext

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 202 · function

```
FScopeCoreRedirectsWriteLockedContext::~FScopeCoreRedirectsWriteLockedContext()
```

Передаёт управление Context.RWLock.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает Context.RWLock.WriteUnlock()
```

<a id="sym-1238169"></a>

## FCoreRedirectsContext::IsInitialized

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 213 · function

```
const bool FCoreRedirectsContext::IsInitialized() const
```

Возвращает результат bInitialized.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–217

```
216 Возвращает bInitialized.load(std::memory_order_acquire)
```

<a id="sym-1238170"></a>

## FCoreRedirectsContext::IsInDebugMode

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 220 · function

```
const bool FCoreRedirectsContext::IsInDebugMode() const
```

AST · строки 220–223

```
222 Возвращает Flags.load(std::memory_order_relaxed) == EFlags::DebugMode
```

<a id="sym-1238171"></a>

## FCoreRedirectsContext::GetFlags

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 226 · function

```
FCoreRedirectsContext::EFlags FCoreRedirectsContext::GetFlags() const
```

Возвращает результат Flags.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–230

```
229 Возвращает Flags.load(std::memory_order_relaxed)
```

<a id="sym-1238172"></a>

## FCoreRedirectsContext::SetFlags

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 233 · function

```
void FCoreRedirectsContext::SetFlags(FCoreRedirectsContext::EFlags NewFlags)
```

Возвращает результат Flags.store с аргументами NewFlags, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Flags.store(NewFlags, std::memory_order_relaxed)
```

<a id="sym-1238173"></a>

## FCoreRedirectsContext::HasValidated

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 239 · function

```
const bool FCoreRedirectsContext::HasValidated() const
```

AST · строки 239–242

```
241 Возвращает bValidatedOnce
```

<a id="sym-1238174"></a>

## FCoreRedirectsContext::SetHasValidated

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 245 · function

```
void FCoreRedirectsContext::SetHasValidated()
```

Выполняет присваивание bValidatedOnce из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bValidatedOnce значение true
```

<a id="sym-1238175"></a>

## FCoreRedirectsContext::GetConfigKeyMap

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 251 · function

```
TMap<FName,ECoreRedirectFlags> & FCoreRedirectsContext::GetConfigKeyMap()
```

Границы Ctags · строки 251–254

```
253 Возвращает ConfigKeyMap
```

<a id="sym-1238176"></a>

## FCoreRedirectsContext::GetRedirectTypeMap

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 257 · function

```
FCoreRedirects::FRedirectTypeMap & FCoreRedirectsContext::GetRedirectTypeMap()
```

Границы Ctags · строки 257–260

```
259 Возвращает RedirectTypeMap
```

<a id="sym-1238177"></a>

## FCoreRedirectsContext::GetRedirectionSummary

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/CoreRedirectsContext.h, строка 263 · function

```
FRedirectionSummary & FCoreRedirectsContext::GetRedirectionSummary()
```

Границы Ctags · строки 263–266

```
265 Возвращает RedirectionSummary
```

<a id="sym-1238178"></a>

## FPredictMatch8::FPredictMatch8

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 58 · function

```
FPredictMatch8::FPredictMatch8()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Reset()
```

<a id="sym-1238179"></a>

## FPredictMatch8::GetMinimumWordLength

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 63 · function

```
uint16 FPredictMatch8::GetMinimumWordLength() const
```

AST · строки 63–66

```
65 Возвращает MinimumWordLength
```

<a id="sym-1238180"></a>

## FPredictMatch8::AddPredictionWord

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 68 · function

```
void FPredictMatch8::AddPredictionWord(const uint8 * Data,const uint16 DataLen)
```

AST · строки 68–130

```
70 Объявляет — uint8 Bytes[8] = {};
72 Вызывает check(DataLen)
73 Выбор ветви — switch (DataLen)
75   Ветка default
76     Записывает в Bytes[7] значение Data[7]
77   Ветка 7
78     Записывает в Bytes[6] значение Data[6]
79   Ветка 6
80     Записывает в Bytes[5] значение Data[5]
81   Ветка 5
82     Записывает в Bytes[4] значение Data[4]
83   Ветка 4
84     Записывает в Bytes[3] значение Data[3]
85   Ветка 3
86     Записывает в Bytes[2] значение Data[2]
87   Ветка 2
88     Записывает в Bytes[1] значение Data[1]
89   Ветка 1
90     Записывает в Bytes[0] значение Data[0]
93 Объявляет — const uint16 Hash1 = HashFn(Bytes[0], Bytes[1]);
94 Объявляет — const uint16 Hash2 = HashFn(Hash1, Bytes[2]);
95 Объявляет — const uint16 Hash3 = HashFn(Hash2, Bytes[3]);
96 Объявляет — const uint16 Hash4 = HashFn(Hash3, Bytes[4]);
97 Объявляет — const uint16 Hash5 = HashFn(Hash4, Bytes[5]);
98 Объявляет — const uint16 Hash6 = HashFn(Hash5, Bytes[6]);
99 Объявляет — const uint16 Hash7 = HashFn(Hash6, Bytes[7]);
115 Обновляет PredictMatchTable[Bytes[0]] операцией &= с (0x3FFF | ((DataLen > 1) << 15))
116 Обновляет PredictMatchTable[Hash1] операцией &= с (DataLen > 1 ? (0xCFFF | ((DataLen > 2) << 13)) : 0xFFFF)
117 Обновляет PredictMatchTable[Hash2] операцией &= с (DataLen > 2 ? (0xF3FF | ((DataLen > 3) << 11)) : 0xFFFF)
118 Обновляет PredictMatchTable[Hash3] операцией &= с (DataLen > 3 ? (0xFCFF | ((DataLen > 4) << 9)) : 0xFFFF)
119 Обновляет PredictMatchTable[Hash4] операцией &= с (DataLen > 4 ? (0xFF3F | ((DataLen > 5) << 7)) : 0xFFFF)
120 Обновляет PredictMatchTable[Hash5] операцией &= с (DataLen > 5 ? (0xFFCF | ((DataLen > 6) << 5)) : 0xFFFF)
121 Обновляет PredictMatchTable[Hash6] операцией &= с (DataLen > 6 ? (0xFFF3 | ((DataLen > 7) << 3)) : 0xFFFF)
122 Обновляет PredictMatchTable[Hash7] операцией &= с (DataLen > 7 ? (0xFFFC) : 0xFFFF)
124 Записывает в MinimumWordLength значение MinimumWordLength < DataLen ? MinimumWordLength : DataLen
125 Цикл — for (int i = 0; i < MinimumWordLength; ++i)
127   Объявляет — const uint8 Byte = Data[i];
128   Обновляет BitApproxTable[Byte] операцией &= с ~(1 << i)
```

<a id="sym-1238181"></a>

## FPredictMatch8::MatchApproximate

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 132 · function

```
bool FPredictMatch8::MatchApproximate(const uint8 * Data,const uint32 DataLen) const
```

AST · строки 132–171

```
134 Вызывает check(DataLen)
139 Объявляет — const uint16 BitApproxMask = (uint16) (1 << (MinimumWordLength - 1));
140 Объявляет — const uint8* const DataEnd = Data + DataLen;
143 Объявляет — uint16 Bits = ~0;
144 Цикл — for (;;)
151   Цикл с условием — while ((Data < DataEnd) && (((Bits = (uint16)(Bits << 1) | BitApproxTable[*Data]) & BitApproxMask) != 0))
153     Операция — Data++
156   Если (Data >= DataEnd)
158     Возвращает false
164   Объявляет — const uint8* PredictionStart = Data - MinimumWordLength + 1;
165   Если (PredictMatch(PredictMatchTable, PredictionStart, (uint32)(DataEnd - PredictionStart)))
167     Возвращает true
169   Операция — ++Data
```

<a id="sym-1238182"></a>

## FPredictMatch8::Reset

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 173 · function

```
void FPredictMatch8::Reset()
```

AST · строки 173–180

```
176 Записывает в MinimumWordLength значение sizeof(BitApproxTable[0]) * 8
178 Вызывает FMemory::Memset(BitApproxTable, 0xFF, sizeof(BitApproxTable))
179 Вызывает FMemory::Memset(PredictMatchTable, 0xFF, sizeof(PredictMatchTable))
```

<a id="sym-1238183"></a>

## FPredictMatch8::HashFn

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 183 · function

```
uint16 FPredictMatch8::HashFn(const uint16 A,const uint8 B)
```

AST · строки 183–186

```
185 Возвращает (uint16)((((uint16)(A) << 3) ^ (uint16)(B)) & (TABLE_SIZE - 1))
```

<a id="sym-1238184"></a>

## FPredictMatch8::PredictMatch

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/PM-k.h, строка 188 · function

```
bool FPredictMatch8::PredictMatch(const uint16 * RESTRICT PredictMatchTable,const uint8 * RESTRICT Data,const uint32 DataLen)
```

AST · строки 188–250

```
190 Объявляет — uint8 Bytes[8] = {};
192 Вызывает check(DataLen)
193 Выбор ветви — switch (DataLen)
195   Ветка default
196     Записывает в Bytes[7] значение Data[7]
197   Ветка 7
198     Записывает в Bytes[6] значение Data[6]
199   Ветка 6
200     Записывает в Bytes[5] значение Data[5]
201   Ветка 5
202     Записывает в Bytes[4] значение Data[4]
203   Ветка 4
204     Записывает в Bytes[3] значение Data[3]
205   Ветка 3
206     Записывает в Bytes[2] значение Data[2]
207   Ветка 2
208     Записывает в Bytes[1] значение Data[1]
209   Ветка 1
210     Записывает в Bytes[0] значение Data[0]
226 Объявляет — const uint16 Hash1 = HashFn(Bytes[0], Bytes[1]);
227 Объявляет — const uint16 Hash2 = HashFn(Hash1, Bytes[2]);
228 Объявляет — const uint16 Hash3 = HashFn(Hash2, Bytes[3]);
229 Объявляет — const uint16 Hash4 = HashFn(Hash3, Bytes[4]);
230 Объявляет — const uint16 Hash5 = HashFn(Hash4, Bytes[5]);
231 Объявляет — const uint16 Hash6 = HashFn(Hash5, Bytes[6]);
232 Объявляет — const uint16 Hash7 = HashFn(Hash6, Bytes[7]);
234 Объявляет — const uint16 AcceptBit0 = PredictMatchTable[Bytes[0]];
235 Объявляет — const uint16 AcceptBit1 = PredictMatchTable[Hash1];
236 Объявляет — const uint16 AcceptBit2 = PredictMatchTable[Hash2];
237 Объявляет — const uint16 AcceptBit3 = PredictMatchTable[Hash3];
238 Объявляет — const uint16 AcceptBit4 = PredictMatchTable[Hash4];
239 Объявляет — const uint16 AcceptBit5 = PredictMatchTable[Hash5];
240 Объявляет — const uint16 AcceptBit6 = PredictMatchTable[Hash6];
241 Объявляет — const uint16 AcceptBit7 = PredictMatchTable[Hash7];
243 Объявляет — const uint16 Bits = (AcceptBit0 & 0xC000) | (AcceptBit1 & 0x3000) | (AcceptBit2 & 0x0C00) | (AcceptBit3 & 0x0300) | (AcceptBit4 & 0x00C0) | (AcceptBit5 & 0x0030) | (AcceptBit6 & 0x000C) | (AcceptBit7 & 0x0003);
246 Объявляет — const uint16 MatchBits = ((((((((((((((Bits >> 2) | Bits) >> 2) | Bits) >> 2) | Bits) >> 2) | Bits) >> 2) | Bits) >> 2) | Bits) >> 1) | Bits);
249 Возвращает MatchBits != 0xFFFF
```

<a id="sym-1238185"></a>

## FRedirectionSummary::FRedirectionSummary

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 23 · prototype

```
FRedirectionSummary::FRedirectionSummary()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238186"></a>

## FRedirectionSummary::FRedirectionSummary

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 24 · prototype

```
FRedirectionSummary::FRedirectionSummary(FRedirectionSummary && Other)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246368)

<a id="sym-1238187"></a>

## FRedirectionSummary::operator =

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 25 · prototype

```
FRedirectionSummary & FRedirectionSummary::operator =(FRedirectionSummary && Other)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246369)

<a id="sym-1238188"></a>

## FRedirectionSummary::Add

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 27 · prototype

```
void FRedirectionSummary::Add(const FCoreRedirect & CoreRedirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246370)

<a id="sym-1238189"></a>

## FRedirectionSummary::Remove

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 28 · prototype

```
void FRedirectionSummary::Remove(const FCoreRedirect & CoreRedirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246371)

<a id="sym-1238190"></a>

## FRedirectionSummary::AddObjectRedirector

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 30 · prototype

```
void FRedirectionSummary::AddObjectRedirector(const FCoreRedirect & ObjectRedirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246372)

<a id="sym-1238191"></a>

## FRedirectionSummary::RemoveObjectRedirector

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 31 · prototype

```
void FRedirectionSummary::RemoveObjectRedirector(const FCoreRedirect & ObjectRedirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246373)

<a id="sym-1238192"></a>

## FRedirectionSummary::GetObjectRedirectHashAffectingPackage

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 33 · prototype

```
void FRedirectionSummary::GetObjectRedirectHashAffectingPackage(const FName & PackageName,FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246374)

<a id="sym-1238193"></a>

## FRedirectionSummary::GetHashAffectingPackages

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 34 · prototype

```
void FRedirectionSummary::GetHashAffectingPackages(const TConstArrayView<FName> & PackageNames,TArray<FBlake3Hash> & HashArray)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246375)

<a id="sym-1238194"></a>

## FRedirectionSummary::AppendHashGlobal

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 35 · prototype

```
void FRedirectionSummary::AppendHashGlobal(FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246376)

<a id="sym-1238195"></a>

## FRedirectionSummary::GetOnGlobalCoreRedirectAdded

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 37 · prototype

```
FCoreRedirects::FGlobalCoreRedirectAddedEvent & FRedirectionSummary::GetOnGlobalCoreRedirectAdded()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246377)

<a id="sym-1238196"></a>

## FRedirectionSummary::DebugPrintGlobalCoreRedirects

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 39 · prototype

```
void FRedirectionSummary::DebugPrintGlobalCoreRedirects() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246378)

<a id="sym-1238197"></a>

## FRedirectionSummary::FCompareRedirect::operator ()

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 44 · prototype

```
bool FRedirectionSummary::FCompareRedirect::operator ()(const FCoreRedirect & A,const FCoreRedirect & B)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246389)

<a id="sym-1238198"></a>

## FRedirectionSummary::FRedirectContainer::Add

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 49 · prototype

```
void FRedirectionSummary::FRedirectContainer::Add(FCoreRedirect && Redirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246379)

<a id="sym-1238199"></a>

## FRedirectionSummary::FRedirectContainer::Remove

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 50 · prototype

```
void FRedirectionSummary::FRedirectContainer::Remove(const FCoreRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246380)

<a id="sym-1238200"></a>

## FRedirectionSummary::FRedirectContainer::IsEmpty

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 51 · prototype

```
bool FRedirectionSummary::FRedirectContainer::IsEmpty() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246381)

<a id="sym-1238201"></a>

## FRedirectionSummary::FRedirectContainer::Empty

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 52 · prototype

```
void FRedirectionSummary::FRedirectContainer::Empty()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246382)

<a id="sym-1238202"></a>

## FRedirectionSummary::FRedirectContainer::TryAppendHashInReadLock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 53 · prototype

```
bool FRedirectionSummary::FRedirectContainer::TryAppendHashInReadLock(FBlake3 & Hasher) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246383)

<a id="sym-1238203"></a>

## FRedirectionSummary::FRedirectContainer::AppendHashInWriteLock

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 54 · prototype

```
void FRedirectionSummary::FRedirectContainer::AppendHashInWriteLock(FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246384)

<a id="sym-1238204"></a>

## FRedirectionSummary::FRedirectContainer::DebugPrint

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 55 · prototype

```
void FRedirectionSummary::FRedirectContainer::DebugPrint() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246385)

<a id="sym-1238205"></a>

## FRedirectionSummary::FRedirectContainer::CalculateHash

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 57 · prototype

```
void FRedirectionSummary::FRedirectContainer::CalculateHash()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246386)

<a id="sym-1238206"></a>

## FRedirectionSummary::FRedirectContainer::AppendHashWithoutDirtyCheck

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 58 · prototype

```
void FRedirectionSummary::FRedirectContainer::AppendHashWithoutDirtyCheck(FBlake3 & Hasher) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246387)

<a id="sym-1238207"></a>

## FRedirectionSummary::GetAffectedPackages

Source/Runtime/CoreUObject/Internal/UObject/CoreRedirects/RedirectionSummary.h, строка 66 · prototype

```
TArray<FName,TInlineAllocator<2>> FRedirectionSummary::GetAffectedPackages(const FCoreRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246388)

<a id="sym-1238208"></a>

## UE::Private::IClassReinstancer::~IClassReinstancer

Source/Runtime/CoreUObject/Internal/UObject/IClassReinstancer.h, строка 10 · prototype

```
UE::Private::IClassReinstancer::~IClassReinstancer()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238209"></a>

## UE::Private::IClassReinstancer::DoReinstance

Source/Runtime/CoreUObject/Internal/UObject/IClassReinstancer.h, строка 11 · prototype

```
void UE::Private::IClassReinstancer::DoReinstance(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1238210"></a>

## UE::Private::CreateClassReinstancer

Source/Runtime/CoreUObject/Internal/UObject/IClassReinstancer.h, строка 14 · prototype

```
TUniquePtr<IClassReinstancer> UE::Private::CreateClassReinstancer(TArray<UClass * > & InOutClasses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238211"></a>

## FImportExportCollector::FImportExportCollector

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 21 · prototype

```
FImportExportCollector::FImportExportCollector(UPackage * InRootPackage)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243826)

<a id="sym-1238212"></a>

## FImportExportCollector::AddExportToIgnore

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 28 · prototype

```
void FImportExportCollector::AddExportToIgnore(UObject * Export)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243828)

Комментарий исходника

```
Mark that a given export (e.g. the export that is doing the collecting) should not be explored
if encountered again. Prevents infinite recursion when the collector is constructed and called during
Serialize.
```

<a id="sym-1238213"></a>

## FImportExportCollector::SerializeObjectAndReferencedExports

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 33 · prototype

```
void FImportExportCollector::SerializeObjectAndReferencedExports(UObject * RootObject)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243829)

Комментарий исходника

```
Serialize the given object, following its object references to find other imports and exports,
and recursively serialize any new exports that it references.
```

<a id="sym-1238214"></a>

## FImportExportCollector::Reset

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 35 · prototype

```
void FImportExportCollector::Reset()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243827)

Комментарий исходника

```
Restore the collector to empty.
```

<a id="sym-1238215"></a>

## FImportExportCollector::GetExports

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 36 · prototype

```
TArray<UObject * > FImportExportCollector::GetExports() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238224)

<a id="sym-1238216"></a>

## FImportExportCollector::GetImports

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 37 · prototype

```
const TMap<FSoftObjectPath,ESoftObjectPathCollectType> & FImportExportCollector::GetImports() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238225)

<a id="sym-1238217"></a>

## FImportExportCollector::GetImportedPackages

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 38 · prototype

```
const TMap<FName,ESoftObjectPathCollectType> & FImportExportCollector::GetImportedPackages() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238226)

<a id="sym-1238218"></a>

## FImportExportCollector::SetCallbackIsEditorOnlyObjectAllowed

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 44 · prototype

```
void FImportExportCollector::SetCallbackIsEditorOnlyObjectAllowed(TFunction<bool (const UObject *)> InCallback)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238227)

Комментарий исходника

```
By default, when this->IsFilterEditorOnly, exports that are EditorOnly exports are not serialized
to look for imports or other exports, and EditorOnly imports are not recorded. But the caller can
override this and allow some of them to be serialized.
```

<a id="sym-1238219"></a>

## FImportExportCollector::operator <<

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 46 · prototype

```
FArchive & FImportExportCollector::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243830)

<a id="sym-1238220"></a>

## FImportExportCollector::operator <<

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 47 · prototype

```
FArchive & FImportExportCollector::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243831)

<a id="sym-1238221"></a>

## FImportExportCollector::AddImport

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 50 · prototype

```
void FImportExportCollector::AddImport(const FSoftObjectPath & Path,ESoftObjectPathCollectType CollectType)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243832)

<a id="sym-1238222"></a>

## FImportExportCollector::Union

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 51 · prototype

```
ESoftObjectPathCollectType FImportExportCollector::Union(ESoftObjectPathCollectType A,ESoftObjectPathCollectType B)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243833)

<a id="sym-1238223"></a>

## FImportExportCollector::CachedIsEditorOnlyObject

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 52 · prototype

```
bool FImportExportCollector::CachedIsEditorOnlyObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243834)

<a id="sym-1238224"></a>

## FImportExportCollector::GetExports

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 75 · function

```
TArray<UObject * > FImportExportCollector::GetExports() const
```

AST · строки 75–86

```
77 Объявляет — TArray<UObject*> Exports;
78 Перебор — for (const TPair<UObject*, EVisitResult>& Pair : Visited)
80   Если (Pair.Value == EVisitResult::Export)
82     Вызывает Exports.Add(Pair.Key)
85 Возвращает Exports
```

<a id="sym-1238225"></a>

## FImportExportCollector::GetImports

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 88 · function

```
const TMap<FSoftObjectPath,ESoftObjectPathCollectType> & FImportExportCollector::GetImports() const
```

Границы Ctags · строки 88–91

```
90 Возвращает Imports
```

<a id="sym-1238226"></a>

## FImportExportCollector::GetImportedPackages

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 93 · function

```
const TMap<FName,ESoftObjectPathCollectType> & FImportExportCollector::GetImportedPackages() const
```

Границы Ctags · строки 93–96

```
95 Возвращает ImportedPackages
```

<a id="sym-1238227"></a>

## FImportExportCollector::SetCallbackIsEditorOnlyObjectAllowed

Source/Runtime/CoreUObject/Internal/UObject/ImportExportCollector.h, строка 98 · function

```
void FImportExportCollector::SetCallbackIsEditorOnlyObjectAllowed(TFunction<bool (const UObject *)> InCallback)
```

AST · строки 98–101

```
100 Записывает в CallbackIsEditorOnlyObjectAllowed значение MoveTemp(InCallback)
```

<a id="sym-1238228"></a>

## UE::IsInstanceDataObjectSupportEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 29 · prototype

```
UE_API bool UE::IsInstanceDataObjectSupportEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243868)

Комментарий исходника

```
Query if InstanceDataObject support is available generally.
```

<a id="sym-1238229"></a>

## UE::IsInstanceDataObjectSupportEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 31 · prototype

```
UE_API bool UE::IsInstanceDataObjectSupportEnabled(const UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243877)

Комментарий исходника

```
Query if InstanceDataObject support is enabled for a specific object.
```

<a id="sym-1238230"></a>

## UE::IsInstanceDataObjectSupportEnabledForGC

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 33 · prototype

```
UE_API bool UE::IsInstanceDataObjectSupportEnabledForGC(const UClass * Class)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243876)

Комментарий исходника

```
Query if InstanceDataObject support is enabled for garbage collection for a specific class.
```

<a id="sym-1238231"></a>

## UE::IsUninitializedAlertUIEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 35 · prototype

```
UE_API bool UE::IsUninitializedAlertUIEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243869)

Комментарий исходника

```
Query if uninitialized alert UI is enabled *
```

<a id="sym-1238232"></a>

## UE::IsInstanceDataObjectImpersonationEnabledOnSave

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 37 · prototype

```
UE_API bool UE::IsInstanceDataObjectImpersonationEnabledOnSave(const UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243870)

Комментарий исходника

```
Query if InstanceDataObjects should be saved instead of instances.
```

<a id="sym-1238233"></a>

## UE::IsInstanceDataObjectArchetypeChainEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 39 · prototype

```
UE_API bool UE::IsInstanceDataObjectArchetypeChainEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243871)

Комментарий исходника

```
Query if InstanceDataObjects should be constructed using an archetype chain.
```

<a id="sym-1238234"></a>

## UE::IsInstanceDataObjectPlaceholderObjectSupportEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 41 · prototype

```
UE_API bool UE::IsInstanceDataObjectPlaceholderObjectSupportEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243872)

Комментарий исходника

```
Query if InstanceDataObjects should impose placeholder objects for missing types.
```

<a id="sym-1238235"></a>

## UE::IsInstanceDataObjectOuterChainEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 43 · prototype

```
UE_API bool UE::IsInstanceDataObjectOuterChainEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243873)

Комментарий исходника

```
Query if InstanceDataObjects of subobjects should be outered to the parent object's IDO
```

<a id="sym-1238236"></a>

## UE::StructContainsLooseProperties

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 45 · prototype

```
UE_API bool UE::StructContainsLooseProperties(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243885)

<a id="sym-1238237"></a>

## UE::StructIsInstanceDataObjectStruct

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 46 · prototype

```
UE_API bool UE::StructIsInstanceDataObjectStruct(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243886)

<a id="sym-1238238"></a>

## UE::IsPropertyLoose

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 49 · prototype

```
UE_API bool UE::IsPropertyLoose(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243899)

Комментарий исходника

```
@return Whether the property's has the "LooseProperty" MetaData
```

<a id="sym-1238239"></a>

## UE::IsSerializingUnknownData

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 51 · prototype

```
UE_API bool UE::IsSerializingUnknownData(const FArchive & Archive,const FProperty * InProperty=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243900)

Комментарий исходника

```
@return Whether the provided property's or any properties in the archive serialization chain has the "LooseProperty" MetaData
```

<a id="sym-1238240"></a>

## UE::CanCreatePropertyBagPlaceholderTypeForImportClass

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 54 · prototype

```
bool UE::CanCreatePropertyBagPlaceholderTypeForImportClass(const UClass * ClassKind,const UE::Serialization::Private::FImportTypeHierarchy * ImportTypeHierarchy)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243879)

Комментарий исходника

```
Query if placeholder support is enabled for a specific import class type.
```

<a id="sym-1238241"></a>

## UE::CanCreatePropertyBagPlaceholderForType

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 56 · prototype

```
bool UE::CanCreatePropertyBagPlaceholderForType(const UClass * ClassKind,const UStruct * Type)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243880)

Комментарий исходника

```
Query if placeholder support is enabled for a specific type.
```

<a id="sym-1238242"></a>

## UE::CanCreatePropertyBagPlaceholderSuperType

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 59 · prototype

```
bool UE::CanCreatePropertyBagPlaceholderSuperType(const UE::Serialization::Private::FTypeResource & SuperType)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243882)

Комментарий исходника

```
Query if a given type can serve as a super-type for a placeholder type.
```

<a id="sym-1238243"></a>

## UE::CanCreatePropertyBagPlaceholderSuperType

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 60 · prototype

```
UE_API bool UE::CanCreatePropertyBagPlaceholderSuperType(const UStruct * SuperType)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243883)

<a id="sym-1238244"></a>

## UE::IsClassOfInstanceDataObjectClass

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 63 · prototype

```
UE_API bool UE::IsClassOfInstanceDataObjectClass(const UStruct * Class)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243884)

Комментарий исходника

```
Helper to check if a class is an IDO class.
```

<a id="sym-1238245"></a>

## UE::GetTemplateForInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 66 · prototype

```
UE_API UObject * UE::GetTemplateForInstanceDataObject(const UObject * Instance,const UObject * InstanceArchetype,const UClass * InstanceDataObjectClass)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243909)

Комментарий исходника

```
When Archetype chains are enabled, find or construct an object of a matching InstanceDataObjectClass with the data in InstanceArchetype
```

<a id="sym-1238246"></a>

## UE::CreateInstanceDataObjectClass

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 69 · prototype

```
UClass * UE::CreateInstanceDataObjectClass(const FPropertyPathNameTree * PropertyTree,const FUnknownEnumNames * EnumNames,UClass * OwnerClass,UObject * Outer)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243913)

Комментарий исходника

```
Generate a UClass that contains the union of the properties of PropertyTree and OwnerClass.
```

<a id="sym-1238247"></a>

## UE::IsInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 72 · prototype

```
UE_API bool UE::IsInstanceDataObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243916)

Комментарий исходника

```
Returns whether the object is an IDO.
```

<a id="sym-1238248"></a>

## UE::CreateInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 84 · prototype

```
UE_API UObject * UE::CreateInstanceDataObject(UObject * Owner)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243917)

Комментарий исходника

```
Creates an IDO for Owner and serializes it from Archive.

USE THE OVERLOAD TAKING AN ARCHIVE IF UNKNOWN PROPERTY VALUES ARE REQUIRED!

Creates an IDO class containing the union of the fields in Owner and any associated unknown property tree.

@param Owner   Object from which to construct an InstanceDataObject.
@return The InstanceDataObject for Owner.
```

<a id="sym-1238249"></a>

## UE::CreateInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 97 · prototype

```
UE_API UObject * UE::CreateInstanceDataObject(UObject * Owner,FArchive & Ar,int64 StartOffset,int64 EndOffset)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243918)

Комментарий исходника

```
Creates an IDO for Owner and serializes it from Archive.

Creates an IDO class containing the union of the fields in Owner and any associated unknown property tree.

@param Owner   Object from which to construct an InstanceDataObject.
@param Archive   Archive from which to serialize script properties for the object.
@param StartOffset   Offset to seek Archive to before serializing script properties for the object.
@param EndOffset   Offset to expect Archive to be at after serializing script properties for the object.
@return The InstanceDataObject for Owner.
```

<a id="sym-1238250"></a>

## UE::ResolveInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataObjectUtils.h, строка 100 · prototype

```
UE_API UObject * UE::ResolveInstanceDataObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243919)

Комментарий исходника

```
Returns the IDO for the object if it has one, otherwise returns the object.
```

<a id="sym-1238251"></a>

## UE::FInstanceDataTransformSet::FOperation::operator ()

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 43 · prototype

```
ETransformResult UE::FInstanceDataTransformSet::FOperation::operator ()(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner,const FPropertyPathName & BasePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1238252"></a>

## UE::FInstanceDataTransformSet::FOperation::operator ()

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 44 · prototype

```
ETransformResult UE::FInstanceDataTransformSet::FOperation::operator ()(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243941)

<a id="sym-1238253"></a>

## UE::FInstanceDataTransforms::Get

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 58 · prototype

```
FInstanceDataTransforms & UE::FInstanceDataTransforms::Get()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243942)

<a id="sym-1238254"></a>

## UE::FInstanceDataTransforms::PatchInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 60 · prototype

```
TObjectPtr<UObject> UE::FInstanceDataTransforms::PatchInstanceDataObject(TNotNull<UObject * > IDO,TNotNull<UObject * > Owner)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243943)

<a id="sym-1238255"></a>

## UE::FInstanceDataTransforms::GetTransformSet

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 62 · prototype

```
FInstanceDataTransformSet UE::FInstanceDataTransforms::GetTransformSet(UStruct & ClassOrStruct)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243944)

<a id="sym-1238256"></a>

## UE::FInstanceDataTransforms::ApplyTransformSet

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 63 · prototype

```
TObjectPtr<UObject> UE::FInstanceDataTransforms::ApplyTransformSet(const FInstanceDataTransformSet & TransformSet,TNotNull<UObject * > IDO,TNotNull<UObject * > Owner)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243945)

<a id="sym-1238257"></a>

## UE::FInstanceDataTransforms::SaveTransformSet

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 64 · prototype

```
void UE::FInstanceDataTransforms::SaveTransformSet(const FInstanceDataTransformSet & TransformSet)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243946)

<a id="sym-1238258"></a>

## UE::FInstanceDataTransforms::IsSerializationEnabled

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 66 · prototype

```
bool UE::FInstanceDataTransforms::IsSerializationEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243947)

<a id="sym-1238259"></a>

## UE::FInstanceDataTransforms::FindTransformsInternal

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 70 · prototype

```
const FInstanceDataTransformSet * UE::FInstanceDataTransforms::FindTransformsInternal(const FTopLevelAssetPath & StructPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243948)

<a id="sym-1238260"></a>

## UE::FInstanceDataTransforms::FindTransformsInternal

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 71 · prototype

```
const FInstanceDataTransformSet * UE::FInstanceDataTransforms::FindTransformsInternal(const TNotNull<UStruct * > Struct)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243949)

<a id="sym-1238261"></a>

## UE::FInstanceDataTransforms::ReadConfigFile

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 73 · prototype

```
void UE::FInstanceDataTransforms::ReadConfigFile(const FString & ConfigFilepath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243950)

<a id="sym-1238262"></a>

## UE::FInstanceDataTransforms::RegisterOperation

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 76 · prototype

```
void UE::FInstanceDataTransforms::RegisterOperation(FStringView Name,FTransformFunction Function)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243951)

<a id="sym-1238263"></a>

## UE::FInstanceDataTransforms::PatchClass

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 78 · prototype

```
void UE::FInstanceDataTransforms::PatchClass(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243952)

<a id="sym-1238264"></a>

## UE::FInstanceDataTransforms::PatchStructs

Source/Runtime/CoreUObject/Internal/UObject/InstanceDataTransforms.h, строка 79 · prototype

```
void UE::FInstanceDataTransforms::PatchStructs(TObjectPtr<UObject> & IDO,TObjectPtr<UObject> & Owner)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243953)

<a id="sym-1238265"></a>

## UE::LinkerLoad::GetPropertyImportLoadBehavior

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 23 · prototype

```
EImportBehavior UE::LinkerLoad::GetPropertyImportLoadBehavior(const FObjectImport & Import,const FLinkerLoad & LinkerLoad)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244283)

<a id="sym-1238266"></a>

## UE::LinkerLoad::TryLazyImport

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 32 · prototype

```
bool UE::LinkerLoad::TryLazyImport(const IAssetRegistryInterface & AssetRegistry,const FObjectImport & Import,const FLinkerLoad & LinkerLoad,FObjectPtr & ObjectPtr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244287)

Комментарий исходника

```
@brief tries to lazy load an imported FObjectPtr

@param AssetRegistry to see if import exists
@param Import to try to lazy load
@param LinkerLoad for the Import
@param ObjectPtr out parameter
@return true if import was lazy loaded otherwise false
```

<a id="sym-1238267"></a>

## UE::LinkerLoad::CanLazyImport

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 40 · prototype

```
bool UE::LinkerLoad::CanLazyImport(const IAssetRegistryInterface & AssetRegistry,const FObjectImport & Import,const FLinkerLoad & LinkerLoad)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244286)

Комментарий исходника

```
@brief determines if an import can be lazy loaded

@param AssetRegistry to see if import exists
@param Import to try to lazy load
@param LinkerLoad for the Import
@return true if import can be lazy loaded otherwise false
```

<a id="sym-1238268"></a>

## UE::LinkerLoad::TryLazyLoad

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 48 · prototype

```
bool UE::LinkerLoad::TryLazyLoad(const UClass & Class,const FSoftObjectPath & ObjectPath,TObjectPtr<UObject> & OutObjectPtr)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244288)

Комментарий исходника

```
@brief tries to resolve an object path to a lazy loaded TObjectPtr

@param Class type of the object that will be resolved
@param ObjectPath object path of to resolve
@param OutObjectPtr out parameter
@return true if was lazy loaded otherwise false
```

<a id="sym-1238269"></a>

## UE::LinkerLoad::FindLoadBehavior

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 52 · prototype

```
EImportBehavior UE::LinkerLoad::FindLoadBehavior(const UClass & Class)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244282)

Комментарий исходника

```
@brief Finds LoadBehavior meta data recursively
@return Eager by default in not found
```

<a id="sym-1238270"></a>

## UE::LinkerLoad::IsImportLazyLoadEnabled

Source/Runtime/CoreUObject/Internal/UObject/LinkerLoadImportBehavior.h, строка 55 · prototype

```
bool UE::LinkerLoad::IsImportLazyLoadEnabled()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244289)

Комментарий исходника

```
@brief returns true if lazy load imports is enabled via command line or config
```

<a id="sym-1238271"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 22 · prototype

```
UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable(TOptional<EAllowSetNullOnNonNullableBehavior> InBehavior)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244496)

Комментарий исходника

```
If set, InBehavior will adjust later code in stack to adopt the behavior
If not set, prevailing behavior is preserved
```

<a id="sym-1238272"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::~FScopedSetNullOnNonNullable

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 23 · prototype

```
UE::CoreUObject::FScopedSetNullOnNonNullable::~FScopedSetNullOnNonNullable()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244497)

<a id="sym-1238273"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::GetBehavior

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 25 · prototype

```
EAllowSetNullOnNonNullableBehavior UE::CoreUObject::FScopedSetNullOnNonNullable::GetBehavior() const
```

[Разбор связанной реализации](symbols-1245.md#sym-1244498)

<a id="sym-1238274"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 28 · prototype

```
UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable(const FScopedSetNullOnNonNullable &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238275"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 29 · prototype

```
UE::CoreUObject::FScopedSetNullOnNonNullable::FScopedSetNullOnNonNullable(FScopedSetNullOnNonNullable &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238276"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::operator =

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 30 · prototype

```
FScopedSetNullOnNonNullable & UE::CoreUObject::FScopedSetNullOnNonNullable::operator =(const FScopedSetNullOnNonNullable &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238277"></a>

## UE::CoreUObject::FScopedSetNullOnNonNullable::operator =

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 31 · prototype

```
FScopedSetNullOnNonNullable & UE::CoreUObject::FScopedSetNullOnNonNullable::operator =(FScopedSetNullOnNonNullable &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238278"></a>

## UE::CoreUObject::AllowSetNullOnNonNullableBehavior

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 42 · prototype

```
EAllowSetNullOnNonNullableBehavior UE::CoreUObject::AllowSetNullOnNonNullableBehavior()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244499)

Комментарий исходника

```
Thread local, set with FScopedSetNullOnNonNullable
If true, will allow setting null on a NonNullable property
Some cases in editor deserialization requires null to be set on NonNull properties
Example: deserializing a previously null value to NonNullable property from the transaction buffer for Undo/Redo
```

<a id="sym-1238279"></a>

## UE::CoreUObject::AllowSetNullOnNonNullableBehavior

Source/Runtime/CoreUObject/Internal/UObject/NonNullPropertyUtils.h, строка 44 · function

```
EAllowSetNullOnNonNullableBehavior UE::CoreUObject::AllowSetNullOnNonNullableBehavior()
```

AST · строки 44–47

```
46 Возвращает EAllowSetNullOnNonNullableBehavior::Disabled
```

<a id="sym-1238280"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageRelocation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Category to use for the log related to the relocation
```

<a id="sym-1238281"></a>

## UE::Package::Relocation::Private::ShouldApplyRelocation

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 40 · prototype

```
bool UE::Package::Relocation::Private::ShouldApplyRelocation(const FPackageFileSummary & PackageSummary,FStringView LoadedPackageName,FPackageRelocationContext & OutPackageRelocationContext)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245175)

Комментарий исходника

```
Determine if we should relocate the package or not.
Populate the context for the relocation functions if the package should be relocated

Note: Keep the package summary and the source of LoadedPackageName StringView in memory as the OutPackageRelocationContext use a view on the data of these arguments
```

<a id="sym-1238282"></a>

## UE::Package::Relocation::Private::TryRelocateReference

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 58 · prototype

```
bool UE::Package::Relocation::Private::TryRelocateReference(const FPackageRelocationContext & InPackageRelocationContext,FStringView InPackageNameToRelocate,FStringBuilderBase & OutNewLocation)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245176)

Комментарий исходника

```
Try to relocate a package name with the same relative pathing from the current package path as from the original package path
i.e.
OriginalPackagePath: /Game/Folder/
CurrentPackagePath: /Game/OtherFolder/SubFolder/
Example 1:
InPackageNameToRelocate: /Game/Folder/Sub/Asset
OutNewLocation: /Game/OtherFolder/SubFolder/Sub/Asset
Example 2:
InPackageNameToRelocate: /Game/OtherAsset
OutNewLocation: /Game/OtherFolder/OtherAsset
@param InPackageRelocationContext The context used for the relocation of the loaded asset
@param InPackageNameToRelocate The package name we want to remap relative to the current location
@param OutNewLocation The relocated package name.
@return True If the package need to be relocated.
```

<a id="sym-1238283"></a>

## UE::Package::Relocation::Private::ApplyRelocationToObjectImportMap

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 60 · prototype

```
void UE::Package::Relocation::Private::ApplyRelocationToObjectImportMap(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FObjectImport> ImportMapView)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245177)

<a id="sym-1238284"></a>

## UE::Package::Relocation::Private::ApplyRelocationToSoftObjectArray

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 62 · prototype

```
void UE::Package::Relocation::Private::ApplyRelocationToSoftObjectArray(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FSoftObjectPath> SoftObjectPaths)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245178)

<a id="sym-1238285"></a>

## UE::Package::Relocation::Private::ApplyRelocationToNameArray

Source/Runtime/CoreUObject/Internal/UObject/PackageRelocation.h, строка 64 · prototype

```
void UE::Package::Relocation::Private::ApplyRelocationToNameArray(const FPackageRelocationContext & InPackageRelocationContext,TArrayView<FName> PackageNames)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245179)

<a id="sym-1238286"></a>

## UE::FPropertyBagRepository::FPropertyBagAssociationData::Destroy

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 48 · prototype

```
void UE::FPropertyBagRepository::FPropertyBagAssociationData::Destroy()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245550)

<a id="sym-1238287"></a>

## UE::FPropertyBagRepository::FPropertyBagRepository

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 68 · prototype

```
UE::FPropertyBagRepository::FPropertyBagRepository()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245551)

<a id="sym-1238288"></a>

## UE::FPropertyBagRepository::FPropertyBagRepository

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 71 · prototype

```
UE::FPropertyBagRepository::FPropertyBagRepository(const FPropertyBagRepository &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238289"></a>

## UE::FPropertyBagRepository::operator =

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 72 · prototype

```
FPropertyBagRepository & UE::FPropertyBagRepository::operator =(const FPropertyBagRepository &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238290"></a>

## UE::FPropertyBagRepository::Get

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 75 · prototype

```
FPropertyBagRepository & UE::FPropertyBagRepository::Get()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245552)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1238291"></a>

## UE::FPropertyBagRepository::ShrinkMaps

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 78 · prototype

```
void UE::FPropertyBagRepository::ShrinkMaps()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245577)

Комментарий исходника

```
Reclaim space - TODO: Hook up to GC.
```

<a id="sym-1238292"></a>

## UE::FPropertyBagRepository::CreateInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 95 · prototype

```
UObject * UE::FPropertyBagRepository::CreateInstanceDataObject(UObject * Owner,FArchive & Archive,int64 StartOffset,int64 EndOffset,bool bIsArchetype=false)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245576)

Комментарий исходника

```
Instantiate an InstanceDataObject object for the owner and serialize it from the archive.

Creates an InstanceDataObject class containing the union of the fields in the owner and its associated
unknown property tree.

@param Owner			Object from which to construct an InstanceDataObject.
@param Archive		Archive from which to serialize script properties for the object.
@param StartOffset	Offset to seek Archive to before serializing script properties for the object.
@param EndOffset		Offset to expect the Archive to be at after serializing script properties for the object.
@param bIsArchetype	True if the IDO is to be treated as an archetype even when RF_ArchetypeObject is not set.
@return				The InstanceDataObject object, UClass derived from associated unknown property tree.
```

<a id="sym-1238293"></a>

## UE::FPropertyBagRepository::ReinstanceWithCachedUnknownPropertyTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 98 · prototype

```
UObject * UE::FPropertyBagRepository::ReinstanceWithCachedUnknownPropertyTree(UObject * Owner)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245575)

Комментарий исходника

```
Replace an existing Ido with a new one who's class is generated from the cached unknown property tree
```

<a id="sym-1238294"></a>

## UE::FPropertyBagRepository::PostLoadInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 101 · prototype

```
void UE::FPropertyBagRepository::PostLoadInstanceDataObject(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245562)

Комментарий исходника

```
called at the end of postload to copy data from Owner to its IDO
```

<a id="sym-1238295"></a>

## UE::FPropertyBagRepository::DestroyOuterBag

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 105 · prototype

```
void UE::FPropertyBagRepository::DestroyOuterBag(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245563)

Комментарий исходника

```
TODO: Restrict property bag  destruction to within UObject::BeginDestroy() & FPropertyBagProperty destructor.
Removes bag, InstanceDataObject, and all associated data for this object.
```

<a id="sym-1238296"></a>

## UE::FPropertyBagRepository::ReassociateObjects

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 111 · prototype

```
void UE::FPropertyBagRepository::ReassociateObjects(const TMap<UObject *,UObject * > & ReplacedObjects)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245553)

Комментарий исходника

```
ReassociateObjects
@param ReplacedObjects - old/new owner object pairs. Reassigns InstanceDataObjects/bags to the new owner.
```

<a id="sym-1238297"></a>

## UE::FPropertyBagRepository::PostEditChangeChainProperty

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 113 · prototype

```
void UE::FPropertyBagRepository::PostEditChangeChainProperty(UObject * Object,const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245560)

<a id="sym-1238298"></a>

## UE::FPropertyBagRepository::RequiresFixup

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 121 · prototype

```
bool UE::FPropertyBagRepository::RequiresFixup(const UObject * Object,bool bIncludeOuter=false) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245564)

Комментарий исходника

```
RequiresFixup - test if InstanceDataObject properties perfectly match object instance properties. This is necessary for the object to be published in UEFN.    
@param Object		- Object to test.
@param bIncludeOuter - Include the outer objects in the check.
@return				- Does the object's InstanceDataObject, or optionally any of its outer objects, contain any loose properties requiring user fixup before the object may be published?
```

<a id="sym-1238299"></a>

## UE::FPropertyBagRepository::RequiresFixup

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 128 · prototype

```
bool UE::FPropertyBagRepository::RequiresFixup(const UObject * Object,const FPropertyPathName & Path) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245566)

Комментарий исходника

```
Return true if the object has an unknown property at the provided path
@param Object - object to test
@param Path - the specific property path to look up and check for an unknown property
```

<a id="sym-1238300"></a>

## UE::FPropertyBagRepository::HasInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 131 · prototype

```
bool UE::FPropertyBagRepository::HasInstanceDataObject(const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245568)

Комментарий исходника

```
Accessors
```

<a id="sym-1238301"></a>

## UE::FPropertyBagRepository::FindInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 132 · prototype

```
UObject * UE::FPropertyBagRepository::FindInstanceDataObject(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245569)

<a id="sym-1238302"></a>

## UE::FPropertyBagRepository::FindInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 133 · prototype

```
const UObject * UE::FPropertyBagRepository::FindInstanceDataObject(const UObject * Owner) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245570)

<a id="sym-1238303"></a>

## UE::FPropertyBagRepository::FindNestedInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 134 · prototype

```
void UE::FPropertyBagRepository::FindNestedInstanceDataObject(const UObject * Owner,bool bRequiresFixupOnly,TFunctionRef<void (UObject *)> Callback)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245571)

<a id="sym-1238304"></a>

## UE::FPropertyBagRepository::AddReferencedInstanceDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 135 · prototype

```
UE_INTERNAL void UE::FPropertyBagRepository::AddReferencedInstanceDataObject(const UObject * Owner,FReferenceCollector & Collector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238305"></a>

## UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 137 · prototype

```
UObject * UE::FPropertyBagRepository::FindFirstInstanceThatNeedsFixup(const UClass * Class)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245590)

<a id="sym-1238306"></a>

## UE::FPropertyBagRepository::FindInstanceForDataObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 139 · prototype

```
const UObject * UE::FPropertyBagRepository::FindInstanceForDataObject(const UObject * InstanceDataObject) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245574)

<a id="sym-1238307"></a>

## UE::FPropertyBagRepository::GatherStats

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 150 · prototype

```
UE_INTERNAL void UE::FPropertyBagRepository::GatherStats(FPropertyBagRepositoryStats & Stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238308"></a>

## UE::FPropertyBagRepository::DumpIDOs

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 153 · prototype

```
UE_INTERNAL void UE::FPropertyBagRepository::DumpIDOs(FOutputDevice & OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238309"></a>

## UE::FPropertyBagRepository::DumpPropertyBagPlaceholderTypes

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 154 · prototype

```
UE_INTERNAL void UE::FPropertyBagRepository::DumpPropertyBagPlaceholderTypes(FOutputDevice & OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238310"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderType

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 157 · prototype

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(const UStruct * Type)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245578)

Комментарий исходника

```
query for whether or not the given struct/class is a placeholder type
```

<a id="sym-1238311"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 159 · prototype

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245579)

Комментарий исходника

```
query for whether or not the given object was created as a placeholder type
```

<a id="sym-1238312"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 161 · prototype

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245587)

Комментарий исходника

```
query for whether or not creating property bag placeholder objects should be allowed
```

<a id="sym-1238313"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 163 · prototype

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(EPlaceholderObjectFeature Feature)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245588)

Комментарий исходника

```
query for whether or not a specific property bag placeholder object feature is enabled
```

<a id="sym-1238314"></a>

## UE::FPropertyBagRepository::CreatePropertyBagPlaceholderType

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 178 · prototype

```
UStruct * UE::FPropertyBagRepository::CreatePropertyBagPlaceholderType(UObject * Outer,UClass * Class,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags,UStruct * SuperStruct=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245589)

Комментарий исходника

```
Create a new placeholder type object to swap in for a missing class/struct. An object of
this type will be associated with a property bag when serialized so it doesn't lose data.

@param Outer			Scope at which to create the placeholder type object (e.g. UPackage).
@param Class			Type object class (or derivative type). For example, UClass::StaticClass().
@param Name			Optional object name. If not specified, a unique object name will be created.
@param Flags			Additional object flags. These will be appended to the default set of type object flags.
					(Note: All placeholder types are transient by definition and internally default to 'RF_Transient'.)
@param SuperStruct	Optional super type. By default, placeholder types are derivatives of UObject (NULL implies default).

@return A reference to a new placeholder type object.
```

<a id="sym-1238315"></a>

## UE::FPropertyBagRepository::CreatePropertyBagPlaceholderClass

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 180 · function

```
UClass * UE::FPropertyBagRepository::CreatePropertyBagPlaceholderClass(UObject * Outer,UClass * Class,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

AST · строки 180–183

```
182 Возвращает Cast<UClass>(CreatePropertyBagPlaceholderType(Outer, Class, Name, Flags, T::StaticClass()))
```

<a id="sym-1238316"></a>

## UE::FPropertyBagRepository::Lock

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 186 · function

```
void UE::FPropertyBagRepository::Lock() const
```

Передаёт управление CriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–186

```
186 Вызывает CriticalSection.Lock()
```

<a id="sym-1238317"></a>

## UE::FPropertyBagRepository::Unlock

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 187 · function

```
void UE::FPropertyBagRepository::Unlock() const
```

Передаёт управление CriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает CriticalSection.Unlock()
```

<a id="sym-1238318"></a>

## UE::FPropertyBagRepository::RemoveAssociationUnsafe

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 192 · prototype

```
bool UE::FPropertyBagRepository::RemoveAssociationUnsafe(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245567)

Комментарий исходника

```
Delete owner reference and disassociate all data. Returns success.
```

<a id="sym-1238319"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderType

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 198 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(const UStruct * Type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1238320"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 200 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObject(const UObject * Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–200

```
200 Возвращает false
```

<a id="sym-1238321"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 202 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectSupportEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1238322"></a>

## UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled

Source/Runtime/CoreUObject/Internal/UObject/PropertyBagRepository.h, строка 204 · function

```
bool UE::FPropertyBagRepository::IsPropertyBagPlaceholderObjectFeatureEnabled(EPlaceholderObjectFeature Feature)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1238323"></a>

## UE::FPropertyPathNameTree::operator ==

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 32 · function

```
bool UE::FPropertyPathNameTree::operator ==(const FKey & Lhs,const FKey & Rhs)
```

AST · строки 32–35

```
34 Возвращает Lhs.Name == Rhs.Name && Lhs.Type == Rhs.Type
```

<a id="sym-1238324"></a>

## UE::FPropertyPathNameTree::operator <

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 37 · function

```
bool UE::FPropertyPathNameTree::operator <(const FKey & Lhs,const FKey & Rhs)
```

AST · строки 37–44

```
39 Если (int32 Compare = Lhs.Name.Compare(Rhs.Name))
41   Возвращает Compare < 0
43 Возвращает Lhs.Type < Rhs.Type
```

<a id="sym-1238325"></a>

## UE::FPropertyPathNameTree::GetTypeHash

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 46 · function

```
uint32 UE::FPropertyPathNameTree::GetTypeHash(const FKey & Key)
```

AST · строки 46–49

```
48 Возвращает HashCombineFast(GetTypeHash(Key.Name), GetTypeHash(Key.Type))
```

<a id="sym-1238326"></a>

## UE::FPropertyPathNameTree::AppendHash

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 51 · function

```
void UE::FPropertyPathNameTree::AppendHash(FBlake3 & Builder,const FKey & Key)
```

AST · строки 51–55

```
53 Вызывает DispatchAppendHash(Builder, Key.Name)
54 Вызывает DispatchAppendHash(Builder, Key.Type)
```

<a id="sym-1238327"></a>

## UE::FPropertyPathNameTree::FConstNode::operator bool

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 68 · function

```
UE::FPropertyPathNameTree::FConstNode::operator bool() const
```

Границы Ctags · строки 68–68

```
68 Возвращает !!Value
```

<a id="sym-1238328"></a>

## UE::FPropertyPathNameTree::FConstNode::GetSubTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 69 · function

```
const FPropertyPathNameTree * UE::FPropertyPathNameTree::FConstNode::GetSubTree() const
```

AST · строки 69–69

```
69 Возвращает Value ? Value->SubTree.Get() : nullptr
```

<a id="sym-1238329"></a>

## UE::FPropertyPathNameTree::FConstNode::GetTag

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 70 · function

```
const FPropertyTag * UE::FPropertyPathNameTree::FConstNode::GetTag() const
```

AST · строки 70–70

```
70 Возвращает Value && !Value->Tag.Name.IsNone() ? &Value->Tag : nullptr
```

<a id="sym-1238330"></a>

## UE::FPropertyPathNameTree::FNode::GetSubTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 77 · function

```
FPropertyPathNameTree * UE::FPropertyPathNameTree::FNode::GetSubTree()
```

AST · строки 77–77

```
77 Возвращает const_cast<FPropertyPathNameTree*>(FConstNode::GetSubTree())
```

<a id="sym-1238331"></a>

## UE::FPropertyPathNameTree::FNode::GetTag

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 78 · function

```
FPropertyTag * UE::FPropertyPathNameTree::FNode::GetTag()
```

AST · строки 78–78

```
78 Возвращает const_cast<FPropertyTag*>(FConstNode::GetTag())
```

<a id="sym-1238332"></a>

## UE::FPropertyPathNameTree::FNode::SetTag

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 79 · prototype

```
UE_API void UE::FPropertyPathNameTree::FNode::SetTag(const FPropertyTag & Tag)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246029)

<a id="sym-1238333"></a>

## UE::FPropertyPathNameTree::FPropertyPathNameTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 82 · prototype

```
UE::FPropertyPathNameTree::FPropertyPathNameTree()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238334"></a>

## UE::FPropertyPathNameTree::FPropertyPathNameTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 83 · prototype

```
UE::FPropertyPathNameTree::FPropertyPathNameTree(FPropertyPathNameTree &&)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238335"></a>

## UE::FPropertyPathNameTree::FPropertyPathNameTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 84 · prototype

```
UE::FPropertyPathNameTree::FPropertyPathNameTree(const FPropertyPathNameTree &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238336"></a>

## UE::FPropertyPathNameTree::operator =

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 85 · prototype

```
FPropertyPathNameTree & UE::FPropertyPathNameTree::operator =(FPropertyPathNameTree &&)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1238337"></a>

## UE::FPropertyPathNameTree::operator =

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 86 · prototype

```
FPropertyPathNameTree & UE::FPropertyPathNameTree::operator =(const FPropertyPathNameTree &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238338"></a>

## UE::FPropertyPathNameTree::IsEmpty

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 89 · function

```
bool UE::FPropertyPathNameTree::IsEmpty() const
```

Возвращает результат Nodes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Nodes.IsEmpty()
```

<a id="sym-1238339"></a>

## UE::FPropertyPathNameTree::Empty

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 92 · prototype

```
UE_API void UE::FPropertyPathNameTree::Empty()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246025)

Комментарий исходника

```
Remove every property path name from the tree.
```

<a id="sym-1238340"></a>

## UE::FPropertyPathNameTree::Add

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 95 · prototype

```
UE_API FNode UE::FPropertyPathNameTree::Add(const FPropertyPathName & Path,int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246026)

Комментарий исходника

```
Adds the path to the tree. Keeps any existing nodes that match both name and type.
```

<a id="sym-1238341"></a>

## UE::FPropertyPathNameTree::Remove

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 98 · prototype

```
UE_API bool UE::FPropertyPathNameTree::Remove(const FPropertyPathName & Path,int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246027)

Комментарий исходника

```
Removes the path from the tree. This may create a parent with no children. If that parent also has no tag, remove it too
```

<a id="sym-1238342"></a>

## UE::FPropertyPathNameTree::Find

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 108 · prototype

```
UE_API FNode UE::FPropertyPathNameTree::Find(const FPropertyPathName & Path,int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246028)

Комментарий исходника

```
Finds the path within the tree.

@param OutSubTree   If non-null, this is set to the maybe-null sub-tree at the path if the path is found.
@param Path         Path to search within the tree.
@param StartIndex   Index of the segment within Path at which to start searching.
@return An accessor for the node at the path if it exists.
```

<a id="sym-1238343"></a>

## UE::FPropertyPathNameTree::Find

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 109 · function

```
FConstNode UE::FPropertyPathNameTree::Find(const FPropertyPathName & Path,int32 StartIndex=0) const
```

AST · строки 109–112

```
111 Возвращает {const_cast<FPropertyPathNameTree*>(this)->Find(Path, StartIndex).Value}
```

<a id="sym-1238344"></a>

## UE::FPropertyPathNameTree::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 117 · function

```
UE::FPropertyPathNameTree::FConstIterator::FConstIterator(const TMap<FKey,FValue>::TConstIterator & InNodeIt)
```

AST · строки 117–120

```
118 Инициализирует — : NodeIt(InNodeIt)
119 Пустое тело функции.
```

<a id="sym-1238345"></a>

## UE::FPropertyPathNameTree::FConstIterator::operator ++

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 122 · function

```
FConstIterator & UE::FPropertyPathNameTree::FConstIterator::operator ++()
```

Границы Ctags · строки 122–122

```
122 Операция — ++NodeIt
122 Возвращает *this
```

<a id="sym-1238346"></a>

## UE::FPropertyPathNameTree::FConstIterator::operator bool

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 124 · function

```
UE::FPropertyPathNameTree::FConstIterator::operator bool() const
```

Границы Ctags · строки 124–124

```
124 Возвращает (bool)NodeIt
```

<a id="sym-1238347"></a>

## UE::FPropertyPathNameTree::FConstIterator::operator ==

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 126 · function

```
bool UE::FPropertyPathNameTree::FConstIterator::operator ==(const FConstIterator & Rhs) const
```

Результат определяет оператор == для левого операнда NodeIt и правого операнда Rhs.NodeIt.

AST · строки 126–126

```
126 Возвращает NodeIt == Rhs.NodeIt
```

<a id="sym-1238348"></a>

## UE::FPropertyPathNameTree::FConstIterator::operator !=

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 127 · function

```
bool UE::FPropertyPathNameTree::FConstIterator::operator !=(const FConstIterator & Rhs) const
```

Результат определяет оператор != для левого операнда NodeIt и правого операнда Rhs.NodeIt.

AST · строки 127–127

```
127 Возвращает NodeIt != Rhs.NodeIt
```

<a id="sym-1238349"></a>

## UE::FPropertyPathNameTree::FConstIterator::GetName

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 129 · function

```
FName UE::FPropertyPathNameTree::FConstIterator::GetName() const
```

AST · строки 129–129

```
129 Возвращает NodeIt.Key().Name
```

<a id="sym-1238350"></a>

## UE::FPropertyPathNameTree::FConstIterator::GetType

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 130 · function

```
FPropertyTypeName UE::FPropertyPathNameTree::FConstIterator::GetType() const
```

AST · строки 130–130

```
130 Возвращает NodeIt.Key().Type
```

<a id="sym-1238351"></a>

## UE::FPropertyPathNameTree::FConstIterator::GetNode

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 131 · function

```
FConstNode UE::FPropertyPathNameTree::FConstIterator::GetNode() const
```

AST · строки 131–131

```
131 Возвращает {&NodeIt.Value()}
```

<a id="sym-1238352"></a>

## UE::FPropertyPathNameTree::CreateConstIterator

Source/Runtime/CoreUObject/Internal/UObject/PropertyPathNameTree.h, строка 137 · function

```
FConstIterator UE::FPropertyPathNameTree::CreateConstIterator() const
```

AST · строки 137–137

```
137 Возвращает FConstIterator(Nodes.CreateConstIterator())
```

<a id="sym-1238353"></a>

## UE::TPropertyValueState::TPropertyValueState

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 40 · function

```
UE::TPropertyValueState::TPropertyValueState(const UStruct * InStruct,void * InData)
```

AST · строки 40–44

```
41 Инициализирует — : Struct(InStruct) , Data(InData)
43 Пустое тело функции.
```

<a id="sym-1238354"></a>

## UE::TPropertyValueState::TPropertyValueState

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 47 · function

```
UE::TPropertyValueState::TPropertyValueState(UObject * Object)
```

AST · строки 47–51

```
48 Инициализирует — : Struct(Object->GetClass()) , Data(Object)
50 Пустое тело функции.
```

<a id="sym-1238355"></a>

## UE::TPropertyValueState::ActivateTracking

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 54 · function

```
bool UE::TPropertyValueState::ActivateTracking()
```

Возвращает результат Struct->ActivateTrackingPropertyValueFlag с аргументами Flag, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Struct->ActivateTrackingPropertyValueFlag(Flag, Data)
```

<a id="sym-1238356"></a>

## UE::TPropertyValueState::IsTracking

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 60 · function

```
bool UE::TPropertyValueState::IsTracking() const
```

Возвращает результат Struct->IsTrackingPropertyValueFlag с аргументами Flag, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Struct->IsTrackingPropertyValueFlag(Flag, Data)
```

<a id="sym-1238357"></a>

## UE::TPropertyValueState::IsSet

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 66 · function

```
bool UE::TPropertyValueState::IsSet(const FProperty * Property,int32 ArrayIndex=0) const
```

AST · строки 66–86

```
68 Объявляет — bool bIsSet = Struct->HasPropertyValueFlag(Flag, Data, Property, ArrayIndex);
73 Если (bIsSet && (Flag == EPropertyValueFlags::Initialized) && Property->HasAnyPropertyFlags(CPF_NonNullable))
75   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
77     Объявляет — const UObject* PropertyValue = ObjectProperty->LoadObjectPropertyValue_InContainer(Data);
78     Если (!PropertyValue)
80       Записывает в bIsSet значение false
85 Возвращает bIsSet
```

<a id="sym-1238358"></a>

## UE::TPropertyValueState::SetTo

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 89 · function

```
void UE::TPropertyValueState::SetTo(bool bValue,const FProperty * Property,int32 ArrayIndex=0)
```

Передаёт управление Struct->SetPropertyValueFlag с аргументами Flag, bValue, Data, Property, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Struct->SetPropertyValueFlag(Flag, bValue, Data, Property, ArrayIndex)
```

<a id="sym-1238359"></a>

## UE::TPropertyValueState::Set

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 95 · function

```
void UE::TPropertyValueState::Set(const FProperty * Property,int32 ArrayIndex=0)
```

Передаёт управление SetTo с аргументами /*bValue*/ true, Property, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SetTo(/*bValue*/ true, Property, ArrayIndex)
```

<a id="sym-1238360"></a>

## UE::TPropertyValueState::Clear

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 101 · function

```
void UE::TPropertyValueState::Clear(const FProperty * Property,int32 ArrayIndex=0)
```

Передаёт управление SetTo с аргументами /*bValue*/ false, Property, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает SetTo(/*bValue*/ false, Property, ArrayIndex)
```

<a id="sym-1238361"></a>

## UE::TPropertyValueState::Reset

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 107 · function

```
void UE::TPropertyValueState::Reset()
```

Передаёт управление Struct->ResetPropertyValueFlags с аргументами Flag, Data. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Struct->ResetPropertyValueFlags(Flag, Data)
```

<a id="sym-1238362"></a>

## UE::TPropertyValueState::Serialize

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 113 · function

```
void UE::TPropertyValueState::Serialize(FStructuredArchiveRecord Record)
```

AST · строки 113–116

```
115 Вызывает Struct->SerializePropertyValueFlags(Flag, Data, Record, GetArchiveFieldName())
```

<a id="sym-1238363"></a>

## UE::TPropertyValueState::GetArchiveFieldName

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 119 · function

```
FArchiveFieldName UE::TPropertyValueState::GetArchiveFieldName()
```

AST · строки 119–130

```
121 Операция — static_assert(Flag == EPropertyValueFlags::Initialized || Flag == EPropertyValueFlags::Serialized);
122 Если (Flag == EPropertyValueFlags::Initialized)
124   Возвращает TEXT("PropertyValueInitializedFlags")
126 Иначе
128   Возвращает TEXT("PropertyValueSerializedFlags")
```

<a id="sym-1238364"></a>

## UE::FUnknownPropertyTree::FUnknownPropertyTree

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 154 · prototype

```
UE::FUnknownPropertyTree::FUnknownPropertyTree(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246153)

Комментарий исходника

```
Constructs an accessor for the unknown property tree of the owner.
```

<a id="sym-1238365"></a>

## UE::FUnknownPropertyTree::Find

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 157 · prototype

```
TSharedPtr<FPropertyPathNameTree> UE::FUnknownPropertyTree::Find() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246154)

Комментарий исходника

```
Finds the existing unknown property path name tree for the owner.
```

<a id="sym-1238366"></a>

## UE::FUnknownPropertyTree::FindOrCreate

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 160 · prototype

```
TSharedPtr<FPropertyPathNameTree> UE::FUnknownPropertyTree::FindOrCreate()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246155)

Комментарий исходника

```
Finds the existing unknown property path name tree for the owner or creates one.
```

<a id="sym-1238367"></a>

## UE::FUnknownPropertyTree::Destroy

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 163 · prototype

```
void UE::FUnknownPropertyTree::Destroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246156)

Комментарий исходника

```
Destroys the unknown property path name tree for the owner if it has one.
```

<a id="sym-1238368"></a>

## UE::FUnknownEnumNames::FUnknownEnumNames

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 176 · prototype

```
UE::FUnknownEnumNames::FUnknownEnumNames(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246159)

Комментарий исходника

```
Constructs an accessor for the unknown enum names of the owner.
```

<a id="sym-1238369"></a>

## UE::FUnknownEnumNames::Add

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 186 · prototype

```
void UE::FUnknownEnumNames::Add(const UEnum * Enum,FPropertyTypeName EnumTypeName,FName EnumValueName)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246160)

Комментарий исходника

```
Adds an unknown enumerator name within an enum type.

@param Enum The enum associated with the unknown enumerator. May be null or the wrong type.
@param EnumTypeName The type name of the enum associated with the unknown enumerator.
@param EnumValueName The name of the unknown enumerator.
@note At least one of Enum and EnumTypeName must be valid.
```

<a id="sym-1238370"></a>

## UE::FUnknownEnumNames::Find

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 195 · prototype

```
void UE::FUnknownEnumNames::Find(FPropertyTypeName EnumTypeName,TArray<FName> & OutNames,bool & bOutHasFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246162)

Комментарий исходника

```
Finds unknown enumerator names associated with an enum type.

@param EnumTypeName The type name of the enum containing the unknown names to find.
@param OutNames Array to assign the unknown names to. Empty on return if no names are found.
@param bOutHasFlags Assigned to true if the enum is known to have flags, otherwise false.
```

<a id="sym-1238371"></a>

## UE::FUnknownEnumNames::IsEmpty

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 198 · prototype

```
bool UE::FUnknownEnumNames::IsEmpty() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246163)

Комментарий исходника

```
True if there are no unknown enumerator names tracked for the owner.
```

<a id="sym-1238372"></a>

## UE::FUnknownEnumNames::Destroy

Source/Runtime/CoreUObject/Internal/UObject/PropertyStateTracking.h, строка 201 · prototype

```
void UE::FUnknownEnumNames::Destroy()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246164)

Комментарий исходника

```
Destroys the unknown property enum names for the owner if it has any.
```

<a id="sym-1238373"></a>

## UE::FScriptTimeLimiter::FScriptTimeLimiter

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 13 · prototype

```
UE::FScriptTimeLimiter::FScriptTimeLimiter()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238374"></a>

## UE::FScriptTimeLimiter::Get

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 16 · prototype

```
FScriptTimeLimiter & UE::FScriptTimeLimiter::Get()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247861)

Комментарий исходника

```
@return Reference to the thread-local singleton ScriptTimeLimiter
```

<a id="sym-1238375"></a>

## UE::FScriptTimeLimiter::StartTimer

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 22 · prototype

```
void UE::FScriptTimeLimiter::StartTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247862)

Комментарий исходника

```
The timer is started when the first (outermost) call to StartTimer occurs.
Nesting calls is allowed, but will not grant additional computation time past the limit.
```

<a id="sym-1238376"></a>

## UE::FScriptTimeLimiter::StopTimer

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 28 · prototype

```
void UE::FScriptTimeLimiter::StopTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247864)

Комментарий исходника

```
The timer is stopped when every call to StartTimer has had a matching StopTimer call.
At this point, the time limit is reset.
```

<a id="sym-1238377"></a>

## UE::FScriptTimeLimiter::AddOverheadTime

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 33 · prototype

```
void UE::FScriptTimeLimiter::AddOverheadTime(double Duration)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247865)

Комментарий исходника

```
Adds a time duration to the accumulated overhead time, so it can be excluded from the total script execution time.
```

<a id="sym-1238378"></a>

## UE::FScriptTimeLimiter::HasExceededTimeLimit

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 39 · prototype

```
bool UE::FScriptTimeLimiter::HasExceededTimeLimit()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247866)

Комментарий исходника

```
Returns true if the timer has been running longer than the Verse computation limit.
False is always returned if the timer is not running.
```

<a id="sym-1238379"></a>

## UE::FScriptTimeLimiter::HasExceededTimeLimit

Source/Runtime/CoreUObject/Internal/UObject/ScriptTimeLimiter.h, строка 45 · prototype

```
bool UE::FScriptTimeLimiter::HasExceededTimeLimit(double TimeLimit)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247867)

Комментарий исходника

```
Returns true if the timer has been running longer than the passed-in time limit.
False is always returned if the timer is not running.
```

<a id="sym-1238380"></a>

## FObjectArchetypeHelper::IObjectArchetypePolicy::GetArchetype

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 17 · prototype

```
UObject * FObjectArchetypeHelper::IObjectArchetypePolicy::GetArchetype(const UObject * InObject) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1238381"></a>

## FObjectArchetypeHelper::GetArchetype

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 22 · prototype

```
UObject * FObjectArchetypeHelper::GetArchetype(const UObject * InObject,const IObjectArchetypePolicy * InPolicy)
```

Комментарий исходника

```
Returns archetype for an object, possibly using a runtime cache
```

<a id="sym-1238382"></a>

## FObjectArchetypeHelper::CacheArchetypeForObject

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 25 · prototype

```
void FObjectArchetypeHelper::CacheArchetypeForObject(UObject * Object,UObject * Archetype)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248050)

Комментарий исходника

```
Fills in archetype cache for specific object if enabled
```

<a id="sym-1238383"></a>

## FObjectArchetypeHelper::CleanupCachedArchetypes

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 28 · prototype

```
void FObjectArchetypeHelper::CleanupCachedArchetypes()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248055)

Комментарий исходника

```
Removes all cached archetypes to avoid doing it in static exit where it may cause crashes
```

<a id="sym-1238384"></a>

## FObjectArchetypeHelper::InvalidateArchetypeCache

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 31 · prototype

```
void FObjectArchetypeHelper::InvalidateArchetypeCache(const UObject * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248056)

Комментарий исходника

```
Invalidate archetype cache for specific object after a rename
```

<a id="sym-1238385"></a>

## FCacheArchetype::IsDefault

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 38 · function

```
bool FCacheArchetype::IsDefault() const
```

Результат определяет оператор == для левого операнда CachedArchetype и правого операнда nullptr.

AST · строки 38–41

```
40 Возвращает CachedArchetype == nullptr
```

<a id="sym-1238386"></a>

## FEditorCacheArchetypeManager::Get

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 52 · prototype

```
FEditorCacheArchetypeManager & FEditorCacheArchetypeManager::Get()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248047)

Комментарий исходника

```
@return the static instance managing the reinstantiation
```

<a id="sym-1238387"></a>

## FEditorCacheArchetypeManager::CacheArchetype

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 60 · function

```
void FEditorCacheArchetypeManager::CacheArchetype(TNotNull<const UObject * > Object,UObject * Archetype=nullptr)
```

AST · строки 60–68

```
62 Объявляет — FCacheArchetype Annotation = ObjectCachedArchetypeAnnotations.GetAnnotation(Object);
63 Если (Annotation.CachedArchetype == nullptr)
65   Записывает в Annotation.CachedArchetype значение Archetype ? Archetype : Object->GetArchetype()
66   Вызывает ObjectCachedArchetypeAnnotations.AddAnnotation(Object, Annotation)
```

<a id="sym-1238388"></a>

## FEditorCacheArchetypeManager::ResetCacheArchetype

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 70 · function

```
void FEditorCacheArchetypeManager::ResetCacheArchetype(TNotNull<const UObject * > Object)
```

Передаёт управление ObjectCachedArchetypeAnnotations.RemoveAnnotation с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ObjectCachedArchetypeAnnotations.RemoveAnnotation(Object)
```

<a id="sym-1238389"></a>

## FEditorCacheArchetypeManager::GetCachedArchetype

Source/Runtime/CoreUObject/Internal/UObject/UObjectArchetypeHelper.h, строка 78 · function

```
UObject * FEditorCacheArchetypeManager::GetCachedArchetype(TNotNull<const UObject * > Object)
```

AST · строки 78–81

```
80 Возвращает ObjectCachedArchetypeAnnotations.GetAnnotation(Object).CachedArchetype
```

<a id="sym-1238390"></a>

## FCoreUObjectInternalDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Internal/UObject/UObjectGlobalsInternal.h, строка 15 · prototype

```
FCoreUObjectInternalDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPackageRename,UPackage *)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FPackageRename,UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1238391"></a>

## FCoreUObjectInternalDelegates::GetOnLeakedPackageRenameDelegate

Source/Runtime/CoreUObject/Internal/UObject/UObjectGlobalsInternal.h, строка 16 · prototype

```
FPackageRename & FCoreUObjectInternalDelegates::GetOnLeakedPackageRenameDelegate()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248262)

<a id="sym-1238392"></a>

## TrashObject

Source/Runtime/CoreUObject/Internal/UObject/UObjectGlobalsInternal.h, строка 26 · prototype

```
void TrashObject(TNotNull<UObject * const> Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248263)

Комментарий исходника

```
Trash a `UObject`. Should be used with extreme caution. Used by systems that
need to force reload objects from disk and thus need to not find the original
object alive and well.

It is illegal to trash an object that is in the process of being loaded.
```

<a id="sym-1238393"></a>

## ToString

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 37 · prototype

```
UE_API const TCHAR * ToString(EObjectMigrationRecvType Value)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248672)

<a id="sym-1238394"></a>

## ToString

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 58 · prototype

```
UE_API const TCHAR * ToString(EObjectMigrationSendType Value)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248673)

<a id="sym-1238395"></a>

## FUObjectMigrationContext::IsValid

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 88 · prototype

```
UE_API bool FUObjectMigrationContext::IsValid() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248665)

Комментарий исходника

```
Are the values of this context valid?
```

<a id="sym-1238396"></a>

## FUObjectMigrationContext::CacheObjectStatus

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 90 · prototype

```
UE_API void FUObjectMigrationContext::CacheObjectStatus(const struct FRemoteObjectData & ObjectData)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248668)

<a id="sym-1238397"></a>

## FUObjectMigrationContext::CacheObjectStatus

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 91 · prototype

```
UE_API const FMigratedObjectStatus & FUObjectMigrationContext::CacheObjectStatus(FRemoteObjectId InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1238398"></a>

## FUObjectMigrationContext::IsOwned

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 93 · function

```
bool FUObjectMigrationContext::IsOwned(FRemoteObjectId InObjectId) const
```

AST · строки 93–96

```
95 Возвращает CachedObjectStatus.FindChecked(InObjectId).OwningServerId.IsLocal()
```

<a id="sym-1238399"></a>

## FUObjectMigrationContext::GetResidence

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 98 · function

```
EResidence FUObjectMigrationContext::GetResidence(FRemoteObjectId InObjectId) const
```

AST · строки 98–101

```
100 Возвращает CachedObjectStatus.FindChecked(InObjectId).Residence
```

<a id="sym-1238400"></a>

## FUObjectMigrationContext::TryGetOwningServerId

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 103 · function

```
FRemoteServerId FUObjectMigrationContext::TryGetOwningServerId(FRemoteObjectId InObjectId) const
```

AST · строки 103–110

```
105 Если (FMigratedObjectStatus* Status = CachedObjectStatus.Find(InObjectId))
107   Возвращает Status->OwningServerId
109 Возвращает FRemoteServerId()
```

<a id="sym-1238401"></a>

## FUObjectMigrationContext::GetObjectMigrationRecvType

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 115 · prototype

```
UE_API EObjectMigrationRecvType FUObjectMigrationContext::GetObjectMigrationRecvType(const UObjectBase * Object) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248666)

Комментарий исходника

```
During migration, figure out the role of the object being received
```

<a id="sym-1238402"></a>

## FUObjectMigrationContext::GetObjectMigrationRecvType

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 116 · prototype

```
UE_API EObjectMigrationRecvType FUObjectMigrationContext::GetObjectMigrationRecvType(FRemoteObjectId ObjectId) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248669)

<a id="sym-1238403"></a>

## FUObjectMigrationContext::GetObjectMigrationSendType

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 121 · prototype

```
UE_API EObjectMigrationSendType FUObjectMigrationContext::GetObjectMigrationSendType(const UObjectBase * Object) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248670)

Комментарий исходника

```
During migration, figure out the role of the object being sent
```

<a id="sym-1238404"></a>

## FUObjectMigrationContext::GetObjectMigrationSendType

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 122 · prototype

```
UE_API EObjectMigrationSendType FUObjectMigrationContext::GetObjectMigrationSendType(FRemoteObjectId ObjectId) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248671)

<a id="sym-1238405"></a>

## FUObjectMigrationContext::GetCurrentMigrationContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 125 · function

```
const FUObjectMigrationContext * const FUObjectMigrationContext::GetCurrentMigrationContext()
```

AST · строки 125–129

```
127 Вызывает checkf(IsInGameThread(), TEXT("%hs: We expect migrations to only occur on the GameThread."), __func__)
128 Возвращает CurrentMigrationContext
```

<a id="sym-1238406"></a>

## FUObjectMigrationContext::SetCurrentMigrationContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 136 · function

```
void FUObjectMigrationContext::SetCurrentMigrationContext(const FUObjectMigrationContext * NewMigrationContext)
```

AST · строки 136–140

```
138 Вызывает checkf(IsInGameThread(), TEXT("%hs: We expect migrations to only occur on the GameThread."), __func__)
139 Записывает в CurrentMigrationContext значение NewMigrationContext
```

<a id="sym-1238407"></a>

## FScopedObjectMigrationContext::FScopedObjectMigrationContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 151 · function

```
FScopedObjectMigrationContext::FScopedObjectMigrationContext(const FUObjectMigrationContext & NewMigrationContext)
```

AST · строки 151–155

```
152 Инициализирует — : PreviousMigrationContext(FUObjectMigrationContext::CurrentMigrationContext)
154 Вызывает FUObjectMigrationContext::SetCurrentMigrationContext(&NewMigrationContext)
```

<a id="sym-1238408"></a>

## FScopedObjectMigrationContext::~FScopedObjectMigrationContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectMigrationContext.h, строка 157 · function

```
FScopedObjectMigrationContext::~FScopedObjectMigrationContext()
```

Передаёт управление FUObjectMigrationContext::SetCurrentMigrationContext с аргументами PreviousMigrationContext. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает FUObjectMigrationContext::SetCurrentMigrationContext(PreviousMigrationContext)
```

<a id="sym-1238409"></a>

## UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectSerializeContext.h, строка 24 · prototype

```
UE_API UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext(UObject * Object,FArchive & Archive)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248694)

<a id="sym-1238410"></a>

## UE::FScopedObjectSerializeContext::~FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectSerializeContext.h, строка 25 · prototype

```
UE_API UE::FScopedObjectSerializeContext::~FScopedObjectSerializeContext()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248695)

<a id="sym-1238411"></a>

## UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectSerializeContext.h, строка 28 · prototype

```
UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext(UObject * Object,FArchive & Archive,const FPropertyPathName & PathBeingSerialized)
```

Комментарий исходника

```
specialized context specifically for serializing individual properties during IDTs
```

<a id="sym-1238412"></a>

## UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Internal/UObject/UObjectSerializeContext.h, строка 30 · prototype

```
UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext(const FScopedObjectSerializeContext &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238413"></a>

## UE::FScopedObjectSerializeContext::operator =

Source/Runtime/CoreUObject/Internal/UObject/UObjectSerializeContext.h, строка 31 · prototype

```
FScopedObjectSerializeContext & UE::FScopedObjectSerializeContext::operator =(const FScopedObjectSerializeContext &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238414"></a>

## Algo::CompareAsInt

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 21 · function

```
int Algo::CompareAsInt(InAT && InputA,InBT && InputB,LessThanType LessThan)
```

AST · строки 21–48

```
23 Объявляет — const SIZE_T SizeA = GetNum(InputA);
24 Объявляет — const SIZE_T SizeB = GetNum(InputB);
26 Если (SizeA != SizeB)
28   Возвращает SizeA < SizeB ? -1 : 1
31 Объявляет — auto* A = GetData(InputA);
32 Объявляет — auto* B = GetData(InputB);
34 Цикл — for (SIZE_T Count = SizeA; Count; --Count)
36   Если (LessThan(*A, *B))
38     Возвращает -1
40   Если (LessThan(*A, *B))
42     Возвращает 1
44   Операция — A++
45   Операция — B++
47 Возвращает 0
```

<a id="sym-1238415"></a>

## Algo::CompareMultiMap

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 52 · function

```
int Algo::CompareMultiMap(const MapType & A,const MapType & B,KeyLessThanType KeyLessThan,ValueLessThanType ValueLessThan)
```

AST · строки 52–93

```
55 Операция — using KeyType = decltype(DeclVal<typename MapType::ElementType>().Key);
56 Операция — using ValueType = decltype(DeclVal<typename MapType::ElementType>().Value);
58 Если (A.Num() != B.Num())
60   Возвращает A.Num() < B.Num() ? -1 : 1
62 Если (A.Num() == 0)
64   Возвращает 0
67 Объявляет — auto PairLessThan = [&KeyLessThan, &ValueLessThan] (const TPair<KeyType, ValueType>& PairA, const TPair<KeyType, ValueType>& PairB) { if (KeyLessThan(PairA.Key, PairB.Key)) { return true; } if (KeyLessThan(PairB.Key, PairA.Key)) { return false; } if (ValueLessThan(PairA.Value, PairB.Value)) { return true; } if (ValueLessThan(PairB.Value, PairA.Value)) { return false; } return false; // equal };
88 Объявляет — TArray<TPair<KeyType, ValueType>> AVals = A.Array();
89 Объявляет — TArray<TPair<KeyType, ValueType>> BVals = B.Array();
90 Вызывает Algo::Sort(AVals, PairLessThan)
91 Вызывает Algo::Sort(BVals, PairLessThan)
92 Возвращает CompareAsInt(AVals, BVals, PairLessThan)
```

<a id="sym-1238416"></a>

## Algo::CompareMultiMap::__anond12590180102

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 69 · function

```
Algo::CompareMultiMap::__anond12590180102(const TPair<KeyType, ValueType>& PairA, const TPair<KeyType, ValueType>& PairB)
```

Лямбда AST · строки 69–87

```
67 Захват лямбды — [&KeyLessThan, &ValueLessThan]
70 Если (KeyLessThan(PairA.Key, PairB.Key))
72   Возвращает true
74 Если (KeyLessThan(PairB.Key, PairA.Key))
76   Возвращает false
78 Если (ValueLessThan(PairA.Value, PairB.Value))
80   Возвращает true
82 Если (ValueLessThan(PairB.Value, PairA.Value))
84   Возвращает false
86 Возвращает false
```

<a id="sym-1238417"></a>

## operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 97 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FSoftObjectPath & SoftObjectPath)
```

Границы Ctags · строки 97–104

```
99 Вызывает Writer.BeginArray()
100 Операция — Writer << SoftObjectPath.GetAssetPath()
101 Операция — Writer << SoftObjectPath.GetSubPathString()
102 Вызывает Writer.EndArray()
103 Возвращает Writer
```

<a id="sym-1238418"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 106 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FSoftObjectPath & SoftObjectPath)
```

AST · строки 106–116

```
108 Объявляет — FTopLevelAssetPath AssetPath;
109 Объявляет — FString SubPath;
110 Объявляет — FCbFieldViewIterator Iter = Field.CreateViewIterator();
111 Объявляет — bool bOk = true;
112 Записывает в bOk значение LoadFromCompactBinary(Iter++, AssetPath) & bOk
113 Записывает в bOk значение LoadFromCompactBinary(Iter++, SubPath) & bOk
114 Записывает в SoftObjectPath значение FSoftObjectPath(MoveTemp(AssetPath), MoveTemp(SubPath))
115 Возвращает bOk
```

<a id="sym-1238419"></a>

## operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 119 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const TPair<FName,TOptional<FString>> & Value)
```

Границы Ctags · строки 119–131

```
121 Объявляет — bool bHasValue = Value.Value.IsSet();
122 Вызывает Writer.BeginArray()
123 Операция — Writer << Value.Key
124 Операция — Writer << bHasValue
125 Если (bHasValue)
127   Операция — Writer << *Value.Value
129 Вызывает Writer.EndArray()
130 Возвращает Writer
```

<a id="sym-1238420"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 133 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TPair<FName,TOptional<FString>> & Value)
```

AST · строки 133–151

```
135 Объявляет — FCbFieldViewIterator Iter = Field.CreateViewIterator();
136 Объявляет — bool bOk = LoadFromCompactBinary(*Iter++, Value.Key);
137 Объявляет — bool bHasValue;
138 Если (LoadFromCompactBinary(*Iter++, bHasValue))
140   Если (bHasValue)
142     Вызывает Value.Value.Emplace()
143     Записывает в bOk значение LoadFromCompactBinary(*Iter++, *Value.Value)
146 Иначе
148   Записывает в bOk значение false
150 Возвращает bOk
```

<a id="sym-1238421"></a>

## FOptionalFStringIgnoreCaseLess::operator ()

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 155 · function

```
bool FOptionalFStringIgnoreCaseLess::operator ()(const TOptional<FString> & A,const TOptional<FString> & B) const
```

AST · строки 155–166

```
157 Если (A.IsSet() != B.IsSet())
159   Возвращает !A.IsSet()
161 Если (!A.IsSet())
163   Возвращает false
165 Возвращает *A < *B
```

<a id="sym-1238422"></a>

## FARFilter::SortForSaving

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 169 · function

```
void FARFilter::SortForSaving()
```

AST · строки 169–178

```
171 Вызывает Algo::Sort(PackageNames, FNameLexicalLess())
172 Вызывает Algo::Sort(PackagePaths, FNameLexicalLess())
173 Вызывает Algo::Sort(SoftObjectPaths, FSoftObjectPathLexicalLess())
174 Вызывает Algo::Sort(ClassPaths, FTopLevelAssetPathLexicalLess())
175 Вызывает TagsAndValues.KeySort(FNameLexicalLess())
176 Вызывает TagsAndValues.ValueSort(FOptionalFStringIgnoreCaseLess())
177 Вызывает RecursiveClassPathsExclusionSet.Sort(FTopLevelAssetPathLexicalLess())
```

<a id="sym-1238423"></a>

## FARFilter::operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 180 · function

```
bool FARFilter::operator ==(const FARFilter & Other) const
```

AST · строки 180–238

```
183 Объявляет — int32 Compare;
184 Записывает в Compare значение Algo::CompareAsInt(PackageNames, Other.PackageNames, FNameLexicalLess())
185 Если (Compare != 0)
187   Возвращает false
189 Записывает в Compare значение Algo::CompareAsInt(PackagePaths, Other.PackagePaths, FNameLexicalLess())
190 Если (Compare != 0)
192   Возвращает false
194 Записывает в Compare значение Algo::CompareAsInt(SoftObjectPaths, Other.SoftObjectPaths, FSoftObjectPathLexicalLess())
195 Если (Compare != 0)
197   Возвращает false
199 Записывает в Compare значение Algo::CompareAsInt(ClassPaths, Other.ClassPaths, FTopLevelAssetPathLexicalLess())
200 Если (Compare != 0)
202   Возвращает false
204 Объявляет — TArray<TPair<FName, TOptional<FString>>> A;
205 Записывает в Compare значение Algo::CompareMultiMap(TagsAndValues, Other.TagsAndValues, FNameLexicalLess(), FOptionalFStringIgnoreCaseLess())
207 Если (Compare != 0)
209   Возвращает false
211 Записывает в Compare значение Algo::CompareSet(RecursiveClassPathsExclusionSet, Other.RecursiveClassPathsExclusionSet, FTopLevelAssetPathLexicalLess())
213 Если (Compare != 0)
215   Возвращает false
217 Если (bRecursivePaths != Other.bRecursivePaths)
219   Возвращает false
221 Если (bRecursiveClasses != Other.bRecursiveClasses)
223   Возвращает false
225 Если (bIncludeOnlyOnDiskAssets != Other.bIncludeOnlyOnDiskAssets)
227   Возвращает false
229 Если (WithoutPackageFlags != Other.WithoutPackageFlags)
231   Возвращает false
233 Если (WithPackageFlags != Other.WithPackageFlags)
235   Возвращает false
237 Возвращает true
```

<a id="sym-1238424"></a>

## FARFilter::operator <

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 240 · function

```
bool FARFilter::operator <(const FARFilter & Other) const
```

AST · строки 240–296

```
242 Объявляет — int32 Compare;
243 Записывает в Compare значение Algo::CompareAsInt(PackageNames, Other.PackageNames, FNameLexicalLess())
244 Если (Compare != 0)
246   Возвращает Compare < 0
248 Записывает в Compare значение Algo::CompareAsInt(PackagePaths, Other.PackagePaths, FNameLexicalLess())
249 Если (Compare != 0)
251   Возвращает Compare < 0
253 Записывает в Compare значение Algo::CompareAsInt(SoftObjectPaths, Other.SoftObjectPaths, FSoftObjectPathLexicalLess())
254 Если (Compare != 0)
256   Возвращает Compare < 0
258 Записывает в Compare значение Algo::CompareAsInt(ClassPaths, Other.ClassPaths, FTopLevelAssetPathLexicalLess())
259 Если (Compare != 0)
261   Возвращает Compare < 0
263 Записывает в Compare значение Algo::CompareMultiMap(TagsAndValues, Other.TagsAndValues, FNameLexicalLess(), FOptionalFStringIgnoreCaseLess())
265 Если (Compare != 0)
267   Возвращает Compare < 0
269 Записывает в Compare значение Algo::CompareSet(RecursiveClassPathsExclusionSet, Other.RecursiveClassPathsExclusionSet, FTopLevelAssetPathLexicalLess())
271 Если (Compare != 0)
273   Возвращает Compare < 0
275 Если (bRecursivePaths != Other.bRecursivePaths)
277   Возвращает !bRecursivePaths
279 Если (bRecursiveClasses != Other.bRecursiveClasses)
281   Возвращает !bRecursiveClasses
283 Если (bIncludeOnlyOnDiskAssets != Other.bIncludeOnlyOnDiskAssets)
285   Возвращает !bIncludeOnlyOnDiskAssets
287 Если (WithoutPackageFlags != Other.WithoutPackageFlags)
289   Возвращает WithoutPackageFlags < Other.WithoutPackageFlags
291 Если (WithPackageFlags != Other.WithPackageFlags)
293   Возвращает WithPackageFlags < Other.WithPackageFlags
295 Возвращает false
```

<a id="sym-1238425"></a>

## FARFilter::Save

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 298 · function

```
void FARFilter::Save(FCbWriter & Writer) const
```

AST · строки 298–316

```
300 Вызывает Writer.BeginObject()
301 Операция — Writer << "Version" << UE::AssetRegistry::FARCompactBinaryVersion
302 Операция — Writer << "PackageNames" << PackageNames
303 Операция — Writer << "PackagePaths" << PackagePaths
304 Операция — Writer << "SoftObjectPaths" << SoftObjectPaths
305 Операция — Writer << "ClassPaths" << ClassPaths
306 Объявляет — TArray<TPair<FName, TOptional<FString>>> TagsAndValuesArray = TagsAndValues.Array();
307 Операция — Writer << "TagsAndValues" << TagsAndValuesArray
308 Объявляет — TArray<FTopLevelAssetPath> RecursiveClassPathsExclusionSetArray = RecursiveClassPathsExclusionSet.Array();
309 Операция — Writer << "RecursiveClassPathsExclusionSet" << RecursiveClassPathsExclusionSetArray
310 Операция — Writer << "bRecursivePaths" << bRecursivePaths
311 Операция — Writer << "bRecursiveClasses" << bRecursiveClasses
312 Операция — Writer << "bIncludeOnlyOnDiskAssets" << bIncludeOnlyOnDiskAssets
313 Операция — Writer << "WithoutPackageFlags" << WithoutPackageFlags
314 Операция — Writer << "WithPackageFlags" << WithPackageFlags
315 Вызывает Writer.EndObject()
```

<a id="sym-1238426"></a>

## FARFilter::TryLoad

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 318 · function

```
bool FARFilter::TryLoad(const FCbFieldView & Field)
```

AST · строки 318–428

```
320 Объявляет — int32 Version = -1;
321 Цикл — for (FCbFieldViewIterator ElementView(Field.CreateViewIterator()); ElementView; )
323   Объявляет — const FCbFieldViewIterator Last = ElementView;
324   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("Version")))
326     Если (!LoadFromCompactBinary(ElementView++, Version))
328       Возвращает false
331   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("PackageNames")))
333     Если (!LoadFromCompactBinary(ElementView++, PackageNames))
335       Возвращает false
338   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("PackagePaths")))
340     Если (!LoadFromCompactBinary(ElementView++, PackagePaths))
342       Возвращает false
345   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("SoftObjectPaths")))
347     Если (!LoadFromCompactBinary(ElementView++, SoftObjectPaths))
349       Возвращает false
352   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("ClassPaths")))
354     Если (!LoadFromCompactBinary(ElementView++, ClassPaths))
356       Возвращает false
359   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("TagsAndValues")))
361     Объявляет — TArray<TPair<FName, TOptional<FString>>> TagsAndValuesArray;
362     Если (!LoadFromCompactBinary(ElementView++, TagsAndValuesArray))
364       Возвращает false
366     Вызывает TagsAndValues.Empty(TagsAndValuesArray.Num())
367     Перебор — for (TPair<FName, TOptional<FString>>& Pair : TagsAndValuesArray)
369       Вызывает TagsAndValues.Add(Pair.Key, Pair.Value)
372   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("RecursiveClassPathsExclusionSet")))
374     Объявляет — TArray<FTopLevelAssetPath> RecursiveClassPathsExclusionSetArray;
375     Если (!LoadFromCompactBinary(ElementView++, RecursiveClassPathsExclusionSetArray))
377       Возвращает false
379     Вызывает RecursiveClassPathsExclusionSet.Empty(RecursiveClassPathsExclusionSetArray.Num())
380     Вызывает RecursiveClassPathsExclusionSet.Append(RecursiveClassPathsExclusionSetArray)
382   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("bRecursivePaths")))
384     Если (!LoadFromCompactBinary(ElementView++, bRecursivePaths))
386       Возвращает false
389   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("bRecursiveClasses")))
391     Если (!LoadFromCompactBinary(ElementView++, bRecursiveClasses))
393       Возвращает false
396   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("bIncludeOnlyOnDiskAssets")))
398     Если (!LoadFromCompactBinary(ElementView++, bIncludeOnlyOnDiskAssets))
400       Возвращает false
403   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("WithoutPackageFlags")))
405     Если (!LoadFromCompactBinary(ElementView++, WithoutPackageFlags))
407       Возвращает false
410   Если (ElementView.GetName().Equals(UTF8TEXTVIEW("WithPackageFlags")))
412     Если (!LoadFromCompactBinary(ElementView++, WithPackageFlags))
414       Возвращает false
418   Если (ElementView == Last)
420     Операция — ++ElementView
423 Если (Version != UE::AssetRegistry::FARCompactBinaryVersion)
425   Возвращает false
427 Возвращает true
```

<a id="sym-1238427"></a>

## UE::AssetRegistry::GetTypeHash

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 432 · function

```
uint32 UE::AssetRegistry::GetTypeHash(const FARFilter & Filter)
```

AST · строки 432–463

```
434 Объявляет — uint32 Hash = 0;
435 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Filter.PackageNames))
436 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Filter.PackagePaths))
437 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Filter.SoftObjectPaths))
438 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Filter.ClassPaths))
440 Цикл — for (TMultiMap<FName, TOptional<FString>>::TConstIterator It = Filter.TagsAndValues.CreateConstIterator(); It; ++It)
442   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(It.Key()))
444   Объявляет — const TOptional<FString>& Value = It.Value();
445   Если (Value.IsSet())
447     Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Value.GetValue()))
451 Перебор — for (const FTopLevelAssetPath& AssetPath : Filter.RecursiveClassPathsExclusionSet)
453   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(AssetPath))
456 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Filter.bRecursivePaths))
457 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Filter.bRecursiveClasses))
458 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Filter.bIncludeOnlyOnDiskAssets))
459 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Filter.WithoutPackageFlags))
460 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Filter.WithPackageFlags))
462 Возвращает Hash
```

<a id="sym-1238428"></a>

## UE::AssetRegistry::ConvertToNonCompiledFilter

Source/Runtime/CoreUObject/Private/AssetRegistry/ARFilter.cpp, строка 465 · function

```
FARFilter UE::AssetRegistry::ConvertToNonCompiledFilter(const FARCompiledFilter & CompiledFilter)
```

AST · строки 465–483

```
467 Объявляет — FARFilter OutFilter;
468 Записывает в OutFilter.PackageNames значение CompiledFilter.PackageNames.Array()
469 Записывает в OutFilter.PackagePaths значение CompiledFilter.PackagePaths.Array()
471 Записывает в OutFilter.SoftObjectPaths значение CompiledFilter.SoftObjectPaths.Array()
473 Записывает в OutFilter.ClassPaths значение CompiledFilter.ClassPaths.Array()
474 Записывает в OutFilter.TagsAndValues значение CompiledFilter.TagsAndValues
475 Записывает в OutFilter.bIncludeOnlyOnDiskAssets значение CompiledFilter.bIncludeOnlyOnDiskAssets
476 Записывает в OutFilter.WithoutPackageFlags значение CompiledFilter.WithoutPackageFlags
477 Записывает в OutFilter.WithPackageFlags значение CompiledFilter.WithPackageFlags
479 Записывает в OutFilter.bRecursivePaths значение false
480 Записывает в OutFilter.bRecursiveClasses значение false
482 Возвращает OutFilter
```

<a id="sym-1238429"></a>

## UE::AssetBundleEntry::Private::SkipPrefix

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 25 · function

```
bool UE::AssetBundleEntry::Private::SkipPrefix(const TCHAR * & InOutIt,FStringView Prefix)
```

AST · строки 25–33

```
27 Объявляет — const bool bOk = FStringView(InOutIt, Prefix.Len()) == Prefix;
28 Если (bOk)
30   Обновляет InOutIt операцией += с Prefix.Len()
32 Возвращает bOk
```

<a id="sym-1238430"></a>

## FAssetBundleEntry::ExportTextItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 36 · function

```
bool FAssetBundleEntry::ExportTextItem(FString & ValueStr,const FAssetBundleEntry & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 36–84

```
42 Если (&DefaultValue != this && DefaultValue.IsValid())
44   Возвращает false
47 Объявляет — using namespace UE::AssetBundleEntry::Private;
49 Объявляет — const uint32 OriginalLen = ValueStr.Len();
51 Обновляет ValueStr операцией += с BundleNamePrefix
52 Вызывает BundleName.AppendString(ValueStr)
53 Обновляет ValueStr операцией += с '\"'
55 Если (AssetPaths.Num())
57   Обновляет ValueStr операцией += с AssetPathsPrefix
58   Объявляет — const FSoftObjectPath EmptyAssetPath;
59   Перебор — for (const FTopLevelAssetPath& Path : AssetPaths)
61     Объявляет — FSoftObjectPath ObjectPath(Path, {});
62     Если (!ObjectPath.ExportTextItem(ValueStr, EmptyAssetPath, Parent, PortFlags, ExportRootScope))
64       Вызывает ValueStr.LeftInline(OriginalLen)
65       Возвращает false
68     Вызывает ValueStr.AppendChar(TEXT(','))
72   Вызывает ValueStr.LeftChopInline(1, EAllowShrinking::No)
74   Обновляет ValueStr операцией += с AssetPathsSuffix
76 Иначе
79   Обновляет ValueStr операцией += с EmptyAssetPathsPrefix
80   Обновляет ValueStr операцией += с StructOrArraySuffix
83 Возвращает true
```

<a id="sym-1238431"></a>

## FAssetBundleEntry::ImportTextItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 86 · function

```
bool FAssetBundleEntry::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST с фрагментами · строки 86–264

```
88 Объявляет — using namespace UE::AssetBundleEntry::Private;
90 Объявляет — const TCHAR* BufferIt = Buffer;
91 Объявляет — FName LocalBundleName;
92 Объявляет — TArray<FSoftObjectPath> LocalObjectPaths;
94 Если (SkipPrefix(/* in-out */ BufferIt, BundleNamePrefix))
96   Если (const TCHAR* BundleNameEnd = FCString::Strchr(BufferIt, TCHAR('"')))
98     Записывает в LocalBundleName значение FName(UE_PTRDIFF_TO_INT32(BundleNameEnd - BufferIt), BufferIt)
99     Записывает в BufferIt значение BundleNameEnd + 1
101   Иначе
103     Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Unterminated BundleName string. When parsing import text '%s'."), Buffer)
104     Возвращает false
107 Иначе
109   Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Text does not start with expected prefix '%.*s'. When parsing import text '%s'."), BundleNamePrefix.Len(), BundleNamePrefix.GetData(), Buffer)
111   Возвращает false
114 Объявляет — FOutputDeviceNull SilenceErrors;
115 Объявляет — bool bBundleAssetsSeen = false;
116 Объявляет — bool bAssetPathsSeen = false;
117 Цикл с условием — while (true)
120   Если (SkipPrefix(/* in-out */ BufferIt, BundleAssetsPrefix))
122     Если (bBundleAssetsSeen)
125       Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Encountered key BundleAssets twice. When parsing import text '%s'."), Buffer)
126       Возвращает false
128     Записывает в bBundleAssetsSeen значение true
130     Если (SkipPrefix(/* in-out */ BufferIt, StructOrArraySuffix))
133       Переходит к следующей итерации — continue;
136     Цикл с условием — while (LocalObjectPaths.Emplace_GetRef().ImportTextItem(/* in-out */ BufferIt, PortFlags, Parent, ErrorText))
138       Если (!LocalObjectPaths.Last().GetSubPathString().IsEmpty())
140         Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FAssetBundleEntry::ImportTextItem - Asset bundle entries should all be top level objects, but found a subobject path '%s'. When parsing import text '%s'."), *LocalObjectPaths.Last().ToString(), Buffer)
144       Если (*BufferIt == ',')
146         Операция — ++BufferIt
148       Иначе
148         Если (SkipPrefix(/* in-out */ BufferIt, StructOrArraySuffix))
151           Выходит из ближайшего цикла или switch — break;
153         Иначе
156           Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Unterminated or ill formed BundleAssets list while importing asset bundle entry. When parsing import text '%s'."), Buffer)
157           Возвращает false
161   Иначе
161     Если (SkipPrefix(/* in-out */ BufferIt, AssetPathsPrefix))
163       Если (bAssetPathsSeen)
166         Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Encountered key AssetPaths twice. When parsing import text '%s'."), Buffer)
167         Возвращает false
169       Записывает в bAssetPathsSeen значение true
171       Если (SkipPrefix(/* in-out */ BufferIt, StructOrArraySuffix))
174         Переходит к следующей итерации — continue;
180       Объявляет — FSoftObjectPath TempObjectPath;
181       Объявляет — FTopLevelAssetPath TempTopLevelPath;
182       Цикл с условием — while (true)
184         Вызывает TempObjectPath.Reset()
185         Вызывает TempTopLevelPath.Reset()
187         Если (TempObjectPath.ImportTextItem(BufferIt, PortFlags, Parent, &SilenceErrors))
189           Если (!TempObjectPath.GetSubPathString().IsEmpty())
192             Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Asset bundle entries should all be top level objects, but found a subobject path '%s'. When parsing import text '%s'."), *TempObjectPath.ToString(), Buffer)
194             Возвращает false
196           Вызывает LocalObjectPaths.Emplace(MoveTemp(TempObjectPath))
199         Иначе
199           Если (TempTopLevelPath.ImportTextItem(BufferIt, PortFlags, Parent, &SilenceErrors))
201             Вызывает LocalObjectPaths.Emplace(TempTopLevelPath)
203           Иначе
205             Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - unterminated or ill formed AssetPaths list while importing asset bundle entry: '%s'. When parsing import text '%s'."), BufferIt, Buffer)
206             Возвращает false
209         Если (*BufferIt == ',')
211           Операция — ++BufferIt
213         Иначе
213           Если (SkipPrefix(/* in-out */ BufferIt, StructOrArraySuffix))
216             Выходит из ближайшего цикла или switch — break;
218           Иначе
221             Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - unterminated or ill formed AssetPaths list while importing asset bundle entry: '%s'. When parsing import text '%s'."), BufferIt, Buffer)
222             Возвращает false
226     Иначе
226       Если (SkipPrefix(/* in-out */ BufferIt, EmptyAssetPathsPrefix))
229         Переходит к следующей итерации — continue;
231       Иначе
231         Если (SkipPrefix(/* in-out */ BufferIt, StructOrArraySuffix))
234           Выходит из ближайшего цикла или switch — break;
236         Иначе
239           Вызывает ErrorText->Logf(ELogVerbosity::Error, TEXT("FAssetBundleEntry::ImportTextItem - Ill-formed asset bundle entry, unexpected: '%s'. When parsing import text '%s'."), BufferIt, Buffer)
240           Возвращает false
244 Записывает в BundleName значение LocalBundleName
245 Вызывает AssetPaths.Reset(LocalObjectPaths.Num())
246 Перебор — for (const FSoftObjectPath& Path : LocalObjectPaths)
248   Вызывает AssetPaths.Add(Path.GetAssetPath())
251 Ветка препроцессора — #if WITH_EDITORONLY_DATA
252   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BundleAssets.Reset(AssetPaths.Num());
254   Перебор — for (const FTopLevelAssetPath& Path : AssetPaths)
256     Вызывает BundleAssets.Add(FSoftObjectPath(Path, {}))
258   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
262 Записывает в Buffer значение BufferIt
263 Возвращает true
```

<a id="sym-1238432"></a>

## FAssetBundleData::FindEntry

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 266 · function

```
FAssetBundleEntry * FAssetBundleData::FindEntry(FName SearchName)
```

AST · строки 266–276

```
268 Перебор — for (FAssetBundleEntry& Entry : Bundles)
270   Если (Entry.BundleName == SearchName)
272     Возвращает &Entry
275 Возвращает nullptr
```

<a id="sym-1238433"></a>

## FAssetBundleData::AddBundleAsset

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 279 · function

```
void FAssetBundleData::AddBundleAsset(FName BundleName,const FTopLevelAssetPath & AssetPath)
```

AST с фрагментами · строки 279–299

```
281 Если (!AssetPath.IsValid())
283   Завершает вызов без значения
286 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
288 Если (!FoundEntry)
290   Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
293 Ветка препроцессора — #if WITH_EDITORONLY_DATA
294   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.AddUnique(FSoftObjectPath(AssetPath, {}));
296   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
298 Вызывает FoundEntry->AssetPaths.AddUnique(AssetPath)
```

<a id="sym-1238434"></a>

## FAssetBundleData::AddBundleAssets

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 301 · function

```
void FAssetBundleData::AddBundleAssets(FName BundleName,const TArray<FTopLevelAssetPath> & AssetPaths)
```

AST с фрагментами · строки 301–323

```
303 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
305 Перебор — for (const FTopLevelAssetPath& Path : AssetPaths)
307   Если (Path.IsValid())
310     Если (!FoundEntry)
312       Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
315     Ветка препроцессора — #if WITH_EDITORONLY_DATA
316       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.AddUnique(FSoftObjectPath(Path, {}));
318       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
320     Вызывает FoundEntry->AssetPaths.AddUnique(Path)
```

<a id="sym-1238435"></a>

## FAssetBundleData::SetBundleAssets

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 325 · function

```
void FAssetBundleData::SetBundleAssets(FName BundleName,TArray<FTopLevelAssetPath> && AssetPaths)
```

AST с фрагментами · строки 325–341

```
327 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
329 Если (!FoundEntry)
331   Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
334 Записывает в FoundEntry->AssetPaths значение MoveTemp(AssetPaths)
335 Ветка препроцессора — #if WITH_EDITORONLY_DATA
336   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.Reset();
338   Вызывает Algo::Transform(FoundEntry->AssetPaths, FoundEntry->BundleAssets, [](FTopLevelAssetPath Path) { return FSoftObjectPath(Path, {}); })
339   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1238436"></a>

## FAssetBundleData::SetBundleAssets::__anon9736e5b30102

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 338 · function

```
FAssetBundleData::SetBundleAssets::__anon9736e5b30102(FTopLevelAssetPath Path)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает FSoftObjectPath(Path, {})
```

<a id="sym-1238437"></a>

## FAssetBundleData::AddBundleAssetTruncated

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 343 · function

```
void FAssetBundleData::AddBundleAssetTruncated(FName BundleName,const FSoftObjectPath & AssetPath)
```

AST с фрагментами · строки 343–363

```
345 Если (!AssetPath.IsValid())
347   Завершает вызов без значения
350 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
352 Если (!FoundEntry)
354   Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
357 Ветка препроцессора — #if WITH_EDITORONLY_DATA
358   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.AddUnique(AssetPath.GetWithoutSubPath());
360   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
362 Вызывает FoundEntry->AssetPaths.AddUnique(AssetPath.GetAssetPath())
```

<a id="sym-1238438"></a>

## FAssetBundleData::AddBundleAssetsTruncated

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 365 · function

```
void FAssetBundleData::AddBundleAssetsTruncated(FName BundleName,const TArray<FSoftObjectPath> & AssetPaths)
```

AST с фрагментами · строки 365–387

```
367 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
369 Перебор — for (const FSoftObjectPath& Path : AssetPaths)
371   Если (Path.IsValid())
374     Если (!FoundEntry)
376       Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
379     Ветка препроцессора — #if WITH_EDITORONLY_DATA
380       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.AddUnique(Path.GetWithoutSubPath());
382       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
384     Вызывает FoundEntry->AssetPaths.AddUnique(Path.GetAssetPath())
```

<a id="sym-1238439"></a>

## FAssetBundleData::SetBundleAssetsTruncated

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 389 · function

```
void FAssetBundleData::SetBundleAssetsTruncated(FName BundleName,const TArray<FSoftObjectPath> & AssetPaths)
```

AST с фрагментами · строки 389–410

```
391 Объявляет — FAssetBundleEntry* FoundEntry = FindEntry(BundleName);
393 Если (!FoundEntry)
395   Записывает в FoundEntry значение &Bundles.Emplace_GetRef(BundleName)
398 Вызывает FoundEntry->AssetPaths.Reset(AssetPaths.Num())
399 Перебор — for (const FSoftObjectPath& Path : AssetPaths)
401   Вызывает FoundEntry->AssetPaths.Add(Path.GetAssetPath())
404 Ветка препроцессора — #if WITH_EDITORONLY_DATA
405   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FoundEntry->BundleAssets.Reset();
407   Вызывает Algo::Transform(FoundEntry->AssetPaths, FoundEntry->BundleAssets, [](FTopLevelAssetPath Path) { return FSoftObjectPath(Path); })
408   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1238440"></a>

## FAssetBundleData::SetBundleAssetsTruncated::__anon9736e5b30202

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 407 · function

```
FAssetBundleData::SetBundleAssetsTruncated::__anon9736e5b30202(FTopLevelAssetPath Path)
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — []
407 Возвращает FSoftObjectPath(Path)
```

<a id="sym-1238441"></a>

## FAssetBundleData::Reset

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 412 · function

```
void FAssetBundleData::Reset()
```

Передаёт управление Bundles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает Bundles.Reset()
```

<a id="sym-1238442"></a>

## FAssetBundleData::ExportTextItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 417 · function

```
bool FAssetBundleData::ExportTextItem(FString & ValueStr,FAssetBundleData const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 417–456

```
419 Если (Bundles.Num() == 0)
422   Возвращает true
428 Иначе
428   Если (&DefaultValue != this && DefaultValue.Bundles.Num() != 0)
430     Возвращает false
433 Объявляет — using namespace UE::AssetBundleEntry::Private;
435 Объявляет — const uint32 OriginalLen = ValueStr.Len();
437 Обновляет ValueStr операцией += с BundlesPrefix
439 Объявляет — const FAssetBundleEntry EmptyEntry;
440 Перебор — for (const FAssetBundleEntry& Entry : Bundles)
442   Если (!Entry.ExportTextItem(ValueStr, EmptyEntry, Parent, PortFlags, ExportRootScope))
444     Вызывает ValueStr.LeftInline(OriginalLen)
445     Возвращает false
447   Вызывает ValueStr.AppendChar(TEXT(','))
451 Вызывает ValueStr.LeftChopInline(1, EAllowShrinking::No)
453 Обновляет ValueStr операцией += с BundlesSuffix
455 Возвращает true
```

<a id="sym-1238443"></a>

## FAssetBundleData::ImportTextItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 458 · function

```
bool FAssetBundleData::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 458–493

```
460 Если (*Buffer != TEXT('('))
463   Возвращает true
466 Объявляет — using namespace UE::AssetBundleEntry::Private;
468 Объявляет — const TCHAR* It = Buffer;
469 Если (SkipPrefix(/* in-out */ It, BundlesPrefix))
471   Объявляет — TArray<FAssetBundleEntry> Entries;
472   Цикл с условием — while (Entries.Emplace_GetRef().ImportTextItem(/* in-out */ It, PortFlags, Parent, ErrorText))
474     Если (*It == ',')
476       Операция — ++It
478     Иначе
478       Если (SkipPrefix(/* in-out */ It, BundlesSuffix))
480         Записывает в Bundles значение MoveTemp(Entries)
481         Записывает в Buffer значение It
483         Возвращает true
485       Иначе
487         Возвращает false
492 Возвращает SkipPrefix(/* in-out */ Buffer, EmptyBundles)
```

<a id="sym-1238444"></a>

## FAssetBundleData::ToDebugString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 495 · function

```
FString FAssetBundleData::ToDebugString() const
```

AST · строки 495–516

```
497 Объявляет — TStringBuilder<220> Result;
499 Объявляет — bool bFirstLine = true;
500 Перебор — for (const FAssetBundleEntry& Data : Bundles)
502   Если (!bFirstLine)
504     Вызывает Result.Append(TEXT("\n"))
507   Вызывает Result.Appendf(TEXT("%s -> (%s)"), *Data.BundleName.ToString(), *FString::JoinBy(Data.AssetPaths, TEXT(", "), [](const FTopLevelAssetPath& LoadBundle) { return LoadBundle.ToString(); }) )
512   Записывает в bFirstLine значение false
515 Возвращает Result.ToString()
```

<a id="sym-1238445"></a>

## FAssetBundleData::ToDebugString::__anon9736e5b30302

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 509 · function

```
FAssetBundleData::ToDebugString::__anon9736e5b30302(const FTopLevelAssetPath& LoadBundle)
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — []
509 Возвращает LoadBundle.ToString()
```

<a id="sym-1238446"></a>

## FAssetBundleEntryImportExportTextTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 526 · function

```
bool FAssetBundleEntryImportExportTextTest::RunTest(const FString & Parameters)
```

AST · строки 526–609

```
528 Объявляет — FAssetBundleEntry DefaultEntry;
530 Объявляет — FAssetBundleEntry EmptyEntry;
531 Записывает в EmptyEntry.BundleName значение "Empty"
532 Объявляет — FString EmptyEntryString = "(BundleName=\"Empty\",AssetPaths=)";
534 Объявляет — FAssetBundleEntry SingleAssetEntry;
535 Записывает в SingleAssetEntry.BundleName значение "Single"
536 Вызывает SingleAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Characters/Steve.Steve")))
537 Объявляет — FString SingleAssetEntryString = "(BundleName=\"Single\",AssetPaths=(\"/Game/Characters/Steve.Steve\"))";
539 Объявляет — FAssetBundleEntry MultiAssetEntry;
540 Записывает в MultiAssetEntry.BundleName значение "Multi"
541 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/ConcreteWall.ConcreteWall")))
542 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/GarbageCan.GarbageCan")))
543 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Blueprints/Widget.Widget_C")))
544 Объявляет — FString MultiAssetEntryString = "(BundleName=\"Multi\",AssetPaths=(\"/Game/Meshes/ConcreteWall.ConcreteWall\",\"/Game/Meshes/GarbageCan.GarbageCan\",\"/Game/Blueprints/Widget.Widget_C\"))";
546 Объявляет — FString EmptyExported;
547 Вызывает TestTrue(TEXT("Empty asset bundle exports to text"), EmptyEntry.ExportTextItem(EmptyExported, FAssetBundleEntry{}, nullptr, PPF_Delimited, nullptr))
548 Вызывает TestEqual(TEXT("Empty asset bundle exports to correct string"), EmptyExported, EmptyEntryString)
550 Объявляет — FString SingleExported;
551 Вызывает TestTrue(TEXT("Single-asset asset bundle exports to text"), SingleAssetEntry.ExportTextItem(SingleExported, FAssetBundleEntry{}, nullptr, PPF_Delimited, nullptr))
552 Вызывает TestEqual(TEXT("Single-asset asset bundle exports to correct string"), SingleExported, SingleAssetEntryString)
554 Объявляет — FString MultiExported;
555 Вызывает TestTrue(TEXT("Multi-asset asset bundle exports to text"), MultiAssetEntry.ExportTextItem(MultiExported, FAssetBundleEntry{}, nullptr, PPF_Delimited, nullptr))
556 Вызывает TestEqual(TEXT("Multi-asset asset bundle exports to correct string"), MultiExported, MultiAssetEntryString)
558 Объявляет — const TCHAR* EmptyBuffer = *EmptyEntryString;
559 Объявляет — FAssetBundleEntry EmptyImported;
560 Вызывает TestTrue(TEXT("Empty asset bundle imports from text"), EmptyImported.ImportTextItem(EmptyBuffer, PPF_Delimited, nullptr, GLog->Get()))
561 Вызывает TestEqual(TEXT("Empty asset bundle imports correctly"), EmptyImported, EmptyEntry)
563 Объявляет — const TCHAR* SingleBuffer = *SingleAssetEntryString;
564 Объявляет — FAssetBundleEntry SingleImported;
565 Вызывает TestTrue(TEXT("Single-asset asset bundle imports from text"), SingleImported.ImportTextItem(SingleBuffer, PPF_Delimited, nullptr, GLog->Get()))
566 Вызывает TestEqual(TEXT("Single-asset asset bundle imports correctly"), SingleImported, SingleAssetEntry)
568 Объявляет — const TCHAR* MultiBuffer = *MultiAssetEntryString;
569 Объявляет — FAssetBundleEntry MultiImported;
570 Вызывает TestTrue(TEXT("Multi-asset asset bundle imports from text"), MultiImported.ImportTextItem(MultiBuffer, PPF_Delimited, nullptr, GLog->Get()))
571 Вызывает TestEqual(TEXT("Multi-asset asset bundle imports correctly"), MultiImported, MultiAssetEntry)
573 Вызывает AddExpectedError(TEXT("FAssetBundleEntry::ImportTextItem - Asset bundle entries should all be top level objects"))
574 Объявляет — FString SubobjectEntryString = "(BundleName=\"Subobject\",AssetPaths=(\"/Game/Characters/Steve.Steve:Hat\"))";
575 Объявляет — const TCHAR* SubobjectBuffer = *SubobjectEntryString;
576 Объявляет — FAssetBundleEntry SubobjectImported;
577 Вызывает TestFalse(TEXT("Subobject bundle does not import from text"), SubobjectImported.ImportTextItem(SubobjectBuffer, PPF_Delimited, nullptr, GLog->Get()))
578 Вызывает TestEqual(TEXT("Subobject bundle does not import from text"), SubobjectImported, DefaultEntry)
580 Вызывает AddExpectedError(TEXT("FAssetBundleEntry::ImportTextItem - Unterminated BundleName string"))
581 Объявляет — FString UnterminatedBundleNameString = "(BundleName=\"TestUnterminated,BundleAssets=))";
582 Объявляет — const TCHAR* UnterminatedBundleNameBuffer = *UnterminatedBundleNameString;
583 Объявляет — FAssetBundleEntry UnterminatedEntry;
584 Вызывает TestFalse(TEXT("Unterminated asset bundle name fails import"), UnterminatedEntry.ImportTextItem(UnterminatedBundleNameBuffer, PPF_Delimited, nullptr, GLog->Get()))
585 Вызывает TestEqual(TEXT("Unterminated asset bundle name fails import"), UnterminatedEntry, DefaultEntry)
587 Вызывает AddExpectedError(TEXT("AssetBundleEntry::ImportTextItem - Ill-formed asset bundle entry"))
588 Объявляет — FString MismatchedQuotesString = "(BundleName=\"TestUnterminated,BundleAssets=(\"/Game/Characters/Steve.Steve\")))";
589 Объявляет — const TCHAR* MismatchedQuotesBuffer = *MismatchedQuotesString;
590 Объявляет — FAssetBundleEntry MismatchedQuotesEntry;
591 Вызывает TestFalse(TEXT("Mismatched quotes asset bundle name fails import"), MismatchedQuotesEntry.ImportTextItem(MismatchedQuotesBuffer, PPF_Delimited, nullptr, GLog->Get()))
592 Вызывает TestEqual(TEXT("Mismatched quotes asset bundle name fails import"), MismatchedQuotesEntry, DefaultEntry)
594 Вызывает AddExpectedError(TEXT("FAssetBundleEntry::ImportTextItem - Text does not start with expected prefix"))
595 Объявляет — FString UnsupportedOrderString = "(BundleAssets=(\"/Game/Characters/Steve.Steve\"), BundleName=\"UnsupportedOrder\")";
596 Объявляет — const TCHAR* UnsupportedOrderBuffer = *UnsupportedOrderString;
597 Объявляет — FAssetBundleEntry UnsupportedOrderEntry;
598 Вызывает TestFalse(TEXT("Unsupported order fails import"), UnsupportedOrderEntry.ImportTextItem(UnsupportedOrderBuffer, PPF_Delimited, nullptr, GLog->Get()))
599 Вызывает TestEqual(TEXT("Unsupported order fails import"), UnsupportedOrderEntry, DefaultEntry)
601 Вызывает AddExpectedError(TEXT("FAssetBundleEntry::ImportTextItem - Encountered key BundleAssets twice"))
602 Объявляет — FString DuplicateKeysString = "(BundleName=\"DuplicateKeys\",BundleAssets=(\"/Game/Characters/Steve.Steve\"),BundleAssets=(\"/Game/Characters/Will.Will\"))";
603 Объявляет — const TCHAR* DuplicateKeysBuffer = *DuplicateKeysString;
604 Объявляет — FAssetBundleEntry DuplicateKeysEntry;
605 Вызывает TestFalse(TEXT("Duplicate keys fails import"), DuplicateKeysEntry.ImportTextItem(DuplicateKeysBuffer, PPF_Delimited, nullptr, GLog->Get()))
606 Вызывает TestEqual(TEXT("Duplicate keys fails import"), DuplicateKeysEntry, DefaultEntry)
608 Возвращает true
```

<a id="sym-1238447"></a>

## FLegacyAssetBundleEntryTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 614 · function

```
bool FLegacyAssetBundleEntryTest::RunTest(const FString & Parameters)
```

AST · строки 614–678

```
617 Объявляет — FAssetBundleEntry DefaultEntry;
619 Объявляет — FAssetBundleEntry EmptyEntry;
620 Записывает в EmptyEntry.BundleName значение "Empty"
621 Объявляет — FString EmptyEntryString = "(BundleName=\"Empty\",AssetPaths=())";
622 Объявляет — FString EmptyEntryString2 = "(BundleName=\"Empty\",AssetPaths=)";
624 Объявляет — FAssetBundleEntry SingleAssetEntry;
625 Записывает в SingleAssetEntry.BundleName значение "Single"
626 Вызывает SingleAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Characters/Steve.Steve")))
627 Объявляет — FString SingleAssetEntryString = "(BundleName=\"Single\",BundleAssets=(\"/Game/Characters/Steve.Steve\"))";
629 Объявляет — FAssetBundleEntry MultiAssetEntry;
630 Записывает в MultiAssetEntry.BundleName значение "Multi"
631 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/ConcreteWall.ConcreteWall")))
632 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/GarbageCan.GarbageCan")))
633 Вызывает MultiAssetEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Blueprints/Widget.Widget_C")))
634 Объявляет — FString MultiAssetEntryString = "(BundleName=\"Multi\",BundleAssets=(\"/Game/Meshes/ConcreteWall.ConcreteWall\",\"/Game/Meshes/GarbageCan.GarbageCan\",\"/Game/Blueprints/Widget.Widget_C\"))";
636 Объявляет — FAssetBundleEntry SubobjectEntry;
637 Записывает в SubobjectEntry.BundleName значение "Subobject"
638 Вызывает SubobjectEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Characters/Steve.Steve")))
639 Объявляет — FString SubobjectEntryString = "(BundleName=\"Subobject\",BundleAssets=(\"/Game/Characters/Steve.Steve:Hat\"))";
641 Объявляет — const TCHAR* EmptyBuffer = *EmptyEntryString;
642 Объявляет — FAssetBundleEntry EmptyImported;
643 Вызывает TestTrue(TEXT("Empty asset bundle imports from text"), EmptyImported.ImportTextItem(EmptyBuffer, PPF_Delimited, nullptr, GLog->Get()))
644 Вызывает TestEqual(TEXT("Empty asset bundle imports correctly"), EmptyImported, EmptyEntry)
646 Объявляет — const TCHAR* EmptyBuffer2 = *EmptyEntryString2;
647 Объявляет — FAssetBundleEntry EmptyImported2;
648 Вызывает TestTrue(TEXT("Empty asset bundle without inner parens imports from text"), EmptyImported2.ImportTextItem(EmptyBuffer2, PPF_Delimited, nullptr, GLog->Get()))
649 Вызывает TestEqual(TEXT("Empty asset bundle without inner parens imports correctly"), EmptyImported2, EmptyEntry)
651 Объявляет — const TCHAR* SingleBuffer = *SingleAssetEntryString;
652 Объявляет — FAssetBundleEntry SingleImported;
653 Вызывает TestTrue(TEXT("Single-asset asset bundle imports from text"), SingleImported.ImportTextItem(SingleBuffer, PPF_Delimited, nullptr, GLog->Get()))
654 Вызывает TestEqual(TEXT("Single-asset asset bundle imports correctly"), SingleImported, SingleAssetEntry)
656 Объявляет — const TCHAR* MultiBuffer = *MultiAssetEntryString;
657 Объявляет — FAssetBundleEntry MultiImported;
658 Вызывает TestTrue(TEXT("Multi-asset asset bundle imports from text"), MultiImported.ImportTextItem(MultiBuffer, PPF_Delimited, nullptr, GLog->Get()))
659 Вызывает TestEqual(TEXT("Multi-asset asset bundle imports correctly"), MultiImported, MultiAssetEntry)
661 Объявляет — const TCHAR* SubobjectBuffer = *SubobjectEntryString;
662 Объявляет — FAssetBundleEntry SubobjectImported;
663 Вызывает TestTrue(TEXT("Subobject asset bundle imports from text"), SubobjectImported.ImportTextItem(SubobjectBuffer, PPF_Delimited, nullptr, GLog->Get()))
664 Вызывает TestEqual(TEXT("Subobject asset bundle imports correctly"), SubobjectImported, SubobjectEntry)
666 Объявляет — FAssetBundleEntry MixedFormatEntry;
667 Записывает в MixedFormatEntry.BundleName значение "MixedFormat"
668 Вызывает MixedFormatEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/ConcreteWall.ConcreteWall")))
669 Вызывает MixedFormatEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Meshes/GarbageCan.GarbageCan")))
670 Вызывает MixedFormatEntry.AssetPaths.Add(FTopLevelAssetPath(TEXT("/Game/Blueprints/Widget.Widget_C")))
671 Объявляет — FString MixedFormatString = "(BundleName=\"MixedFormat\",AssetPaths=(\"/Game/Meshes/ConcreteWall.ConcreteWall\"),BundleAssets=(\"/Game/Meshes/GarbageCan.GarbageCan\",\"/Game/Blueprints/Widget.Widget_C\"))";
672 Объявляет — const TCHAR* MixedFormatBuffer = *MixedFormatString;
673 Объявляет — FAssetBundleEntry MixedFormatImported;
674 Вызывает TestTrue(TEXT("Mixed format asset bundle imports from text"), MixedFormatImported.ImportTextItem(MixedFormatBuffer, PPF_Delimited, nullptr, GLog->Get()))
675 Вызывает TestEqual(TEXT("Mixed format asset bundle imports correctly"), MixedFormatImported, MixedFormatEntry)
677 Возвращает true
```

<a id="sym-1238448"></a>

## FAssetBundlDataImportExportTextTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetBundleData.cpp, строка 681 · function

```
bool FAssetBundlDataImportExportTextTest::RunTest(const FString & Parameters)
```

AST · строки 681–746

```
683 Объявляет — UScriptStruct* Struct = TBaseStructure<FAssetBundleData>::Get();
685 Объявляет — FAssetBundleData AssetBundles;
686 Объявляет — FAssetBundleEntry& Entry = AssetBundles.Bundles.Add_GetRef(FAssetBundleEntry{});
687 Записывает в Entry.BundleName значение "TestBundle"
688 Вызывает Entry.AssetPaths.Add(FTopLevelAssetPath("/Game/Characters/Steve.Steve"))
690 Объявляет — constexpr const TCHAR* NullTChar = (const TCHAR*)nullptr;
693 Объявляет — FString Exported;
694 Вызывает Struct->ExportText(Exported, &AssetBundles, nullptr, nullptr, PPF_None, nullptr)
695 Если (TestFalse("Single-asset bundle: Export with no defaults: Exported text not empty", Exported.IsEmpty()))
697   Объявляет — FAssetBundleData Imported1;
698   Если (TestNotEqual("Single-asset bundle: Export with no defaults: Asset bundle data re-imports successfully", Struct->ImportText(*Exported, &Imported1, nullptr, PPF_None, GLog->Get(), Struct->GetName()), NullTChar))
701     Вызывает TestEqual("Single-asset bundle: Export with no defaults: Re-imported asset bundle data matches", Imported1, AssetBundles)
705 Вызывает Exported.Reset()
706 Вызывает Struct->ExportText(Exported, &AssetBundles, &AssetBundles, nullptr, PPF_None, nullptr)
707 Если (TestFalse("Single-asset bundle: Export with defaults: Exported text not empty", Exported.IsEmpty()))
709   Объявляет — FAssetBundleData Imported2;
710   Если (TestNotEqual("Single-asset bundle: Export with defaults: Asset bundle data re-imports successfully", Struct->ImportText(*Exported, &Imported2, nullptr, PPF_None, GLog->Get(), Struct->GetName()), NullTChar))
713     Вызывает TestEqual("Single-asset bundle: Export with defaults: Re-imported asset bundle data matches", Imported2, AssetBundles)
718 Записывает в Entry.BundleName значение "TestBundle"
719 Вызывает Entry.AssetPaths.Add(FTopLevelAssetPath("/Game/Characters/Geoff.Geoff"))
720 Вызывает Entry.AssetPaths.Add(FTopLevelAssetPath("/Game/Characters/Mary.Mary"))
722 Вызывает Exported.Reset()
723 Вызывает Struct->ExportText(Exported, &AssetBundles, nullptr, nullptr, PPF_None, nullptr)
724 Если (TestFalse("Multi-asset bundle: Export with no defaults: Exported text not empty", Exported.IsEmpty()))
726   Объявляет — FAssetBundleData Imported3;
727   Если (TestNotEqual("Multi-asset bundle: Export with no defaults: Asset bundle data re-imports successfully", Struct->ImportText(*Exported, &Imported3, nullptr, PPF_None, GLog->Get(), Struct->GetName()), NullTChar))
730     Вызывает TestEqual("Multi-asset bundle: Export with no defaults: Re-imported asset bundle data matches", Imported3, AssetBundles)
734 Вызывает Exported.Reset()
735 Вызывает Struct->ExportText(Exported, &AssetBundles, &AssetBundles, nullptr, PPF_None, nullptr)
736 Если (TestFalse("Multi-asset bundle: Export with defaults: Exported text not empty", Exported.IsEmpty()))
738   Объявляет — FAssetBundleData Imported4;
739   Если (TestNotEqual("Multi-asset bundle: Export with defaults: Asset bundle data re-imports successfully", Struct->ImportText(*Exported, &Imported4, nullptr, PPF_None, GLog->Get(), Struct->GetName()), NullTChar))
742     Вызывает TestEqual("Multi-asset bundle: Export with defaults: Re-imported asset bundle data matches", Imported4, AssetBundles)
745 Возвращает true
```

<a id="sym-1238449"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1238450"></a>

## FAssetIdentifier::WriteCompactBinary

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 40 · function

```
void FAssetIdentifier::WriteCompactBinary(FCbWriter & Writer) const
```

AST · строки 40–51

```
42 Вызывает Writer.BeginArray()
43 Объявляет — FName PrimaryAssetTypeName = (FName)PrimaryAssetType;
44 Операция — Writer << PrimaryAssetTypeName
45 Операция — Writer << PackageName
46 Если (!ObjectName.IsNone())
48   Операция — Writer << ObjectName
50 Вызывает Writer.EndArray()
```

<a id="sym-1238451"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 53 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FAssetIdentifier & Identifier)
```

AST · строки 53–85

```
55 Объявляет — FCbArrayView ArrayView = Field.AsArrayView();
56 Если (ArrayView.Num() < 2)
58   Записывает в Identifier значение FAssetIdentifier()
59   Возвращает false
61 Объявляет — FCbFieldViewIterator Iter = ArrayView.CreateViewIterator();
62 Объявляет — FName PrimaryAssetTypeName;
63 Если (LoadFromCompactBinary(Iter++, PrimaryAssetTypeName))
65   Записывает в Identifier.PrimaryAssetType значение PrimaryAssetTypeName
67 Иначе
69   Записывает в Identifier значение FAssetIdentifier()
70   Возвращает false
72 Если (!LoadFromCompactBinary(Iter++, Identifier.PackageName))
74   Возвращает false
76 Если (ArrayView.Num() >= 3)
78   Если (!LoadFromCompactBinary(Iter++, Identifier.ObjectName))
80     Записывает в Identifier значение FAssetIdentifier()
81     Возвращает false
84 Возвращает true
```

<a id="sym-1238452"></a>

## SerializeForLog

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 87 · function

```
void SerializeForLog(FCbWriter & Writer,const FAssetIdentifier & Value)
```

AST · строки 87–99

```
89 Вызывает Writer.BeginObject()
90 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("AssetIdentifier"))
91 Объявляет — TStringBuilder<256> Text;
92 Вызывает Value.AppendString(Text)
93 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), Text)
94 Вызывает Writer.AddString(ANSITEXTVIEW("PackageName"), WriteToUtf8String<256>(Value.PackageName))
95 Вызывает Writer.AddString(ANSITEXTVIEW("PrimaryAssetType"), WriteToUtf8String<256>(Value.PrimaryAssetType.GetName()))
96 Вызывает Writer.AddString(ANSITEXTVIEW("ObjectName"), WriteToUtf8String<256>(Value.ObjectName))
97 Вызывает Writer.AddString(ANSITEXTVIEW("ValueName"), WriteToUtf8String<256>(Value.ValueName))
98 Вызывает Writer.EndObject()
```

<a id="sym-1238453"></a>

## UE::AssetRegistry::Private::SplitIntoOuterPathAndAssetName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 103 · function

```
FAssetPathParts UE::AssetRegistry::Private::SplitIntoOuterPathAndAssetName(FStringView InObjectPath)
```

AST · строки 103–112

```
105 Объявляет — constexpr FAsciiSet Delimiters(SUBOBJECT_DELIMITER ".");
106 Объявляет — FStringView OuterPathPlusDelimiter = FAsciiSet::TrimSuffixWithout(InObjectPath, Delimiters);
108 Возвращает FAssetPathParts{ OuterPathPlusDelimiter.LeftChop(1), InObjectPath.RightChop(OuterPathPlusDelimiter.Len()) }
```

<a id="sym-1238454"></a>

## UE::AssetRegistry::Private::ConcatenateOuterPathAndObjectName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 114 · function

```
void UE::AssetRegistry::Private::ConcatenateOuterPathAndObjectName(FStringBuilderBase & Builder,FName OuterPath,FName ObjectName)
```

AST · строки 114–141

```
122 Объявляет — int32 StartingLen = Builder.Len();
123 Операция — Builder << OuterPath
125 Объявляет — TCHAR Delimiter = '.';
127 Объявляет — FStringView OuterPathView = Builder.ToView().Mid(StartingLen, Builder.Len() - StartingLen);
128 Объявляет — int32 DotIndex = 0;
129 Если (OuterPathView.FindChar('.', DotIndex))
132   Объявляет — int32 SubobjectDelimIndex = 0;
133   Если (!OuterPathView.RightChop(DotIndex + 1).FindChar(SUBOBJECT_DELIMITER_CHAR, SubobjectDelimIndex))
136     Записывает в Delimiter значение SUBOBJECT_DELIMITER_CHAR
140 Операция — Builder << Delimiter << ObjectName
```

<a id="sym-1238455"></a>

## UE::AssetRegistry::Private::FVersePathHelper::FVersePathHelper

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 146 · prototype

```
UE::AssetRegistry::Private::FVersePathHelper::FVersePathHelper()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1238456"></a>

## UE::AssetRegistry::Private::FVersePathHelper::FVersePathHelper

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 147 · prototype

```
UE::AssetRegistry::Private::FVersePathHelper::FVersePathHelper(const FVersePathHelper &)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1238457"></a>

## UE::AssetRegistry::Private::FVersePathHelper::operator =

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 149 · prototype

```
FVersePathHelper & UE::AssetRegistry::Private::FVersePathHelper::operator =(const FVersePathHelper &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1238458"></a>

## UE::AssetRegistry::Private::FVersePathHelper::IsGeneratedBlueprintClass

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 151 · function

```
bool UE::AssetRegistry::Private::FVersePathHelper::IsGeneratedBlueprintClass(const FTopLevelAssetPath & AssetClassPath)
```

AST · строки 151–185

```
155 Вызывает check(IsInGameThread())
157 Объявляет — const uint64 ExpectedVersionNumber = GetRegisteredNativeClassesVersionNumber();
158 Если (!VersionNumber.IsSet() || VersionNumber.GetValue() != ExpectedVersionNumber)
160   Записывает в VersionNumber значение ExpectedVersionNumber
161   Вызывает GeneratedBlueprintClassPaths.Reset()
163   Объявляет — const UClass* BlueprintGeneratedClass = FindObject<UClass>(GetClassPathBlueprintGeneratedClass());
164   Если (BlueprintGeneratedClass != nullptr)
166     Объявляет — TArray<UClass*> DerivedClasses;
167     Вызывает GetDerivedClasses(BlueprintGeneratedClass, DerivedClasses, true)
169     Вызывает GeneratedBlueprintClassPaths.Reserve(1 + DerivedClasses.Num())
170     Если (!BlueprintGeneratedClass->HasAnyClassFlags(CLASS_Abstract))
172       Вызывает GeneratedBlueprintClassPaths.Add(BlueprintGeneratedClass->GetClassPathName())
174     Перебор — for (const UClass* DerivedClass : DerivedClasses)
176       Если (!DerivedClass->HasAnyClassFlags(CLASS_Abstract))
178         Вызывает GeneratedBlueprintClassPaths.Add(DerivedClass->GetClassPathName())
184 Возвращает GeneratedBlueprintClassPaths.Contains(AssetClassPath)
```

<a id="sym-1238459"></a>

## UE::AssetData::Private::ParseAssetBundles

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 197 · function

```
TSharedPtr<FAssetBundleData,ESPMode::ThreadSafe> UE::AssetData::Private::ParseAssetBundles(const TCHAR * Text,const FAssetData & Context)
```

AST · строки 197–219

```
200 Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NonPackage, ESoftObjectPathSerializeType::AlwaysSerialize);
202 Объявляет — FAssetBundleData Temp;
203 Если (!Temp.ImportTextItem(Text, PPF_None, nullptr, (FOutputDevice*)GWarn))
208   Объявляет — UScriptStruct& Struct = *TBaseStructure<FAssetBundleData>::Get();
209   Вызывает Struct.ImportText(Text, &Temp, nullptr, PPF_None, (FOutputDevice*)GWarn, [&]() { return Context.AssetName.ToString(); })
213 Если (Temp.Bundles.Num() > 0)
215   Возвращает TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>(new FAssetBundleData(MoveTemp(Temp)))
218 Возвращает TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>()
```

<a id="sym-1238460"></a>

## UE::AssetData::Private::ParseAssetBundles::__anond222cb590102

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 210 · function

```
UE::AssetData::Private::ParseAssetBundles::__anond222cb590102()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&]
210 Возвращает Context.AssetName.ToString()
```

<a id="sym-1238461"></a>

## UE::AssetRegistry::FChunkArrayRegistryEntry::FChunkArrayRegistryEntry

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 229 · function

```
UE::AssetRegistry::FChunkArrayRegistryEntry::FChunkArrayRegistryEntry(FAssetData::FChunkArray && InChunkArray)
```

AST · строки 229–232

```
230 Инициализирует — : ChunkArray(MoveTemp(InChunkArray))
231 Пустое тело функции.
```

<a id="sym-1238462"></a>

## UE::AssetRegistry::FChunkArrayRegistryEntry::operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 234 · function

```
bool UE::AssetRegistry::FChunkArrayRegistryEntry::operator ==(const FChunkArrayRegistryEntry & OtherEntry) const
```

Результат определяет оператор == для левого операнда ChunkArray и правого операнда OtherEntry.ChunkArray.

AST · строки 234–238

```
237 Возвращает ChunkArray == OtherEntry.ChunkArray
```

<a id="sym-1238463"></a>

## UE::AssetRegistry::FChunkArrayRegistryEntry::GetChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 240 · function

```
FAssetData::FChunkArrayView UE::AssetRegistry::FChunkArrayRegistryEntry::GetChunkIDs() const
```

AST · строки 240–243

```
242 Возвращает ChunkArray
```

<a id="sym-1238464"></a>

## UE::AssetRegistry::GetTypeHash

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 245 · function

```
uint32 UE::AssetRegistry::GetTypeHash(const FChunkArrayRegistryEntry & InEntry)
```

AST · строки 245–253

```
247 Объявляет — uint32 Hash = 0;
248 Перебор — for (int32 ChunkID : InEntry.ChunkArray)
250   Записывает в Hash значение ::HashCombineFast(Hash, ::GetTypeHash(ChunkID))
252 Возвращает Hash
```

<a id="sym-1238465"></a>

## UE::AssetRegistry::FChunkArrayRegistryEntry::GetAllocatedSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 255 · function

```
SIZE_T UE::AssetRegistry::FChunkArrayRegistryEntry::GetAllocatedSize() const
```

Возвращает результат ChunkArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает ChunkArray.GetAllocatedSize()
```

<a id="sym-1238466"></a>

## UE::AssetRegistry::FChunkArrayRegistry::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 268 · function

```
FChunkArrayRegistryHandle UE::AssetRegistry::FChunkArrayRegistry::FindOrAdd(const FAssetData::FChunkArrayView & InChunkIDs)
```

AST · строки 268–273

```
271 Объявляет — FAssetData::FChunkArray ChunkArray = FAssetData::FChunkArray(InChunkIDs);
272 Возвращает FindOrAdd(MoveTemp(ChunkArray))
```

<a id="sym-1238467"></a>

## UE::AssetRegistry::FChunkArrayRegistry::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 275 · function

```
FChunkArrayRegistryHandle UE::AssetRegistry::FChunkArrayRegistry::FindOrAdd(FAssetData::FChunkArray && InChunkIDs)
```

AST · строки 275–280

```
278 Вызывает Algo::Sort(InChunkIDs)
279 Возвращает FindOrAddSorted(MoveTemp(InChunkIDs))
```

<a id="sym-1238468"></a>

## UE::AssetRegistry::FChunkArrayRegistry::FindOrAddSorted

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 282 · function

```
FChunkArrayRegistryHandle UE::AssetRegistry::FChunkArrayRegistry::FindOrAddSorted(FAssetData::FChunkArray && InChunkIDs)
```

AST · строки 282–311

```
285 Вызывает InChunkIDs.SetNum(Algo::Unique(InChunkIDs))
287 Объявляет — FChunkArrayRegistryHandle Index;
288 Если (!InChunkIDs.IsEmpty())
290   Объявляет — FChunkArrayRegistryEntry Entry(MoveTemp(InChunkIDs));
291   Объявляет — const uint32 Hash = GetTypeHash(Entry);
293   Объявляет — const UE::TReadScopeLock _(Lock);
294   Записывает в Index значение ChunkArrays.FindIdByHash(Hash, Entry)
297   Если (!Index.IsValidId())
302     Объявляет — const UE::TWriteScopeLock _(Lock);
303     Записывает в Index значение ChunkArrays.FindIdByHash(Hash, Entry)
304     Если (!Index.IsValidId())
306       Записывает в Index значение ChunkArrays.EmplaceByHash(Hash, MoveTemp(Entry))
310 Возвращает Index
```

<a id="sym-1238469"></a>

## UE::AssetRegistry::FChunkArrayRegistry::GetChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 313 · function

```
FAssetData::FChunkArrayView UE::AssetRegistry::FChunkArrayRegistry::GetChunkIDs(FChunkArrayRegistryHandle ChunkArrayRegistryHandle) const
```

AST · строки 313–322

```
315 Объявляет — FAssetData::FChunkArrayView ChunkIDs;
316 Если (ChunkArrayRegistryHandle.IsValidId())
318   Объявляет — const UE::TReadScopeLock _(Lock);
319   Записывает в ChunkIDs значение ChunkArrays[ChunkArrayRegistryHandle].GetChunkIDs()
321 Возвращает ChunkIDs
```

<a id="sym-1238470"></a>

## UE::AssetRegistry::FChunkArrayRegistry::GetAllocatedSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 324 · function

```
SIZE_T UE::AssetRegistry::FChunkArrayRegistry::GetAllocatedSize() const
```

AST · строки 324–333

```
326 Объявляет — SIZE_T AllocatedSize = sizeof(*this);
327 Обновляет AllocatedSize операцией += с ChunkArrays.GetAllocatedSize()
328 Перебор — for (const FChunkArrayRegistryEntry& Entry : ChunkArrays)
330   Обновляет AllocatedSize операцией += с Entry.GetAllocatedSize()
332 Возвращает AllocatedSize
```

<a id="sym-1238471"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 343 · function

```
FAssetData::FAssetData(FName InPackageName,FName InPackagePath,FName InAssetName,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags,TArrayView<const int32> InChunkIDs,uint32 InPackageFlags)
```

AST с фрагментами · строки 343–362

```
344 Инициализирует — : PackageName(InPackageName) , PackagePath(InPackagePath) , AssetName(InAssetName) , AssetClassPath(InAssetClassPathName) , PackageFlags(InPackageFlags)
350 Вызывает SetTagsAndAssetBundles(MoveTemp(InTags))
352 Объявляет — FNameBuilder ObjectPathStr(PackageName);
353 Операция — ObjectPathStr << TEXT('.')
354 Вызывает AssetName.AppendString(ObjectPathStr)
355 Ветка препроцессора — #if WITH_EDITORONLY_DATA
356   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectPath = FName(FStringView(ObjectPathStr));
358   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
361 Вызывает SetChunkIDs(InChunkIDs)
```

<a id="sym-1238472"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 364 · function

```
FAssetData::FAssetData(FStringView InLongPackageName,FStringView InObjectPath,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags,TArrayView<const int32> InChunkIDs,uint32 InPackageFlags)
```

AST с фрагментами · строки 364–403

```
365 Инициализирует — : PackageName(InLongPackageName) , AssetClassPath(InAssetClassPathName) , PackageFlags(InPackageFlags)
369 Объявляет — using namespace UE::AssetRegistry::Private;
371 Ветка препроцессора — #if WITH_EDITORONLY_DATA
372   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectPath = FName(InObjectPath);
374   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
377 Вызывает SetTagsAndAssetBundles(MoveTemp(InTags))
382 Записывает в PackagePath значение FName(FPathViews::GetPath(InLongPackageName))
383 Если (PackagePath.IsNone())
385   Если (int32 Unused = INDEX_NONE; !InLongPackageName.FindChar(TEXT('/'), Unused))
388     Записывает в PackagePath значение PackageName
392 Объявляет — const FAssetPathParts Parts = SplitIntoOuterPathAndAssetName(InObjectPath);
393 Записывает в AssetName значение FName(Parts.InnermostName)
395 Ветка препроцессора — #if WITH_EDITORONLY_DATA
396   Если (!Parts.OuterPath.Equals(InLongPackageName, ESearchCase::IgnoreCase))
398     Записывает в OptionalOuterPath значение FName(Parts.OuterPath)
402 Вызывает SetChunkIDs(InChunkIDs)
```

<a id="sym-1238473"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 405 · function

```
FAssetData::FAssetData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags)
```

AST · строки 405–408

```
406 Инициализирует — : FAssetData(InAsset, InCreationFlags, EAssetRegistryTagsCaller::Uncategorized)
407 Пустое тело функции.
```

<a id="sym-1238474"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 410 · function

```
FAssetData::FAssetData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags,EAssetRegistryTagsCaller Caller)
```

AST с фрагментами · строки 410–449

```
412 Если (InAsset != nullptr)
414   Ветка препроцессора — #if WITH_EDITORONLY_DATA
416     Объявляет — const UClass* InClass = Cast<UClass>(InAsset);
417     Если (InClass && InClass->ClassGeneratedBy && !EnumHasAnyFlags(InCreationFlags, FAssetData::ECreationFlags::AllowBlueprintClass))
420       Записывает в InAsset значение InClass->ClassGeneratedBy
424   Объявляет — const UPackage* Package = InAsset->GetPackage();
426   Записывает в PackageName значение Package->GetFName()
427   Записывает в PackagePath значение FName(*FPackageName::GetLongPackagePath(Package->GetName()))
428   Записывает в AssetName значение InAsset->GetFName()
429   Записывает в AssetClassPath значение InAsset->GetClass()->GetPathName()
430   Ветка препроцессора — #if WITH_EDITORONLY_DATA
431     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectPath = FName(*InAsset->GetPathName());
433     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InAsset->GetOuter() != Package)
436     Записывает в OptionalOuterPath значение *InAsset->GetOuter()->GetPathName()
440   Если (!EnumHasAnyFlags(InCreationFlags, FAssetData::ECreationFlags::SkipAssetRegistryTagsGathering))
442     Объявляет — FAssetRegistryTagsContextData Context(InAsset, Caller);
443     Вызывает InAsset->GetAssetRegistryTags(Context, *this)
446   Записывает в PackageFlags значение Package->GetPackageFlags()
447   Вызывает SetChunkIDs(Package->GetChunkIDs())
```

<a id="sym-1238475"></a>

## FAssetData::GetSoftObjectPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 451 · function

```
FSoftObjectPath FAssetData::GetSoftObjectPath() const
```

AST · строки 451–463

```
453 Если (IsTopLevelAsset())
455   Возвращает FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageName, AssetName))
457 Иначе
459   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
460   Вызывает AppendObjectPath(Builder)
461   Возвращает FSoftObjectPath(Builder.ToView())
```

<a id="sym-1238476"></a>

## FAssetData::IsUAsset

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 465 · function

```
bool FAssetData::IsUAsset(UObject * InAsset)
```

AST · строки 465–488

```
467 Если (InAsset == nullptr)
469   Возвращает false
472 Ветка препроцессора — #if WITH_EDITORONLY_DATA
473   Если (InAsset->IsPackageExternal())
475     Возвращает false
479 Объявляет — const UPackage* Package = InAsset->GetPackage();
481 Объявляет — TStringBuilder<FName::StringBufferSize> AssetNameStrBuilder;
482 Вызывает InAsset->GetPathName(Package, AssetNameStrBuilder)
484 Объявляет — TStringBuilder<FName::StringBufferSize> PackageNameStrBuilder;
485 Вызывает Package->GetFName().AppendString(PackageNameStrBuilder)
487 Возвращает DetectIsUAssetByNames(PackageNameStrBuilder, AssetNameStrBuilder)
```

<a id="sym-1238477"></a>

## FAssetData::IsTopLevelAsset

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 490 · function

```
bool FAssetData::IsTopLevelAsset() const
```

AST · строки 490–509

```
492 Ветка препроцессора — #if WITH_EDITORONLY_DATA
493   Если (OptionalOuterPath.IsNone())
496     Возвращает true
499   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
500   Вызывает AppendObjectPath(Builder)
502   Объявляет — int32 SubObjectIndex;
503   Вызывает FStringView(Builder).FindChar(SUBOBJECT_DELIMITER_CHAR, SubObjectIndex)
504   Возвращает SubObjectIndex == INDEX_NONE
505   Ветка препроцессора — #else
507     Возвращает true
```

<a id="sym-1238478"></a>

## FAssetData::IsTopLevelAsset

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 511 · function

```
bool FAssetData::IsTopLevelAsset(UObject * Object)
```

AST · строки 511–523

```
513 Если (!Object)
515   Возвращает false
517 Объявляет — UObject* Outer = Object->GetOuter();
518 Если (!Outer)
520   Возвращает false
522 Возвращает Outer->IsA<UPackage>()
```

<a id="sym-1238479"></a>

## FAssetData::GetVersePath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 525 · function

```
UE::Core::FVersePath FAssetData::GetVersePath() const
```

AST · строки 525–569

```
527 Если (!IsValid() || !IsTopLevelAsset())
529   Возвращает {}
532 Если (AssetClassPath == UVerseClass::StaticClass()->GetClassPathName())
534   Объявляет — FName PackageVersePath;
535   Объявляет — FName PackageRelativeVersePath;
536   Если (GetTagValue(UVerseClass::PackageVersePathTagName, PackageVersePath) && GetTagValue(UVerseClass::PackageRelativeVersePathTagName, PackageRelativeVersePath))
538     Объявляет — FNameBuilder PackageVersePathBuilder;
539     Вызывает PackageVersePath.ToString(PackageVersePathBuilder)
541     Объявляет — FNameBuilder PackageRelativeVersePathBuilder;
542     Вызывает PackageRelativeVersePath.ToString(PackageRelativeVersePathBuilder)
544     Объявляет — UE::Core::FVersePath Result;
545     Если (UE::Core::FVersePath::TryMake(Result, FPaths::Combine(PackageVersePathBuilder, PackageRelativeVersePathBuilder)))
547       Возвращает Result
551   Возвращает {}
554 Объявляет — FName VerseAssetName = AssetName;
556 Если (UE::AssetRegistry::Private::GVersePathHelper.IsGeneratedBlueprintClass(AssetClassPath))
558   Объявляет — FNameBuilder AssetNameBuilder(AssetName);
559   Объявляет — FStringView AssetNameView(AssetNameBuilder);
560   Если (AssetNameView.EndsWith(TEXT("_C"), ESearchCase::CaseSensitive))
562     Вызывает AssetNameView.LeftChopInline(2)
564     Записывает в VerseAssetName значение FName(AssetNameView)
568 Возвращает FPackageName::GetVersePath(FTopLevelAssetPath(PackageName, VerseAssetName))
```

<a id="sym-1238480"></a>

## FAssetData::GetClass

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 571 · function

```
UClass * FAssetData::GetClass(EResolveClass ResolveClass) const
```

AST · строки 571–597

```
573 Если ( !IsValid() )
576   Возвращает nullptr
579 Объявляет — UClass* FoundClass = FindObject<UClass>(AssetClassPath);
580 Если (!FoundClass)
583   Объявляет — FString NewPath = FLinkerLoad::FindNewPathNameForClass(AssetClassPath.ToString(), false);
584   Если (!NewPath.IsEmpty())
586     Записывает в FoundClass значение FindObject<UClass>(nullptr, *NewPath)
591 Если (!FoundClass && ResolveClass == EResolveClass::Yes)
593   Записывает в FoundClass значение LoadObject<UClass>(nullptr, *AssetClassPath.ToString())
596 Возвращает FoundClass
```

<a id="sym-1238481"></a>

## FAssetData::GetChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 600 · function

```
FAssetData::FChunkArrayView FAssetData::GetChunkIDs() const
```

Возвращает результат UE::AssetRegistry::GChunkArrayRegistry.GetChunkIDs с аргументами ChunkArrayRegistryHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает UE::AssetRegistry::GChunkArrayRegistry.GetChunkIDs(ChunkArrayRegistryHandle)
```

<a id="sym-1238482"></a>

## FAssetData::SetChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 605 · function

```
void FAssetData::SetChunkIDs(FChunkArray && InChunkIDs)
```

AST · строки 605–608

```
607 Записывает в ChunkArrayRegistryHandle значение UE::AssetRegistry::GChunkArrayRegistry.FindOrAdd(MoveTemp(InChunkIDs))
```

<a id="sym-1238483"></a>

## FAssetData::SetChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 610 · function

```
void FAssetData::SetChunkIDs(const FChunkArrayView & InChunkIDs)
```

AST · строки 610–613

```
612 Записывает в ChunkArrayRegistryHandle значение UE::AssetRegistry::GChunkArrayRegistry.FindOrAdd(InChunkIDs)
```

<a id="sym-1238484"></a>

## FAssetData::AddChunkID

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 615 · function

```
void FAssetData::AddChunkID(int32 ChunkID)
```

AST · строки 615–635

```
618 Объявляет — const FChunkArrayView CurrentChunkIDs = GetChunkIDs();
619 Объявляет — const int32 NumChunkIDs = CurrentChunkIDs.Num();
620 Объявляет — const int32 InsertIndex = Algo::LowerBound(CurrentChunkIDs, ChunkID);
621 Если (CurrentChunkIDs.IsValidIndex(InsertIndex) && (CurrentChunkIDs[InsertIndex] == ChunkID))
623   Завершает вызов без значения
627 Объявляет — const FChunkArrayView BeforeInserted = CurrentChunkIDs.Left(InsertIndex);
628 Объявляет — const FChunkArrayView AfterInserted = CurrentChunkIDs.RightChop(InsertIndex);
629 Объявляет — FChunkArray NewChunkIDs;
630 Вызывает NewChunkIDs.Reserve(NumChunkIDs + 1)
631 Вызывает NewChunkIDs.Append(BeforeInserted.GetData(), BeforeInserted.Num())
632 Вызывает NewChunkIDs.Add(ChunkID)
633 Вызывает NewChunkIDs.Append(AfterInserted.GetData(), AfterInserted.Num())
634 Записывает в ChunkArrayRegistryHandle значение UE::AssetRegistry::GChunkArrayRegistry.FindOrAddSorted(MoveTemp(NewChunkIDs))
```

<a id="sym-1238485"></a>

## FAssetData::ClearChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 637 · function

```
void FAssetData::ClearChunkIDs()
```

AST · строки 637–640

```
639 Вызывает SetChunkIDs(FChunkArray())
```

<a id="sym-1238486"></a>

## FAssetData::HasSameChunkIDs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 642 · function

```
bool FAssetData::HasSameChunkIDs(const FAssetData & OtherAssetData) const
```

Результат определяет оператор == для левого операнда ChunkArrayRegistryHandle и правого операнда OtherAssetData.ChunkArrayRegistryHandle.

AST · строки 642–645

```
644 Возвращает ChunkArrayRegistryHandle == OtherAssetData.ChunkArrayRegistryHandle
```

<a id="sym-1238487"></a>

## FAssetData::GetChunkArrayRegistryAllocatedSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 647 · function

```
SIZE_T FAssetData::GetChunkArrayRegistryAllocatedSize()
```

Возвращает результат UE::AssetRegistry::GChunkArrayRegistry.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает UE::AssetRegistry::GChunkArrayRegistry.GetAllocatedSize()
```

<a id="sym-1238488"></a>

## FAssetData::SetTagsAndAssetBundles

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 652 · function

```
void FAssetData::SetTagsAndAssetBundles(FAssetDataTagMap && Tags)
```

AST · строки 652–687

```
654 Объявляет — using namespace UE::AssetData::Private;
656 Цикл — for (FAssetDataTagMap::TIterator Iter(Tags); Iter; ++Iter)
658   Если (Iter->Key.IsNone())
660     Вызывает ensureMsgf(!Iter->Key.IsNone(), TEXT("FAssetData::SetTagsAndAssetBundles called on %s with empty key name. Empty key names are invalid. The Tag will be removed."), *this->GetFullName())
663     Вызывает Iter.RemoveCurrent()
664     Переходит к следующей итерации — continue;
666   Если (Iter->Value.IsEmpty())
668     Вызывает ensureMsgf(!Iter->Value.IsEmpty(), TEXT("FAssetData::SetTagsAndAssetBundles called on %s with empty value for tag %s. Empty values are invalid. The Tag will be removed."), *this->GetFullName(), *Iter->Key.ToString())
671     Вызывает Iter.RemoveCurrent()
672     Переходит к следующей итерации — continue;
676 Объявляет — FString AssetBundles;
677 Если (Tags.RemoveAndCopyValue(GAssetBundleDataName, AssetBundles))
679   Записывает в TaggedAssetBundles значение ParseAssetBundles(*AssetBundles, *this)
681 Иначе
683   Вызывает TaggedAssetBundles.Reset()
686 Записывает в TagsAndValues значение Tags.Num() > 0 ? FAssetDataTagMapSharedView(MoveTemp(Tags)) : FAssetDataTagMapSharedView()
```

<a id="sym-1238489"></a>

## FAssetData::GetPrimaryAssetId

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 689 · function

```
FPrimaryAssetId FAssetData::GetPrimaryAssetId() const
```

AST · строки 689–700

```
691 Объявляет — FName PrimaryAssetType = GetTagValueRef<FName>(FPrimaryAssetId::PrimaryAssetTypeTag);
692 Объявляет — FName PrimaryAssetName = GetTagValueRef<FName>(FPrimaryAssetId::PrimaryAssetNameTag);
694 Если (!PrimaryAssetType.IsNone() && !PrimaryAssetName.IsNone())
696   Возвращает FPrimaryAssetId(PrimaryAssetType, PrimaryAssetName)
699 Возвращает FPrimaryAssetId()
```

<a id="sym-1238490"></a>

## FAssetData::SerializeForCacheInternal

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 702 · function

```
void FAssetData::SerializeForCacheInternal(FArchive & Ar,FAssetRegistryVersion::Type Version,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type))
```

AST с фрагментами · строки 702–793

```
707 Объявляет — FName OldObjectPath;
708 Если (Version < FAssetRegistryVersion::RemoveAssetPathFNames)
710   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << OldObjectPath;
712   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
715 Операция — Ar << PackagePath
718 Если (Version >= FAssetRegistryVersion::ClassPaths)
720   Операция — Ar << AssetClassPath
722 Иначе
724   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << AssetClass;
726   Записывает в AssetClassPath значение FAssetData::TryConvertShortClassNameToPathName(AssetClass, ELogVerbosity::NoLogging)
727   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
730 Операция — Ar << PackageName
731 Операция — Ar << AssetName
733 Ветка препроцессора — #if WITH_EDITORONLY_DATA
734   Если (Version >= FAssetRegistryVersion::RemoveAssetPathFNames)
736     Если (!Ar.IsFilterEditorOnly())
738       Операция — Ar << OptionalOuterPath
740     Иначе
740       Если (Ar.IsLoading())
742         Записывает в OptionalOuterPath значение NAME_None
745   Иначе
747     Вызывает check(Ar.IsLoading())
748     Вызывает check(!OldObjectPath.IsNone())
750     Объявляет — using namespace UE::AssetRegistry::Private;
752     Записывает в OptionalOuterPath значение NAME_None
753     Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
754     Операция — Builder << PackageName << '.' << AssetName
755     Если (OldObjectPath != *Builder)
757       Вызывает Builder.Reset()
758       Операция — Builder << OldObjectPath
759       Объявляет — FAssetPathParts Parts = SplitIntoOuterPathAndAssetName(Builder.ToView());
760       Если (PackageName.ToString() != Parts.OuterPath)
762         Записывает в OptionalOuterPath значение FName(Parts.OuterPath)
768 Вызывает SerializeTagsAndBundles(Ar, *this, Version)
770 Объявляет — FAssetData::FChunkArray SerializedChunkIDs;
771 Если (Ar.IsSaving())
773   Записывает в SerializedChunkIDs значение GetChunkIDs()
774   Операция — Ar << SerializedChunkIDs
776 Иначе
778   Операция — Ar << SerializedChunkIDs
779   Вызывает check(Algo::IsSorted(SerializedChunkIDs))
780   Записывает в ChunkArrayRegistryHandle значение UE::AssetRegistry::GChunkArrayRegistry.FindOrAddSorted(MoveTemp(SerializedChunkIDs))
783 Операция — Ar << PackageFlags
785 Ветка препроцессора — #if WITH_EDITORONLY_DATA
787   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
788   Вызывает AppendObjectPath(Builder)
789   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectPath = *Builder;
791   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1238491"></a>

## FAssetData::NetworkWrite

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 795 · function

```
void FAssetData::NetworkWrite(FCbWriter & Writer,bool bWritePackageName) const
```

AST · строки 795–839

```
798 Вызывает Writer.BeginObject()
799 Если (bWritePackageName)
801   Операция — Writer << "P" << PackagePath
802   Операция — Writer << "Q" << PackageName
803   Ветка препроцессора — #if WITH_EDITORONLY_DATA
804     Операция — Writer << "OO" << OptionalOuterPath
807 Операция — Writer << "N" << AssetName
808 Операция — Writer << "C" << AssetClassPath.ToString()
809 Если (TagsAndValues.Num() != 0 || TaggedAssetBundles)
811   Вызывает Writer.BeginArray("T")
812   Вызывает TagsAndValues.ForEach([&Writer](const TPair<FName, FAssetTagValueRef>& Pair) { Writer.BeginObject(); Writer << "K" << Pair.Key; Writer << "V" << Pair.Value.GetStorageString(); Writer.EndObject(); })
819   Если (TaggedAssetBundles)
821     Объявляет — FString ValueText;
822     Вызывает TaggedAssetBundles->ExportTextItem(ValueText, FAssetBundleData(), nullptr, PPF_None, nullptr)
824     Вызывает Writer.BeginObject()
825     Операция — Writer << "K" << GAssetBundleDataName
826     Операция — Writer << "V" << ValueText
827     Вызывает Writer.EndObject()
829   Вызывает Writer.EndArray()
832 Объявляет — FChunkArrayView CurrentChunkIDs = GetChunkIDs();
833 Если (!CurrentChunkIDs.IsEmpty())
835   Объявляет — FChunkArray SerializedChunkIDs(CurrentChunkIDs);
836   Операция — Writer << "I" << SerializedChunkIDs
838 Вызывает Writer.EndObject()
```

<a id="sym-1238492"></a>

## FAssetData::NetworkWrite::__anond222cb590202

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 813 · function

```
FAssetData::NetworkWrite::__anond222cb590202(const TPair<FName, FAssetTagValueRef>& Pair)
```

Лямбда AST · строки 813–818

```
812 Захват лямбды — [&Writer]
814 Вызывает Writer.BeginObject()
815 Операция — Writer << "K" << Pair.Key
816 Операция — Writer << "V" << Pair.Value.GetStorageString()
817 Вызывает Writer.EndObject()
```

<a id="sym-1238493"></a>

## FAssetData::TryNetworkRead

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 841 · function

```
bool FAssetData::TryNetworkRead(FCbFieldView Field,bool bReadPackageName,FName InPackageName)
```

AST с фрагментами · строки 841–915

```
843 Объявляет — bool bOk = true;
844 Объявляет — FCbObjectView Object = Field.AsObjectView();
845 Обновляет bOk операцией &= с !Field.HasError()
847 Объявляет — bool bHasAssetName = LoadFromCompactBinary(Object["N"], AssetName);
848 Обновляет bOk операцией &= с bHasAssetName
849 Если (bReadPackageName)
851   Записывает в bOk значение LoadFromCompactBinary(Object["P"], PackagePath) & bOk
852   Записывает в bOk значение LoadFromCompactBinary(Object["Q"], PackageName) & bOk
853   Ветка препроцессора — #if WITH_EDITORONLY_DATA
854     Записывает в bOk значение LoadFromCompactBinary(Object["OO"], OptionalOuterPath) & bOk
857 Иначе
859   Если (bHasAssetName)
861     Записывает в PackagePath значение FName(FPathViews::GetPath(WriteToString<256>(InPackageName)))
863   Иначе
865     Записывает в PackagePath значение NAME_None
867   Записывает в PackageName значение InPackageName
869 Объявляет — FString ClassPath;
870 Если (LoadFromCompactBinary(Object["C"], ClassPath))
872   Записывает в bOk значение AssetClassPath.TrySetPath(ClassPath) & bOk
874 Иначе
876   Вызывает AssetClassPath.Reset()
877   Записывает в bOk значение false
880 Объявляет — FCbFieldView TagsField = Object["T"];
881 Объявляет — FCbArrayView TagsArray = TagsField.AsArrayView();
882 Если (!TagsField.HasError())
884   Объявляет — FAssetDataTagMap Tags;
885   Вызывает Tags.Reserve(IntCastChecked<int32>(TagsArray.Num()))
886   Перебор — for (FCbFieldView TagField : TagsArray)
888     Объявляет — FName TagName;
889     Записывает в bOk значение LoadFromCompactBinary(TagField["K"], TagName) & bOk
890     Объявляет — FString& TagValue = Tags.FindOrAdd(TagName);
891     Записывает в bOk значение LoadFromCompactBinary(TagField["V"], TagValue) & bOk
893   Вызывает SetTagsAndAssetBundles(MoveTemp(Tags))
895 Иначе
897   Вызывает SetTagsAndAssetBundles(FAssetDataTagMap())
900 Объявляет — FChunkArray SerializedChunkIDs;
901 Вызывает LoadFromCompactBinary(Object["I"], SerializedChunkIDs)
902 Вызывает check(Algo::IsSorted(SerializedChunkIDs))
903 Записывает в ChunkArrayRegistryHandle значение UE::AssetRegistry::GChunkArrayRegistry.FindOrAddSorted(MoveTemp(SerializedChunkIDs))
905 Ветка препроцессора — #if WITH_EDITORONLY_DATA
907   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
908   Вызывает AppendObjectPath(Builder)
909   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectPath = *Builder;
911   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
914 Возвращает bOk
```

<a id="sym-1238494"></a>

## FAssetData::SerializeForCacheWithTagsAndBundles

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 917 · function

```
void FAssetData::SerializeForCacheWithTagsAndBundles(FArchive & Ar,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type))
```

Передаёт управление SerializeForCacheInternal с аргументами Ar, FAssetRegistryVersion::LatestVersion, SerializeTagsAndBundles. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает SerializeForCacheInternal(Ar, FAssetRegistryVersion::LatestVersion, SerializeTagsAndBundles)
```

<a id="sym-1238495"></a>

## FAssetData::SerializeForCacheOldVersionWithTagsAndBundles

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 921 · function

```
void FAssetData::SerializeForCacheOldVersionWithTagsAndBundles(FArchive & Ar,FAssetRegistryVersion::Type Version,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type Version))
```

Передаёт управление SerializeForCacheInternal с аргументами Ar, Version, SerializeTagsAndBundles. Сам вызов записан как отдельная инструкция.

AST · строки 921–924

```
923 Вызывает SerializeForCacheInternal(Ar, Version, SerializeTagsAndBundles)
```

<a id="sym-1238496"></a>

## FAssetData::IsRedirectorClassName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 926 · function

```
bool FAssetData::IsRedirectorClassName(FTopLevelAssetPath ClassPathName)
```

AST · строки 926–929

```
928 Возвращает ClassPathName == UE::AssetRegistry::GetClassPathObjectRedirector()
```

<a id="sym-1238497"></a>

## FAssetData::TryConvertShortClassNameToPathName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 931 · function

```
FTopLevelAssetPath FAssetData::TryConvertShortClassNameToPathName(FName InClassName,ELogVerbosity::Type FailureMessageVerbosity)
```

AST · строки 931–967

```
933 Объявляет — FTopLevelAssetPath ClassPath;
934 Если (!InClassName.IsNone())
936   Объявляет — FString ClassNameString(InClassName.ToString());
937   Объявляет — ELogVerbosity::Type AmbiguousMessageVerbosity = (FailureMessageVerbosity == ELogVerbosity::NoLogging || FailureMessageVerbosity > ELogVerbosity::Warning) ? FailureMessageVerbosity : ELogVerbosity::Warning;
939   Записывает в ClassPath значение UClass::TryConvertShortTypeNameToPathName<UStruct>(ClassNameString, AmbiguousMessageVerbosity, TEXT("AssetRegistry trying to convert short name to path name"))
940   Если (ClassPath.IsNull())
943     Объявляет — FString RedirectedName = FLinkerLoad::FindNewPathNameForClass(ClassNameString, false);
944     Если (!FPackageName::IsShortPackageName(RedirectedName))
946       Записывает в ClassPath значение FTopLevelAssetPath(RedirectedName)
948     Иначе
950       Записывает в ClassPath значение UClass::TryConvertShortTypeNameToPathName<UStruct>(RedirectedName, AmbiguousMessageVerbosity, TEXT("AssetRegistry trying to convert redirected short name to path name"))
953     Если (ClassPath.IsNull())
956       Записывает в ClassPath значение FTopLevelAssetPath(TEXT("/Unknown"), InClassName)
957       Ветка препроцессора — #if !NO_LOGGING
958         Если (FailureMessageVerbosity != ELogVerbosity::NoLogging)
960           Вызывает FMsg::Logf(__FILE__, __LINE__, LogAssetData.GetCategoryName(), FailureMessageVerbosity, TEXT("Failed to convert deprecated short class name \"%s\" to path name. Using \"%s\""), *InClassName.ToString(), *ClassPath.ToString())
966 Возвращает ClassPath
```

<a id="sym-1238498"></a>

## FAssetRegistryVersion::SerializeVersion

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 969 · function

```
bool FAssetRegistryVersion::SerializeVersion(FArchive & Ar,FAssetRegistryVersion::Type & Version)
```

AST · строки 969–999

```
971 Объявляет — FGuid Guid = FAssetRegistryVersion::GUID;
973 Если (Ar.IsLoading())
975   Записывает в Version значение FAssetRegistryVersion::PreVersioning
978 Операция — Ar << Guid
980 Если (Ar.IsError())
982   Возвращает false
985 Если (Guid == FAssetRegistryVersion::GUID)
987   Объявляет — int32 VersionInt = Version;
988   Операция — Ar << VersionInt
989   Записывает в Version значение (FAssetRegistryVersion::Type)VersionInt
991   Вызывает Ar.SetCustomVersion(Guid, VersionInt, TEXT("AssetRegistry"))
993 Иначе
995   Возвращает false
998 Возвращает !Ar.IsError()
```

<a id="sym-1238499"></a>

## UE::AssetRegistry::FPackageCustomVersion::Write

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1004 · function

```
FCbWriter & UE::AssetRegistry::FPackageCustomVersion::Write(FCbWriter & Writer) const
```

Границы Ctags · строки 1004–1010

```
1006 Вызывает Writer.BeginArray()
1007 Операция — Writer << Key << Version
1008 Вызывает Writer.EndArray()
1009 Возвращает Writer
```

<a id="sym-1238500"></a>

## UE::AssetRegistry::FPackageCustomVersion::TryRead

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1012 · function

```
bool UE::AssetRegistry::FPackageCustomVersion::TryRead(const FCbFieldView & Field)
```

AST · строки 1012–1018

```
1014 Объявляет — FCbFieldViewIterator Iter = Field.CreateViewIterator();
1015 Объявляет — bool bOk = LoadFromCompactBinary(*Iter++, Key);
1016 Записывает в bOk значение LoadFromCompactBinary(*Iter++, Version) & bOk
1017 Возвращает bOk
```

<a id="sym-1238501"></a>

## FAssetPackageData::SerializeForCacheInternal

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1022 · function

```
void FAssetPackageData::SerializeForCacheInternal(FArchive & Ar,FAssetPackageData & PackageData,FAssetRegistryVersion::Type Version)
```

AST · строки 1022–1104

```
1024 Операция — Ar << PackageData.DiskSize
1031 Если (Version < FAssetRegistryVersion::PackageSavedHash)
1033   Объявляет — FGuid LegacyGuid;
1034   Операция — Ar << LegacyGuid
1035   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1036     Если (Ar.IsLoading())
1038       Вызывает FMemory::Memcpy(&PackageData.PackageSavedHash, &LegacyGuid, FMath::Min(sizeof(decltype(PackageData.PackageSavedHash.GetBytes())), sizeof(LegacyGuid)))
1043 Иначе
1045   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1046     Операция — Ar << PackageData.PackageSavedHash
1047     Ветка препроцессора — #else
1048       Объявляет — FIoHash PlaceholderSavedHash;
1049       Операция — Ar << PlaceholderSavedHash
1052 Если (Version >= FAssetRegistryVersion::AddedCookedMD5Hash)
1054   Операция — Ar << PackageData.CookedHash
1056 Если (Version >= FAssetRegistryVersion::AddedChunkHashes)
1058   Операция — Ar << PackageData.ChunkHashes
1060 Если (Version >= FAssetRegistryVersion::WorkspaceDomain)
1062   Если (Version >= FAssetRegistryVersion::PackageFileSummaryVersionChange)
1064     Операция — Ar << PackageData.FileVersionUE
1066   Иначе
1068     Объявляет — int32 UE4Version;
1069     Операция — Ar << UE4Version
1071     Записывает в PackageData.FileVersionUE значение FPackageFileVersion::CreateUE4Version(UE4Version)
1074   Операция — Ar << PackageData.FileVersionLicenseeUE
1075   Операция — Ar << PackageData.Flags
1076   Операция — Ar << PackageData.CustomVersions
1078 Если (Version >= FAssetRegistryVersion::PackageImportedClasses)
1080   Если (Ar.IsSaving() && !Algo::IsSorted(PackageData.ImportedClasses, FNameLexicalLess()))
1082     Вызывает Algo::Sort(PackageData.ImportedClasses, FNameLexicalLess())
1084   Операция — Ar << PackageData.ImportedClasses
1086 Если (Version >= FAssetRegistryVersion::AssetPackageDataHasExtension)
1088   Объявляет — FString ExtensionText;
1089   Если (Ar.IsLoading())
1091     Операция — Ar << ExtensionText
1092     Записывает в PackageData.Extension значение FPackagePath::ParseExtension(ExtensionText)
1094   Иначе
1096     Записывает в ExtensionText значение LexToString(PackageData.Extension)
1097     Операция — Ar << ExtensionText
1100 Иначе
1100   Если (Ar.IsLoading())
1102     Записывает в Extension значение EPackageExtension::Unspecified
```

<a id="sym-1238502"></a>

## FAssetPackageData::SerializeForCache

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1106 · function

```
void FAssetPackageData::SerializeForCache(FArchive & Ar)
```

Передаёт управление SerializeForCacheInternal с аргументами Ar, *this, FAssetRegistryVersion::LatestVersion. Сам вызов записан как отдельная инструкция.

AST · строки 1106–1110

```
1109 Вызывает SerializeForCacheInternal(Ar, *this, FAssetRegistryVersion::LatestVersion)
```

<a id="sym-1238503"></a>

## FAssetPackageData::SerializeForCacheOldVersion

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1112 · function

```
void FAssetPackageData::SerializeForCacheOldVersion(FArchive & Ar,FAssetRegistryVersion::Type Version)
```

Передаёт управление SerializeForCacheInternal с аргументами Ar, *this, Version. Сам вызов записан как отдельная инструкция.

AST · строки 1112–1115

```
1114 Вызывает SerializeForCacheInternal(Ar, *this, Version)
```

<a id="sym-1238504"></a>

## FAssetPackageData::GetPackageSavedHash

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1118 · function

```
FIoHash FAssetPackageData::GetPackageSavedHash() const
```

AST · строки 1118–1121

```
1120 Возвращает PackageSavedHash
```

<a id="sym-1238505"></a>

## FAssetPackageData::SetPackageSavedHash

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1123 · function

```
void FAssetPackageData::SetPackageSavedHash(const FIoHash & InHash)
```

Выполняет присваивание PackageSavedHash из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1123–1126

```
1125 Записывает в PackageSavedHash значение InHash
```

<a id="sym-1238506"></a>

## operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1129 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const TPair<FIoChunkId,FIoHash> & Value)
```

Границы Ctags · строки 1129–1135

```
1131 Вызывает Writer.BeginArray()
1132 Операция — Writer << Value.Key << Value.Value
1133 Вызывает Writer.EndArray()
1134 Возвращает Writer
```

<a id="sym-1238507"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1137 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TPair<FIoChunkId,FIoHash> & Value)
```

AST · строки 1137–1143

```
1139 Объявляет — FCbFieldViewIterator Iter = Field.CreateViewIterator();
1140 Объявляет — bool bOk = LoadFromCompactBinary(*Iter++, Value.Key);
1141 Записывает в bOk значение LoadFromCompactBinary(*Iter++, Value.Value) & bOk
1142 Возвращает bOk
```

<a id="sym-1238508"></a>

## FAssetPackageData::NetworkWrite

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1145 · function

```
void FAssetPackageData::NetworkWrite(FCbWriter & Writer) const
```

AST · строки 1145–1179

```
1147 Вызывает Writer.BeginArray()
1148 Объявляет — bool bCookedHash = CookedHash.IsValid();
1149 Операция — Writer << bCookedHash
1150 Если (bCookedHash)
1152   Операция — Writer << CookedHash
1157 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1158   Объявляет — bool bPackageSavedHash = !PackageSavedHash.IsZero();
1159   Операция — Writer << bPackageSavedHash
1160   Если (bPackageSavedHash)
1162     Операция — Writer << PackageSavedHash
1164   Ветка препроцессора — #else
1165     Объявляет — bool bPackageSavedHash = false;
1166     Операция — Writer << bPackageSavedHash
1168 Операция — Writer << ChunkHashes.Array()
1169 Операция — Writer << ImportedClasses
1170 Операция — Writer << DiskSize
1171 Операция — Writer << FileVersionUE
1172 Операция — Writer << FileVersionLicenseeUE
1173 Объявляет — TArray<UE::AssetRegistry::FPackageCustomVersion> LocalCustomVersions;
1174 Вызывает LocalCustomVersions.Append(GetCustomVersions())
1175 Операция — Writer << LocalCustomVersions
1176 Операция — Writer << Flags
1177 Операция — Writer << static_cast<uint8>(Extension)
1178 Вызывает Writer.EndArray()
```

<a id="sym-1238509"></a>

## FAssetPackageData::TryNetworkRead

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1181 · function

```
bool FAssetPackageData::TryNetworkRead(FCbFieldView Field)
```

AST · строки 1181–1245

```
1183 Объявляет — FCbFieldViewIterator Iter = Field.CreateViewIterator();
1184 Объявляет — bool bCookedHash = false;
1185 Объявляет — bool bOk = LoadFromCompactBinary(*Iter++, bCookedHash);
1186 Если (bCookedHash)
1188   Записывает в bOk значение LoadFromCompactBinary(*Iter++, CookedHash) & bOk
1190 Иначе
1192   Записывает в CookedHash значение FMD5Hash()
1194 Объявляет — bool bPackageSavedHash = false;
1195 Записывает в bOk значение LoadFromCompactBinary(*Iter++, bPackageSavedHash) & bOk
1196 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1197   Если (bPackageSavedHash)
1199     Записывает в bOk значение LoadFromCompactBinary(*Iter++, PackageSavedHash) & bOk
1201   Иначе
1203     Записывает в PackageSavedHash значение FIoHash::Zero
1205   Ветка препроцессора — #else
1206     Если (bPackageSavedHash)
1208       Объявляет — FIoHash UnusedPackageSavedHash;
1209       Записывает в bOk значение LoadFromCompactBinary(*Iter++, UnusedPackageSavedHash) & bOk
1212 Объявляет — TArray<TPair<FIoChunkId, FIoHash>> ChunkHashesArray;
1213 Если (LoadFromCompactBinary(*Iter++, ChunkHashesArray))
1215   Вызывает ChunkHashes.Empty(ChunkHashesArray.Num())
1216   Перебор — for (TPair<FIoChunkId, FIoHash>& Pair : ChunkHashesArray)
1218     Вызывает ChunkHashes.Add(Pair.Key, Pair.Value)
1221 Иначе
1223   Записывает в bOk значение false
1225 Записывает в bOk значение LoadFromCompactBinary(*Iter++, ImportedClasses) & bOk
1226 Записывает в bOk значение LoadFromCompactBinary(*Iter++, DiskSize) & bOk
1227 Записывает в bOk значение LoadFromCompactBinary(*Iter++, FileVersionUE) & bOk
1228 Записывает в bOk значение LoadFromCompactBinary(*Iter++, FileVersionLicenseeUE) & bOk
1229 Объявляет — TArray<UE::AssetRegistry::FPackageCustomVersion> LocalCustomVersions;
1230 Если (LoadFromCompactBinary(*Iter++, LocalCustomVersions))
1232   Вызывает SetCustomVersions(LocalCustomVersions)
1234 Записывает в bOk значение LoadFromCompactBinary(*Iter++, Flags) & bOk
1235 Объявляет — uint8 ExtensionInt = 0;
1236 Если (LoadFromCompactBinary(*Iter++, ExtensionInt) && ExtensionInt < static_cast<uint8>(EPackageExtension::Count))
1238   Записывает в Extension значение static_cast<EPackageExtension>(ExtensionInt)
1240 Иначе
1242   Записывает в bOk значение false
1244 Возвращает bOk
```

<a id="sym-1238510"></a>

## FARFilter::PostSerialize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1247 · function

```
void FARFilter::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 1247–1280

```
1249 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1250 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1252   Объявляет — auto ConvertShortClassNameToPathName = [](FName ShortClassFName) { FTopLevelAssetPath ClassPathName; if (ShortClassFName != NAME_None) { FString ShortClassName = ShortClassFName.ToString(); ClassPathName = UClass::TryConvertShortTypeNameToPathName<UStruct>(*ShortClassName, ELogVerbosity::Warning, TEXT("FARFilter::PostSerialize")); UE_CLOGF(ClassPathName.IsNull(), LogAssetData, Error, "Failed to convert short class name %ls to class path name.", *ShortClassName); } return ClassPathName; };
1264   Перебор — for (FName ClassFName : ClassNames)
1266     Объявляет — FTopLevelAssetPath ClassPathName = ConvertShortClassNameToPathName(ClassFName);
1267     Вызывает ClassPaths.Add(ClassPathName)
1269   Перебор — for (FName ClassFName : RecursiveClassesExclusionSet)
1271     Объявляет — FTopLevelAssetPath ClassPathName = ConvertShortClassNameToPathName(ClassFName);
1272     Вызывает RecursiveClassPathsExclusionSet.Add(ClassPathName)
1275   Вызывает ClassNames.Empty()
1276   Вызывает RecursiveClassPathsExclusionSet.Empty()
1279 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1238511"></a>

## FARFilter::PostSerialize::__anond222cb590302

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1253 · function

```
FARFilter::PostSerialize::__anond222cb590302(FName ShortClassFName)
```

Лямбда AST · строки 1253–1262

```
1252 Захват лямбды — []
1254 Объявляет — FTopLevelAssetPath ClassPathName;
1255 Если (ShortClassFName != NAME_None)
1257   Объявляет — FString ShortClassName = ShortClassFName.ToString();
1258   Записывает в ClassPathName значение UClass::TryConvertShortTypeNameToPathName<UStruct>(*ShortClassName, ELogVerbosity::Warning, TEXT("FARFilter::PostSerialize"))
1259   Вызывает UE_CLOGF(ClassPathName.IsNull(), LogAssetData, Error, "Failed to convert short class name %ls to class path name.", *ShortClassName)
1261 Возвращает ClassPathName
```

<a id="sym-1238512"></a>

## UE::AssetRegistry::GetTypeHash

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1287 · function

```
uint32 UE::AssetRegistry::GetTypeHash(const TArray<FPackageCustomVersion> & Versions)
```

AST · строки 1287–1297

```
1289 Объявляет — constexpr uint32 HashPrime = 23;
1290 Объявляет — uint32 Hash = 0;
1291 Перебор — for (const FPackageCustomVersion& Version : Versions)
1293   Записывает в Hash значение Hash * HashPrime + GetTypeHash(Version.Key)
1294   Записывает в Hash значение Hash * HashPrime + Version.Version
1296 Возвращает Hash
```

<a id="sym-1238513"></a>

## UE::AssetRegistry::FPackageCustomVersionRegistry::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1302 · function

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionRegistry::FindOrAdd(TArray<FPackageCustomVersion> && InVersions)
```

AST · строки 1302–1326

```
1304 Объявляет — FPackageCustomVersionsHandle Result;
1305 Вызывает Algo::Sort(InVersions)
1306 Объявляет — uint32 Hash = GetTypeHash(InVersions);
1308 Объявляет — const UE::TReadScopeLock _(Lock);
1309 Объявляет — TArray<FPackageCustomVersion>* Existing = RegisteredValues.FindByHash(Hash, InVersions);
1310 Если (Existing)
1316   Записывает в Result.Ptr значение TConstArrayView<FPackageCustomVersion>(*Existing)
1317   Возвращает Result
1321 Объявляет — const UE::TWriteScopeLock _(Lock);
1322 Объявляет — TArray<FPackageCustomVersion>& Existing = RegisteredValues.FindOrAddByHash(Hash, MoveTemp(InVersions));
1323 Записывает в Result.Ptr значение TConstArrayView<FPackageCustomVersion>(Existing)
1324 Возвращает Result
```

<a id="sym-1238514"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1333 · function

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TConstArrayView<FCustomVersion> InVersions)
```

AST · строки 1333–1342

```
1335 Объявляет — TArray<FPackageCustomVersion> PackageFormat;
1336 Вызывает PackageFormat.Reserve(InVersions.Num())
1337 Перебор — for (const FCustomVersion& Version : InVersions)
1339   Вызывает PackageFormat.Emplace(Version.Key, Version.Version)
1341 Возвращает GFPackageCustomVersionRegistry.FindOrAdd(MoveTemp(PackageFormat))
```

<a id="sym-1238515"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1344 · function

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TConstArrayView<FPackageCustomVersion> InVersions)
```

AST · строки 1344–1347

```
1346 Возвращает GFPackageCustomVersionRegistry.FindOrAdd(TArray<FPackageCustomVersion>(InVersions))
```

<a id="sym-1238516"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1349 · function

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TArray<FPackageCustomVersion> && InVersions)
```

AST · строки 1349–1352

```
1351 Возвращает GFPackageCustomVersionRegistry.FindOrAdd(MoveTemp(InVersions))
```

<a id="sym-1238517"></a>

## UE::AssetRegistry::operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1354 · function

```
FArchive & UE::AssetRegistry::operator <<(FArchive & Ar,UE::AssetRegistry::FPackageCustomVersionsHandle & Handle)
```

Границы Ctags · строки 1354–1381

```
1356 Объявляет — using namespace UE::AssetRegistry;
1358 Если (Ar.IsLoading())
1360   Объявляет — int32 NumCustomVersions;
1361   Операция — Ar << NumCustomVersions
1362   Объявляет — TArray<UE::AssetRegistry::FPackageCustomVersion> CustomVersions;
1363   Вызывает CustomVersions.SetNum(NumCustomVersions)
1364   Перебор — for (UE::AssetRegistry::FPackageCustomVersion& CustomVersion : CustomVersions)
1366     Операция — Ar << CustomVersion
1368   Записывает в Handle значение FPackageCustomVersionsHandle::FindOrAdd(MoveTemp(CustomVersions))
1370 Иначе
1372   Объявляет — TConstArrayView<UE::AssetRegistry::FPackageCustomVersion> CustomVersions = Handle.Get();
1373   Объявляет — int32 NumCustomVersions = CustomVersions.Num();
1374   Операция — Ar << NumCustomVersions
1375   Перебор — for (UE::AssetRegistry::FPackageCustomVersion CustomVersion : CustomVersions)
1377     Операция — Ar << CustomVersion
1380 Возвращает Ar
```

<a id="sym-1238518"></a>

## FAssetIdentifier::FAssetIdentifier

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1386 · function

```
FAssetIdentifier::FAssetIdentifier(UObject * SourceObject,FName InValueName)
```

AST · строки 1386–1395

```
1388 Если (SourceObject)
1390   Объявляет — UPackage* Package = SourceObject->GetOutermost();
1391   Записывает в PackageName значение Package->GetFName()
1392   Записывает в ObjectName значение SourceObject->GetFName()
1393   Записывает в ValueName значение InValueName
```

<a id="sym-1238519"></a>

## FAssetDataTests::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetData.cpp, строка 1401 · function

```
bool FAssetDataTests::RunTest(const FString & Parameters)
```

AST · строки 1401–1408

```
1403 Объявляет — FAssetData EmptyAssetData;
1405 Вызывает TestEqual(TEXT("Empty Asset Data: Object path string is empty"), EmptyAssetData.GetObjectPathString(), FString())
1407 Возвращает true
```

<a id="sym-1238520"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetDataTags,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1238521"></a>

## UE::AssetRegistry::AlignPosInArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 26 · function

```
void UE::AssetRegistry::AlignPosInArchive(FArchive & Archive)
```

Границы Ctags · строки 26–54

```
29 Объявляет — int64 Pos = Archive.Tell();
30 Объявляет — int64 AlignedPos = Align(Pos, AlignmentForMemoryMappedArchive);
31 Если (AlignedPos != Pos)
33   Объявляет — int64 DataToSkip = AlignedPos - Pos;
35   Если (Archive.IsSaving())
37     Объявляет — char Dunnage[AlignmentForMemoryMappedArchive] = { 0 };
39     Ветка препроцессора — #if 0 // for easier debugging
40       Цикл — for (SIZE_T Idx = 0; Idx < sizeof(Dunnage); ++Idx)
42         Записывает в Dunnage[Idx] значение static_cast<char>(Idx)
45     Вызывает Archive.Serialize(Dunnage, DataToSkip)
47   Иначе
49     Вызывает Archive.Seek(AlignedPos)
52   Вызывает checkf(Archive.Tell() == AlignedPos, TEXT("We were not able to align the position in the archive to the desired boundary."))
```

<a id="sym-1238522"></a>

## ParseExportPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 59 · function

```
FAssetRegistryExportPath ParseExportPath(T ExportPath)
```

AST · строки 59–85

```
61 Объявляет — FAssetRegistryExportPath Out;
63 Объявляет — int32 Dummy;
64 Объявляет — T ObjectPath;
65 Если (ExportPath.FindChar('\'', Dummy))
67   Объявляет — T ClassName;
68   Вызывает verify(FPackageName::ParseExportTextPath(ExportPath, &ClassName, &ObjectPath))
69   Записывает в Out.ClassPath значение FTopLevelAssetPath(ClassName)
71 Иначе
73   Записывает в ObjectPath значение ExportPath
76 Объявляет — T PackageName = FPackageName::ObjectPathToPackageName(ObjectPath);
77 Если (PackageName != ObjectPath)
79   Записывает в Out.Object значение FName(ObjectPath.Mid(PackageName.Len() + 1))
82 Записывает в Out.Package значение FName(PackageName)
84 Возвращает Out
```

<a id="sym-1238523"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 87 · function

```
FAssetRegistryExportPath::FAssetRegistryExportPath(FWideStringView ExportPath)
```

AST · строки 87–89

```
88 Инициализирует — : FAssetRegistryExportPath(ParseExportPath(ExportPath))
89 Пустое тело функции.
```

<a id="sym-1238524"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 91 · function

```
FAssetRegistryExportPath::FAssetRegistryExportPath(FAnsiStringView ExportPath)
```

AST · строки 91–93

```
92 Инициализирует — : FAssetRegistryExportPath(ParseExportPath(ExportPath))
93 Пустое тело функции.
```

<a id="sym-1238525"></a>

## FAssetRegistryExportPath::ToString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 95 · function

```
FString FAssetRegistryExportPath::ToString() const
```

AST · строки 95–100

```
97 Объявляет — TStringBuilder<256> Path;
98 Вызывает ToString(Path)
99 Возвращает FString(Path)
```

<a id="sym-1238526"></a>

## FAssetRegistryExportPath::ToName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 102 · function

```
FName FAssetRegistryExportPath::ToName() const
```

AST · строки 102–112

```
104 Если (ClassPath.IsNull() && Object.IsNone())
106   Возвращает Package
109 Объявляет — TStringBuilder<256> Path;
110 Вызывает ToString(Path)
111 Возвращает FName(Path)
```

<a id="sym-1238527"></a>

## FAssetRegistryExportPath::ToString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 114 · function

```
void FAssetRegistryExportPath::ToString(FStringBuilderBase & Out) const
```

AST · строки 114–129

```
116 Если (!ClassPath.IsNull())
118   Операция — Out << ClassPath << '\''
120 Операция — Out << Package
121 Если (!Object.IsNone())
123   Операция — Out << '.' << Object
125 Если (!ClassPath.IsNull())
127   Операция — Out << '\''
```

<a id="sym-1238528"></a>

## FAssetRegistryExportPath::ToPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 131 · function

```
FString FAssetRegistryExportPath::ToPath() const
```

AST · строки 131–136

```
133 Объявляет — TStringBuilder<256> Path;
134 Вызывает ToPath(Path)
135 Возвращает FString(Path)
```

<a id="sym-1238529"></a>

## FAssetRegistryExportPath::ToPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 138 · function

```
void FAssetRegistryExportPath::ToPath(FStringBuilderBase & Out) const
```

AST · строки 138–145

```
140 Операция — Out << Package
141 Если (!Object.IsNone())
143   Операция — Out << '.' << Object
```

<a id="sym-1238530"></a>

## MakeNumberedPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 147 · function

```
FAssetRegistryExportPath MakeNumberedPath(const FNameEntry & NameEntry)
```

AST · строки 147–152

```
149 Объявляет — TStringBuilder<NAME_SIZE> Buffer;
150 Вызывает NameEntry.AppendNameToString(Buffer)
151 Возвращает FAssetRegistryExportPath(FStringView(Buffer))
```

<a id="sym-1238531"></a>

## MakeNumberedPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 154 · function

```
FAssetRegistryExportPath MakeNumberedPath(FName Name)
```

AST · строки 154–159

```
156 Объявляет — TCHAR Buffer[FName::StringBufferSize];
157 Вызывает Name.ToString(Buffer)
158 Возвращает FAssetRegistryExportPath(FStringView(Buffer))
```

<a id="sym-1238532"></a>

## operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 161 · function

```
FArchive & operator <<(FArchive & Ar,FAssetRegistryExportPath & Path)
```

Границы Ctags · строки 161–164

```
163 Возвращает Ar << Path.ClassPath << Path.Object << Path.Package
```

<a id="sym-1238533"></a>

## operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 166 · function

```
bool operator ==(const FAssetRegistryExportPath & A,const FAssetRegistryExportPath & B)
```

AST · строки 166–169

```
168 Возвращает A.ClassPath == B.ClassPath & A.Package == B.Package & A.Object == B.Object
```

<a id="sym-1238534"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 171 · function

```
uint32 GetTypeHash(const FAssetRegistryExportPath & Path)
```

AST · строки 171–174

```
173 Возвращает FixedTagPrivate::HashCombineQuick(GetTypeHash(Path.ClassPath), GetTypeHash(Path.Package), GetTypeHash(Path.Object))
```

<a id="sym-1238535"></a>

## ToComplexString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 178 · function

```
FString ToComplexString(const FText & In)
```

AST · строки 178–183

```
180 Объявляет — FString Out;
181 Вызывает FTextStringHelper::WriteToBuffer(Out, In, /*bRequireQuotes*/false, /*bStripPackageNamespace*/true)
182 Возвращает Out
```

<a id="sym-1238536"></a>

## FromComplexString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 185 · function

```
bool FromComplexString(const FString & In,FText & Out)
```

AST · строки 185–188

```
187 Возвращает FTextStringHelper::IsComplexText(*In) && FTextStringHelper::ReadFromBuffer(*In, Out)
```

<a id="sym-1238537"></a>

## LocalizeIfComplexString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 190 · function

```
FString LocalizeIfComplexString(const FString & Value)
```

AST · строки 190–202

```
192 Если (FTextStringHelper::IsComplexText(*Value))
194   Объявляет — FText Text;
195   Если (FTextStringHelper::ReadFromBuffer(*Value, Text))
197     Возвращает Text.ToString()
201 Возвращает Value
```

<a id="sym-1238538"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 208 · function

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FUtf8String & InComplexString)
```

AST · строки 208–211

```
209 Инициализирует — : String(InComplexString)
210 Пустое тело функции.
```

<a id="sym-1238539"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 212 · function

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FString & InComplexString)
```

AST · строки 212–215

```
213 Инициализирует — : String(InComplexString)
214 Пустое тело функции.
```

<a id="sym-1238540"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 216 · function

```
FixedTagPrivate::FMarshalledText::FMarshalledText(FUtf8String && InComplexString)
```

AST · строки 216–219

```
217 Инициализирует — : String(MoveTemp(InComplexString))
218 Пустое тело функции.
```

<a id="sym-1238541"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 220 · function

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FText & InText)
```

AST · строки 220–223

```
221 Инициализирует — : String(ToComplexString(InText))
222 Пустое тело функции.
```

<a id="sym-1238542"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 224 · function

```
FixedTagPrivate::FMarshalledText::FMarshalledText(FText && InText)
```

AST · строки 224–227

```
225 Инициализирует — : String(ToComplexString(InText))
226 Пустое тело функции.
```

<a id="sym-1238543"></a>

## FixedTagPrivate::FMarshalledText::GetAsComplexString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 229 · function

```
const FUtf8String & FixedTagPrivate::FMarshalledText::GetAsComplexString() const
```

Границы Ctags · строки 229–232

```
231 Возвращает String
```

<a id="sym-1238544"></a>

## FixedTagPrivate::FMarshalledText::GetAsText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 234 · function

```
FText FixedTagPrivate::FMarshalledText::GetAsText() const
```

AST · строки 234–237

```
236 Возвращает FTextStringHelper::CreateFromBuffer(StringCast<TCHAR>(*String).Get())
```

<a id="sym-1238545"></a>

## FixedTagPrivate::FMarshalledText::GetResourceSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 239 · function

```
int64 FixedTagPrivate::FMarshalledText::GetResourceSize() const
```

Возвращает результат String.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает String.GetAllocatedSize()
```

<a id="sym-1238546"></a>

## FixedTagPrivate::FMarshalledText::CompareToCaseIgnored

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 244 · function

```
int32 FixedTagPrivate::FMarshalledText::CompareToCaseIgnored(const FMarshalledText & Other) const
```

Возвращает результат String.Compare с аргументами Other.String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает String.Compare(Other.String)
```

<a id="sym-1238547"></a>

## FixedTagPrivate::operator <<

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 249 · function

```
FArchive & FixedTagPrivate::operator <<(FArchive & Ar,FLegacyAssetRegistryExportPath & Path)
```

Границы Ctags · строки 249–252

```
251 Возвращает Ar << Path.Class << Path.Object << Path.Package
```

<a id="sym-1238548"></a>

## FixedTagPrivate::HashCaseSensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 254 · function

```
uint32 FixedTagPrivate::HashCaseSensitive(const TCHAR * Str,int32 Len)
```

AST · строки 254–257

```
256 Возвращает CityHash32(reinterpret_cast<const char*>(Str), sizeof(TCHAR) * Len)
```

<a id="sym-1238549"></a>

## FixedTagPrivate::HashCaseSensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 259 · function

```
uint32 FixedTagPrivate::HashCaseSensitive(const UTF8CHAR * Str,int32 Len)
```

AST · строки 259–262

```
261 Возвращает CityHash32(reinterpret_cast<const char*>(Str), sizeof(UTF8CHAR) * Len)
```

<a id="sym-1238550"></a>

## FixedTagPrivate::HashCombineQuick

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 264 · function

```
uint32 FixedTagPrivate::HashCombineQuick(uint32 A,uint32 B)
```

AST · строки 264–267

```
266 Возвращает A ^ (B + 0x9e3779b9 + (A << 6) + (A >> 2))
```

<a id="sym-1238551"></a>

## FixedTagPrivate::HashCombineQuick

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 269 · function

```
uint32 FixedTagPrivate::HashCombineQuick(uint32 A,uint32 B,uint32 C)
```

AST · строки 269–272

```
271 Возвращает HashCombineQuick(HashCombineQuick(A, B), C)
```

<a id="sym-1238552"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 274 · function

```
bool FixedTagPrivate::EqualsInsensitive(FStringView A,const ANSICHAR * B)
```

AST · строки 274–277

```
276 Возвращает FPlatformString::Strnicmp(A.GetData(), B, A.Len()) == 0 && B[A.Len()] == '\0'
```

<a id="sym-1238553"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 279 · function

```
bool FixedTagPrivate::EqualsInsensitive(FStringView A,const WIDECHAR * B)
```

AST · строки 279–282

```
281 Возвращает FPlatformString::Strnicmp(A.GetData(), B, A.Len()) == 0 && B[A.Len()] == '\0'
```

<a id="sym-1238554"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 284 · function

```
bool FixedTagPrivate::EqualsInsensitive(FStringView A,const UTF8CHAR * B)
```

AST · строки 284–288

```
286 Объявляет — auto BStringCast = StringCast<TCHAR>(B);
287 Возвращает A.Equals(FStringView(BStringCast.Get(), BStringCast.Length()), ESearchCase::IgnoreCase)
```

<a id="sym-1238555"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 290 · function

```
bool FixedTagPrivate::EqualsInsensitive(const ANSICHAR * A,const ANSICHAR * B)
```

AST · строки 290–293

```
292 Возвращает FPlatformString::Stricmp(A, B) == 0
```

<a id="sym-1238556"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 295 · function

```
bool FixedTagPrivate::EqualsInsensitive(const WIDECHAR * A,const WIDECHAR * B)
```

AST · строки 295–298

```
297 Возвращает FPlatformString::Stricmp(A, B) == 0
```

<a id="sym-1238557"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 300 · function

```
bool FixedTagPrivate::EqualsInsensitive(const UTF8CHAR * A,const UTF8CHAR * B)
```

AST · строки 300–303

```
302 Возвращает FPlatformString::Stricmp(A, B) == 0
```

<a id="sym-1238558"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 305 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FMarshalledText & A,const FMarshalledText & B)
```

AST · строки 305–308

```
307 Возвращает A.CompareToCaseIgnored(B) == 0
```

<a id="sym-1238559"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 310 · function

```
bool FixedTagPrivate::EqualsInsensitive(FName A,FName B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 310–313

```
312 Возвращает A == B
```

<a id="sym-1238560"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 315 · function

```
bool FixedTagPrivate::EqualsInsensitive(FNameEntryId A,FNameEntryId B)
```

AST · строки 315–318

```
317 Возвращает A == B || FName::GetComparisonIdFromDisplayId(A) == FName::GetComparisonIdFromDisplayId(B)
```

<a id="sym-1238561"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 320 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FNumberlessExportPath & A,const FNumberlessExportPath & B)
```

AST · строки 320–326

```
322 Возвращает EqualsInsensitive(A.ClassPackage, B.ClassPackage) & //-V792 EqualsInsensitive(A.ClassObject, B.ClassObject) & //-V792 EqualsInsensitive(A.Package, B.Package) & //-V792 EqualsInsensitive(A.Object, B.Object)
```

<a id="sym-1238562"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 328 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FAssetRegistryExportPath & A,const FAssetRegistryExportPath & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 328–331

```
330 Возвращает A == B
```

<a id="sym-1238563"></a>

## FixedTagPrivate::IsNumberless

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 333 · function

```
bool FixedTagPrivate::IsNumberless(FName Name)
```

AST · строки 333–336

```
335 Возвращает Name.GetNumber() == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1238564"></a>

## FixedTagPrivate::MakeNumberedName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 338 · function

```
FName FixedTagPrivate::MakeNumberedName(FNameEntryId EntryId)
```

Возвращает результат FName::CreateFromDisplayId с аргументами EntryId, NAME_NO_NUMBER_INTERNAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FName::CreateFromDisplayId(EntryId, NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1238565"></a>

## FixedTagPrivate::MakeNumberedName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 343 · function

```
FName FixedTagPrivate::MakeNumberedName(FDisplayNameEntryId EntryId)
```

Возвращает результат EntryId.ToName с аргументами NAME_NO_NUMBER_INTERNAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает EntryId.ToName(NAME_NO_NUMBER_INTERNAL)
```

<a id="sym-1238566"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 348 · function

```
bool FixedTagPrivate::EqualsInsensitive(FDisplayNameEntryId A,FDisplayNameEntryId B)
```

AST · строки 348–351

```
350 Возвращает MakeNumberedName(A) == MakeNumberedName(B)
```

<a id="sym-1238567"></a>

## FixedTagPrivate::MakeNumberlessDisplayName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 353 · function

```
FNameEntryId FixedTagPrivate::MakeNumberlessDisplayName(FName Name)
```

AST · строки 353–357

```
355 Вызывает check(Name.GetNumber() == NAME_NO_NUMBER_INTERNAL)
356 Возвращает Name.GetDisplayIndex()
```

<a id="sym-1238568"></a>

## FixedTagPrivate::IsNumberless

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 359 · function

```
bool FixedTagPrivate::IsNumberless(FAssetRegistryExportPath Path)
```

AST · строки 359–362

```
361 Возвращает IsNumberless(Path.ClassPath.GetAssetName()) & IsNumberless(Path.Object) & IsNumberless(Path.Package)
```

<a id="sym-1238569"></a>

## FixedTagPrivate::MakeNumberedPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 364 · function

```
FAssetRegistryExportPath FixedTagPrivate::MakeNumberedPath(const FNumberlessExportPath & Path)
```

AST · строки 364–371

```
366 Объявляет — FAssetRegistryExportPath Out;
367 Записывает в Out.ClassPath значение FTopLevelAssetPath(MakeNumberedName(Path.ClassPackage), MakeNumberedName(Path.ClassObject))
368 Записывает в Out.Object значение MakeNumberedName(Path.Object)
369 Записывает в Out.Package значение MakeNumberedName(Path.Package)
370 Возвращает Out
```

<a id="sym-1238570"></a>

## FixedTagPrivate::MakeNumberlessPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 373 · function

```
FNumberlessExportPath FixedTagPrivate::MakeNumberlessPath(const FAssetRegistryExportPath & Path)
```

AST · строки 373–381

```
375 Объявляет — FNumberlessExportPath Out;
376 Записывает в Out.ClassPackage значение MakeNumberlessDisplayName(Path.ClassPath.GetPackageName())
377 Записывает в Out.ClassObject значение MakeNumberlessDisplayName(Path.ClassPath.GetAssetName())
378 Записывает в Out.Object значение MakeNumberlessDisplayName(Path.Object)
379 Записывает в Out.Package значение MakeNumberlessDisplayName(Path.Package)
380 Возвращает Out
```

<a id="sym-1238571"></a>

## FixedTagPrivate::ConvertLegacyPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 383 · function

```
FAssetRegistryExportPath FixedTagPrivate::ConvertLegacyPath(const FLegacyAssetRegistryExportPath & Path)
```

AST · строки 383–390

```
385 Объявляет — FAssetRegistryExportPath Out;
386 Записывает в Out.ClassPath значение FAssetData::TryConvertShortClassNameToPathName(Path.Class, ELogVerbosity::NoLogging)
387 Записывает в Out.Object значение Path.Object
388 Записывает в Out.Package значение Path.Package
389 Возвращает Out
```

<a id="sym-1238572"></a>

## FixedTagPrivate::FNumberlessExportPath::ToString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 392 · function

```
FString FixedTagPrivate::FNumberlessExportPath::ToString() const
```

AST · строки 392–395

```
394 Возвращает MakeNumberedPath(*this).ToString()
```

<a id="sym-1238573"></a>

## FixedTagPrivate::FNumberlessExportPath::ToName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 397 · function

```
FName FixedTagPrivate::FNumberlessExportPath::ToName() const
```

AST · строки 397–400

```
399 Возвращает MakeNumberedPath(*this).ToName()
```

<a id="sym-1238574"></a>

## FixedTagPrivate::FNumberlessExportPath::ToString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 402 · function

```
void FixedTagPrivate::FNumberlessExportPath::ToString(FStringBuilderBase & Out) const
```

AST · строки 402–405

```
404 Вызывает MakeNumberedPath(*this).ToString(Out)
```

<a id="sym-1238575"></a>

## FixedTagPrivate::FStoreManager::operator []

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 430 · function

```
FStore & FixedTagPrivate::FStoreManager::operator [](uint32 Index) const
```

Границы Ctags · строки 430–434

```
432 Вызывает check(Index < Capacity && Data[Index] != nullptr)
433 Возвращает *Data[Index]
```

<a id="sym-1238576"></a>

## FixedTagPrivate::FStoreManager::CreateAndRegister

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 436 · function

```
FStore * FixedTagPrivate::FStoreManager::CreateAndRegister()
```

AST · строки 436–456

```
438 Объявляет — UE::TScopeLock Lock(Mutex);
440 Объявляет — static constexpr uint32 Mask = Capacity - 1;
441 Цикл — for (uint32 RawIndex = ProbeIndex, RawEnd = ProbeIndex + Capacity; RawIndex < RawEnd + Capacity; ++RawIndex)
443   Объявляет — uint32 Index = RawIndex & Mask;
444   Если (Data[Index] == nullptr)
446     Записывает в Data[Index] значение new FStore(Index)
447     Записывает в ProbeIndex значение (Index + 1) & Mask
448     Возвращает Data[Index]
452 Вызывает checkf(false, TEXT("Failed to allocated asset registry fixed tag store. " "Might be caused by a FAssetDataTagMapSharedView or FAssetRegistryState leak."))
455 Возвращает nullptr
```

<a id="sym-1238577"></a>

## FixedTagPrivate::FStoreManager::CreateSkipBytesStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 462 · function

```
FStore * FixedTagPrivate::FStoreManager::CreateSkipBytesStore()
```

AST · строки 462–465

```
464 Возвращает new FStore(Capacity)
```

<a id="sym-1238578"></a>

## FixedTagPrivate::FStoreManager::Unregister

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 467 · function

```
void FixedTagPrivate::FStoreManager::Unregister(FStore & Store)
```

AST · строки 467–480

```
469 Если (Store.Index == Capacity)
472   Завершает вызов без значения
474 Вызывает check(Store.Index < Capacity)
476 Объявляет — UE::TScopeLock Lock(Mutex);
477 Вызывает check(Data[Store.Index] == &Store)
479 Записывает в Data[Store.Index] значение nullptr
```

<a id="sym-1238579"></a>

## FixedTagPrivate::FStoreManager::GetDataForVisualizer

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 483 · function

```
UE::CoreUObject::Private::FStoreBase * const * FixedTagPrivate::FStoreManager::GetDataForVisualizer() const
```

AST · строки 483–486

```
485 Возвращает reinterpret_cast<UE::CoreUObject::Private::FStoreBase* const*>(Data)
```

<a id="sym-1238580"></a>

## FixedTagPrivate::FInitFixedTagStoresForVisualizer::FInitFixedTagStoresForVisualizer

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 502 · function

```
FixedTagPrivate::FInitFixedTagStoresForVisualizer::FInitFixedTagStoresForVisualizer()
```

AST · строки 502–505

```
504 Записывает в GCoreFixedTagStoresForDebugVisualizers значение GStores.GetDataForVisualizer()
```

<a id="sym-1238581"></a>

## FixedTagPrivate::FValueHandle::AsString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 512 · function

```
FString FixedTagPrivate::FValueHandle::AsString() const
```

AST · строки 512–532

```
514 Объявляет — FStore& Store = GStores[StoreIndex];
515 Объявляет — uint32 Index = Id.Index;
517 Выбор ветви — switch (Id.Type)
519   Ветка EValueType::AnsiString
519     Возвращает FString(Store.GetAnsiString(Index))
520   Ветка EValueType::WideString
520     Возвращает FString(Store.GetWideString(Index))
521   Ветка EValueType::NumberlessName
521     Возвращает MakeNumberedName(Store.NumberlessNames[Index]).GetPlainNameString()
522   Ветка EValueType::Name
522     Возвращает Store.Names[Index].ToString()
523   Ветка EValueType::NumberlessExportPath
523     Возвращает Store.NumberlessExportPaths[Index].ToString()
524   Ветка EValueType::ExportPath
524     Возвращает Store.ExportPaths[Index].ToString()
525   Ветка EValueType::LocalizedText
526     Возвращает bForStorage ? StringCast<TCHAR>(*Store.Texts[Index].GetAsComplexString()).Get() : Store.Texts[Index].GetAsText().ToString()
530 Вызывает check(false)
531 Возвращает FString()
```

<a id="sym-1238582"></a>

## FixedTagPrivate::FValueHandle::GetResourceSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 534 · function

```
int64 FixedTagPrivate::FValueHandle::GetResourceSize() const
```

AST · строки 534–552

```
536 Объявляет — FStore& Store = GStores[StoreIndex];
537 Объявляет — uint32 Index = Id.Index;
539 Выбор ветви — switch (Id.Type)
541   Ветка EValueType::AnsiString
541     Возвращает TCString<ANSICHAR>::Strlen(Store.GetAnsiString(Index))*sizeof(ANSICHAR)
542   Ветка EValueType::WideString
542     Возвращает TCString<WIDECHAR>::Strlen(Store.GetWideString(Index))*sizeof(WIDECHAR)
543   Ветка EValueType::NumberlessName
543     Возвращает sizeof(FDisplayNameEntryId)
544   Ветка EValueType::Name
544     Возвращает sizeof(FName)
545   Ветка EValueType::NumberlessExportPath
545     Возвращает sizeof(FNumberlessExportPath)
546   Ветка EValueType::ExportPath
546     Возвращает sizeof(FAssetRegistryExportPath)
547   Ветка EValueType::LocalizedText
547     Возвращает sizeof(Store.Texts[Index]) + Store.Texts[Index].GetResourceSize()
550 Вызывает check(false)
551 Возвращает 0
```

<a id="sym-1238583"></a>

## FixedTagPrivate::FValueHandle::AsDisplayString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 555 · function

```
FString FixedTagPrivate::FValueHandle::AsDisplayString() const
```

AST · строки 555–558

```
557 Возвращает AsString<false /* bForStorage */>()
```

<a id="sym-1238584"></a>

## FixedTagPrivate::FValueHandle::AsStorageString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 560 · function

```
FString FixedTagPrivate::FValueHandle::AsStorageString() const
```

AST · строки 560–563

```
562 Возвращает AsString<true /* bForStorage */>()
```

<a id="sym-1238585"></a>

## FixedTagPrivate::FValueHandle::AsName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 565 · function

```
FName FixedTagPrivate::FValueHandle::AsName() const
```

AST · строки 565–585

```
567 Объявляет — FStore& Store = GStores[StoreIndex];
568 Объявляет — uint32 Index = Id.Index;
570 Вызывает ensureMsgf(Id.Type != EValueType::LocalizedText, TEXT("Localized strings should never be converted to FName"))
572 Выбор ветви — switch (Id.Type)
574   Ветка EValueType::AnsiString
574     Возвращает FName(Store.GetAnsiString(Index))
575   Ветка EValueType::WideString
575     Возвращает FName(Store.GetWideString(Index))
576   Ветка EValueType::NumberlessName
576     Возвращает MakeNumberedName(Store.NumberlessNames[Index])
577   Ветка EValueType::Name
577     Возвращает Store.Names[Index]
578   Ветка EValueType::NumberlessExportPath
578     Возвращает Store.NumberlessExportPaths[Index].ToName()
579   Ветка EValueType::ExportPath
579     Возвращает Store.ExportPaths[Index].ToName()
580   Ветка EValueType::LocalizedText
580     Возвращает FName(Store.Texts[Index].GetAsText().ToString())
583 Вызывает check(false)
584 Возвращает FName()
```

<a id="sym-1238586"></a>

## FixedTagPrivate::FValueHandle::AsExportPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 587 · function

```
FAssetRegistryExportPath FixedTagPrivate::FValueHandle::AsExportPath() const
```

AST · строки 587–607

```
589 Объявляет — FStore& Store = GStores[StoreIndex];
590 Объявляет — uint32 Index = Id.Index;
592 Вызывает ensureMsgf(Id.Type != EValueType::LocalizedText, TEXT("Localized strings should never be converted to FAssetRegistryExportPath"))
594 Выбор ветви — switch (Id.Type)
596   Ветка EValueType::AnsiString
596     Возвращает FAssetRegistryExportPath(Store.GetAnsiString(Index))
597   Ветка EValueType::WideString
597     Возвращает FAssetRegistryExportPath(Store.GetWideString(Index))
598   Ветка EValueType::NumberlessName
598     Возвращает MakeNumberedPath(MakeNumberedName(Store.NumberlessNames[Index]))
599   Ветка EValueType::Name
599     Возвращает MakeNumberedPath(Store.Names[Index])
600   Ветка EValueType::NumberlessExportPath
600     Возвращает MakeNumberedPath(Store.NumberlessExportPaths[Index])
601   Ветка EValueType::ExportPath
601     Возвращает Store.ExportPaths[Index]
602   Ветка EValueType::LocalizedText
602     Возвращает FAssetRegistryExportPath(Store.Texts[Index].GetAsText().ToString())
605 Вызывает check(false)
606 Возвращает FAssetRegistryExportPath()
```

<a id="sym-1238587"></a>

## FixedTagPrivate::FValueHandle::AsText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 609 · function

```
bool FixedTagPrivate::FValueHandle::AsText(FText & Out) const
```

AST · строки 609–618

```
611 Если (Id.Type == EValueType::LocalizedText)
613   Записывает в Out значение GStores[StoreIndex].Texts[Id.Index].GetAsText()
614   Возвращает true
617 Возвращает false
```

<a id="sym-1238588"></a>

## FixedTagPrivate::FValueHandle::AsMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 620 · function

```
bool FixedTagPrivate::FValueHandle::AsMarshalledText(FMarshalledText & Out) const
```

AST · строки 620–628

```
622 Если (Id.Type == EValueType::LocalizedText)
624   Записывает в Out значение GStores[StoreIndex].Texts[Id.Index]
625   Возвращает true
627 Возвращает false
```

<a id="sym-1238589"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 630 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FStringView & Str,const FAssetRegistryExportPath & Path)
```

AST · строки 630–635

```
632 Объявляет — TStringBuilder<256> Temp;
633 Вызывает Path.ToString(Temp)
634 Возвращает Str.Equals(FStringView(Temp), ESearchCase::IgnoreCase)
```

<a id="sym-1238590"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 637 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FStringView & A,FName B)
```

AST · строки 637–642

```
639 Объявляет — TCHAR Buffer[FName::StringBufferSize];
640 Объявляет — uint32 Len = B.ToString(Buffer);
641 Возвращает Len == A.Len() && FPlatformString::Strnicmp(A.GetData(), Buffer, Len) == 0
```

<a id="sym-1238591"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 644 · function

```
bool FixedTagPrivate::EqualsInsensitive(const FStringView & Str,const FNumberlessExportPath & Path)
```

AST · строки 644–647

```
646 Возвращает EqualsInsensitive(Str, MakeNumberedPath(Path))
```

<a id="sym-1238592"></a>

## FixedTagPrivate::FValueHandle::Equals

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 649 · function

```
bool FixedTagPrivate::FValueHandle::Equals(FStringView Str) const
```

AST · строки 649–667

```
651 Объявляет — FStore& Store = GStores[StoreIndex];
652 Объявляет — uint32 Index = Id.Index;
654 Выбор ветви — switch (Id.Type)
656   Ветка EValueType::AnsiString
656     Возвращает EqualsInsensitive(Str, Store.GetAnsiString(Index))
657   Ветка EValueType::WideString
657     Возвращает EqualsInsensitive(Str, Store.GetWideString(Index))
658   Ветка EValueType::NumberlessName
658     Возвращает EqualsInsensitive(Str, MakeNumberedName(Store.NumberlessNames[Index]))
659   Ветка EValueType::Name
659     Возвращает EqualsInsensitive(Str, Store.Names[Index])
660   Ветка EValueType::NumberlessExportPath
660     Возвращает EqualsInsensitive(Str, Store.NumberlessExportPaths[Index])
661   Ветка EValueType::ExportPath
661     Возвращает EqualsInsensitive(Str, Store.ExportPaths[Index])
662   Ветка EValueType::LocalizedText
662     Возвращает EqualsInsensitive(Str, *Store.Texts[Index].GetAsComplexString())
665 Вызывает check(false)
666 Возвращает false
```

<a id="sym-1238593"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 669 · function

```
bool FixedTagPrivate::EqualsInsensitive(FValueId A,FValueId B,const FStore & StoreA,const FStore & StoreB)
```

AST · строки 669–690

```
671 Если (A.Type != B.Type)
674   Возвращает false
677 Выбор ветви — switch (A.Type)
679   Ветка EValueType::AnsiString
679     Возвращает EqualsInsensitive(StoreA.GetAnsiString(A.Index), StoreB.GetAnsiString(B.Index))
680   Ветка EValueType::WideString
680     Возвращает EqualsInsensitive(StoreA.GetWideString(A.Index), StoreB.GetWideString(B.Index))
681   Ветка EValueType::NumberlessName
681     Возвращает EqualsInsensitive(StoreA.NumberlessNames[A.Index], StoreB.NumberlessNames[B.Index])
682   Ветка EValueType::Name
682     Возвращает EqualsInsensitive(StoreA.Names[A.Index], StoreB.Names[B.Index])
683   Ветка EValueType::NumberlessExportPath
683     Возвращает EqualsInsensitive(StoreA.NumberlessExportPaths[A.Index], StoreB.NumberlessExportPaths[B.Index])
684   Ветка EValueType::ExportPath
684     Возвращает EqualsInsensitive(StoreA.ExportPaths[A.Index], StoreB.ExportPaths[B.Index])
685   Ветка EValueType::LocalizedText
685     Возвращает EqualsInsensitive(StoreA.Texts[A.Index], StoreB.Texts[B.Index])
688 Вызывает check(false)
689 Возвращает false
```

<a id="sym-1238594"></a>

## FixedTagPrivate::Slice

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 695 · function

```
TArrayView<T> FixedTagPrivate::Slice(TArrayView<T> FullView,int32 SliceIndex,int32 SliceNum)
```

AST · строки 695–699

```
697 Вызывает check(SliceIndex + SliceNum <= FullView.Num())
698 Возвращает TArrayView<T>(FullView.GetData() + SliceIndex, SliceNum)
```

<a id="sym-1238595"></a>

## FixedTagPrivate::FMapHandle::GetNumberedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 703 · function

```
TArrayView<const FNumberedPair> FixedTagPrivate::FMapHandle::GetNumberedView() const
```

AST · строки 703–707

```
705 Вызывает check(HasNumberlessKeys == 0)
706 Возвращает Slice(GStores[StoreIndex].Pairs, PairBegin, Num)
```

<a id="sym-1238596"></a>

## FixedTagPrivate::FMapHandle::GetNumberlessView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 709 · function

```
TArrayView<const FNumberlessPair> FixedTagPrivate::FMapHandle::GetNumberlessView() const
```

AST · строки 709–713

```
711 Вызывает check(HasNumberlessKeys == 1)
712 Возвращает Slice(GStores[StoreIndex].NumberlessPairs, PairBegin, Num)
```

<a id="sym-1238597"></a>

## FixedTagPrivate::FMapHandle::FindValue

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 715 · function

```
const FValueId * FixedTagPrivate::FMapHandle::FindValue(FName Key) const
```

AST · строки 715–739

```
717 Если (HasNumberlessKeys == 0)
719   Перебор — for (const FNumberedPair& Pair : GetNumberedView())
721     Если (Key == Pair.Key)
723       Возвращает &Pair.Value
727 Иначе
727   Если (Key.GetNumber() == NAME_NO_NUMBER_INTERNAL)
729     Перебор — for (const FNumberlessPair& Pair : GetNumberlessView())
731       Если (Key.GetComparisonIndex() == MakeNumberedName(Pair.Key).GetComparisonIndex())
733         Возвращает &Pair.Value
738 Возвращает nullptr
```

<a id="sym-1238598"></a>

## FixedTagPrivate::MakeNumberedPair

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 741 · function

```
FNumberedPair FixedTagPrivate::MakeNumberedPair(FNumberlessPair Pair)
```

AST · строки 741–744

```
743 Возвращает {MakeNumberedName(Pair.Key), Pair.Value }
```

<a id="sym-1238599"></a>

## FixedTagPrivate::MakeNumberlessPair

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 746 · function

```
FNumberlessPair FixedTagPrivate::MakeNumberlessPair(FNumberedPair Pair)
```

AST · строки 746–750

```
748 Вызывает check(Pair.Key.GetNumber() == NAME_NO_NUMBER_INTERNAL)
749 Возвращает {FDisplayNameEntryId(Pair.Key), Pair.Value}
```

<a id="sym-1238600"></a>

## FixedTagPrivate::FMapHandle::At

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 752 · function

```
FNumberedPair FixedTagPrivate::FMapHandle::At(uint32 Index) const
```

AST · строки 752–764

```
754 Вызывает check(Index < Num)
756 Если (HasNumberlessKeys == 1)
758   Возвращает MakeNumberedPair(GStores[StoreIndex].NumberlessPairs[PairBegin + Index])
760 Иначе
762   Возвращает GStores[StoreIndex].Pairs[PairBegin + Index]
```

<a id="sym-1238601"></a>

## FixedTagPrivate::EqualsInsensitive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 767 · function

```
bool FixedTagPrivate::EqualsInsensitive(TArrayView<PairType> A,TArrayView<PairType> B,const FStore & AStore,const FStore & BStore)
```

AST · строки 767–781

```
769 Вызывает check(A.Num() == B.Num())
771 Цикл — for (int32 Idx = 0; Idx < A.Num(); ++Idx)
773   Если (!EqualsInsensitive(A[Idx].Key, B[Idx].Key) || !EqualsInsensitive(A[Idx].Value, B[Idx].Value, AStore, BStore))
776     Возвращает false
780 Возвращает true
```

<a id="sym-1238602"></a>

## FixedTagPrivate::operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 783 · function

```
bool FixedTagPrivate::operator ==(FMapHandle A,FMapHandle B)
```

AST · строки 783–802

```
785 Если (reinterpret_cast<uint64&>(A) == reinterpret_cast<uint64&>(B))
787   Возвращает true
790 Вызывает check(A.IsValid & B.IsValid)
792 Если ((A.Num == B.Num) & (A.HasNumberlessKeys == B.HasNumberlessKeys))
794   Объявляет — const FStore& StoreA = GStores[A.StoreIndex];
795   Объявляет — const FStore& StoreB = GStores[B.StoreIndex];
797   Возвращает A.HasNumberlessKeys ? EqualsInsensitive(A.GetNumberlessView(), B.GetNumberlessView(), StoreA, StoreB) : EqualsInsensitive(A.GetNumberedView(), B.GetNumberedView(), StoreA, StoreB)
801 Возвращает false
```

<a id="sym-1238603"></a>

## FixedTagPrivate::FPartialMapHandle::ToInt

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 806 · function

```
uint64 FixedTagPrivate::FPartialMapHandle::ToInt() const
```

AST · строки 806–809

```
808 Возвращает (uint64(bHasNumberlessKeys) << 63) | (uint64(Num) << 32) | PairBegin
```

<a id="sym-1238604"></a>

## FixedTagPrivate::FPartialMapHandle::FromInt

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 811 · function

```
FPartialMapHandle FixedTagPrivate::FPartialMapHandle::FromInt(uint64 Int)
```

AST · строки 811–818

```
813 Объявляет — FPartialMapHandle Out;
814 Записывает в Out.bHasNumberlessKeys значение !!(Int >> 63)
815 Записывает в Out.Num значение static_cast<uint16>(Int >> 32)
816 Записывает в Out.PairBegin значение static_cast<uint32>(Int)
817 Возвращает Out
```

<a id="sym-1238605"></a>

## FixedTagPrivate::FPartialMapHandle::MakeFullHandle

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 820 · function

```
FMapHandle FixedTagPrivate::FPartialMapHandle::MakeFullHandle(uint32 StoreIndex) const
```

AST · строки 820–832

```
822 Вызывает check(StoreIndex < FStoreManager::Capacity)
824 Объявляет — FMapHandle Out;
825 Записывает в Out.IsValid значение 1
826 Записывает в Out.HasNumberlessKeys значение bHasNumberlessKeys
827 Записывает в Out.StoreIndex значение static_cast<uint16>(StoreIndex)
828 Записывает в Out.Num значение Num
829 Записывает в Out.PairBegin значение PairBegin
831 Возвращает Out
```

<a id="sym-1238606"></a>

## FixedTagPrivate::FStoreBuilder::AddTagMap

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 836 · function

```
FPartialMapHandle FixedTagPrivate::FStoreBuilder::AddTagMap(const FAssetDataTagMapSharedView & Map)
```

AST · строки 836–873

```
838 Вызывает check(!bFinalized)
840 Если (Map.Num() == 0)
843   Возвращает FPartialMapHandle()
846 Объявляет — bool bHasNumberlessKeys = true;
847 Перебор — for (TPair<FName, FAssetTagValueRef> Pair : Map)
849   Обновляет bHasNumberlessKeys операцией &= с IsNumberless(Pair.Key)
851 Объявляет — TArray<FNumberedPair>& Pairs = bHasNumberlessKeys ? NumberlessPairs : NumberedPairs;
853 Объявляет — FPartialMapHandle Out;
854 Записывает в Out.bHasNumberlessKeys значение bHasNumberlessKeys
855 Вызывает check(Map.Num() <= TNumericLimits<decltype(FPartialMapHandle::Num)>::Max())
856 Записывает в Out.Num значение static_cast<uint16>(Map.Num())
857 Записывает в Out.PairBegin значение Pairs.Num()
859 Объявляет — TArray<TPair<FName, FAssetTagValueRef>> SortedMap;
860 Вызывает SortedMap.Reserve(Map.Num())
861 Перебор — for (TPair<FName, FAssetTagValueRef> Pair : Map)
863   Вызывает SortedMap.Add(Pair)
865 Вызывает Algo::Sort(SortedMap, [](TPair<FName, FAssetTagValueRef>& A, TPair<FName, FAssetTagValueRef>& B) { return A.Key.LexicalLess(B.Key); })
866 Перебор — for (TPair<FName, FAssetTagValueRef> Pair : SortedMap)
868   Объявляет — FValueId Value = IndexValue(Pair.Key, Pair.Value);
869   Вызывает Pairs.Add({Pair.Key, Value})
872 Возвращает Out
```

<a id="sym-1238607"></a>

## FixedTagPrivate::FStoreBuilder::AddTagMap::__anon5b2a13930102

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 865 · function

```
FixedTagPrivate::FStoreBuilder::AddTagMap::__anon5b2a13930102(TPair<FName, FAssetTagValueRef>& A, TPair<FName, FAssetTagValueRef>& B)
```

Лямбда AST · строки 865–865

```
865 Захват лямбды — []
865 Возвращает A.Key.LexicalLess(B.Key)
```

<a id="sym-1238608"></a>

## FixedTagPrivate::CopyString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 877 · function

```
void FixedTagPrivate::CopyString(CharType * Dst,const TCHAR * Src,uint32 Num)
```

AST · строки 877–884

```
879 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
881   Вызывает check(Src[Idx] <= std::numeric_limits<CharType>::max())
882   Записывает в Dst[Idx] значение static_cast<CharType>(Src[Idx])
```

<a id="sym-1238609"></a>

## FixedTagPrivate::FlattenAndConcatenateAs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 887 · function

```
TArray<CharType> FixedTagPrivate::FlattenAndConcatenateAs(uint32 NumCharacters,const MapType & StringIndices,const TArray<uint32> & Offsets)
```

AST · строки 887–899

```
889 Вызывает check(StringIndices.Num() == Offsets.Num())
891 Объявляет — TArray<CharType> Out;
892 Вызывает Out.SetNumUninitialized(NumCharacters)
893 Перебор — for (const TPair<FString, uint32>& Pair : StringIndices)
895   Вызывает CopyString(&Out[Offsets[Pair.Value]], *Pair.Key, Pair.Key.Len() + 1)
898 Возвращает Out
```

<a id="sym-1238610"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsAnsi

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 901 · function

```
TArray<ANSICHAR> FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsAnsi() const
```

Границы Ctags · строки 901–904

```
903 Возвращает FlattenAndConcatenateAs<ANSICHAR>(NumCharacters, StringIndices, Offsets)
```

<a id="sym-1238611"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsWide

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 906 · function

```
TArray<WIDECHAR> FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsWide() const
```

Границы Ctags · строки 906–909

```
908 Возвращает FlattenAndConcatenateAs<WIDECHAR>(NumCharacters, StringIndices, Offsets)
```

<a id="sym-1238612"></a>

## FixedTagPrivate::Flatten

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 912 · function

```
TArray<T> FixedTagPrivate::Flatten(const TMap<T,uint32,FDefaultSetAllocator,KeyFuncs> & Index)
```

AST · строки 912–922

```
914 Объявляет — TArray<T> Out;
915 Вызывает Out.SetNum(Index.Num())
916 Перебор — for (const TPair<T, uint32>& Pair : Index)
918   Записывает в Out[Pair.Value] значение Pair.Key
921 Возвращает Out
```

<a id="sym-1238613"></a>

## FixedTagPrivate::MakeNumberlessPairs

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 924 · function

```
TArray<FNumberlessPair> FixedTagPrivate::MakeNumberlessPairs(const TArray<FNumberedPair> & In)
```

AST · строки 924–933

```
926 Объявляет — TArray<FNumberlessPair> Out;
927 Вызывает Out.Reserve(In.Num())
928 Перебор — for (FNumberedPair Pair : In)
930   Вызывает Out.Add(MakeNumberlessPair(Pair))
932 Возвращает Out
```

<a id="sym-1238614"></a>

## FixedTagPrivate::FStoreBuilder::Finalize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 935 · function

```
FStoreData FixedTagPrivate::FStoreBuilder::Finalize()
```

AST · строки 935–954

```
937 Вызывает check(!bFinalized)
938 Записывает в bFinalized значение true
940 Объявляет — FStoreData Out;
941 Записывает в Out.Pairs значение NumberedPairs
942 Записывает в Out.NumberlessPairs значение MakeNumberlessPairs(NumberlessPairs)
943 Записывает в Out.AnsiStringOffsets значение AnsiStrings.Offsets
944 Записывает в Out.WideStringOffsets значение WideStrings.Offsets
945 Записывает в Out.NumberlessNames значение Flatten(NumberlessNameIndices)
946 Записывает в Out.Names значение Flatten(NameIndices)
947 Записывает в Out.NumberlessExportPaths значение Flatten(NumberlessExportPathIndices)
948 Записывает в Out.ExportPaths значение Flatten(ExportPathIndices)
949 Записывает в Out.Texts значение Flatten(TextIndices)
950 Записывает в Out.AnsiStrings значение AnsiStrings.FlattenAsAnsi()
951 Записывает в Out.WideStrings значение WideStrings.FlattenAsWide()
953 Возвращает Out
```

<a id="sym-1238615"></a>

## FixedTagPrivate::Index

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 959 · function

```
uint32 FixedTagPrivate::Index(MapType & OutIndices,ValueType && Value)
```

AST · строки 959–964

```
961 Объявляет — uint32 Index = OutIndices.FindOrAdd(MoveTemp(Value), OutIndices.Num());
962 Вызывает check(Index < MaxValuesPerType)
963 Возвращает Index
```

<a id="sym-1238616"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::Index

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 966 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FStringIndexer::Index(FString && String)
```

Границы Ctags · строки 966–981

```
968 Объявляет — uint32 Len = String.Len();
969 Объявляет — uint32 Idx = FixedTagPrivate::Index(StringIndices, MoveTemp(String));
971 Если (Offsets.Num() < StringIndices.Num())
973   Вызывает Offsets.Add(NumCharacters)
974   Обновляет NumCharacters операцией += с Len + 1
976   Вызывает check(Offsets.Num() == StringIndices.Num())
977   Вызывает checkf(NumCharacters > Offsets.Last(), TEXT("Overflow"))
980 Возвращает Idx
```

<a id="sym-1238617"></a>

## FixedTagPrivate::FStoreBuilder::IndexValue

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 983 · function

```
FValueId FixedTagPrivate::FStoreBuilder::IndexValue(FName Key,FAssetTagValueRef Value)
```

AST · строки 983–1020

```
985 Объявляет — FMarshalledText MarshalledText;
986 Если (Value.TryGetAsMarshalledText(MarshalledText))
988   Возвращает FValueId{EValueType::LocalizedText, Index(TextIndices, MoveTemp(MarshalledText))}
990 Иначе
990   Если (Options.StoreAsName.Contains(Key))
992     Объявляет — FName Name = Value.AsName();
993     Возвращает IsNumberless(Name) ? FValueId{EValueType::NumberlessName, Index(NumberlessNameIndices, FDisplayNameEntryId(Name))} : FValueId{EValueType::Name, Index(NameIndices, Name)}
997   Иначе
997     Если (Options.StoreAsPath.Contains(Key))
999       Объявляет — FAssetRegistryExportPath Path = Value.AsExportPath();
1000       Возвращает IsNumberless(Path) ? FValueId{EValueType::NumberlessExportPath, Index(NumberlessExportPathIndices, MakeNumberlessPath(Path))} : FValueId{EValueType::ExportPath, Index(ExportPathIndices, MoveTemp(Path))}
1004     Иначе
1006       Объявляет — FString String = Value.AsString();
1009       Вызывает checkf(String.Len() > 0, TEXT("Invalid Zero-length tag: Key: \"%s\", Value: \"%s\" IsFixed: %s."), *Key.ToString(), *String, *LexToString(Value.IsFixed()))
1011       Если (FCString::IsPureAnsi(*String, String.Len()))
1013         Возвращает FValueId{EValueType::AnsiString, AnsiStrings.Index(MoveTemp(String))}
1015       Иначе
1017         Возвращает FValueId{EValueType::WideString, WideStrings.Index(MoveTemp(String))}
```

<a id="sym-1238618"></a>

## FixedTagPrivate::VisitViews

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1027 · function

```
void FixedTagPrivate::VisitViews(StoreType && Store,VisitorType && Visitor)
```

AST · строки 1027–1055

```
1033 Если (Order == EOrder::TextFirst)
1035   Вызывает Visitor(Store.Texts)
1038 Вызывает Visitor(Store.NumberlessNames)
1039 Вызывает Visitor(Store.Names)
1040 Вызывает Visitor(Store.NumberlessExportPaths)
1041 Вызывает Visitor(Store.ExportPaths)
1043 Если (Order == EOrder::Member)
1045   Вызывает Visitor(Store.Texts)
1048 Вызывает Visitor(Store.AnsiStringOffsets)
1049 Вызывает Visitor(Store.WideStringOffsets)
1050 Вызывает Visitor(Store.AnsiStrings)
1051 Вызывает Visitor(Store.WideStrings)
1053 Вызывает Visitor(Store.NumberlessPairs)
1054 Вызывает Visitor(Store.Pairs)
```

<a id="sym-1238619"></a>

## FixedTagPrivate::DestroyElements

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1058 · function

```
void FixedTagPrivate::DestroyElements(TArrayView<T> View)
```

AST · строки 1058–1064

```
1060 Перебор — for (T& Item : View)
1062   Вызывает Item.~T()
```

<a id="sym-1238620"></a>

## FixedTagPrivate::FStore::AllocateMemoryForView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1067 · function

```
void * FixedTagPrivate::FStore::AllocateMemoryForView(SIZE_T NumBytes,SIZE_T AlignmentRequired)
```

AST · строки 1067–1076

```
1069 Объявляет — void* Memory = FMemory::Malloc(NumBytes, static_cast<uint32>(AlignmentRequired));
1070 Если (LIKELY(Memory))
1072   Объявляет — FScopeLock Lock(&ViewPointersCS);
1073   Вызывает ViewPointers.Add(Memory)
1075 Возвращает Memory
```

<a id="sym-1238621"></a>

## FixedTagPrivate::FStore::FStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1078 · function

```
FixedTagPrivate::FStore::FStore(uint32 InIndex)
```

AST · строки 1078–1083

```
1079 Инициализирует — : Index(InIndex)
1081 Вызывает checkf(!AutoRTFM::IsClosed() || !AutoRTFM::IsOnCurrentTransactionStack(this), TEXT("Not allowed to construct a stack local within a transaction."))
1082 Записывает в RefCountObject значение new FStoreRefCount(this)
```

<a id="sym-1238622"></a>

## FixedTagPrivate::FStore::~FStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1085 · function

```
FixedTagPrivate::FStore::~FStore()
```

AST · строки 1085–1104

```
1087 Вызывает GStores.Unregister(*this)
1090 Вызывает VisitViews(*this, [this](auto& View) { // If the view is not memory-mmapped, destroy its elements. Memory-mapped views have no-op destructors if (ViewPointers.Contains(View.GetData())) { DestroyElements(View); } } )
1100 Перебор — for (void* Ptr : ViewPointers)
1102   Вызывает FMemory::Free(Ptr)
```

<a id="sym-1238623"></a>

## FixedTagPrivate::FStore::~FStore::__anon5b2a13930202

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1091 · function

```
FixedTagPrivate::FStore::~FStore::__anon5b2a13930202(auto& View)
```

Лямбда AST · строки 1091–1097

```
1090 Захват лямбды — [this]
1093 Если (ViewPointers.Contains(View.GetData()))
1095   Вызывает DestroyElements(View)
```

<a id="sym-1238624"></a>

## FixedTagPrivate::FStoreRefCount::FStoreRefCount

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1106 · function

```
FixedTagPrivate::FStoreRefCount::FStoreRefCount(FStore * InOwner)
```

AST · строки 1106–1110

```
1107 Инициализирует — : Owner(InOwner)
1109 Вызывает WeakAddRef()
```

<a id="sym-1238625"></a>

## FixedTagPrivate::FStoreRefCount::StrongRelease

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1112 · function

```
void FixedTagPrivate::FStoreRefCount::StrongRelease()
```

AST · строки 1112–1125

```
1114 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
1124 Операция — ;
```

<a id="sym-1238626"></a>

## FixedTagPrivate::FStoreRefCount::WeakAddRef

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1127 · function

```
void FixedTagPrivate::FStoreRefCount::WeakAddRef()
```

AST с фрагментами · строки 1127–1138

```
1129 Операция — UE_AUTORTFM_OPEN { WeakRefCount.fetch_add(1, std::memory_order_relaxed); }
1134 Вложенное определение — UE_AUTORTFM_ONABORT(this)
1137 Операция — ;
```

<a id="sym-1238627"></a>

## FixedTagPrivate::FStoreRefCount::WeakRelease

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1140 · function

```
void FixedTagPrivate::FStoreRefCount::WeakRelease()
```

AST · строки 1140–1149

```
1142 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
1148 Операция — ;
```

<a id="sym-1238628"></a>

## FixedTagPrivate::FStoreRefCount::Pin

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1151 · function

```
TRefCountPtr<const FStore> FixedTagPrivate::FStoreRefCount::Pin()
```

AST с фрагментами · строки 1151–1194

```
1153 Объявляет — bool bSucceeded = false;
1157 Операция — UE_AUTORTFM_OPEN { // See SharedPointerInternals::TReferenceControllerBase<Mode>::ConditionallyAddSharedReference // for commenting about the std::atomic implementation details of this loop. int32 OriginalCount = StrongRefCount.load(std::memory_order_relaxed)
1162 Цикл — for (;;)
1164   Если (OriginalCount == 0)
1167     Выходит из ближайшего цикла или switch — break;
1169   Если (StrongRefCount.compare_exchange_weak(OriginalCount, OriginalCount + 1, std::memory_order_relaxed))
1171     Записывает в bSucceeded значение true
1172     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1238629"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1196 · function

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(const TRefCountPtr<const FStore> & Store)
```

AST · строки 1196–1203

```
1198 Если (Store)
1200   Записывает в RefCountObject значение Store->RefCountObject
1201   Вызывает RefCountObject->WeakAddRef()
```

<a id="sym-1238630"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1205 · function

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(const FWeakStorePtr & Other)
```

AST · строки 1205–1212

```
1207 Если (Other.RefCountObject)
1209   Записывает в RefCountObject значение Other.RefCountObject
1210   Вызывает RefCountObject->WeakAddRef()
```

<a id="sym-1238631"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1214 · function

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(FWeakStorePtr && Other)
```

AST · строки 1214–1221

```
1216 Если (Other.RefCountObject)
1218   Записывает в RefCountObject значение Other.RefCountObject
1219   Записывает в Other.RefCountObject значение nullptr
```

<a id="sym-1238632"></a>

## FixedTagPrivate::FWeakStorePtr::operator =

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1223 · function

```
FWeakStorePtr & FixedTagPrivate::FWeakStorePtr::operator =(const FWeakStorePtr & Other)
```

Границы Ctags · строки 1223–1240

```
1225 Если (&Other == this)
1227   Возвращает *this
1229 Объявляет — FStoreRefCount* OldObject = RefCountObject;
1230 Записывает в RefCountObject значение Other.RefCountObject
1231 Если (RefCountObject)
1233   Вызывает RefCountObject->WeakAddRef()
1235 Если (OldObject)
1237   Вызывает OldObject->WeakRelease()
1239 Возвращает *this
```

<a id="sym-1238633"></a>

## FixedTagPrivate::FWeakStorePtr::operator =

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1242 · function

```
FWeakStorePtr & FixedTagPrivate::FWeakStorePtr::operator =(FWeakStorePtr && Other)
```

Границы Ctags · строки 1242–1259

```
1244 Если (&Other == this)
1246   Возвращает *this
1248 Объявляет — FStoreRefCount* OldObject = RefCountObject;
1249 Записывает в RefCountObject значение Other.RefCountObject
1250 Если (RefCountObject)
1252   Записывает в Other.RefCountObject значение nullptr
1254 Если (OldObject)
1256   Вызывает OldObject->WeakRelease()
1258 Возвращает *this
```

<a id="sym-1238634"></a>

## FixedTagPrivate::FWeakStorePtr::~FWeakStorePtr

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1261 · function

```
FixedTagPrivate::FWeakStorePtr::~FWeakStorePtr()
```

AST · строки 1261–1267

```
1263 Если (RefCountObject)
1265   Вызывает RefCountObject->WeakRelease()
```

<a id="sym-1238635"></a>

## FixedTagPrivate::FWeakStorePtr::Pin

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1269 · function

```
TRefCountPtr<const FStore> FixedTagPrivate::FWeakStorePtr::Pin() const
```

AST · строки 1269–1285

```
1271 Если (RefCountObject)
1273   Объявляет — TRefCountPtr<const FStore> StrongPtr = RefCountObject->Pin();
1274   Если (!StrongPtr)
1276     Вызывает RefCountObject->WeakRelease()
1277     Записывает в RefCountObject значение nullptr
1279   Возвращает StrongPtr
1281 Иначе
1283   Возвращает TRefCountPtr<const FStore>()
```

<a id="sym-1238636"></a>

## FixedTagPrivate::GetBytes

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1290 · function

```
uint64 FixedTagPrivate::GetBytes(TArrayView<T> View)
```

AST · строки 1290–1293

```
1292 Возвращает sizeof(T) * View.Num()
```

<a id="sym-1238637"></a>

## FixedTagPrivate::SetNum

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1296 · function

```
void FixedTagPrivate::SetNum(TArrayView<T> & View,int32 Num)
```

AST · строки 1296–1299

```
1298 Записывает в View значение MakeArrayView(View.GetData(), Num)
```

<a id="sym-1238638"></a>

## FixedTagPrivate::SetUntypedDataPtr

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1303 · function

```
void FixedTagPrivate::SetUntypedDataPtr(TArrayView<T> & View,void * Data)
```

AST · строки 1303–1307

```
1305 Вызывает check(IsAligned(Data, alignof(T)))
1306 Записывает в View значение MakeArrayView(reinterpret_cast<T*>(Data), View.Num())
```

<a id="sym-1238639"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1313 · function

```
void FixedTagPrivate::TSerializer::SaveItem(T Item)
```

AST · строки 1313–1316

```
1315 Операция — Ar << Item
```

<a id="sym-1238640"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1319 · function

```
T FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1319–1324

```
1321 Объявляет — T Item;
1322 Операция — Ar << Item
1323 Возвращает Item
```

<a id="sym-1238641"></a>

## FixedTagPrivate::TSerializer::SkipItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1327 · function

```
void FixedTagPrivate::TSerializer::SkipItem()
```

AST · строки 1327–1330

```
1329 Операция — (void) LoadItem<T>()
```

<a id="sym-1238642"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1332 · function

```
void FixedTagPrivate::TSerializer::SaveItem(FDisplayNameEntryId NameId)
```

AST · строки 1332–1335

```
1334 Вызывает SaveItem(MakeNumberedName(NameId))
```

<a id="sym-1238643"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1337 · function

```
FDisplayNameEntryId FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1337–1340

```
1339 Возвращает FDisplayNameEntryId(LoadItem<FName>())
```

<a id="sym-1238644"></a>

## FixedTagPrivate::TSerializer::SkipItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1342 · function

```
void FixedTagPrivate::TSerializer::SkipItem()
```

AST · строки 1342–1345

```
1344 Вызывает SkipItem<FName>()
```

<a id="sym-1238645"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1347 · function

```
void FixedTagPrivate::TSerializer::SaveItem(FNumberlessExportPath Path)
```

AST · строки 1347–1350

```
1349 Вызывает SaveItem(MakeNumberedPath(Path))
```

<a id="sym-1238646"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1352 · function

```
FAssetRegistryExportPath FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1352–1364

```
1354 Если (Version >= FAssetRegistryVersion::ClassPaths)
1356   Объявляет — FAssetRegistryExportPath ExportPath;
1357   Операция — Ar << ExportPath
1358   Возвращает ExportPath
1360 Иначе
1362   Возвращает ConvertLegacyPath(LoadItem<FLegacyAssetRegistryExportPath>())
```

<a id="sym-1238647"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1366 · function

```
FNumberlessExportPath FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1366–1369

```
1368 Возвращает MakeNumberlessPath(LoadItem<FAssetRegistryExportPath>())
```

<a id="sym-1238648"></a>

## FixedTagPrivate::TSerializer::SkipItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1371 · function

```
void FixedTagPrivate::TSerializer::SkipItem()
```

AST · строки 1371–1374

```
1373 Вызывает SkipItem<FAssetRegistryExportPath>()
```

<a id="sym-1238649"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1376 · function

```
void FixedTagPrivate::TSerializer::SaveItem(FValueId Value)
```

AST · строки 1376–1379

```
1378 Вызывает SaveItem(Value.ToInt())
```

<a id="sym-1238650"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1381 · function

```
FValueId FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1381–1384

```
1383 Возвращает FValueId::FromInt(LoadItem<uint32>())
```

<a id="sym-1238651"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1386 · function

```
void FixedTagPrivate::TSerializer::SaveItem(FNumberlessPair Pair)
```

AST · строки 1386–1390

```
1388 Вызывает SaveItem(Pair.Key)
1389 Вызывает SaveItem(Pair.Value)
```

<a id="sym-1238652"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1392 · function

```
FNumberlessPair FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1392–1396

```
1395 Возвращает { LoadItem<FDisplayNameEntryId>(), LoadItem<FValueId>() }
```

<a id="sym-1238653"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1398 · function

```
void FixedTagPrivate::TSerializer::SaveItem(FNumberedPair Pair)
```

AST · строки 1398–1402

```
1400 Вызывает SaveItem(Pair.Key)
1401 Вызывает SaveItem(Pair.Value)
```

<a id="sym-1238654"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1404 · function

```
FNumberedPair FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1404–1408

```
1407 Возвращает { LoadItem<FName>(), LoadItem<FValueId>() }
```

<a id="sym-1238655"></a>

## FixedTagPrivate::TSerializer::SaveItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1410 · function

```
void FixedTagPrivate::TSerializer::SaveItem(const FMarshalledText & Text)
```

AST · строки 1410–1413

```
1412 Операция — Ar << const_cast<FUtf8String&>(Text.GetAsComplexString())
```

<a id="sym-1238656"></a>

## FixedTagPrivate::TSerializer::LoadItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1415 · function

```
FMarshalledText FixedTagPrivate::TSerializer::LoadItem()
```

AST · строки 1415–1429

```
1417 Если (Version >= FAssetRegistryVersion::MarshalledTextAsUTF8String)
1419   Объявляет — FUtf8String ComplexString;
1420   Операция — Ar << ComplexString
1421   Возвращает FMarshalledText(MoveTemp(ComplexString))
1423 Иначе
1425   Объявляет — FString ComplexString;
1426   Операция — Ar << ComplexString
1427   Возвращает FMarshalledText(ComplexString)
```

<a id="sym-1238657"></a>

## FixedTagPrivate::TSerializer::SkipItem

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1431 · function

```
void FixedTagPrivate::TSerializer::SkipItem()
```

AST · строки 1431–1443

```
1433 Если (Version >= FAssetRegistryVersion::MarshalledTextAsUTF8String)
1435   Объявляет — FUtf8String ComplexString;
1436   Операция — Ar << ComplexString
1438 Иначе
1440   Объявляет — FString ComplexString;
1441   Операция — Ar << ComplexString
```

<a id="sym-1238658"></a>

## FixedTagPrivate::TSerializer::SaveViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1446 · function

```
void FixedTagPrivate::TSerializer::SaveViewData(TArrayView<T> Items)
```

AST · строки 1446–1452

```
1448 Перебор — for (T& Item : Items)
1450   Вызывает SaveItem(Item)
```

<a id="sym-1238659"></a>

## FixedTagPrivate::TSerializer::MemZeroViewDataIfNeeded

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1455 · function

```
void FixedTagPrivate::TSerializer::MemZeroViewDataIfNeeded(TArrayView<T> Items)
```

AST · строки 1455–1463

```
1459 Если (!std::is_trivially_move_assignable_v<T> || !std::is_trivially_destructible_v<T>)
1461   Вызывает FMemory::Memzero(Items.GetData(), Items.Num() * sizeof(T))
```

<a id="sym-1238660"></a>

## FixedTagPrivate::TSerializer::LoadViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1466 · function

```
void FixedTagPrivate::TSerializer::LoadViewData(TArrayView<T> Items)
```

AST · строки 1466–1475

```
1468 Если (!Ar.IsError())
1470   Перебор — for (T& Item : Items)
1472     Записывает в Item значение LoadItem<T>()
```

<a id="sym-1238661"></a>

## FixedTagPrivate::TSerializer::SkipViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1477 · function

```
void FixedTagPrivate::TSerializer::SkipViewData(TArrayView<T> Items)
```

AST · строки 1477–1489

```
1481 Если (!Ar.IsError())
1483   Объявляет — int32 NumItems = Items.Num();
1484   Цикл — for (int32 Index = 0; Index < NumItems; ++Index)
1486     Вызывает SkipItem<T>()
```

<a id="sym-1238662"></a>

## FixedTagPrivate::TSerializer::BulkSerialize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1492 · function

```
void FixedTagPrivate::TSerializer::BulkSerialize(TArrayView<T> View)
```

AST · строки 1492–1495

```
1494 Вызывает Ar.Serialize(View.GetData(), View.Num() * View.GetTypeSize())
```

<a id="sym-1238663"></a>

## FixedTagPrivate::TSerializer::SaveViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1497 · function

```
void FixedTagPrivate::TSerializer::SaveViewData(TArrayView<ANSICHAR> View)
```

Передаёт управление BulkSerialize с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 1497–1497

```
1497 Вызывает BulkSerialize(View)
```

<a id="sym-1238664"></a>

## FixedTagPrivate::TSerializer::SaveViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1498 · function

```
void FixedTagPrivate::TSerializer::SaveViewData(TArrayView<WIDECHAR> View)
```

Передаёт управление BulkSerialize с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 1498–1498

```
1498 Вызывает BulkSerialize(View)
```

<a id="sym-1238665"></a>

## FixedTagPrivate::TSerializer::LoadViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1499 · function

```
void FixedTagPrivate::TSerializer::LoadViewData(TArrayView<ANSICHAR> View)
```

Передаёт управление BulkSerialize с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 1499–1499

```
1499 Вызывает BulkSerialize(View)
```

<a id="sym-1238666"></a>

## FixedTagPrivate::TSerializer::LoadViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1500 · function

```
void FixedTagPrivate::TSerializer::LoadViewData(TArrayView<WIDECHAR> View)
```

Передаёт управление BulkSerialize с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 1500–1500

```
1500 Вызывает BulkSerialize(View)
```

<a id="sym-1238667"></a>

## FixedTagPrivate::TSerializer::SkipViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1502 · function

```
void FixedTagPrivate::TSerializer::SkipViewData(TArrayView<WIDECHAR> View)
```

AST · строки 1502–1502

```
1502 Вызывает Ar.Seek(Ar.Tell() + GetBytes(View))
```

<a id="sym-1238668"></a>

## FixedTagPrivate::TSerializer::SkipViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1503 · function

```
void FixedTagPrivate::TSerializer::SkipViewData(TArrayView<ANSICHAR> View)
```

AST · строки 1503–1503

```
1503 Вызывает Ar.Seek(Ar.Tell() + GetBytes(View))
```

<a id="sym-1238669"></a>

## FixedTagPrivate::TSerializer::SkipViewData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1504 · function

```
void FixedTagPrivate::TSerializer::SkipViewData(TArrayView<uint32> View)
```

AST · строки 1504–1504

```
1504 Вызывает Ar.Seek(Ar.Tell() + GetBytes(View))
```

<a id="sym-1238670"></a>

## FixedTagPrivate::TSerializer::LoadViewFromMemoryWithoutAttemptingToMap

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1507 · function

```
void FixedTagPrivate::TSerializer::LoadViewFromMemoryWithoutAttemptingToMap(FStore & Store,TArrayView<T> & View)
```

AST · строки 1507–1516

```
1509 Объявляет — uint64 Bytes = GetBytes(View);
1510 Если (Bytes)
1512   Вызывает SetUntypedDataPtr(View, Store.AllocateMemoryForView(Bytes, alignof(T)))
1513   Вызывает MemZeroViewDataIfNeeded(View)
1514   Вызывает LoadViewData(View)
```

<a id="sym-1238671"></a>

## FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1520 · function

```
void FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive(FStore & Store,TArrayView<T> & View)
```

Передаёт управление LoadViewFromMemoryWithoutAttemptingToMap с аргументами Store, View. Сам вызов записан как отдельная инструкция.

AST · строки 1520–1523

```
1522 Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
```

<a id="sym-1238672"></a>

## FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1525 · function

```
void FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive(FStore & Store,TArrayView<uint32> & View)
```

AST с фрагментами · строки 1525–1551

```
1527 Ветка препроцессора — #if WITH_EDITOR
1528   Если (Store.BackingFile.IsValid())
1530     Если (int64 Size = GetBytes(View))
1532       Объявляет — int64 Offset = Ar.Tell();
1533       Объявляет — FMemoryView Part = Store.BackingFile->GetView(Offset, Size);
1534       Если (void* DataPtr = const_cast<void*>(Part.GetData()))
1536         Вызывает SetUntypedDataPtr(View, DataPtr)
1537         Вызывает Ar.Seek(Offset + Size)
1539       Иначе
1542         Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
1546   Фрагмент с неоднозначным синтаксисом — else
1549 Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
```

<a id="sym-1238673"></a>

## FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1554 · function

```
void FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive(FStore & Store,TArrayView<ANSICHAR> & View)
```

AST с фрагментами · строки 1554–1580

```
1556 Ветка препроцессора — #if WITH_EDITOR
1557   Если (Store.BackingFile.IsValid())
1559     Если (int64 Size = GetBytes(View))
1561       Объявляет — int64 Offset = Ar.Tell();
1562       Объявляет — FMemoryView Part = Store.BackingFile->GetView(Offset, Size);
1563       Если (void* DataPtr = const_cast<void*>(Part.GetData()))
1565         Вызывает SetUntypedDataPtr(View, DataPtr)
1566         Вызывает Ar.Seek(Offset + Size)
1568       Иначе
1571         Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
1575   Фрагмент с неоднозначным синтаксисом — else
1578 Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
```

<a id="sym-1238674"></a>

## FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1581 · function

```
void FixedTagPrivate::TSerializer::LoadViewFromMemoryMappedArchive(FStore & Store,TArrayView<WIDECHAR> & View)
```

AST с фрагментами · строки 1581–1607

```
1583 Ветка препроцессора — #if WITH_EDITOR
1584   Если (Store.BackingFile.IsValid())
1586     Если (int64 Size = GetBytes(View))
1588       Объявляет — int64 Offset = Ar.Tell();
1589       Объявляет — FMemoryView Part = Store.BackingFile->GetView(Offset, Size);
1590       Если (void* DataPtr = const_cast<void*>(Part.GetData()))
1592         Вызывает SetUntypedDataPtr(View, DataPtr)
1593         Вызывает Ar.Seek(Offset + Size)
1595       Иначе
1598         Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
1602   Фрагмент с неоднозначным синтаксисом — else
1605 Вызывает LoadViewFromMemoryWithoutAttemptingToMap(Store, View)
```

<a id="sym-1238675"></a>

## FixedTagPrivate::TSerializer::TSerializer

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1618 · function

```
FixedTagPrivate::TSerializer::TSerializer(FArchive & InAr)
```

AST · строки 1618–1621

```
1619 Инициализирует — : Ar(InAr)
1620 Пустое тело функции.
```

<a id="sym-1238676"></a>

## FixedTagPrivate::TSerializer::SaveTextData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1623 · function

```
void FixedTagPrivate::TSerializer::SaveTextData(TArrayView<const FMarshalledText> Texts)
```

AST · строки 1623–1630

```
1625 Объявляет — FArrayWriter Data;
1626 Вызывает TSerializer<Version>(Data).SaveViewData(Texts)
1627 Вызывает SaveItem(Data.Num())
1628 Вызывает AlignPosInArchive()
1629 Вызывает Ar.Serialize(Data.GetData(), Data.Num())
```

<a id="sym-1238677"></a>

## FixedTagPrivate::TSerializer::Save

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1632 · function

```
void FixedTagPrivate::TSerializer::Save(const FStoreData & Store)
```

AST · строки 1632–1642

```
1635 Вызывает check(UE::AssetRegistry::IsPosInArchiveAligned(Ar))
1636 Вызывает SaveItem(BeginMagic)
1637 Вызывает VisitViews(Store, [&](auto& Array) { SaveItem(Array.Num()); })
1638 Вызывает SaveTextData(MakeArrayView(Store.Texts))
1640 Вызывает VisitViews<EOrder::SkipText>(Store, [&] (auto& Array) { AlignPosInArchive(); SaveViewData(MakeArrayView(Array)); })
1641 Вызывает SaveItem(EndMagic)
```

<a id="sym-1238678"></a>

## FixedTagPrivate::TSerializer::Save::__anon5b2a13930302

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1637 · function

```
FixedTagPrivate::TSerializer::Save::__anon5b2a13930302(auto& Array)
```

Лямбда AST · строки 1637–1637

```
1637 Захват лямбды — [&]
1637 Вызывает SaveItem(Array.Num())
```

<a id="sym-1238679"></a>

## FixedTagPrivate::TSerializer::Save::__anon5b2a13930402

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1640 · function

```
FixedTagPrivate::TSerializer::Save::__anon5b2a13930402(auto& Array)
```

Лямбда AST · строки 1640–1640

```
1640 Захват лямбды — [&]
1640 Вызывает AlignPosInArchive()
1640 Вызывает SaveViewData(MakeArrayView(Array))
```

<a id="sym-1238680"></a>

## FixedTagPrivate::TSerializer::GetLoadOrder

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1644 · function

```
TOptional<ELoadOrder> FixedTagPrivate::TSerializer::GetLoadOrder(uint32 InitialMagic)
```

AST · строки 1644–1652

```
1646 Выбор ветви — switch (InitialMagic)
1648   Ветка OldBeginMagic
1648     Возвращает ELoadOrder::Member
1649   Ветка BeginMagic
1649     Возвращает ELoadOrder::TextFirst
1650   Ветка default
1650     Возвращает TOptional<ELoadOrder>()
```

<a id="sym-1238681"></a>

## FixedTagPrivate::TSerializer::AlignPosInArchive

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1654 · function

```
void FixedTagPrivate::TSerializer::AlignPosInArchive()
```

AST · строки 1654–1660

```
1656 Если (Version >= FAssetRegistryVersion::MemoryMappedTagDataStore)
1658   Вызывает UE::AssetRegistry::AlignPosInArchive(Ar)
```

<a id="sym-1238682"></a>

## FixedTagPrivate::TSerializer::LoadHeader

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1662 · function

```
TOptional<ELoadOrder> FixedTagPrivate::TSerializer::LoadHeader(FStore & Store)
```

AST · строки 1662–1680

```
1665 Вызывает AlignPosInArchive()
1666 Объявляет — uint32 InitialMagic = LoadItem<uint32>();
1667 Объявляет — TOptional<ELoadOrder> Order = GetLoadOrder(InitialMagic);
1669 Если (!Order)
1671   Вызывает UE_LOGF(LogAssetDataTags, Warning, "Bad init magic, archive '%ls' is corrupt", *Ar.GetArchiveName())
1672   Вызывает Ar.SetError()
1673   Возвращает Order
1677 Вызывает VisitViews(Store, [&] (auto& View) { SetNum(View, LoadItem<int32>()); })
1679 Возвращает Order
```

<a id="sym-1238683"></a>

## FixedTagPrivate::TSerializer::LoadHeader::__anon5b2a13930502

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1677 · function

```
FixedTagPrivate::TSerializer::LoadHeader::__anon5b2a13930502(auto& View)
```

Лямбда AST · строки 1677–1677

```
1677 Захват лямбды — [&]
1677 Вызывает SetNum(View, LoadItem<int32>())
```

<a id="sym-1238684"></a>

## FixedTagPrivate::TSerializer::Load

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1682 · function

```
void FixedTagPrivate::TSerializer::Load(FStore & Store)
```

AST · строки 1682–1704

```
1684 Если (TOptional<ELoadOrder> Order = LoadHeader(/* Out */ Store))
1687   Если (Order.GetValue() == ELoadOrder::TextFirst)
1689     Объявляет — uint32 TextDataBytes = LoadItem<uint32>();
1691     Вызывает VisitViews<EOrder::TextFirst>(Store, [&](auto& View) { AlignPosInArchive(); LoadViewFromMemoryMappedArchive(Store, View); })
1693   Иначе
1695     Вызывает VisitViews(Store, [&] (auto View) { LoadViewData(View); })
1698   Если (LoadItem<uint32>() != EndMagic)
1700     Вызывает UE_LOGF(LogAssetDataTags, Warning, "Bad end magic, archive '%ls' is corrupt", *Ar.GetArchiveName())
1701     Вызывает Ar.SetError()
```

<a id="sym-1238685"></a>

## FixedTagPrivate::TSerializer::Load::__anon5b2a13930602

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1691 · function

```
FixedTagPrivate::TSerializer::Load::__anon5b2a13930602(auto& View)
```

Лямбда AST · строки 1691–1691

```
1691 Захват лямбды — [&]
1691 Вызывает AlignPosInArchive()
1691 Вызывает LoadViewFromMemoryMappedArchive(Store, View)
```

<a id="sym-1238686"></a>

## FixedTagPrivate::TSerializer::Load::__anon5b2a13930702

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1695 · function

```
FixedTagPrivate::TSerializer::Load::__anon5b2a13930702(auto View)
```

Лямбда AST · строки 1695–1695

```
1695 Захват лямбды — [&]
1695 Вызывает LoadViewData(View)
```

<a id="sym-1238687"></a>

## FixedTagPrivate::TSerializer::SkipBytes

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1706 · function

```
void FixedTagPrivate::TSerializer::SkipBytes()
```

AST · строки 1706–1727

```
1708 Объявляет — TRefCountPtr<FStore> PlaceholderStore = GStores.CreateSkipBytesStore();
1709 Если (TOptional<ELoadOrder> Order = LoadHeader(/* Out */ *PlaceholderStore))
1712   Вызывает checkf(Order.GetValue() == ELoadOrder::TextFirst, TEXT("SkipBytes of old versions is not supported."))
1713   Объявляет — uint32 TextDataBytes = LoadItem<uint32>();
1715   Вызывает VisitViews<EOrder::TextFirst>(*PlaceholderStore, [&](auto& View) { AlignPosInArchive(); SkipViewData(View); })
1721   Если (LoadItem<uint32>() != EndMagic)
1723     Вызывает UE_LOGF(LogAssetDataTags, Warning, "Bad end magic, archive '%ls' is corrupt", *Ar.GetArchiveName())
1724     Вызывает Ar.SetError()
```

<a id="sym-1238688"></a>

## FixedTagPrivate::TSerializer::SkipBytes::__anon5b2a13930802

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1716 · function

```
FixedTagPrivate::TSerializer::SkipBytes::__anon5b2a13930802(auto& View)
```

Лямбда AST · строки 1716–1719

```
1715 Захват лямбды — [&]
1717 Вызывает AlignPosInArchive()
1718 Вызывает SkipViewData(View)
```

<a id="sym-1238689"></a>

## FixedTagPrivate::TSerializer::ReadTextData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1729 · function

```
TArray<uint8> FixedTagPrivate::TSerializer::ReadTextData()
```

AST · строки 1729–1737

```
1731 Объявляет — uint32 TextDataBytes = LoadItem<uint32>();
1732 Объявляет — TArray<uint8> Out;
1733 Вызывает Out.SetNumUninitialized(TextDataBytes)
1734 Вызывает AlignPosInArchive()
1735 Вызывает Ar.Serialize(Out.GetData(), Out.Num())
1736 Возвращает Out
```

<a id="sym-1238690"></a>

## FixedTagPrivate::TSerializer::LoadTextData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1739 · function

```
void FixedTagPrivate::TSerializer::LoadTextData(FStore & Store)
```

Передаёт управление LoadViewFromMemoryMappedArchive с аргументами Store, Store.Texts. Сам вызов записан как отдельная инструкция.

AST · строки 1739–1742

```
1741 Вызывает LoadViewFromMemoryMappedArchive(Store, Store.Texts)
```

<a id="sym-1238691"></a>

## FixedTagPrivate::TSerializer::LoadFinalData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1744 · function

```
void FixedTagPrivate::TSerializer::LoadFinalData(FStore & Store,ELoadOrder Order)
```

AST · строки 1744–1754

```
1746 Вызывает checkf(Order == ELoadOrder::TextFirst, TEXT("Loading old versions of cache is no longer supported"))
1747 Вызывает VisitViews<EOrder::SkipText>(Store, [&] (auto& View) { AlignPosInArchive(); LoadViewFromMemoryMappedArchive(Store, View); })
1749 Если (LoadItem<uint32>() != EndMagic)
1751   Вызывает UE_LOGF(LogAssetDataTags, Warning, "Bad end magic, archive '%ls' is corrupt", *Ar.GetArchiveName())
1752   Вызывает Ar.SetError()
```

<a id="sym-1238692"></a>

## FixedTagPrivate::TSerializer::LoadFinalData::__anon5b2a13930902

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1747 · function

```
FixedTagPrivate::TSerializer::LoadFinalData::__anon5b2a13930902(auto& View)
```

Лямбда AST · строки 1747–1747

```
1747 Захват лямбды — [&]
1747 Вызывает AlignPosInArchive()
1747 Вызывает LoadViewFromMemoryMappedArchive(Store, View)
```

<a id="sym-1238693"></a>

## FixedTagPrivate::SaveStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1757 · function

```
void FixedTagPrivate::SaveStore(const FStoreData & Store,FArchive & Ar)
```

AST · строки 1757–1761

```
1760 Вызывает TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).Save(Store)
```

<a id="sym-1238694"></a>

## FixedTagPrivate::LoadStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1763 · function

```
TRefCountPtr<const FStore> FixedTagPrivate::LoadStore(FArchive & Ar,FAssetRegistryVersion::Type Version,TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> InBackingFile)
```

AST · строки 1763–1799

```
1765 Если (Ar.IsError())
1767   Возвращает nullptr
1770 Объявляет — FStore* Store = GStores.CreateAndRegister();
1771 Ветка препроцессора — #if WITH_EDITOR
1772   Записывает в Store->BackingFile значение InBackingFile
1781 Если (Version < FAssetRegistryVersion::ClassPaths)
1783   Вызывает TSerializer<FAssetRegistryVersion::AddedChunkHashes>(Ar).Load(*Store)
1785 Иначе
1785   Если (Version <= FAssetRegistryVersion::AssetPackageDataHasPackageLocation)
1787     Вызывает TSerializer<FAssetRegistryVersion::AssetPackageDataHasPackageLocation>(Ar).Load(*Store)
1789   Иначе
1789     Если (Version <= FAssetRegistryVersion::TagSetMapSupports64BitStringNum)
1791       Вызывает TSerializer<FAssetRegistryVersion::TagSetMapSupports64BitStringNum>(Ar).Load(*Store)
1793     Иначе
1795       Вызывает TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).Load(*Store)
1798 Возвращает TRefCountPtr<const FStore>(Store)
```

<a id="sym-1238695"></a>

## FixedTagPrivate::SkipBytesStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1801 · function

```
void FixedTagPrivate::SkipBytesStore(FArchive & Ar,FAssetRegistryVersion::Type Version)
```

AST · строки 1801–1810

```
1803 Если (Ar.IsError())
1805   Завершает вызов без значения
1809 Вызывает TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).SkipBytes()
```

<a id="sym-1238696"></a>

## FixedTagPrivate::FAsyncStoreLoader::FAsyncStoreLoader

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1812 · function

```
FixedTagPrivate::FAsyncStoreLoader::FAsyncStoreLoader()
```

AST · строки 1812–1814

```
1813 Инициализирует — : Store(GStores.CreateAndRegister())
1814 Пустое тело функции.
```

<a id="sym-1238697"></a>

## FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1816 · function

```
TFuture<void> FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad(FArchive & Ar,uint32 MaxWorkerTasks,FAssetRegistryVersion::Type HeaderVersion)
```

AST · строки 1816–1836

```
1819 Вызывает check(HeaderVersion == FAssetRegistryVersion::LatestVersion)
1820 Записывает в Order значение TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).LoadHeader(*Store)
1822 Вызывает checkf(Order == ELoadOrder::TextFirst, TEXT("Reading old formats isn't supported."))
1824 Вызывает UE::AssetRegistry::AlignPosInArchive(Ar)
1825 Объявляет — TArray<uint8> TextData = TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).ReadTextData();
1827 Если (TextData.Num())
1829   Возвращает Async(EAsyncExecution::TaskGraph, [Data = MoveTemp(TextData), OutStore = Store]() { FMemoryReader Reader(Data); TSerializer<FAssetRegistryVersion::LatestVersion>(Reader).LoadTextData(*OutStore); })
1835 Возвращает TFuture<void>()
```

<a id="sym-1238698"></a>

## FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad::__anon5b2a13930a02

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1830 · function

```
FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad::__anon5b2a13930a02()
```

Лямбда AST · строки 1830–1833

```
1829 Захват лямбды — [Data = MoveTemp(TextData), OutStore = Store]
1831 Объявляет — FMemoryReader Reader(Data);
1832 Вызывает TSerializer<FAssetRegistryVersion::LatestVersion>(Reader).LoadTextData(*OutStore)
```

<a id="sym-1238699"></a>

## FixedTagPrivate::FAsyncStoreLoader::LoadFinalData

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1838 · function

```
TRefCountPtr<const FStore> FixedTagPrivate::FAsyncStoreLoader::LoadFinalData(FArchive & Ar,FAssetRegistryVersion::Type HeaderVersion)
```

AST · строки 1838–1850

```
1840 Если (Order.IsSet())
1843   Вызывает check(HeaderVersion == FAssetRegistryVersion::LatestVersion)
1844   Вызывает TSerializer<FAssetRegistryVersion::LatestVersion>(Ar).LoadFinalData(/* Out */ *Store, Order.GetValue())
1846   Возвращает TRefCountPtr<const FStore>(Store)
1849 Возвращает TRefCountPtr<const FStore>()
```

<a id="sym-1238700"></a>

## FixedTagPrivate::InitializeFromBuilder

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1852 · function

```
TRefCountPtr<const FStore> FixedTagPrivate::InitializeFromBuilder(FStoreBuilder & InBuilder)
```

AST · строки 1852–1863

```
1854 Объявляет — TArray64<uint8> Data;
1855 Объявляет — FMemoryWriter64 MemoryWriter(Data, true);
1856 Объявляет — FStoreData StoreData = InBuilder.Finalize();
1858 Вызывает SaveStore(StoreData, MemoryWriter)
1860 Объявляет — FMemoryView DataView(Data);
1861 Объявляет — FMemoryReaderView MemoryReader(DataView, true);
1862 Возвращает LoadStore(MemoryReader)
```

<a id="sym-1238701"></a>

## FAssetTagValueRef::AsFixed

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1869 · function

```
FixedTagPrivate::FValueHandle FAssetTagValueRef::AsFixed() const
```

AST · строки 1869–1873

```
1871 Вызывает checkSlow(IsFixed())
1872 Возвращает { Fixed.GetStoreIndex(), FixedTagPrivate::FValueId::FromInt(Fixed.GetValueId()) }
```

<a id="sym-1238702"></a>

## FAssetTagValueRef::AsLoose

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1875 · function

```
const FString & FAssetTagValueRef::AsLoose() const
```

Границы Ctags · строки 1875–1880

```
1877 Вызывает checkSlow(!IsFixed())
1878 Вызывает check(IsSet())
1879 Возвращает *Loose
```

<a id="sym-1238703"></a>

## FAssetTagValueRef::AsString

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1882 · function

```
FString FAssetTagValueRef::AsString() const
```

AST · строки 1882–1885

```
1884 Возвращает IsFixed() ? AsFixed().AsDisplayString() : LocalizeIfComplexString(AsLoose())
```

<a id="sym-1238704"></a>

## FAssetTagValueRef::AsName

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1887 · function

```
FName FAssetTagValueRef::AsName() const
```

AST · строки 1887–1890

```
1889 Возвращает IsFixed() ? AsFixed().AsName() : FName(AsLoose())
```

<a id="sym-1238705"></a>

## FAssetTagValueRef::AsExportPath

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1892 · function

```
FAssetRegistryExportPath FAssetTagValueRef::AsExportPath() const
```

AST · строки 1892–1895

```
1894 Возвращает IsFixed() ? AsFixed().AsExportPath() : FAssetRegistryExportPath(AsLoose())
```

<a id="sym-1238706"></a>

## FAssetTagValueRef::TryGetAsText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1897 · function

```
bool FAssetTagValueRef::TryGetAsText(FText & Out) const
```

AST · строки 1897–1900

```
1899 Возвращает IsFixed() ? AsFixed().AsText(Out) : FromComplexString(AsLoose(), Out)
```

<a id="sym-1238707"></a>

## FAssetTagValueRef::AsText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1902 · function

```
FText FAssetTagValueRef::AsText() const
```

AST · строки 1902–1906

```
1904 Объявляет — FText Tmp;
1905 Возвращает TryGetAsText(Tmp) ? Tmp : FText::FromString(IsFixed() ? AsFixed().AsStorageString() : AsLoose())
```

<a id="sym-1238708"></a>

## FAssetTagValueRef::ToLoose

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1908 · function

```
FString FAssetTagValueRef::ToLoose() const
```

AST · строки 1908–1911

```
1910 Возвращает IsFixed() ? AsFixed().AsStorageString() : AsLoose()
```

<a id="sym-1238709"></a>

## FAssetTagValueRef::GetResourceSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1913 · function

```
int64 FAssetTagValueRef::GetResourceSize() const
```

AST · строки 1913–1916

```
1915 Возвращает IsFixed() ? AsFixed().GetResourceSize() : AsLoose().GetAllocatedSize()
```

<a id="sym-1238710"></a>

## FAssetTagValueRef::TryGetAsMarshalledText

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1918 · function

```
bool FAssetTagValueRef::TryGetAsMarshalledText(FixedTagPrivate::FMarshalledText & Out) const
```

AST · строки 1918–1934

```
1920 Если (IsFixed())
1922   Возвращает AsFixed().AsMarshalledText(Out)
1924 Иначе
1926   Объявляет — const FString& String = AsLoose();
1927   Если (FTextStringHelper::IsComplexText(*String))
1929     Записывает в Out значение FixedTagPrivate::FMarshalledText(String)
1930     Возвращает true
1932   Возвращает false
```

<a id="sym-1238711"></a>

## FAssetTagValueRef::Equals

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1936 · function

```
bool FAssetTagValueRef::Equals(FStringView Str) const
```

AST · строки 1936–1944

```
1938 Если (IsSet())
1940   Возвращает IsFixed() ? AsFixed().Equals(Str) : FStringView(AsLoose()) == Str
1943 Возвращает Str.IsEmpty()
```

<a id="sym-1238712"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1948 · function

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(const FAssetDataTagMapSharedView & O)
```

AST с фрагментами · строки 1948–1977

```
1949 Инициализирует — : Bits(O.Bits)
1951 Если (IsFixed())
1953   Объявляет — FixedTagPrivate::FStore* Store = &FixedTagPrivate::GStores[Fixed.StoreIndex];
1954   Операция — UE_AUTORTFM_OPEN { Store->AddRef(); }
1958   Вложенное определение — UE_AUTORTFM_ONABORT(Store)
1961   Операция — ;
1963 Иначе
1963   Если (IsLoose())
1965     Операция — UE_AUTORTFM_OPEN { Loose->RefCount.Increment(); //-V614 }
1969     Вложенное определение — UE_AUTORTFM_ONABORT(Loose = this->Loose)
1975     Операция — ;
```

<a id="sym-1238713"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1979 · function

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FAssetDataTagMapSharedView && O)
```

AST · строки 1979–1983

```
1980 Инициализирует — : Bits(O.Bits)
1982 Записывает в O.Bits значение 0
```

<a id="sym-1238714"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1985 · function

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FixedTagPrivate::FMapHandle InFixed)
```

AST с фрагментами · строки 1985–1997

```
1986 Инициализирует — : Fixed(InFixed)
1988 Объявляет — FixedTagPrivate::FStore* Store = &FixedTagPrivate::GStores[Fixed.StoreIndex];
1989 Операция — UE_AUTORTFM_OPEN { Store->AddRef(); }
1993 Вложенное определение — UE_AUTORTFM_ONABORT(Store)
1996 Операция — ;
```

<a id="sym-1238715"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 1999 · function

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FAssetDataTagMap && InLoose)
```

AST с фрагментами · строки 1999–2009

```
2001 Если (InLoose.Num())
2003   Записывает в Loose значение new FAssetDataTagMap(MoveTemp(InLoose))
2004   Операция — UE_AUTORTFM_OPEN { Loose->RefCount.Increment(); }
```

<a id="sym-1238716"></a>

## FAssetDataTagMapSharedView::operator =

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2011 · function

```
FAssetDataTagMapSharedView & FAssetDataTagMapSharedView::operator =(const FAssetDataTagMapSharedView & O)
```

Границы Ctags · строки 2011–2016

```
2013 Объявляет — FAssetDataTagMapSharedView Tmp(O);
2014 Вызывает Swap(Bits, Tmp.Bits)
2015 Возвращает *this
```

<a id="sym-1238717"></a>

## FAssetDataTagMapSharedView::operator =

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2018 · function

```
FAssetDataTagMapSharedView & FAssetDataTagMapSharedView::operator =(FAssetDataTagMapSharedView && O)
```

Границы Ctags · строки 2018–2023

```
2020 Объявляет — FAssetDataTagMapSharedView Tmp(MoveTemp(O));
2021 Вызывает Swap(Bits, Tmp.Bits)
2022 Возвращает *this
```

<a id="sym-1238718"></a>

## FAssetDataTagMapSharedView::~FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2025 · function

```
FAssetDataTagMapSharedView::~FAssetDataTagMapSharedView()
```

AST · строки 2025–2045

```
2027 Если (IsFixed())
2029   Объявляет — FixedTagPrivate::FStore* Store = &FixedTagPrivate::GStores[Fixed.StoreIndex];
2030   Вложенное определение — UE_AUTORTFM_ONCOMMIT(Store)
2033   Операция — ;
2035 Иначе
2035   Если (IsLoose())
2037     Вложенное определение — UE_AUTORTFM_ONCOMMIT(Loose = this->Loose)
2043     Операция — ;
```

<a id="sym-1238719"></a>

## FAssetDataTagMapSharedView::CopyMap

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2047 · function

```
FAssetDataTagMap FAssetDataTagMapSharedView::CopyMap() const
```

AST · строки 2047–2060

```
2049 Если (IsFixed())
2051   Объявляет — FAssetDataTagMap Out;
2052   Вызывает Out.Reserve(Num())
2053   Вызывает ForEach([&](TPair<FName, FAssetTagValueRef> Pair){ Out.Add(Pair.Key, Pair.Value.AsFixed().AsStorageString()); })
2054   Возвращает Out
2056 Иначе
2058   Возвращает Loose != nullptr ? *Loose : FAssetDataTagMap()
```

<a id="sym-1238720"></a>

## FAssetDataTagMapSharedView::CopyMap::__anon5b2a13930b02

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2053 · function

```
FAssetDataTagMapSharedView::CopyMap::__anon5b2a13930b02(TPair<FName, FAssetTagValueRef> Pair)
```

Лямбда AST · строки 2053–2053

```
2053 Захват лямбды — [&]
2053 Вызывает Out.Add(Pair.Key, Pair.Value.AsFixed().AsStorageString())
```

<a id="sym-1238721"></a>

## FAssetDataTagMapSharedView::Shrink

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2062 · function

```
void FAssetDataTagMapSharedView::Shrink()
```

AST · строки 2062–2068

```
2064 Если (IsLoose())
2066   Вызывает Loose->Shrink()
```

<a id="sym-1238722"></a>

## FixedTagPrivate::MapEqualsHelper

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2072 · function

```
bool FixedTagPrivate::MapEqualsHelper(FixedTagPrivate::FMapHandle Fixed,const FAssetDataTagMap * Loose)
```

AST · строки 2072–2100

```
2074 Вызывает checkSlow(Fixed.Num == Loose->Num())
2077 Если (Fixed.HasNumberlessKeys != 0)
2079   Перебор — for (FNumberlessPair Pair : Fixed.GetNumberlessView())
2081     Объявляет — const FString* LooseValue = Loose->Find(MakeNumberedName(Pair.Key));
2082     Если (!LooseValue || FAssetTagValueRef(Fixed.StoreIndex, Pair.Value) != *LooseValue)
2084       Возвращает false
2088 Иначе
2090   Перебор — for (FNumberedPair Pair : Fixed.GetNumberedView())
2092     Объявляет — const FString* LooseValue = Loose->Find(Pair.Key);
2093     Если (!LooseValue || FAssetTagValueRef(Fixed.StoreIndex, Pair.Value) != *LooseValue)
2095       Возвращает false
2099 Возвращает true
```

<a id="sym-1238723"></a>

## operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2103 · function

```
bool operator ==(const FAssetDataTagMapSharedView & A,const FAssetDataTagMap & B)
```

AST · строки 2103–2115

```
2105 Если (A.Num() != B.Num())
2107   Возвращает false
2109 Иначе
2109   Если (A.IsFixed())
2111     Возвращает FixedTagPrivate::MapEqualsHelper(A.Fixed, &B)
2114 Возвращает A.Num() == 0 || *A.Loose == B
```

<a id="sym-1238724"></a>

## operator ==

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2117 · function

```
bool operator ==(const FAssetDataTagMapSharedView & A,const FAssetDataTagMapSharedView & B)
```

AST · строки 2117–2140

```
2119 Если (A.Num() != B.Num())
2121   Возвращает false
2123 Иначе
2123   Если (A.Num() == 0)
2125     Возвращает true
2127   Иначе
2127     Если (A.IsFixed() != B.IsFixed())
2129       Возвращает A.IsFixed() ? FixedTagPrivate::MapEqualsHelper(A.Fixed, B.Loose) : FixedTagPrivate::MapEqualsHelper(B.Fixed, A.Loose)
2132     Иначе
2132       Если (A.IsFixed())
2134         Возвращает A.Fixed == B.Fixed
2136       Иначе
2138         Возвращает *A.Loose == *B.Loose
```

<a id="sym-1238725"></a>

## GetLooseMapMemoryUsage

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2142 · function

```
SIZE_T GetLooseMapMemoryUsage(const FAssetDataTagMap & Map)
```

AST · строки 2142–2151

```
2144 Объявляет — SIZE_T Out = sizeof(FAssetDataTagMap) + Map.GetAllocatedSize();
2145 Перебор — for (const TPair<FName, FString> & Pair : Map)
2147   Обновляет Out операцией += с Pair.Value.GetAllocatedSize()
2150 Возвращает Out
```

<a id="sym-1238726"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::Include

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2153 · function

```
void FAssetDataTagMapSharedView::FMemoryCounter::Include(const FAssetDataTagMapSharedView & Tags)
```

Границы Ctags · строки 2153–2163

```
2155 Если (Tags.IsFixed())
2157   Вызывает FixedStoreIndices.Add(Tags.Fixed.StoreIndex)
2159 Иначе
2159   Если (Tags.IsLoose())
2161     Обновляет LooseBytes операцией += с GetLooseMapMemoryUsage(*Tags.Loose)
```

<a id="sym-1238727"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2165 · function

```
SIZE_T FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize() const
```

Границы Ctags · строки 2165–2175

```
2167 Объявляет — SIZE_T Out = 0;
2168 Перебор — for (uint32 StoreIndex : FixedStoreIndices)
2170   Обновляет Out операцией += с sizeof(FixedTagPrivate::FStore)
2171   Вызывает VisitViews(FixedTagPrivate::GStores[StoreIndex], [&Out] (auto& View) { Out += View.Num() * View.GetTypeSize(); })
2174 Возвращает Out
```

<a id="sym-1238728"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize::__anon5b2a13930c02

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2171 · function

```
FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize::__anon5b2a13930c02(auto& View)
```

Лямбда AST · строки 2171–2171

```
2171 Захват лямбды — [&Out]
2171 Обновляет Out операцией += с View.Num() * View.GetTypeSize()
```

<a id="sym-1238729"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2177 · function

```
void FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown() const
```

Границы Ctags с фрагментами · строки 2177–2186

```
2179 Перебор — for (uint32 StoreIndex : FixedStoreIndices)
2181   Объявляет — uint32 Idx = 0;
2182   Вызывает VisitViews(FixedTagPrivate::GStores[StoreIndex], [StoreIndex, &Idx] (auto& View) { UE_LOG(LogAssetDataTags, Log, TEXT("Store[%d]:View[%d]: Num=%d Size=%" SIZE_T_FMT "k"), StoreIndex, Idx++, View.Num(), View.Num() * View.GetTypeSize() / 1024); })
```

<a id="sym-1238730"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown::__anon5b2a13930d02

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2182 · function

```
FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown::__anon5b2a13930d02(auto& View)
```

Лямбда AST с фрагментами · строки 2182–2184

```
2182 Захват лямбды — [StoreIndex, &Idx]
2183 Вызывает UE_LOG(LogAssetDataTags, Log, TEXT("Store[%d]:View[%d]: Num=%d Size=%" SIZE_T_FMT "k"), StoreIndex, Idx++, View.Num(), View.Num() * View.GetTypeSize() / 1024)
```

<a id="sym-1238731"></a>

## UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2190 · function

```
UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile(const TCHAR * Path)
```

AST · строки 2190–2197

```
2192 Объявляет — FOpenMappedResult Result = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(Path, IPlatformFile::EOpenReadFlags::AllowDelete);
2193 Если (!Result.HasError())
2195   Записывает в Handle значение Result.StealValue()
```

<a id="sym-1238732"></a>

## UE::AssetRegistry::FMemoryMappedFile::GetView

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2199 · function

```
FMemoryView UE::AssetRegistry::FMemoryMappedFile::GetView(uint64 Start,uint64 Length) const
```

AST · строки 2199–2219

```
2201 Объявляет — FMappedSubRegion New;
2202 Записывает в New.Start значение Start
2203 Записывает в New.Length значение Length
2205 Если (!Handle)
2207   Возвращает FMemoryView()
2210 Вызывает New.Region.Reset(Handle->MapRegion(Start, Length))
2211 Если (!New.Region)
2213   Возвращает FMemoryView()
2216 Объявляет — FMemoryView Result = FMemoryView(New.Region->GetMappedPtr(), New.Region->GetMappedSize());
2217 Вызывает Regions.Add(MoveTemp(New))
2218 Возвращает Result
```

<a id="sym-1238733"></a>

## FAssetRegistryExportPathTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2232 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAssetRegistryExportPathTest,"System.AssetRegistry.ExportPath",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FAssetRegistryExportPathTest::RunTest(const FString & Parameters)
```

AST · строки 2232–2243

```
2234 Вызывает TestEqual("Full numbered path", FAssetRegistryExportPath("/S/P.C_1\'P_2.O_3\'").ToString(), "/S/P.C_1\'P_2.O_3\'")
2235 Вызывает TestEqual("Full path", FAssetRegistryExportPath("/S/P.C\'P.O\'").ToString(), "/S/P.C\'P.O\'")
2236 Вызывает TestEqual("Package path", FAssetRegistryExportPath("P.O").ToString(), "P.O")
2237 Вызывает TestEqual("Object only path", FAssetRegistryExportPath("O").ToString(), "O")
2238 Вызывает TestEqual("Class parse", FAssetRegistryExportPath("/S/P.C\'P.O\'").ClassPath.ToString(), "/S/P.C")
2239 Вызывает TestEqual("Package parse", FAssetRegistryExportPath("/S/P.C\'P.O\'").Package, FName("P"))
2240 Вызывает TestEqual("Object parse", FAssetRegistryExportPath("/S/P.C\'P.O\'").Object, FName("O"))
2242 Возвращает true
```

<a id="sym-1238734"></a>

## FixedTagPrivate::FCompactExportPathTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2250 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompactExportPathTest,"System.AssetRegistry.FixedTag.NumberlessExportPath",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FixedTagPrivate::FCompactExportPathTest::RunTest(const FString & Parameters)
```

AST · строки 2250–2257

```
2252 Объявляет — const FAssetRegistryExportPath FullPath = FAssetRegistryExportPath("/S/P.C\'P.O\'");
2254 Вызывает TestTrue("Roundtrip", FullPath == MakeNumberedPath(MakeNumberlessPath(FullPath)))
2256 Возвращает true
```

<a id="sym-1238735"></a>

## FixedTagPrivate::MakeTestStore

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2262 · function

```
FixedTagPrivate::MakeTestStore(FStoreData & Data)
```

AST · строки 2262–2281

```
2264 Объявляет — FStore* Out = GStores.CreateAndRegister();
2266 Записывает в Out->NumberlessPairs значение MakeArrayView(Data.NumberlessPairs)
2267 Записывает в Out->Pairs значение MakeArrayView(Data.Pairs)
2269 Записывает в Out->AnsiStringOffsets значение MakeArrayView(Data.AnsiStringOffsets)
2270 Записывает в Out->WideStringOffsets значение MakeArrayView(Data.WideStringOffsets)
2271 Записывает в Out->NumberlessNames значение MakeArrayView(Data.NumberlessNames)
2272 Записывает в Out->Names значение MakeArrayView(Data.Names)
2273 Записывает в Out->NumberlessExportPaths значение MakeArrayView(Data.NumberlessExportPaths)
2274 Записывает в Out->ExportPaths значение MakeArrayView(Data.ExportPaths)
2275 Записывает в Out->Texts значение MakeArrayView(Data.Texts)
2277 Записывает в Out->AnsiStrings значение MakeArrayView(Data.AnsiStrings)
2278 Записывает в Out->WideStrings значение MakeArrayView(Data.WideStrings)
2280 Возвращает Out
```

<a id="sym-1238736"></a>

## FixedTagPrivate::MakeLooseMap

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2283 · function

```
FAssetDataTagMapSharedView FixedTagPrivate::MakeLooseMap(std::initializer_list<TPairInitializer<const char *,FString>> Pairs)
```

AST · строки 2283–2292

```
2285 Объявляет — FAssetDataTagMap Out;
2286 Вызывает Out.Reserve(Pairs.size())
2287 Перебор — for (TPair<const char*, FString> Pair : Pairs)
2289   Вызывает Out.Add(FName(Pair.Key), Pair.Value)
2291 Возвращает FAssetDataTagMapSharedView(MoveTemp(Out))
```

<a id="sym-1238737"></a>

## FixedTagPrivate::Scan

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2295 · function

```
FAnsiStringView FixedTagPrivate::Scan(FAnsiStringView String,FAnsiStringView Substring)
```

AST · строки 2295–2308

```
2297 Вызывает check(Substring.Len() > 0)
2299 Цикл — for (FAnsiStringView It = String; It.Len() >= Substring.Len(); It.RightChopInline(1))
2301   Если (It.StartsWith(Substring, ESearchCase::CaseSensitive))
2303     Возвращает It
2307 Возвращает FAnsiStringView()
```

<a id="sym-1238738"></a>

## FixedTagPrivate::CountOccurences

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2310 · function

```
uint32 FixedTagPrivate::CountOccurences(const TArray<ANSICHAR> & Characters,FAnsiStringView Substring)
```

AST · строки 2310–2324

```
2312 Объявляет — FAnsiStringView It = FAnsiStringView(Characters.GetData(), Characters.Num());
2313 Цикл — for (uint32 Out = 0; true; ++Out)
2315   Записывает в It значение Scan(It, Substring)
2317   Если (It.IsEmpty())
2319     Возвращает Out
2322   Записывает в It значение It.RightChop(Substring.Len())
```

<a id="sym-1238739"></a>

## FixedTagPrivate::FStoreTest::RunTest

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2326 · function

```
bool FixedTagPrivate::FStoreTest::RunTest(const FString & Parameters)
```

AST · строки 2326–2418

```
2328 Объявляет — TArray<FAssetDataTagMapSharedView> LooseMaps;
2329 Вызывает LooseMaps.Add(FAssetDataTagMapSharedView())
2330 Вызывает LooseMaps.Add(MakeLooseMap({{"Key", "StringValue"}, {"Key_0", "StringValue_0"}}))
2332 Вызывает LooseMaps.Add(MakeLooseMap({{"Name", "NameValue"}, {"Name_0", "NameValue_0"}}))
2334 Вызывает LooseMaps.Add(MakeLooseMap({{"FullPath", "/S/P.C\'P.O\'"}, {"PkgPath", "P.O"}, {"ObjPath", "O"}}))
2337 Вызывает LooseMaps.Add(MakeLooseMap({{"NumPath_0", "/S/P.C\'P.O_0\'"}, {"NumPath_1", "/S/P.C\'P_0.O\'"}, {"NumPath_2", "/S/P.C_0\'P.O\'"}, {"NumPath_3", "/S/P.C\'P_0.O_0\'"}, {"NumPath_4", "/S/P.C_0\'P_0.O\'"}, {"NumPath_5", "/S/P.C_0\'P.O_0\'"}, {"NumPath_6", "/S/P.C_0\'P_0.O_0\'"}}))
2344 Вызывает LooseMaps.Add(MakeLooseMap({{"SameSame", "SameSame"}, {"AlsoSame", "SameSame"}}))
2346 Вызывает LooseMaps.Add(MakeLooseMap({{"FilterKey1", "FilterValue1"}, {"FilterKey2", "FilterValue2"}}))
2348 Вызывает LooseMaps.Add(MakeLooseMap({{"Localized", "NSLOCTEXT(\"\", \"5F8411BA4D1A349F6E2C56BB04A1A810\", \"Content Browser Walkthrough\")"}}))
2349 Вызывает LooseMaps.Add(MakeLooseMap({{"Wide", TEXT("Wide\x00DF")}}))
2350 Вызывает LooseMaps.Add(MakeLooseMap({{"LowerCase", "stringvalue"}}))
2352 Объявляет — FOptions Options;
2353 Записывает в Options.StoreAsName значение { "Name", "Name_0"}
2354 Записывает в Options.StoreAsPath значение { "FullPath", "PkgPath", "ObjPath", "NumPath_0", "NumPath_1", "NumPath_2", "NumPath_3", "NumPath_4", "NumPath_5", "NumPath_6"}
2359 Объявляет — auto FixLooseMaps = [this, &LooseMaps](const FOptions& Options) { FStoreBuilder Builder(Options); TArray<FPartialMapHandle> PartialFixedMaps; for (FAssetDataTagMapSharedView LooseMap : LooseMaps) { PartialFixedMaps.Add(Builder.AddTagMap(LooseMap)); } // FixedData must outlive FixedStore FStoreData FixedData = Builder.Finalize(); TRefCountPtr<const FStore> FixedStore = MakeTestStore(FixedData); TArray<FAssetDataTagMapSharedView> FixedMaps; for (FPartialMapHandle PartialMap : PartialFixedMaps) { FMapHandle FixedMapHandle = PartialMap.MakeFullHandle(FixedStore->Index); FixedMaps.Add(FAssetDataTagMapSharedView(FixedMapHandle)); } TestTrue("StoreBuilder round-trip", FixedMaps == LooseMaps); return FixedData; };
2387 Объявляет — FStoreData Data = FixLooseMaps(Options);
2389 Вызывает TestEqual("String values contains", CountOccurences(Data.AnsiStrings, "StringValue_0"), 1)
2390 Вызывает TestEqual("String values contains", CountOccurences(Data.AnsiStrings, "StringValue"), 2)
2391 Вызывает TestEqual("String values lower case", CountOccurences(Data.AnsiStrings, "stringvalue"), 1)
2392 Вызывает TestEqual("String values excludes", CountOccurences(Data.AnsiStrings, "NameValue"), 0)
2393 Вызывает TestEqual("String value deduplication", CountOccurences(Data.AnsiStrings, "SameSame"), 1)
2394 Вызывает TestEqual("Wide characters", FStringView(Data.WideStrings.GetData(), Data.WideStrings.Num() - 1), FStringView(TEXT("Wide\x00DF")))
2395 Вызывает TestEqual("Numberless name values", Data.NumberlessNames, {FDisplayNameEntryId("NameValue")})
2396 Вызывает TestEqual("Numbered name values", Data.Names, {FName("NameValue_0")})
2397 Вызывает TestEqual("Numberless path values", Data.NumberlessExportPaths.Num(), 3)
2398 Вызывает TestEqual("Numbered path values", Data.ExportPaths.Num(), 7)
2399 Вызывает TestEqual("Localized values", Data.Texts.Num(), 1)
2400 Вызывает TestEqual("Numberless keys", Data.NumberlessPairs.Num(), 10)
2401 Вызывает TestEqual("Numbered keys", Data.Pairs.Num(), 11)
2406 Объявляет — FStoreData Data = FixLooseMaps(FOptions{});
2408 Вызывает TestEqual("Numberless name values", Data.NumberlessNames.Num(), 0)
2409 Вызывает TestEqual("Numbered name values", Data.Names.Num(), 0)
2410 Вызывает TestEqual("Numberless path values", Data.NumberlessExportPaths.Num(), 0)
2411 Вызывает TestEqual("Numbered path values", Data.ExportPaths.Num(), 0)
2412 Вызывает TestEqual("Localized values", Data.Texts.Num(), 1)
2413 Вызывает TestEqual("Numberless keys", Data.NumberlessPairs.Num(), 10)
2414 Вызывает TestEqual("Numbered keys", Data.Pairs.Num(), 11)
2417 Возвращает true
```

<a id="sym-1238740"></a>

## FixedTagPrivate::FStoreTest::RunTest::__anon5b2a13930e02

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataTagMap.cpp, строка 2361 · function

```
FixedTagPrivate::FStoreTest::RunTest::__anon5b2a13930e02(const FOptions& Options)
```

Лямбда AST · строки 2361–2383

```
2360 Захват лямбды — [this, &LooseMaps]
2362 Объявляет — FStoreBuilder Builder(Options);
2363 Объявляет — TArray<FPartialMapHandle> PartialFixedMaps;
2364 Перебор — for (FAssetDataTagMapSharedView LooseMap : LooseMaps)
2366   Вызывает PartialFixedMaps.Add(Builder.AddTagMap(LooseMap))
2370 Объявляет — FStoreData FixedData = Builder.Finalize();
2371 Объявляет — TRefCountPtr<const FStore> FixedStore = MakeTestStore(FixedData);
2373 Объявляет — TArray<FAssetDataTagMapSharedView> FixedMaps;
2374 Перебор — for (FPartialMapHandle PartialMap : PartialFixedMaps)
2376   Объявляет — FMapHandle FixedMapHandle = PartialMap.MakeFullHandle(FixedStore->Index);
2377   Вызывает FixedMaps.Add(FAssetDataTagMapSharedView(FixedMapHandle))
2380 Вызывает TestTrue("StoreBuilder round-trip", FixedMaps == LooseMaps)
2382 Возвращает FixedData
```

<a id="sym-1238741"></a>

## FAssetDataToken::Create

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataToken.cpp, строка 10 · function

```
TSharedRef<FAssetDataToken> FAssetDataToken::Create(const FAssetData & InAssetData,const FText & InLabelOverride)
```

AST · строки 10–13

```
12 Возвращает MakeShared<FAssetDataToken>(FPrivateToken{}, InAssetData, InLabelOverride)
```

<a id="sym-1238742"></a>

## FAssetDataToken::FAssetDataToken

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataToken.cpp, строка 15 · function

```
FAssetDataToken::FAssetDataToken(FPrivateToken,const FAssetData & InAssetData,const FText & InLabelOverride)
```

AST с фрагментами · строки 15–43

```
16 Инициализирует — : AssetData(InAssetData)
18 Если ( !InLabelOverride.IsEmpty() )
20   Записывает в CachedText значение InLabelOverride
22 Иначе
24   Если ( DefaultGetAssetDisplayName.IsBound() )
26     Записывает в CachedText значение DefaultGetAssetDisplayName.Execute(InAssetData, false)
28   Ветка препроцессора — #if WITH_EDITORONLY_DATA
29     Объявляет — else if (InAssetData.GetOptionalOuterPathName() != FName{})
32     Записывает в CachedText значение FText::Format(LOCTEXT("AssetDataToken_ExternalPackageObject", "{0} ({1})"), FText::FromString(InAssetData.GetExportTextName()), FText::FromStringView(WriteToString<256>(InAssetData.PackageName).ToView()) )
38   Операция — else { CachedText = FText::FromString(InAssetData.GetExportTextName())
```

<a id="sym-1238743"></a>

## FAssetDataToken::GetOnMessageTokenActivated

Source/Runtime/CoreUObject/Private/AssetRegistry/AssetDataToken.cpp, строка 45 · function

```
const FOnMessageTokenActivated & FAssetDataToken::GetOnMessageTokenActivated() const
```

Границы Ctags · строки 45–55

```
47 Если (MessageTokenActivated.IsBound())
49   Возвращает MessageTokenActivated
51 Иначе
53   Возвращает DefaultMessageTokenActivated
```

<a id="sym-1238744"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintSupport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1238745"></a>

## FBlueprintSupport::DuplicateAllFields

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 72 · function

```
void FBlueprintSupport::DuplicateAllFields(UStruct * StructToDuplicate,FDuplicateDataWriter & Writer)
```

AST · строки 72–96

```
76 Если (StructToDuplicate)
79   Цикл — for (TFieldIterator<UField> FieldIt(StructToDuplicate, EFieldIteratorFlags::ExcludeSuper); FieldIt; ++FieldIt)
81     Объявляет — UField* Field = *FieldIt;
84     Если (UFunction* Function = dynamic_cast<UFunction*>(Field))
86       Цикл — for (TFieldIterator<UField> FunctionFieldIt(Function, EFieldIteratorFlags::ExcludeSuper); FunctionFieldIt; ++FunctionFieldIt)
88         Объявляет — UField* InnerField = *FunctionFieldIt;
89         Вызывает Writer.GetDuplicatedObject(InnerField)
93     Вызывает Writer.GetDuplicatedObject(Field)
```

<a id="sym-1238746"></a>

## FBlueprintSupport::UseDeferredDependencyLoading

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 98 · function

```
bool FBlueprintSupport::UseDeferredDependencyLoading()
```

AST · строки 98–113

```
100 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
101   Объявляет — static const FBoolConfigValueHelper DeferDependencyLoads(TEXT("Kismet"), TEXT("bDeferDependencyLoads"), GEngineIni);
102   Объявляет — bool bUseDeferredDependencyLoading = DeferDependencyLoads;
104   Если (FPlatformProperties::RequiresCookedData())
106     Объявляет — static const FBoolConfigValueHelper DisableCookedBuildDefering(TEXT("Kismet"), TEXT("bForceDisableCookedDependencyDeferring"), GEngineIni);
107     Обновляет bUseDeferredDependencyLoading операцией &= с !((bool)DisableCookedBuildDefering)
109   Возвращает bUseDeferredDependencyLoading
110   Ветка препроцессора — #else
111     Возвращает false
```

<a id="sym-1238747"></a>

## FBlueprintSupport::IsDeferredExportCreationDisabled

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 115 · function

```
bool FBlueprintSupport::IsDeferredExportCreationDisabled()
```

AST · строки 115–123

```
117 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
118   Объявляет — static const FBoolConfigValueHelper NoDeferredExports(TEXT("Kismet"), TEXT("bForceDisableDeferredExportCreation"), GEngineIni);
119   Возвращает !UseDeferredDependencyLoading() || NoDeferredExports
120   Ветка препроцессора — #else
121     Возвращает false
```

<a id="sym-1238748"></a>

## FBlueprintSupport::IsDeferredCDOInitializationDisabled

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 125 · function

```
bool FBlueprintSupport::IsDeferredCDOInitializationDisabled()
```

AST · строки 125–133

```
127 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
128   Объявляет — static const FBoolConfigValueHelper NoDeferredCDOInit(TEXT("Kismet"), TEXT("bForceDisableDeferredCDOInitialization"), GEngineIni);
129   Возвращает !UseDeferredDependencyLoading() || NoDeferredCDOInit
130   Ветка препроцессора — #else
131     Возвращает false
```

<a id="sym-1238749"></a>

## FBlueprintSupport::FlushReinstancingQueue

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 139 · function

```
void FBlueprintSupport::FlushReinstancingQueue()
```

AST · строки 139–145

```
141 Если (FlushReinstancingQueueFPtr)
143   Вызывает (*FlushReinstancingQueueFPtr)()
```

<a id="sym-1238750"></a>

## FBlueprintSupport::FlushCompilationQueue

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 147 · function

```
void FBlueprintSupport::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext)
```

AST · строки 147–153

```
149 Если (FlushCompilationQueueFPtr)
151   Вызывает (*FlushCompilationQueueFPtr)(InLoadContext)
```

<a id="sym-1238751"></a>

## FBlueprintSupport::ReparentHierarchies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 155 · function

```
void FBlueprintSupport::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

AST · строки 155–161

```
157 Если (ClassReparentingFPtr)
159   Вызывает (*ClassReparentingFPtr)(OldClassToNewClass)
```

<a id="sym-1238752"></a>

## FBlueprintSupport::SetFlushReinstancingQueueFPtr

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 163 · function

```
void FBlueprintSupport::SetFlushReinstancingQueueFPtr(FFlushReinstancingQueueFPtr Ptr)
```

Выполняет присваивание FlushReinstancingQueueFPtr из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в FlushReinstancingQueueFPtr значение Ptr
```

<a id="sym-1238753"></a>

## FBlueprintSupport::SetFlushCompilationQueueFPtr

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 168 · function

```
void FBlueprintSupport::SetFlushCompilationQueueFPtr(FFlushCompilationQueueFPtr Ptr)
```

Выполняет присваивание FlushCompilationQueueFPtr из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в FlushCompilationQueueFPtr значение Ptr
```

<a id="sym-1238754"></a>

## FBlueprintSupport::SetClassReparentingFPtr

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 173 · function

```
void FBlueprintSupport::SetClassReparentingFPtr(FClassReparentingFPtr Ptr)
```

Выполняет присваивание ClassReparentingFPtr из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в ClassReparentingFPtr значение Ptr
```

<a id="sym-1238755"></a>

## FBlueprintSupport::IsDeferredDependencyPlaceholder

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 178 · function

```
bool FBlueprintSupport::IsDeferredDependencyPlaceholder(const UObject * LoadedObj)
```

AST · строки 178–183

```
180 Возвращает LoadedObj && ( LoadedObj->IsA<ULinkerPlaceholderClass>() || LoadedObj->IsA<ULinkerPlaceholderFunction>() || LoadedObj->IsA<ULinkerPlaceholderExportObject>() )
```

<a id="sym-1238756"></a>

## FBlueprintSupport::RegisterDeferredDependenciesInStruct

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 186 · function

```
void FBlueprintSupport::RegisterDeferredDependenciesInStruct(const UStruct * Struct,void * StructData)
```

AST · строки 186–233

```
188 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
189   Цикл — for (TPropertyValueIterator<const FObjectProperty> It(Struct, StructData); It; ++It)
191     Объявляет — const FObjectProperty* Property = It.Key();
192     Объявляет — void* PropertyValue = (void*)It.Value();
193     Объявляет — TObjectPtr<UObject> ObjectValue = Property->GetObjectPtrPropertyValue(PropertyValue);
195     Объявляет — ULinkerPlaceholderExportObject* PlaceholderVal = Cast<ULinkerPlaceholderExportObject>(ObjectValue);
196     Объявляет — ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(ObjectValue);
198     Если (PlaceholderVal == nullptr && PlaceholderClass == nullptr)
200       Переходит к следующей итерации — continue;
204     Объявляет — TArray<const FProperty*> PropertyChain;
205     Вызывает It.GetPropertyChain(PropertyChain)
206     Объявляет — TIndirectArray<FScopedPlaceholderPropertyTracker> PlaceholderStack;
209     Цикл — for (int32 PropertyIndex = PropertyChain.Num() - 1; PropertyIndex >= 0; PropertyIndex--)
211       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyChain[PropertyIndex]))
213         Вызывает PlaceholderStack.Add(new FScopedPlaceholderPropertyTracker(StructProperty))
217     Если (PlaceholderVal)
219       Вызывает PlaceholderVal->AddReferencingPropertyValue(Property, PropertyValue)
221     Иначе
223       Вызывает PlaceholderClass->AddReferencingPropertyValue(Property, PropertyValue)
227     Цикл — for (int32 StackIndex = PlaceholderStack.Num() - 1; StackIndex >= 0; StackIndex--)
229       Вызывает PlaceholderStack.RemoveAt(StackIndex)
```

<a id="sym-1238757"></a>

## FBlueprintSupport::RepairDeferredDependenciesInObject

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 236 · function

```
void FBlueprintSupport::RepairDeferredDependenciesInObject(UObject * Object)
```

AST · строки 236–296

```
242 Цикл — for (TPropertyValueIterator<const FObjectProperty> It(Object->GetClass(), Object); It; ++It)
244   Объявляет — const FObjectProperty* Property = It.Key();
245   Объявляет — const TObjectPtr<UObject>& PropertyValue = Property->GetPropertyValue(It.Value());
246   Если (!PropertyValue.IsResolved())
248     Переходит к следующей итерации — continue;
251   Объявляет — UObject* PropertyValueAsObj = PropertyValue.Get();
253   Объявляет — FLinkerPlaceholderBase* Placeholder = nullptr;
255   Если (ULinkerPlaceholderExportObject* ValueAsPlaceholderObj = Cast<ULinkerPlaceholderExportObject>(PropertyValueAsObj))
257     Записывает в Placeholder значение (FLinkerPlaceholderBase*)ValueAsPlaceholderObj
259   Иначе
259     Если (ULinkerPlaceholderClass* ValueAsPlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyValueAsObj))
261       Записывает в Placeholder значение (FLinkerPlaceholderBase*)ValueAsPlaceholderClass
264   Если (Placeholder)
266     Вызывает UE_LOGF(LogBlueprintSupport, Warning, "Object %ls still has a %ls '%ls' in property %ls. This indicates a failure to resolve every deferred/circular dependency in blueprints.", *Object->GetName(), *PropertyValueAsObj->GetClass()->GetName(), *PropertyValueAsObj->GetName(), *Property->GetName())
268     Объявляет — bool bDidRepairStalePlaceholder = false;
270     Если (!Placeholder->PackageIndex.IsNull())
272       Если (const UPackage* PlaceholderPackage = PropertyValueAsObj->GetPackage())
274         Если (FLinkerLoad* PlaceholderLinker = PlaceholderPackage->GetLinker())
276           Объявляет — int32 const ImportIndex = Placeholder->PackageIndex.ToImport();
277           Объявляет — FObjectImport& Import = PlaceholderLinker->ImportMap[ImportIndex];
278           Если ((Import.XObject != nullptr) && (Import.XObject != PropertyValueAsObj))
280             Вызывает Property->SetObjectPropertyValue(PropertyValue, Import.XObject)
281             Записывает в bDidRepairStalePlaceholder значение true
283             Вызывает UE_LOGF(LogBlueprintSupport, Display, "Repaired deferred dependency on object %ls: replaced '%ls' with '%ls'", *Object->GetName(), *PropertyValueAsObj->GetName(), *Import.XObject->GetName())
289     Если (!bDidRepairStalePlaceholder)
291       Вызывает UE_LOGF(LogBlueprintSupport, Error, "Failed to repair deferred dependency on object %ls (%ls). This may lead to blueprint execution problems.", *Object->GetName(), *PropertyValueAsObj->GetName())
```

<a id="sym-1238758"></a>

## FBlueprintSupport::IsInBlueprintPackage

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 299 · function

```
bool FBlueprintSupport::IsInBlueprintPackage(UObject * LoadedObj)
```

AST · строки 299–319

```
301 Объявляет — bool bHasBlueprintClass = false;
303 Объявляет — UPackage* Pkg = LoadedObj->GetOutermost();
304 Если (Pkg && !Pkg->HasAnyPackageFlags(PKG_CompiledIn))
306   Вызывает ForEachObjectWithOuterBreakable(Pkg, [&bHasBlueprintClass](UObject* PkgObj) { if (UClass* PkgClass = Cast<UClass>(PkgObj)) { bHasBlueprintClass = PkgClass && PkgClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint); return false; // break } return true; }, EGetObjectsFlags::None)
318 Возвращает bHasBlueprintClass
```

<a id="sym-1238759"></a>

## FBlueprintSupport::IsInBlueprintPackage::__anon7302bcad0102

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 307 · function

```
FBlueprintSupport::IsInBlueprintPackage::__anon7302bcad0102(UObject* PkgObj)
```

Лямбда AST · строки 307–315

```
306 Захват лямбды — [&bHasBlueprintClass]
308 Если (UClass* PkgClass = Cast<UClass>(PkgObj))
310   Записывает в bHasBlueprintClass значение PkgClass && PkgClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint)
311   Возвращает false
314 Возвращает true
```

<a id="sym-1238760"></a>

## FBlueprintSupport::RegisterBlueprintWarning

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 325 · function

```
void FBlueprintSupport::RegisterBlueprintWarning(const FBlueprintWarningDeclaration & Warning)
```

Передаёт управление BlueprintWarnings.Add с аргументами Warning. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает BlueprintWarnings.Add(Warning)
```

<a id="sym-1238761"></a>

## FBlueprintSupport::GetBlueprintWarnings

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 330 · function

```
const TArray<FBlueprintWarningDeclaration> & FBlueprintSupport::GetBlueprintWarnings()
```

Границы Ctags · строки 330–333

```
332 Возвращает BlueprintWarnings
```

<a id="sym-1238762"></a>

## FBlueprintSupport::UpdateWarningBehavior

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 335 · function

```
void FBlueprintSupport::UpdateWarningBehavior(const TArray<FName> & WarningIdentifiersToTreatAsError,const TArray<FName> & WarningIdentifiersToSuppress)
```

AST · строки 335–339

```
337 Записывает в BlueprintWarningsToTreatAsError значение TSet<FName>(WarningIdentifiersToTreatAsError)
338 Записывает в BlueprintWarningsToSuppress значение TSet<FName>(WarningIdentifiersToSuppress)
```

<a id="sym-1238763"></a>

## FBlueprintSupport::ShouldTreatWarningAsError

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 341 · function

```
bool FBlueprintSupport::ShouldTreatWarningAsError(FName WarningIdentifier)
```

AST · строки 341–344

```
343 Возвращает BlueprintWarningsToTreatAsError.Find(WarningIdentifier) != nullptr
```

<a id="sym-1238764"></a>

## FBlueprintSupport::ShouldSuppressWarning

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 346 · function

```
bool FBlueprintSupport::ShouldSuppressWarning(FName WarningIdentifier)
```

AST · строки 346–349

```
348 Возвращает BlueprintWarningsToSuppress.Find(WarningIdentifier) != nullptr
```

<a id="sym-1238765"></a>

## FBlueprintSupport::IsClassPlaceholder

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 351 · function

```
bool FBlueprintSupport::IsClassPlaceholder(const UClass * Class)
```

AST · строки 351–364

```
353 Цикл с условием — while (Class)
355   Если (Cast<const ULinkerPlaceholderClass>(Class))
357     Возвращает true
360   Записывает в Class значение Class->GetSuperClass()
363 Возвращает false
```

<a id="sym-1238766"></a>

## FBlueprintSupport::ValidateNoRefsToOutOfDateClasses

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 367 · function

```
void FBlueprintSupport::ValidateNoRefsToOutOfDateClasses()
```

AST · строки 367–389

```
370 Объявляет — TArray<UObject*> OutOfDateClasses;
371 Вызывает GetObjectsOfClass(UClass::StaticClass(), OutOfDateClasses)
372 Вызывает OutOfDateClasses.RemoveAllSwap( [](UObject* Obj) { UClass* AsClass = CastChecked<UClass>(Obj); return (!AsClass->HasAnyClassFlags(CLASS_NewerVersionExists)) || !AsClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint); } )
380 Перебор — for(UObject* Obj : OutOfDateClasses)
382   Объявляет — FReferenceChainSearch RefChainSearch(Obj, EReferenceChainSearchMode::Shortest);
383   Если ( RefChainSearch.GetReferenceChains().Num() != 0 )
385     Вызывает RefChainSearch.PrintResults()
386     Вызывает ensureAlwaysMsgf(false, TEXT("Found and output bad class references"))
```

<a id="sym-1238767"></a>

## FBlueprintSupport::ValidateNoRefsToOutOfDateClasses::__anon7302bcad0202

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 374 · function

```
FBlueprintSupport::ValidateNoRefsToOutOfDateClasses::__anon7302bcad0202(UObject* Obj)
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — []
375 Объявляет — UClass* AsClass = CastChecked<UClass>(Obj);
376 Возвращает (!AsClass->HasAnyClassFlags(CLASS_NewerVersionExists)) || !AsClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint)
```

<a id="sym-1238768"></a>

## FBlueprintSupport::ValidateNoExternalRefsToSkeletons

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 391 · function

```
void FBlueprintSupport::ValidateNoExternalRefsToSkeletons()
```

AST · строки 391–464

```
395 Объявляет — auto IsSkeleton = [](UClass* InClass) { return InClass->ClassGeneratedBy && InClass->GetName().StartsWith(TEXT("SKEL_")); };
400 Объявляет — auto IsOuteredToSkeleton = [IsSkeleton](UObject* Object) { UObject* Iter = Object->GetOuter(); while(Iter) { if(UClass* AsClass = Cast<UClass>(Iter)) { if(IsSkeleton(AsClass)) { return true; } } Iter = Iter->GetOuter(); } return false; };
417 Объявляет — TArray<UObject*> SkeletonClasses;
418 Вызывает GetObjectsOfClass(UClass::StaticClass(), SkeletonClasses)
419 Вызывает SkeletonClasses.RemoveAllSwap( [IsSkeleton](UObject* Obj) { UClass* AsClass = CastChecked<UClass>(Obj); return !IsSkeleton(AsClass); } )
427 Перебор — for(UObject* SkeletonClass : SkeletonClasses)
429   Объявляет — FReferenceChainSearch RefChainSearch(SkeletonClass, EReferenceChainSearchMode::Shortest | EReferenceChainSearchMode::ExternalOnly);
430   Объявляет — bool bBadRefs = false;
431   Перебор — for(const FReferenceChainSearch::FReferenceChain* Chain : RefChainSearch.GetReferenceChains())
433     Объявляет — UObject* ChainRootObject = Chain->GetRootNode()->ObjectInfo->TryResolveObject();
434     Вызывает checkf(ChainRootObject, TEXT("Unable to resolve reference chain root object %s"), *Chain->GetRootNode()->ObjectInfo->GetPathName())
435     Если (ChainRootObject->GetOutermost() != SkeletonClass->GetOutermost())
437       Записывает в bBadRefs значение true
438       Цикл — for (int32 NodeIndex = 1; bBadRefs && NodeIndex < Chain->Num(); ++NodeIndex)
441         Объявляет — UObject* ObjectReferencingSkeletonClass = Chain->GetNode(NodeIndex)->ObjectInfo->TryResolveObject();
442         Вызывает checkf(ChainRootObject, TEXT("Unable to resolve reference object referencing skeleton class %s"), *Chain->GetNode(NodeIndex)->ObjectInfo->GetPathName())
443         Если (UClass* AsClass = Cast<UClass>(ObjectReferencingSkeletonClass))
445           Если (IsSkeleton(AsClass))
447             Записывает в bBadRefs значение false
450         Иначе
450           Если (IsOuteredToSkeleton(ObjectReferencingSkeletonClass))
452             Записывает в bBadRefs значение false
458   Если (bBadRefs)
460     Вызывает RefChainSearch.PrintResults()
461     Вызывает ensureAlwaysMsgf(false, TEXT("Found and output bad references to skeleton classes"))
```

<a id="sym-1238769"></a>

## FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0302

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 396 · function

```
FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0302(UClass* InClass)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — []
397 Возвращает InClass->ClassGeneratedBy && InClass->GetName().StartsWith(TEXT("SKEL_"))
```

<a id="sym-1238770"></a>

## FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0402

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 401 · function

```
FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0402(UObject* Object)
```

Лямбда AST · строки 401–415

```
400 Захват лямбды — [IsSkeleton]
402 Объявляет — UObject* Iter = Object->GetOuter();
403 Цикл с условием — while(Iter)
405   Если (UClass* AsClass = Cast<UClass>(Iter))
407     Если (IsSkeleton(AsClass))
409       Возвращает true
412   Записывает в Iter значение Iter->GetOuter()
414 Возвращает false
```

<a id="sym-1238771"></a>

## FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0502

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 421 · function

```
FBlueprintSupport::ValidateNoExternalRefsToSkeletons::__anon7302bcad0502(UObject* Obj)
```

Лямбда AST · строки 421–424

```
420 Захват лямбды — [IsSkeleton]
422 Объявляет — UClass* AsClass = CastChecked<UClass>(Obj);
423 Возвращает !IsSkeleton(AsClass)
```

<a id="sym-1238772"></a>

## FScopedClassDependencyGather::FScopedClassDependencyGather

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 476 · function

```
FScopedClassDependencyGather::FScopedClassDependencyGather(UClass * ClassToGather,FUObjectSerializeContext * InLoadContext)
```

AST · строки 476–498

```
477 Инициализирует — : bAuthoritativeClass(false) , LoadContext(InLoadContext)
481 Если ( !GIsDuplicatingClassForReinstancing )
483   Если ( BatchAuthorityClass == nullptr )
486     Записывает в BatchAuthorityClass значение ClassToGather
487     Вызывает BatchClassDependencies.Empty()
488     Записывает в bAuthoritativeClass значение true
490     Записывает в AuthoritativeScope значение this
492   Иначе
495     Вызывает BatchClassDependencies.AddUnique(ClassToGather)
```

<a id="sym-1238773"></a>

## FScopedClassDependencyGather::~FScopedClassDependencyGather

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 500 · function

```
FScopedClassDependencyGather::~FScopedClassDependencyGather()
```

AST · строки 500–517

```
504 Если ( bAuthoritativeClass )
506   Вызывает BatchAuthorityClass->ConditionalRecompileClass(LoadContext)
508   Записывает в BatchAuthorityClass значение nullptr
511 Если (AuthoritativeScope == this)
513   Записывает в AuthoritativeScope значение nullptr
515   Вызывает OnScopeExitDelegate.Broadcast()
```

<a id="sym-1238774"></a>

## FScopedClassDependencyGather::GetAuthoritativeScope

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 519 · function

```
FScopedClassDependencyGather * FScopedClassDependencyGather::GetAuthoritativeScope()
```

AST · строки 519–522

```
521 Возвращает AuthoritativeScope
```

<a id="sym-1238775"></a>

## FScopedClassDependencyGather::GetCachedDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 524 · function

```
TArray<UClass * > const & FScopedClassDependencyGather::GetCachedDependencies()
```

Границы Ctags · строки 524–527

```
526 Возвращает BatchClassDependencies
```

<a id="sym-1238776"></a>

## FPreloadMembersHelper::PreloadMembers

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 546 · function

```
void FPreloadMembersHelper::PreloadMembers(UObject * InObject)
```

AST · строки 546–568

```
549 Объявляет — TArray<UObject*> BPMemberReferences;
550 Объявляет — FReferenceFinder ComponentCollector(BPMemberReferences, InObject, false, true, true, true);
551 Вызывает ComponentCollector.FindReferences(InObject)
554 Цикл — for (TArray<UObject*>::TIterator it(BPMemberReferences); it; ++it)
556   Объявляет — UObject* CurrentObject = *it;
557   Если (!CurrentObject->HasAnyFlags(RF_LoadCompleted))
559     Если (FLinkerLoad* Linker = CurrentObject->GetLinker())
561       Объявляет — UE::TUniqueLock LinkerLock(Linker->Mutex);
562       Вызывает CurrentObject->SetFlags(RF_NeedLoad)
563       Вызывает Linker->Preload(CurrentObject)
564       Вызывает PreloadMembers(CurrentObject)
```

<a id="sym-1238777"></a>

## FPreloadMembersHelper::PreloadExternalNativeDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 570 · function

```
void FPreloadMembersHelper::PreloadExternalNativeDependencies(UObject * InObject)
```

AST · строки 570–595

```
572 Объявляет — TArray<UObject*> MemberReferences;
573 Объявляет — FReferenceFinder ComponentCollector(MemberReferences, nullptr, false, true, true, true);
574 Вызывает ComponentCollector.FindReferences(InObject)
576 Перебор — for (UObject* CurrentObject : MemberReferences)
578   Вызывает check(CurrentObject)
580   Объявляет — const bool bIsValidNativeDependency = CurrentObject->HasAnyFlags(RF_NeedLoad) && !CurrentObject->IsA<UClass>() && !CurrentObject->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) ;
586   Если (bIsValidNativeDependency)
588     Если (FLinkerLoad* Linker = CurrentObject->GetLinker())
590       Вызывает Linker->Preload(CurrentObject)
591       Вызывает PreloadExternalNativeDependencies(CurrentObject)
```

<a id="sym-1238778"></a>

## FPreloadMembersHelper::PreloadObject

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 597 · function

```
void FPreloadMembersHelper::PreloadObject(UObject * InObject)
```

AST · строки 597–608

```
599 Если (InObject && !InObject->HasAnyFlags(RF_LoadCompleted))
601   Если (FLinkerLoad* Linker = InObject->GetLinker())
603     Объявляет — UE::TUniqueLock LinkerLock(Linker->Mutex);
604     Вызывает InObject->SetFlags(RF_NeedLoad)
605     Вызывает Linker->Preload(InObject)
```

<a id="sym-1238779"></a>

## FResolvingExportTracker::FlagLinkerExportAsResolving

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 621 · function

```
void FResolvingExportTracker::FlagLinkerExportAsResolving(FLinkerLoad * Linker,int32 ExportIndex)
```

AST · строки 621–624

```
623 Вызывает ResolvingExports.FindOrAdd(Linker).Add(ExportIndex)
```

<a id="sym-1238780"></a>

## FResolvingExportTracker::IsLinkerExportBeingResolved

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 627 · function

```
bool FResolvingExportTracker::IsLinkerExportBeingResolved(FLinkerLoad * Linker,int32 ExportIndex) const
```

AST · строки 627–634

```
629 Если (const TSet<int32>* ExportIndices = ResolvingExports.Find(Linker))
631   Возвращает ExportIndices->Contains(ExportIndex)
633 Возвращает false
```

<a id="sym-1238781"></a>

## FResolvingExportTracker::FlagExportClassAsFullyResolved

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 637 · function

```
void FResolvingExportTracker::FlagExportClassAsFullyResolved(FLinkerLoad * Linker,int32 ExportIndex)
```

AST · строки 637–647

```
639 Если (TSet<int32>* ExportIndices = ResolvingExports.Find(Linker))
641   Вызывает ExportIndices->Remove(ExportIndex)
642   Если (ExportIndices->Num() == 0)
644     Вызывает ResolvingExports.Remove(Linker)
```

<a id="sym-1238782"></a>

## FResolvingExportTracker::FlagFullExportResolvePassComplete

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 650 · function

```
void FResolvingExportTracker::FlagFullExportResolvePassComplete(FLinkerLoad * Linker)
```

Передаёт управление FullyResolvedLinkers.Add с аргументами Linker. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает FullyResolvedLinkers.Add(Linker)
```

<a id="sym-1238783"></a>

## FResolvingExportTracker::HasPerformedFullExportResolvePass

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 655 · function

```
bool FResolvingExportTracker::HasPerformedFullExportResolvePass(FLinkerLoad * Linker)
```

Возвращает результат FullyResolvedLinkers.Contains с аргументами Linker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает FullyResolvedLinkers.Contains(Linker)
```

<a id="sym-1238784"></a>

## FResolvingExportTracker::Reset

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 661 · function

```
void FResolvingExportTracker::Reset(FLinkerLoad * Linker)
```

AST · строки 661–672

```
663 Вызывает ResolvingExports.Remove(Linker)
664 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
665   Вызывает FullyResolvedLinkers.Remove(Linker)
671 Вызывает ClassToPlaceholderMap.Reset()
```

<a id="sym-1238785"></a>

## FResolvingExportTracker::AddLinkerPlaceholderObject

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 674 · function

```
void FResolvingExportTracker::AddLinkerPlaceholderObject(UClass * ClassWaitingFor,ULinkerPlaceholderExportObject * Placeholder)
```

AST · строки 674–677

```
676 Вызывает ClassToPlaceholderMap.FindOrAdd(ClassWaitingFor).Add(Placeholder)
```

<a id="sym-1238786"></a>

## FResolvingExportTracker::ResolvePlaceholders

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 679 · function

```
void FResolvingExportTracker::ResolvePlaceholders(UClass * ForClass)
```

AST · строки 679–703

```
681 Объявляет — TArray<ULinkerPlaceholderExportObject*>* PlaceholdersPtr = ClassToPlaceholderMap.Find(ForClass);
682 Если (PlaceholdersPtr)
688   Объявляет — TArray<ULinkerPlaceholderExportObject*> Placeholders(*PlaceholdersPtr);
689   Перебор — for (ULinkerPlaceholderExportObject* Placeholder : Placeholders)
691     Если (!Placeholder->IsMarkedResolved())
693       Объявляет — FLinkerLoad* Linker = Placeholder->GetLinker();
694       Если (ensure(Linker))
696         Вызывает Linker->ResolvePlaceholder( Placeholder )
701   Вызывает ClassToPlaceholderMap.Remove(ForClass)
```

<a id="sym-1238787"></a>

## FLinkerLoad::RegenerateBlueprintClass

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 716 · function

```
bool FLinkerLoad::RegenerateBlueprintClass(UClass * LoadClass,UObject * ClassDefaultObject)
```

AST · строки 716–924

```
718 Вызывает check(LoadClass)
719 Вызывает ensure(ClassDefaultObject && ClassDefaultObject->HasAnyFlags(RF_ClassDefaultObject))
721 Объявляет — auto GetClassSourceObjectLambda = [](UClass* ForClass) -> UObject* { #if WITH_EDITORONLY_DATA return ForClass->ClassGeneratedBy ? ForClass->ClassGeneratedBy : ForClass; #else return ForClass; #endif };
730 Объявляет — UObject* ClassSourceObject = GetClassSourceObjectLambda(LoadClass);
731 Вызывает check(ClassSourceObject)
733 Если (CVarEnableFullBlueprintPreloading.GetValueOnAnyThread())
744   Объявляет — auto ForcePreloadObject = [this](UObject& Object) { // The absence of the RF_LoadCompleted flag implies that they're currently in the preload stage. if (!Object.HasAnyFlags(RF_LoadCompleted)) { Object.SetFlags(RF_NeedLoad); Preload(&Object); } };
757   Вызывает ForcePreloadObject(*ClassSourceObject)
759   Ветка препроцессора — #if WITH_METADATA
764     Объявляет — int32 MetadataIndex = LoadMetaDataFromExportMap(true);
767     Если (MetadataIndex != INDEX_NONE)
769       Объявляет — const FObjectExport& MetadataExport = Exp(FPackageIndex::FromExport(MetadataIndex));
770       Если (MetadataExport.Object)
772         Вызывает ForcePreloadObject(*MetadataExport.Object)
787   Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num(); ++ExportIndex)
790     Если (UClass* Class = GetExportLoadClass(ExportIndex))
792       Объявляет — const bool bForcePreload = true;
793       Вызывает CreateExportAndPreload(ExportIndex, bForcePreload)
798   Вызывает FPreloadMembersHelper::PreloadExternalNativeDependencies(ClassDefaultObject)
801   Ветка препроцессора — #if WITH_EDITOR
805     Вызывает ClassSourceObject->SetFlags(RF_BeingRegenerated)
806     Вызывает ClassSourceObject->RegenerateClass(LoadClass, ClassDefaultObject)
807     Вызывает ClassSourceObject->ClearFlags(RF_BeingRegenerated)
810     Вызывает LoadClass->ClearFlags(RF_NeedPostLoad | RF_NeedPostLoadSubobjects)
815   Вызывает FResolvingExportTracker::Get().ResolvePlaceholders(LoadClass)
817   Возвращает true
822 Объявляет — const bool bAlreadyRegenerating = ClassSourceObject->HasAnyFlags(RF_BeingRegenerated);
824 Вызывает ClassSourceObject->SetFlags(RF_BeingRegenerated)
830 Вызывает check(!bAlreadyRegenerating || (LoadClass->GetDefaultObject(false) == ClassDefaultObject))
831 Вызывает LoadClass->SetDefaultObject(ClassDefaultObject)
834 Объявляет — TArray<UObject*> AllChildMembers;
835 Вызывает GetObjectsWithOuter(LoadClass, /*out*/ AllChildMembers)
836 Цикл — for (int32 Index = 0; Index < AllChildMembers.Num(); ++Index)
838   Объявляет — UObject* Member = AllChildMembers[Index];
839   Вызывает Preload(Member)
844 Объявляет — const bool bWasSubsequentlyRegenerated = !ClassSourceObject->HasAnyFlags(RF_BeingRegenerated);
850 Если (!bWasSubsequentlyRegenerated)
852   Вызывает Preload(LoadClass)
854   Вызывает LoadClass->StaticLink(true)
855   Вызывает Preload(ClassDefaultObject)
858   Вызывает FResolvingExportTracker::Get().ResolvePlaceholders(LoadClass)
861   Объявляет — TArray<UClass*> ClassChainOrdered;
864   Объявляет — UClass* ClassChain = LoadClass->GetSuperClass();
865   Цикл с условием — while (ClassChain && ClassChain->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
868     Вызывает ClassChainOrdered.Insert(ClassChain, 0)
869     Записывает в ClassChain значение ClassChain->GetSuperClass()
872   Перебор — for (UClass* SuperClass : ClassChainOrdered)
874     Объявляет — UObject* SuperClassSourceObject = GetClassSourceObjectLambda(SuperClass);
875     Если (SuperClassSourceObject && SuperClassSourceObject->HasAnyFlags(RF_BeingRegenerated))
881       Вызывает FPreloadMembersHelper::PreloadObject(SuperClassSourceObject)
883       Вызывает FPreloadMembersHelper::PreloadMembers(SuperClassSourceObject)
886       Вызывает RegenerateBlueprintClass(SuperClass, SuperClass->GetDefaultObject(false))
891   Ветка препроцессора — #if WITH_EDITOR
892     Записывает в ClassSourceObject значение GetClassSourceObjectLambda(LoadClass)
895     Вызывает FPreloadMembersHelper::PreloadObject(ClassSourceObject)
897     Объявляет — UClass* RegeneratedClass = ClassSourceObject->RegenerateClass(LoadClass, ClassDefaultObject);
898     Если (RegeneratedClass)
900       Вызывает ClassSourceObject->ClearFlags(RF_BeingRegenerated)
902       Вызывает LoadClass->ClearFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects)
907     Если (LoadClass->bCooked)
909       Вызывает ClassSourceObject->SetFlags(RF_Standalone)
915 Объявляет — const bool bSuccessfulRegeneration = !ClassSourceObject->HasAnyFlags(RF_BeingRegenerated);
918 Если (!bAlreadyRegenerating)
920   Вызывает ClassSourceObject->ClearFlags(RF_BeingRegenerated)
923 Возвращает bSuccessfulRegeneration
```

<a id="sym-1238788"></a>

## FLinkerLoad::RegenerateBlueprintClass::__anon7302bcad0602

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 722 · function

```
UObject * FLinkerLoad::RegenerateBlueprintClass::__anon7302bcad0602(UClass* ForClass)
```

Лямбда AST · строки 722–728

```
721 Захват лямбды — []
723 Ветка препроцессора — #if WITH_EDITORONLY_DATA
724   Возвращает ForClass->ClassGeneratedBy ? ForClass->ClassGeneratedBy : ForClass
725   Ветка препроцессора — #else
726     Возвращает ForClass
```

<a id="sym-1238789"></a>

## FLinkerLoad::RegenerateBlueprintClass::__anon7302bcad0702

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 745 · function

```
FLinkerLoad::RegenerateBlueprintClass::__anon7302bcad0702(UObject& Object)
```

Лямбда AST · строки 745–752

```
744 Захват лямбды — [this]
747 Если (!Object.HasAnyFlags(RF_LoadCompleted))
749   Вызывает Object.SetFlags(RF_NeedLoad)
750   Вызывает Preload(&Object)
```

<a id="sym-1238790"></a>

## GetPlaceholderPrefix

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 930 · function

```
FString GetPlaceholderPrefix()
```

Возвращает результат TEXT с аргументами "PLACEHOLDER_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–930

```
930 Возвращает TEXT("PLACEHOLDER_")
```

<a id="sym-1238791"></a>

## GetPlaceholderPrefix

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 932 · function

```
FString GetPlaceholderPrefix()
```

Возвращает результат TEXT с аргументами "PLACEHOLDER-FUNCTION_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–932

```
932 Возвращает TEXT("PLACEHOLDER-FUNCTION_")
```

<a id="sym-1238792"></a>

## GetPlaceholderPrefix

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 934 · function

```
FString GetPlaceholderPrefix()
```

Возвращает результат TEXT с аргументами "PLACEHOLDER-CLASS_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–934

```
934 Возвращает TEXT("PLACEHOLDER-CLASS_")
```

<a id="sym-1238793"></a>

## MakeImportPlaceholder

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 938 · function

```
PlaceholderType * MakeImportPlaceholder(UObject * Outer,const UClass * TargetObjType,const TCHAR * TargetObjName,int32 ImportIndex=INDEX_NONE)
```

AST · строки 938–973

```
940 Объявляет — PlaceholderType* PlaceholderObj = nullptr;
942 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
943   Объявляет — FName PlaceholderName(*FString::Printf(TEXT("%s_%s"), *GetPlaceholderPrefix<PlaceholderType>(), TargetObjName));
944   Записывает в PlaceholderName значение MakeUniqueObjectName(Outer, PlaceholderType::StaticClass(), PlaceholderName)
946   Записывает в PlaceholderObj значение NewObject<PlaceholderType>(Outer, PlaceholderType::StaticClass(), PlaceholderName, RF_Public | RF_Transient)
948   Если (ImportIndex != INDEX_NONE)
950     Записывает в PlaceholderObj->PackageIndex значение FPackageIndex::FromImport(ImportIndex)
957   Записывает в PlaceholderObj->DeferredObjectType значение TargetObjType
961   Вызывает PlaceholderObj->Bind()
962   Вызывает PlaceholderObj->StaticLink(/*bRelinkExistingProperties =*/true)
964   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
965     Если (ULinkerPlaceholderClass* OuterAsPlaceholder = dynamic_cast<ULinkerPlaceholderClass*>(Outer))
967       Вызывает OuterAsPlaceholder->AddChildObject(PlaceholderObj)
972 Возвращает PlaceholderObj
```

<a id="sym-1238794"></a>

## FindExistingImportObject

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 976 · function

```
UObject * FindExistingImportObject(const int32 Index,const TArray<FObjectImport> & ImportMap)
```

AST · строки 976–1019

```
978 Объявляет — const FObjectImport& Import = ImportMap[Index];
980 Объявляет — UObject* FindOuter = nullptr;
981 Если (Import.OuterIndex.IsImport())
983   Объявляет — int32 OuterIndex = Import.OuterIndex.ToImport();
984   Объявляет — const FObjectImport& OuterImport = ImportMap[OuterIndex];
986   Если (OuterImport.XObject != nullptr)
988     Записывает в FindOuter значение OuterImport.XObject
990   Иначе
992     Записывает в FindOuter значение FindExistingImportObject(OuterIndex, ImportMap)
996 Объявляет — UObject* FoundObject = nullptr;
997 Если (FindOuter != nullptr || Import.OuterIndex.IsNull())
999   Если (UObject* ClassPackage = FindObject<UPackage>(/*Outer =*/nullptr, *Import.ClassPackage.ToString()))
1001     Если (UClass* ImportClass = FindObject<UClass>(ClassPackage, *Import.ClassName.ToString()))
1011       Если (!ImportClass->HasAnyFlags(RF_NeedLoad) && ImportClass->GetDefaultObject(false))
1013         Записывает в FoundObject значение StaticFindObjectFast(ImportClass, FindOuter, Import.ObjectName)
1018 Возвращает FoundObject
```

<a id="sym-1238795"></a>

## FUnresolvedStructTracker::FUnresolvedStructTracker

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1031 · function

```
FUnresolvedStructTracker::FUnresolvedStructTracker(UStruct * LoadStruct)
```

AST · строки 1031–1037

```
1032 Инициализирует — : TrackedStruct(LoadStruct)
1034 Вызывает DEFERRED_DEPENDENCY_CHECK((LoadStruct != nullptr) && (LoadStruct->GetLinker() != nullptr))
1035 Объявляет — FScopeLock UnresolvedStructsLock(&UnresolvedStructsCritical);
1036 Вызывает UnresolvedStructs.Add(LoadStruct)
```

<a id="sym-1238796"></a>

## FUnresolvedStructTracker::~FUnresolvedStructTracker

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1040 · function

```
FUnresolvedStructTracker::~FUnresolvedStructTracker()
```

AST · строки 1040–1048

```
1046 Объявляет — FScopeLock UnresolvedStructsLock(&UnresolvedStructsCritical);
1047 Вызывает UnresolvedStructs.Remove(TrackedStruct)
```

<a id="sym-1238797"></a>

## FUnresolvedStructTracker::IsImportStructUnresolved

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1058 · function

```
bool FUnresolvedStructTracker::IsImportStructUnresolved(UObject * ImportObject)
```

AST · строки 1058–1062

```
1060 Объявляет — FScopeLock UnresolvedStructsLock(&UnresolvedStructsCritical);
1061 Возвращает UnresolvedStructs.Contains(ImportObject)
```

<a id="sym-1238798"></a>

## FUnresolvedStructTracker::IsAssociatedStructUnresolved

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1076 · function

```
bool FUnresolvedStructTracker::IsAssociatedStructUnresolved(const FLinkerLoad * Linker)
```

AST · строки 1076–1089

```
1078 Объявляет — FScopeLock UnresolvedStructsLock(&UnresolvedStructsCritical);
1079 Перебор — for (UObject* UnresolvedObj : UnresolvedStructs)
1083   Если (UnresolvedObj->GetLinker() == Linker)
1085     Возвращает true
1088 Возвращает false
```

<a id="sym-1238799"></a>

## FUnresolvedStructTracker::Reset

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1092 · function

```
void FUnresolvedStructTracker::Reset(const FLinkerLoad * Linker)
```

AST · строки 1092–1107

```
1094 Объявляет — FScopeLock UnresolvedStructsLock(&UnresolvedStructsCritical);
1095 Объявляет — TArray<UObject*> ToRemove;
1096 Перебор — for (UObject* UnresolvedObj : UnresolvedStructs)
1098   Если (UnresolvedObj->GetLinker() == Linker)
1100     Вызывает ToRemove.Add(UnresolvedObj)
1103 Перебор — for (UObject* ResetingObj : ToRemove)
1105   Вызывает UnresolvedStructs.Remove(ResetingObj)
```

<a id="sym-1238800"></a>

## FLinkerLoad::DeferPotentialCircularImport

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1125 · function

```
bool FLinkerLoad::DeferPotentialCircularImport(const int32 Index)
```

AST · строки 1125–1258

```
1127 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1128   Если (!FBlueprintSupport::UseDeferredDependencyLoading())
1130     Возвращает false
1137   Объявляет — FObjectImport& Import = ImportMap[Index];
1139   Если (Import.XObject != nullptr)
1141     Объявляет — FLinkerPlaceholderBase* ImportPlaceholder = nullptr;
1142     Если (ULinkerPlaceholderClass* AsPlaceholderClass = Cast<ULinkerPlaceholderClass>(Import.XObject))
1144       Записывает в ImportPlaceholder значение AsPlaceholderClass
1146     Иначе
1146       Если (ULinkerPlaceholderFunction* AsPlaceholderFunc = Cast<ULinkerPlaceholderFunction>(Import.XObject))
1148         Записывает в ImportPlaceholder значение AsPlaceholderFunc
1151     Объявляет — const bool bIsResolvingPlaceholders = ImportPlaceholder && (LoadFlags & LOAD_DeferDependencyLoads) == LOAD_None;
1154     Если (bIsResolvingPlaceholders)
1157       Вызывает DEFERRED_DEPENDENCY_CHECK(FUnresolvedStructTracker::IsAssociatedStructUnresolved(this))
1159       Объявляет — UClass* LoadClass = nullptr;
1164       Если (DeferredCDOIndex != INDEX_NONE)
1166         Объявляет — FPackageIndex ClassIndex = ExportMap[DeferredCDOIndex].ClassIndex;
1167         Вызывает DEFERRED_DEPENDENCY_CHECK(ClassIndex.IsExport())
1169         Если (ClassIndex.IsExport())
1171           Объявляет — FObjectExport ClassExport = ExportMap[ClassIndex.ToExport()];
1172           Записывает в LoadClass значение Cast<UClass>(ClassExport.Object)
1175         Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass != nullptr)
1184       Вызывает ResolveDependencyPlaceholder(ImportPlaceholder, LoadClass)
1186       Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1187         Объявляет — const bool bIsStillPlaceholder = Import.XObject && (Import.XObject->IsA<ULinkerPlaceholderClass>() || Import.XObject->IsA<ULinkerPlaceholderFunction>());
1188         Вызывает DEFERRED_DEPENDENCY_CHECK(!bIsStillPlaceholder)
1189         Возвращает bIsStillPlaceholder
1190         Ветка препроцессора — #else
1192           Возвращает false
1196     Возвращает (ImportPlaceholder != nullptr)
1199   Если ((LoadFlags & LOAD_DeferDependencyLoads) && !IsImportNative(Index))
1208     Если (!GIsEditor && !IsRunningCommandlet())
1210       Записывает в Import.XObject значение FindExistingImportObject(Index, ImportMap)
1211       Если (Import.XObject)
1213         Возвращает true
1217     Если (UObject* ClassPackage = FindObject<UPackage>(/*Outer =*/nullptr, *Import.ClassPackage.ToString()))
1219       Если (const UClass* ImportClass = FindObject<UClass>(ClassPackage, *Import.ClassName.ToString()))
1221         Если (ImportClass->HasAnyClassFlags(CLASS_NeedsDeferredDependencyLoading))
1223           Записывает в Import.XObject значение MakeImportPlaceholder<ULinkerPlaceholderClass>(LinkerRoot, ImportClass, *Import.ObjectName.ToString(), Index)
1225         Иначе
1225           Если (ImportClass->IsChildOf<UFunction>() && Import.OuterIndex.IsImport())
1227             Объявляет — const int32 OuterImportIndex = Import.OuterIndex.ToImport();
1232             Если (DeferPotentialCircularImport(OuterImportIndex))
1234               Объявляет — UObject* FuncOuter = ImportMap[OuterImportIndex].XObject;
1238               Если (Cast<UClass>(FuncOuter))
1240                 Записывает в Import.XObject значение MakeImportPlaceholder<ULinkerPlaceholderFunction>(FuncOuter, ImportClass, *Import.ObjectName.ToString(), Index)
1241                 Вызывает DEFERRED_DEPENDENCY_CHECK(dynamic_cast<ULinkerPlaceholderClass*>(FuncOuter) != nullptr)
1252     Вызывает DEFERRED_DEPENDENCY_CHECK(!Import.ObjectName.ToString().StartsWith("Default__"))
1254   Возвращает (Import.XObject != nullptr)
1255   Ветка препроцессора — #else // !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1256     Возвращает false
```

<a id="sym-1238801"></a>

## FindImportClass

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1262 · function

```
UClass * FindImportClass(FName ClassPackageName,FName ClassName)
```

AST · строки 1262–1271

```
1264 Объявляет — UClass* Class = nullptr;
1265 Объявляет — UPackage* ClassPackage = Cast<UPackage>(StaticFindObjectFast(UPackage::StaticClass(), nullptr, ClassPackageName));
1266 Если (ClassPackage)
1268   Записывает в Class значение Cast<UClass>(StaticFindObjectFast(UClass::StaticClass(), ClassPackage, ClassName))
1270 Возвращает Class
```

<a id="sym-1238802"></a>

## FLinkerLoad::IsSuppressableBlueprintImportError

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1272 · function

```
bool FLinkerLoad::IsSuppressableBlueprintImportError(int32 ImportIndex) const
```

AST · строки 1272–1318

```
1278 Объявляет — static const FName NAME_BlueprintGeneratedClass("BlueprintGeneratedClass");
1279 Объявляет — static const FName NAME_EnginePackage("/Script/Engine");
1280 Объявляет — UClass* BlueprintGeneratedClass = FindImportClass(NAME_EnginePackage, NAME_BlueprintGeneratedClass);
1281 Вызывает check(BlueprintGeneratedClass)
1283 Цикл с условием — while (ImportMap.IsValidIndex(ImportIndex))
1285   Объявляет — const FObjectImport& TestImport = ImportMap[ImportIndex];
1286   Объявляет — UClass* ImportClass = FindImportClass(TestImport.ClassPackage, TestImport.ClassName);
1287   Если (ImportClass && ImportClass->IsChildOf(BlueprintGeneratedClass))
1290     Возвращает true
1294   Перебор — for (const FObjectImport& PotentialBPClass : ImportMap)
1296     Если (PotentialBPClass.ObjectName == TestImport.ClassName)
1298       Объявляет — UClass* PotentialBPClassClass = FindImportClass(PotentialBPClass.ClassPackage, PotentialBPClass.ClassName);
1299       Если (PotentialBPClassClass && PotentialBPClassClass->IsChildOf(BlueprintGeneratedClass))
1301         Возвращает true
1306   Если (!TestImport.OuterIndex.IsNull() && TestImport.OuterIndex.IsImport())
1308     Записывает в ImportIndex значение TestImport.OuterIndex.ToImport()
1310   Иначе
1313     Выходит из ближайшего цикла или switch — break;
1317 Возвращает false
```

<a id="sym-1238803"></a>

## FScopedResolvingExportTracker::FScopedResolvingExportTracker

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1328 · function

```
FScopedResolvingExportTracker::FScopedResolvingExportTracker(FLinkerLoad * Linker,int32 ExportIndex)
```

AST · строки 1328–1332

```
1329 Инициализирует — : TrackedLinker(Linker), TrackedExport(ExportIndex)
1331 Вызывает FResolvingExportTracker::Get().FlagLinkerExportAsResolving(Linker, ExportIndex)
```

<a id="sym-1238804"></a>

## FScopedResolvingExportTracker::~FScopedResolvingExportTracker

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1334 · function

```
FScopedResolvingExportTracker::~FScopedResolvingExportTracker()
```

AST · строки 1334–1337

```
1336 Вызывает FResolvingExportTracker::Get().FlagExportClassAsFullyResolved(TrackedLinker, TrackedExport)
```

<a id="sym-1238805"></a>

## FLinkerLoad::DeferExportCreation

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1344 · function

```
bool FLinkerLoad::DeferExportCreation(const int32 Index,UObject * Outer)
```

AST · строки 1344–1483

```
1346 Объявляет — FObjectExport& Export = ExportMap[Index];
1348 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1349   Если (!FBlueprintSupport::UseDeferredDependencyLoading() || FBlueprintSupport::IsDeferredExportCreationDisabled())
1351     Возвращает false
1354   Если ((Export.Object != nullptr))
1356     Возвращает false
1359   Объявляет — UClass* LoadClass = GetExportLoadClass(Index);
1361   Если (LoadClass == nullptr)
1363     Возвращает false
1366   Если (ULinkerPlaceholderExportObject* OuterPlaceholder = Cast<ULinkerPlaceholderExportObject>(Outer))
1370     Объявляет — FString ClassName = LoadClass->GetName();
1371     Объявляет — FName PlaceholderName(*FString::Printf(TEXT("PLACEHOLDER-INST_of_%s"), *ClassName));
1372     Объявляет — UClass* PlaceholderType = ULinkerPlaceholderExportObject::StaticClass();
1373     Записывает в PlaceholderName значение MakeUniqueObjectName(Outer, PlaceholderType, PlaceholderName)
1375     Объявляет — ULinkerPlaceholderExportObject* Placeholder = NewObject<ULinkerPlaceholderExportObject>(Outer, PlaceholderType, PlaceholderName, RF_Public | RF_Transient);
1376     Вызывает Placeholder->SetLinker(this, Index, false)
1377     Записывает в Placeholder->PackageIndex значение FPackageIndex::FromExport(Index)
1379     Записывает в Export.Object значение Placeholder
1382     Вызывает OuterPlaceholder->SetupPlaceholderSubobject(Placeholder)
1384     Возвращает true
1387   Если (LoadClass->HasAnyClassFlags(CLASS_Native))
1389     Возвращает false
1392   Объявляет — const bool bIsCDOExport = (Export.ObjectFlags & RF_ClassDefaultObject) != 0;
1393   Если (bIsCDOExport)
1396     Объявляет — bool bHasDeferredDependencies = false;
1397     Объявляет — TArray<UObject*> CDOPreloadDependencies;
1398     Вызывает LoadClass->GetDefaultObjectPreloadDependencies(CDOPreloadDependencies)
1399     Перебор — for (const UObject* PreloadDependency : CDOPreloadDependencies)
1401       Если (FBlueprintSupport::IsDeferredDependencyPlaceholder(PreloadDependency))
1403         Записывает в bHasDeferredDependencies значение true
1410     Если (((LoadFlags & LOAD_DeferDependencyLoads) != 0) && bHasDeferredDependencies)
1415       Вызывает DEFERRED_DEPENDENCY_CHECK(DeferredCDOIndex == INDEX_NONE)
1416       Записывает в DeferredCDOIndex значение Index
1418     Иначе
1420       Возвращает false
1424   Объявляет — ULinkerPlaceholderClass* AsPlaceholderClass = Cast<ULinkerPlaceholderClass>(LoadClass);
1425   Объявляет — const bool bIsPlaceholderClass = (AsPlaceholderClass != nullptr);
1427   Объявляет — FLinkerLoad* ClassLinker = LoadClass->GetLinker();
1428   Объявляет — const UObject* ClassDefaultObject = LoadClass->GetDefaultObject(false);
1429   Если (!bIsPlaceholderClass && ((ClassLinker == nullptr) || !ClassLinker->IsBlueprintFinalizationPending()) && (!ClassDefaultObject || ClassDefaultObject->HasAnyFlags(RF_LoadCompleted) || !ClassDefaultObject->HasAnyFlags(RF_WasLoaded)))
1433     Возвращает false
1436   Объявляет — const bool bIsLoadingExportClass = (LoadFlags & LOAD_DeferDependencyLoads) || IsBlueprintFinalizationPending();
1444   Если (!bIsLoadingExportClass || (LoadFlags & LOAD_ResolvingDeferredExports) != 0)
1446     Объявляет — bool bAlreadyResolvingExport = IsExportBeingResolved(Index);
1447     Объявляет — FScopedResolvingExportTracker ReentranceGuard(this, Index);
1452     Если (!bAlreadyResolvingExport || GetLoaderType() != ELoaderType::ZenLoader)
1454       Вызывает ForceRegenerateClass(LoadClass)
1457     Возвращает false
1460   Объявляет — UPackage* PlaceholderOuter = LinkerRoot;
1461   Объявляет — UClass* PlaceholderType = ULinkerPlaceholderExportObject::StaticClass();
1463   Объявляет — FString ClassName = LoadClass->GetName();
1465   Объявляет — FName PlaceholderName(*FString::Printf(TEXT("PLACEHOLDER-INST_of_%s"), *ClassName));
1466   Записывает в PlaceholderName значение MakeUniqueObjectName(PlaceholderOuter, PlaceholderType, PlaceholderName)
1468   Объявляет — ULinkerPlaceholderExportObject* Placeholder = NewObject<ULinkerPlaceholderExportObject>(PlaceholderOuter, PlaceholderType, PlaceholderName, RF_Public | RF_Transient);
1469   Записывает в Placeholder->PackageIndex значение FPackageIndex::FromExport(Index)
1470   Вызывает Placeholder->SetLinker(this, Index, false)
1471   Вызывает FResolvingExportTracker::Get().AddLinkerPlaceholderObject(LoadClass, Placeholder)
1473   Записывает в Export.Object значение Placeholder
1475   Если (bIsCDOExport)
1477     Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass->GetDefaultObject(false) == nullptr)
1478     Вызывает LoadClass->SetDefaultObject(Placeholder)
1482 Возвращает true
```

<a id="sym-1238806"></a>

## FLinkerLoad::FindCDOExportIndex

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1485 · function

```
int32 FLinkerLoad::FindCDOExportIndex(UClass * LoadClass)
```

AST · строки 1485–1501

```
1487 Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass->GetLinker() == this)
1488 Объявляет — int32 const ClassExportIndex = LoadClass->GetLinkerIndex();
1492 Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num(); ++ExportIndex)
1494   Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
1495   Если ((Export.ObjectFlags & RF_ClassDefaultObject) && Export.ClassIndex.IsExport() && (Export.ClassIndex.ToExport() == ClassExportIndex))
1497     Возвращает ExportIndex
1500 Возвращает INDEX_NONE
```

<a id="sym-1238807"></a>

## LoadPackageInternal

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1503 · prototype

```
UPackage * LoadPackageInternal(UPackage * InOuter,const FPackagePath & PackagePath,uint32 LoadFlags,FLinkerLoad * ImportLinker,FArchive * InReaderOverride,const FLinkerInstancingContext * InstancingContext,const FPackagePath * DiffPackagePath)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1873](symbols-1249.md#sym-1248317)

<a id="sym-1238808"></a>

## ShouldSkipResolveDeferredDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1505 · function

```
bool ShouldSkipResolveDeferredDependencies(UStruct * LoadStruct)
```

AST · строки 1505–1521

```
1507 Если (IsInActualLoadingThread() || IsInParallelLoadingThread())
1509   Если (!LoadStruct->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1))
1516     Возвращает true
1520 Возвращает false
```

<a id="sym-1238809"></a>

## FLinkerLoad::ResolveDeferredDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1523 · function

```
void FLinkerLoad::ResolveDeferredDependencies(UStruct * LoadStruct)
```

AST · строки 1523–1755

```
1525 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1526   Объявляет — UE::TUniqueLock ScopeLock(Mutex);
1530   Объявляет — TGuardValue<uint32> LoadFlagsGuard(LoadFlags, (LoadFlags & ~LOAD_DeferDependencyLoads));
1532   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1533     Объявляет — static int32 RecursiveDepth = 0;
1534     Объявляет — int32 const MeasuredDepth = RecursiveDepth;
1535     Объявляет — TGuardValue<int32> RecursiveDepthGuard(RecursiveDepth, RecursiveDepth + 1);
1537     Вызывает DEFERRED_DEPENDENCY_CHECK( (LoadStruct != nullptr) && (LoadStruct->GetLinker() == this) )
1538     Вызывает DEFERRED_DEPENDENCY_CHECK( LoadStruct->HasAnyFlags(RF_LoadCompleted) )
1545   Объявляет — FUnresolvedStructTracker ScopedResolveTracker(LoadStruct);
1547   Объявляет — UClass* const LoadClass = Cast<UClass>(LoadStruct);
1549   Объявляет — int32 StartingImportIndex = 0;
1554   Если (ResolvingPlaceholderStack.Num() > 0)
1560     Объявляет — const FPackageIndex& FirstResolvingIndex = ResolvingPlaceholderStack[0]->PackageIndex;
1561     Если (FirstResolvingIndex.IsNull())
1566       Записывает в StartingImportIndex значение ImportMap.Num()
1568     Иначе
1570       Вызывает DEFERRED_DEPENDENCY_CHECK(FirstResolvingIndex.IsImport())
1580     Цикл с условием — while (ResolvingPlaceholderStack.Num() > 0)
1582       Объявляет — FLinkerPlaceholderBase* ResolvingPlaceholder = ResolvingPlaceholderStack.Pop();
1586       Вызывает ResolveDependencyPlaceholder(ResolvingPlaceholder, LoadClass)
1589     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1590       Цикл — for (int32 ImportIndex = 0; ImportIndex < StartingImportIndex; ++ImportIndex)
1592         Если (UObject* ImportObj = ImportMap[ImportIndex].XObject)
1594           Вызывает DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderClass>(ImportObj) == nullptr)
1595           Вызывает DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderFunction>(ImportObj) == nullptr)
1604   Цикл — for (int32 ImportIndex = StartingImportIndex; ImportIndex < ImportMap.Num() && HasUnresolvedDependencies(); ++ImportIndex)
1606     Объявляет — FObjectImport& Import = ImportMap[ImportIndex];
1608     Объявляет — FLinkerLoad* SourceLinker = Import.SourceLinker;
1615     Если (SourceLinker == nullptr)
1617       Если (Import.XObject != nullptr)
1619         Записывает в SourceLinker значение Import.XObject->GetLinker()
1634     Объявляет — const UPackage* SourcePackage = (SourceLinker != nullptr) ? SourceLinker->LinkerRoot : nullptr;
1638     Если ((SourcePackage != nullptr) && !SourcePackage->HasAnyFlags(RF_WasLoaded | RF_WillBeLoaded))
1640       Объявляет — uint32 InternalLoadFlags = LoadFlags & (LOAD_NoVerify | LOAD_NoWarn | LOAD_Quiet);
1642       Вызывает LoadPackageInternal(/*Outer =*/nullptr, SourceLinker->GetPackagePath(), InternalLoadFlags, this, nullptr/*InReaderOverride*/, nullptr/*InstancingContext*/, nullptr /* DiffPackagePath */)
1645     Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Num() == 0)
1646     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(Import.XObject))
1648       Вызывает DEFERRED_DEPENDENCY_CHECK(PlaceholderClass->PackageIndex.ToImport() == ImportIndex)
1654       Вызывает ResolveDependencyPlaceholder(PlaceholderClass, LoadClass)
1656     Иначе
1656       Если (ULinkerPlaceholderFunction* PlaceholderFunction = Cast<ULinkerPlaceholderFunction>(Import.XObject))
1658         Если (ULinkerPlaceholderClass* PlaceholderOwner = Cast<ULinkerPlaceholderClass>(PlaceholderFunction->GetOwnerClass()))
1660           Вызывает ResolveDependencyPlaceholder(PlaceholderOwner, LoadClass)
1663         Вызывает DEFERRED_DEPENDENCY_CHECK(PlaceholderFunction->PackageIndex.ToImport() == ImportIndex)
1664         Вызывает ResolveDependencyPlaceholder(PlaceholderFunction, LoadClass)
1666       Иначе
1666         Если (UScriptStruct* StructObj = Cast<UScriptStruct>(Import.XObject))
1670           Если (SourceLinker != nullptr && !ShouldSkipResolveDeferredDependencies(StructObj))
1672             Вызывает SourceLinker->ResolveDeferredDependencies(StructObj)
1675     Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Num() == 0)
1680   Цикл с условием — while (ImportPlaceholders.Num() > 0)
1682     Объявляет — auto PlaceholderIt = ImportPlaceholders.CreateIterator();
1685     Объявляет — const FName PlaceholderKey = PlaceholderIt.Key();
1686     Вызывает ResolveDependencyPlaceholder(PlaceholderIt.Value(), LoadClass, PlaceholderKey)
1688     Вызывает ImportPlaceholders.Remove(PlaceholderKey)
1691   Если (UStruct* SuperStruct = LoadStruct->GetSuperStruct())
1693     Если (!ShouldSkipResolveDeferredDependencies(SuperStruct))
1695       Объявляет — FLinkerLoad* SuperLinker = SuperStruct->GetLinker();
1699       Если ((SuperLinker != nullptr) && SuperLinker->HasUnresolvedDependencies())
1708         Вызывает SuperLinker->ResolveDeferredDependencies(SuperStruct)
1723   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1724     Объявляет — auto CheckPlaceholderReferences = [this](FLinkerPlaceholderBase* Placeholder) { UObject* PlaceholderObj = Placeholder->GetPlaceholderAsUObject(); if (PlaceholderObj->GetOuter() == LinkerRoot) { // there shouldn't be any deferred dependencies (belonging to this // linker) that need to be resolved by this point DEFERRED_DEPENDENCY_CHECK(!Placeholder->HasKnownReferences()); if (!Placeholder->PackageIndex.IsNull() && ensure(Placeholder->PackageIndex.IsImport())) { const UObject* ImportObj = ImportMap[Placeholder->PackageIndex.ToImport()].XObject; DEFERRED_DEPENDENCY_CHECK(ImportObj != PlaceholderObj); DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderClass>(ImportObj) == nullptr); DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderFunction>(ImportObj) == nullptr); } } };
1743     Цикл — for (TObjectIterator<ULinkerPlaceholderClass> PlaceholderIt; PlaceholderIt; ++PlaceholderIt)
1745       Вызывает CheckPlaceholderReferences(*PlaceholderIt)
1747     Цикл — for (TObjectIterator<ULinkerPlaceholderFunction> PlaceholderIt; PlaceholderIt; ++PlaceholderIt)
1749       Вызывает CheckPlaceholderReferences(*PlaceholderIt)
1752     Вызывает DEFERRED_DEPENDENCY_CHECK(ImportPlaceholders.Num() == 0)
```

<a id="sym-1238810"></a>

## FLinkerLoad::ResolveDeferredDependencies::__anon7302bcad0802

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1725 · function

```
FLinkerLoad::ResolveDeferredDependencies::__anon7302bcad0802(FLinkerPlaceholderBase* Placeholder)
```

Лямбда AST · строки 1725–1741

```
1724 Захват лямбды — [this]
1726 Объявляет — UObject* PlaceholderObj = Placeholder->GetPlaceholderAsUObject();
1727 Если (PlaceholderObj->GetOuter() == LinkerRoot)
1731   Вызывает DEFERRED_DEPENDENCY_CHECK(!Placeholder->HasKnownReferences())
1733   Если (!Placeholder->PackageIndex.IsNull() && ensure(Placeholder->PackageIndex.IsImport()))
1735     Объявляет — const UObject* ImportObj = ImportMap[Placeholder->PackageIndex.ToImport()].XObject;
1736     Вызывает DEFERRED_DEPENDENCY_CHECK(ImportObj != PlaceholderObj)
1737     Вызывает DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderClass>(ImportObj) == nullptr)
1738     Вызывает DEFERRED_DEPENDENCY_CHECK(Cast<ULinkerPlaceholderFunction>(ImportObj) == nullptr)
```

<a id="sym-1238811"></a>

## FLinkerLoad::HasUnresolvedDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1757 · function

```
bool FLinkerLoad::HasUnresolvedDependencies() const
```

AST · строки 1757–1774

```
1759 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1763   Объявляет — bool bIsClassExportUnresolved = FUnresolvedStructTracker::IsAssociatedStructUnresolved(this);
1767   Вызывает DEFERRED_DEPENDENCY_CHECK((ResolvingPlaceholderStack.Num() <= 0) || bIsClassExportUnresolved)
1769   Возвращает bIsClassExportUnresolved
1771   Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1772     Возвращает false
```

<a id="sym-1238812"></a>

## FLinkerLoad::ResolveDependencyPlaceholder

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1776 · function

```
int32 FLinkerLoad::ResolveDependencyPlaceholder(FLinkerPlaceholderBase * PlaceholderIn,UClass * ReferencingClass,const FName ObjectPathIn)
```

AST · строки 1776–1921

```
1778 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1779   Объявляет — TGuardValue<uint32> LoadFlagsGuard(LoadFlags, (LoadFlags & ~LOAD_DeferDependencyLoads));
1780   Вызывает ResolvingPlaceholderStack.Push(PlaceholderIn)
1782   Объявляет — UObject* PlaceholderObj = PlaceholderIn->GetPlaceholderAsUObject();
1783   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1784     Вызывает DEFERRED_DEPENDENCY_CHECK(PlaceholderObj != nullptr)
1785     Вызывает DEFERRED_DEPENDENCY_CHECK(PlaceholderObj->GetOutermost() == LinkerRoot)
1786     Объявляет — const int32 ResolvingStackDepth = ResolvingPlaceholderStack.Num();
1789   Объявляет — UObject* RealImportObj = nullptr;
1791   Объявляет — FName ObjectPathName = NAME_None;
1792   Если (PlaceholderIn->PackageIndex.IsNull())
1794     Записывает в ObjectPathName значение ObjectPathIn
1795     Если (!ObjectPathIn.IsValid() || ObjectPathIn.IsNone())
1797       Объявляет — const FName* ObjectPathPtr = ImportPlaceholders.FindKey(PlaceholderIn);
1798       Вызывает DEFERRED_DEPENDENCY_CHECK(ObjectPathPtr != nullptr)
1799       Если (ObjectPathPtr)
1801         Записывает в ObjectPathName значение *ObjectPathPtr
1804     Вызывает DEFERRED_DEPENDENCY_CHECK(ObjectPathName.IsValid() && !ObjectPathName.IsNone())
1808     Записывает в RealImportObj значение StaticLoadObject(UObject::StaticClass(), /*Outer =*/nullptr, *ObjectPathName.ToString(), /*Filename =*/nullptr, (LOAD_NoWarn | LOAD_FindIfFail))
1810   Иначе
1812     Вызывает DEFERRED_DEPENDENCY_CHECK(PlaceholderIn->PackageIndex.IsImport())
1813     Объявляет — int32 const ImportIndex = PlaceholderIn->PackageIndex.ToImport();
1814     Объявляет — FObjectImport& Import = ImportMap[ImportIndex];
1816     Если ((Import.XObject != nullptr) && (Import.XObject != PlaceholderObj))
1818       Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Num() > 0 && ResolvingPlaceholderStack.Top() == PlaceholderIn)
1819       Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Num() == ResolvingStackDepth)
1821       Записывает в RealImportObj значение Import.XObject
1823     Иначе
1827       Записывает в Import.XObject значение nullptr
1832       Записывает в RealImportObj значение CreateImport(ImportIndex)
1836   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1837     Объявляет — UFunction* AsFunction = Cast<UFunction>(RealImportObj);
1838     Объявляет — UClass* FunctionOwner = (AsFunction != nullptr) ? AsFunction->GetOwnerClass() : nullptr;
1843     Объявляет — bool const bIsSuperFunction = (AsFunction != nullptr) && (ReferencingClass != nullptr) && ReferencingClass->IsChildOf(FunctionOwner);
1848     Объявляет — bool const bIsRegeneratedFunc = (AsFunction != nullptr) && (AsFunction->GetLinker() == nullptr);
1850     Объявляет — bool const bExpectsLoadCompleteFlag = (RealImportObj != nullptr) && !bIsSuperFunction && !bIsRegeneratedFunc;
1853     Вызывает DEFERRED_DEPENDENCY_CHECK( (RealImportObj == nullptr) || bExpectsLoadCompleteFlag || (FunctionOwner && FunctionOwner->HasAnyFlags(RF_LoadCompleted)) )
1856     Вызывает DEFERRED_DEPENDENCY_CHECK(RealImportObj != PlaceholderObj)
1857     Вызывает DEFERRED_DEPENDENCY_CHECK(!bExpectsLoadCompleteFlag || RealImportObj->HasAnyFlags(RF_LoadCompleted))
1860   Объявляет — int32 ReplacementCount = 0;
1861   Если (ReferencingClass != nullptr)
1864     Перебор — for (FImplementedInterface& Interface : ReferencingClass->Interfaces)
1866       Если (Interface.Class == PlaceholderObj)
1868         Операция — ++ReplacementCount
1869         Записывает в Interface.Class значение CastChecked<UClass>(RealImportObj, ECastCheckedType::NullAllowed)
1881   Вызывает DEFERRED_DEPENDENCY_CHECK( (ReplacementCount > 0) || PlaceholderIn->HasKnownReferences() || PlaceholderIn->HasBeenFullyResolved() )
1883   Обновляет ReplacementCount операцией += с PlaceholderIn->ResolveAllPlaceholderReferences(RealImportObj)
1885   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
1891     Объявляет — FReferencerInformationList UnresolvedReferences;
1892     Объявляет — bool const bIsReferenced = false;
1900     Объявляет — bool const bIsAsyncLoadRef = (UnresolvedReferences.ExternalReferences.Num() == 1) && PlaceholderObj->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading) && (UnresolvedReferences.ExternalReferences[0].Referencer == FGCObject::GGCObjectReferencer);
1903     Вызывает DEFERRED_DEPENDENCY_CHECK(!bIsReferenced || bIsAsyncLoadRef)
1908   Если (ResolvingPlaceholderStack.Num() > 0)
1910     Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Top() == PlaceholderIn)
1911     Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingPlaceholderStack.Num() == ResolvingStackDepth)
1913     Вызывает ResolvingPlaceholderStack.Pop()
1915   Вызывает ImportPlaceholders.Remove(ObjectPathName)
1917   Возвращает ReplacementCount
1918   Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1919     Возвращает 0
```

<a id="sym-1238813"></a>

## FLinkerLoad::PRIVATE_ForceLoadAllDependencies

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1923 · function

```
void FLinkerLoad::PRIVATE_ForceLoadAllDependencies(UPackage * Package)
```

AST · строки 1923–1929

```
1925 Если (FLinkerLoad* PkgLinker = FindExistingLinkerForPackage(Package))
1927   Вызывает PkgLinker->ResolveAllImports()
```

<a id="sym-1238814"></a>

## FLinkerLoad::ResolveAllImports

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1931 · function

```
void FLinkerLoad::ResolveAllImports()
```

AST · строки 1931–1978

```
1933 Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(LinkerRoot->GetFName(), PackageAccessTrackingOps::NAME_Load)
1934 Цикл — for (int32 ImportIndex = 0; ImportIndex < ImportMap.Num() && IsBlueprintFinalizationPending(); ++ImportIndex)
1948   Объявляет — FObjectImport& Import = ImportMap[ImportIndex];
1950   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
1951     Если (FLinkerLoad::IsImportLazyLoadEnabled())
1953       Объявляет — using namespace UE::LinkerLoad;
1954       Если (GetPropertyImportLoadBehavior(Import, *this) != EImportBehavior::Eager)
1956         Переходит к следующей итерации — continue;
1961   Объявляет — UObject* ImportObject = CreateImport(ImportIndex);
1967   Если (FUnresolvedStructTracker::IsImportStructUnresolved(ImportObject))
1970     Вызывает DEFERRED_DEPENDENCY_CHECK(Cast<UStruct>(ImportObject) != nullptr)
1971     Объявляет — FLinkerLoad* SourceLinker = FindExistingLinkerForImport(ImportIndex);
1972     Если (SourceLinker)
1974       Вызывает SourceLinker->ResolveDeferredDependencies((UStruct*)ImportObject)
```

<a id="sym-1238815"></a>

## FLinkerLoad::FinalizeBlueprint

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 1980 · function

```
void FLinkerLoad::FinalizeBlueprint(UClass * LoadClass)
```

AST с фрагментами · строки 1980–2154

```
1982 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1983   Если (!FBlueprintSupport::UseDeferredDependencyLoading())
1985     Завершает вызов без значения
1987   Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass->HasAnyFlags(RF_LoadCompleted))
1992   Объявляет — TGuardValue<uint32> LoadFlagsGuard(LoadFlags, LoadFlags & ~LOAD_DeferDependencyLoads);
1999   Если (UClass* SuperClass = LoadClass->GetSuperClass())
2001     Объявляет — FLinkerLoad* SuperLinker = SuperClass->GetLinker();
2002     Если ((SuperLinker != nullptr) && SuperLinker->IsBlueprintFinalizationPending())
2004       Вызывает DEFERRED_DEPENDENCY_CHECK(SuperLinker->DeferredCDOIndex != INDEX_NONE || SuperLinker->bForceBlueprintFinalization)
2005       Объявляет — UObject* SuperCDO = SuperLinker->DeferredCDOIndex != INDEX_NONE ? ToRawPtr(SuperLinker->ExportMap[SuperLinker->DeferredCDOIndex].Object) : SuperClass->GetDefaultObject(false);
2013       Если ((SuperCDO != nullptr) && !SuperCDO->HasAnyFlags(RF_NeedLoad|RF_LoadCompleted) && !FBlueprintSupport::IsDeferredDependencyPlaceholder(SuperCDO))
2015         Вызывает SuperCDO->SetFlags(RF_NeedLoad)
2017       Вызывает SuperLinker->FinalizeBlueprint(SuperClass)
2041   Вызывает ResolveAllImports()
2050   Ветка препроцессора — #if WITH_EDITOR
2051     Вызывает LoadClass->FlushCompilationQueueForLevel()
2060   Перебор — for (const FImplementedInterface& InterfaceDesc : LoadClass->Interfaces)
2062     Объявляет — FLinkerLoad* InterfaceLinker = (InterfaceDesc.Class) ? InterfaceDesc.Class->GetLinker() : nullptr;
2063     Если ((InterfaceLinker != nullptr) && InterfaceLinker->IsBlueprintFinalizationPending())
2065       Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2068         Если (!ensure(!InterfaceLinker->HasUnresolvedDependencies()))
2070           Если (InterfaceLinker->HasUnresolvedDependencies())
2070             Операция — 
2073       Вызывает InterfaceLinker->ResolveDeferredDependencies(InterfaceDesc.Class)
2075       Вызывает InterfaceLinker->FinalizeBlueprint(InterfaceDesc.Class)
2081   Вызывает ResolveDeferredExports(LoadClass)
2088   Если (IsBlueprintFinalizationPending())
2090     Объявляет — int32 DeferredCDOIndexCopy = DeferredCDOIndex;
2091     Объявляет — UObject* CDO = DeferredCDOIndex != INDEX_NONE ? ToRawPtr(ExportMap[DeferredCDOIndexCopy].Object) : LoadClass->GetDefaultObject(false);
2093     Записывает в FLinkerLoad::bForceBlueprintFinalization значение false
2095     Записывает в DeferredCDOIndex значение INDEX_NONE
2097     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2101       Объявляет — TArray<UObject*> ClassInstances;
2102       Вызывает GetObjectsOfClass(LoadClass, ClassInstances, /*bIncludeDerivedClasses =*/true)
2105       Вызывает ClassInstances.RemoveAllSwap([LoadClass](UObject* Obj){return Obj->GetOutermost() == LoadClass->GetOutermost();})
2107       Перебор — for (UObject* ClassInst : ClassInstances)
2112         Объявляет — FReferencerInformationList InstanceReferences;
2113         Объявляет — bool const bIsReferenced = false;
2114         Вызывает DEFERRED_DEPENDENCY_CHECK(!bIsReferenced)
2116       Вызывает DEFERRED_DEPENDENCY_CHECK(ClassInstances.Num() == 0)
2118       Объявляет — UClass* BlueprintClass = DeferredCDOIndexCopy != INDEX_NONE ? Cast<UClass>(IndexToObject(ExportMap[DeferredCDOIndexCopy].ClassIndex)) : LoadClass;
2119       Вызывает DEFERRED_DEPENDENCY_CHECK(BlueprintClass == LoadClass)
2120       Вызывает DEFERRED_DEPENDENCY_CHECK(BlueprintClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2129     Вызывает FStructScriptLoader::ResolveDeferredScriptLoads(this)
2131     Вызывает DEFERRED_DEPENDENCY_CHECK(ImportPlaceholders.Num() == 0)
2132     Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass->GetOutermost() != GetTransientPackage())
2135     Ветка препроцессора — #if !WITH_EDITOR
2136       Если (!LoadClass->bCooked)
2136         Операция — 
2139     Объявляет — UObject* OldCDO = LoadClass->GetDefaultObject(false);
2140     Если (RegenerateBlueprintClass(LoadClass, CDO))
2146       Если (OldCDO == LoadClass->GetDefaultObject(false))
2148         Вызывает LoadClass->SetDefaultObject(CDO)
```

<a id="sym-1238816"></a>

## FLinkerLoad::FinalizeBlueprint::__anon7302bcad0902

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2105 · function

```
FLinkerLoad::FinalizeBlueprint::__anon7302bcad0902(UObject* Obj)
```

Лямбда AST · строки 2105–2105

```
2105 Захват лямбды — [LoadClass]
2105 Возвращает Obj->GetOutermost() == LoadClass->GetOutermost()
```

<a id="sym-1238817"></a>

## FLinkerLoad::ResolveDeferredExports

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2156 · function

```
void FLinkerLoad::ResolveDeferredExports(UClass * LoadClass)
```

AST · строки 2156–2413

```
2158 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2159   Если (!IsBlueprintFinalizationPending())
2161     Завершает вызов без значения
2164   Вызывает DEFERRED_DEPENDENCY_CHECK(DeferredCDOIndex != INDEX_NONE || bForceBlueprintFinalization)
2168   Если (DeferredCDOIndex != INDEX_NONE)
2170     Если (ULinkerPlaceholderExportObject* PlaceholderExport = Cast<ULinkerPlaceholderExportObject>(ExportMap[DeferredCDOIndex].Object))
2172       Вызывает LoadClass->SetDefaultObject(nullptr)
2173       Вызывает PlaceholderExport->SetLinker(nullptr, INDEX_NONE)
2174       Вызывает ExportMap[DeferredCDOIndex].ResetObject()
2175       Объявляет — UObject* ExportObj = CreateExport(DeferredCDOIndex);
2177       Вызывает PlaceholderExport->ResolveAllPlaceholderReferences(ExportObj)
2178       Вызывает ResolvedDeferredSubobjects(PlaceholderExport)
2179       Вызывает PlaceholderExport->MarkAsGarbage()
2181       Вызывает DEFERRED_DEPENDENCY_CHECK(LoadClass->GetDefaultObject(false) == ExportObj)
2185   Объявляет — UObject* BlueprintCDO = DeferredCDOIndex != INDEX_NONE ? ToRawPtr(ExportMap[DeferredCDOIndex].Object) : LoadClass->GetDefaultObject(false);
2186   Вызывает DEFERRED_DEPENDENCY_CHECK(BlueprintCDO != nullptr)
2188   Объявляет — TArray<int32> DeferredTemplateObjects;
2190   Если (!FBlueprintSupport::IsDeferredExportCreationDisabled())
2192     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2193       Объявляет — auto IsPlaceholderReferenced = [](ULinkerPlaceholderExportObject* ExportPlaceholder)->bool { UObject* PlaceholderObj = ExportPlaceholder; FReferencerInformationList UnresolvedReferences; bool bIsReferenced = IsReferenced(PlaceholderObj, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, /*bCheckSubObjects =*/false, &UnresolvedReferences); if (bIsReferenced && IsAsyncLoading()) { // if we're async loading, then we assume a single external // reference belongs to FAsyncObjectsReferencer, which is allowable bIsReferenced = (UnresolvedReferences.ExternalReferences.Num() != 1) || (UnresolvedReferences.InternalReferences.Num() > 0); } return bIsReferenced; };
2219     Обновляет LoadFlags операцией |= с LOAD_ResolvingDeferredExports
2221     Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num() && IsBlueprintFinalizationPending(); ++ExportIndex)
2223       Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2224       Если (ULinkerPlaceholderExportObject* PlaceholderExport = Cast<ULinkerPlaceholderExportObject>(Export.Object))
2226         Если (Export.ClassIndex.IsExport())
2228           Вызывает DeferredTemplateObjects.Push(ExportIndex)
2229           Переходит к следующей итерации — continue;
2232         Если (PlaceholderExport->IsDeferredSubobject())
2234           Переходит к следующей итерации — continue;
2237         Объявляет — UClass* ExportClass = GetExportLoadClass(ExportIndex);
2244         Если (ExportClass != nullptr)
2246           Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2247             Вызывает DEFERRED_DEPENDENCY_CHECK(!ExportClass->HasAnyClassFlags(CLASS_Intrinsic) && ExportClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2248             Объявляет — FLinkerLoad* ClassLinker = ExportClass->GetLinker();
2249             Вызывает DEFERRED_DEPENDENCY_CHECK((ClassLinker != nullptr) && (ClassLinker != this))
2252           Объявляет — FScopedResolvingExportTracker ForceRegenGuard(this, ExportIndex);
2255           Вызывает ForceRegenerateClass(ExportClass)
2257           Если (PlaceholderExport != Export.Object)
2259             Вызывает DEFERRED_DEPENDENCY_CHECK( !IsPlaceholderReferenced(PlaceholderExport) )
2260             Переходит к следующей итерации — continue;
2265         Вызывает PlaceholderExport->SetLinker(nullptr, INDEX_NONE)
2266         Вызывает Export.ResetObject()
2267         Объявляет — UObject* ExportObj = CreateExport(ExportIndex);
2273         Вызывает PlaceholderExport->ResolveAllPlaceholderReferences(ExportObj)
2275         Вызывает ResolvedDeferredSubobjects(PlaceholderExport)
2277         Вызывает PlaceholderExport->MarkAsGarbage()
2281         Если (ExportObj != nullptr)
2283           Вызывает Preload(ExportObj)
2285         Вызывает DEFERRED_DEPENDENCY_CHECK( !IsPlaceholderReferenced(PlaceholderExport) )
2289     Обновляет LoadFlags операцией &= с ~LOAD_ResolvingDeferredExports
2292   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2296     Вызывает FResolvingExportTracker::Get().FlagFullExportResolvePassComplete(this)
2303   Если (IsBlueprintFinalizationPending())
2308     Если (DeferredCDOIndex != INDEX_NONE)
2310       Объявляет — const EObjectFlags OldFlags = BlueprintCDO->GetFlags();
2311       Вызывает BlueprintCDO->ClearFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects)
2312       Вызывает BlueprintCDO->SetLinker(this, DeferredCDOIndex, /*bShouldDetatchExisting =*/false)
2313       Вызывает BlueprintCDO->SetFlags(OldFlags)
2316     Вызывает DEFERRED_DEPENDENCY_CHECK(BlueprintCDO->GetClass() == LoadClass)
2328     Вызывает Preload(BlueprintCDO)
2334     Цикл — for (int32 ExportIndex = 0; ExportIndex < ExportMap.Num(); ++ExportIndex)
2336       Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2337       Объявляет — FPackageIndex CheckOuterIndex = Export.OuterIndex;
2338       Объявляет — bool bInsideCDO = false;
2339       Цикл с условием — while (CheckOuterIndex.IsExport())
2341         Объявляет — int32 OuterExportIndex = CheckOuterIndex.ToExport();
2342         Если (OuterExportIndex == DeferredCDOIndex)
2344           Записывает в bInsideCDO значение true
2345           Выходит из ближайшего цикла или switch — break;
2347         Иначе
2350           Записывает в CheckOuterIndex значение ExportMap[OuterExportIndex].OuterIndex
2354       Если (bInsideCDO)
2356         Если (Export.Object == nullptr)
2358           Вызывает CreateExport(ExportIndex)
2363         Если (Export.Object)
2365           Вызывает Preload(Export.Object)
2372     Объявляет — TGuardValue<int32> ClearDeferredCDOToPreventDeferExportCreation(DeferredCDOIndex, INDEX_NONE);
2373     Перебор — for(int32 ExportIndex : DeferredTemplateObjects)
2375       Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2376       Объявляет — ULinkerPlaceholderExportObject* PlaceholderExport = Cast<ULinkerPlaceholderExportObject>(Export.Object);
2377       Если (ensure(PlaceholderExport) && !PlaceholderExport->IsMarkedResolved())
2380         Вызывает PlaceholderExport->SetLinker(nullptr, INDEX_NONE)
2381         Вызывает Export.ResetObject()
2382         Объявляет — UObject* ExportObj = CreateExport(ExportIndex);
2384         Вызывает PlaceholderExport->ResolveAllPlaceholderReferences(ExportObj)
2385         Вызывает ResolvedDeferredSubobjects(PlaceholderExport)
2387         Вызывает PlaceholderExport->MarkAsGarbage()
2388         Если (ExportObj != nullptr)
2390           Вызывает Preload(ExportObj)
2408     Вызывает FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype(BlueprintCDO)
2410     Вызывает DEFERRED_DEPENDENCY_CHECK(BlueprintCDO->HasAnyFlags(RF_LoadCompleted))
```

<a id="sym-1238818"></a>

## FLinkerLoad::ResolveDeferredExports::__anon7302bcad0a02

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2194 · function

```
bool FLinkerLoad::ResolveDeferredExports::__anon7302bcad0a02(ULinkerPlaceholderExportObject* ExportPlaceholder)
```

Лямбда AST · строки 2194–2207

```
2193 Захват лямбды — []
2195 Объявляет — UObject* PlaceholderObj = ExportPlaceholder;
2197 Объявляет — FReferencerInformationList UnresolvedReferences;
2198 Объявляет — bool bIsReferenced = IsReferenced(PlaceholderObj, GARBAGE_COLLECTION_KEEPFLAGS, EInternalObjectFlags_GarbageCollectionKeepFlags, /*bCheckSubObjects =*/false, &UnresolvedReferences);
2200 Если (bIsReferenced && IsAsyncLoading())
2204   Записывает в bIsReferenced значение (UnresolvedReferences.ExternalReferences.Num() != 1) || (UnresolvedReferences.InternalReferences.Num() > 0)
2206 Возвращает bIsReferenced
```

<a id="sym-1238819"></a>

## FLinkerLoad::ResolvePlaceholder

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2415 · function

```
void FLinkerLoad::ResolvePlaceholder(ULinkerPlaceholderExportObject * Placeholder)
```

AST · строки 2415–2437

```
2417 Объявляет — int32 ExportIndex = Placeholder->PackageIndex.ToExport();
2419 Вызывает Placeholder->SetLinker(nullptr, INDEX_NONE)
2421 Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2422 Записывает в Export.Object значение nullptr
2424 Объявляет — UObject* ReplacementObject = CreateExport(ExportIndex);
2425 Вызывает Placeholder->ResolveAllPlaceholderReferences(ReplacementObject)
2426 Вызывает Placeholder->MarkAsGarbage()
2429 Вызывает ResolvedDeferredSubobjects(Placeholder)
2433 Если (ReplacementObject != nullptr)
2435   Вызывает Preload(ReplacementObject)
```

<a id="sym-1238820"></a>

## FLinkerLoad::ResolvedDeferredSubobjects

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2439 · function

```
void FLinkerLoad::ResolvedDeferredSubobjects(ULinkerPlaceholderExportObject * OwningPlaceholder)
```

AST · строки 2439–2467

```
2441 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2442   Вызывает ensure(OwningPlaceholder->IsMarkedResolved())
2443   Перебор — for(ULinkerPlaceholderExportObject* PlaceholderSubobject : OwningPlaceholder->GetSubobjectPlaceholders() )
2445     Объявляет — int32 ExportIndex = PlaceholderSubobject->PackageIndex.ToExport();
2447     Вызывает PlaceholderSubobject->SetLinker(nullptr, INDEX_NONE)
2449     Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2451     Вызывает Export.ResetObject()
2453     Объявляет — UObject* ReplacementObject = CreateExport(ExportIndex);
2454     Вызывает PlaceholderSubobject->ResolveAllPlaceholderReferences(ReplacementObject)
2455     Вызывает PlaceholderSubobject->MarkAsGarbage()
2458     Вызывает ResolvedDeferredSubobjects(PlaceholderSubobject)
2461     Если (ReplacementObject != nullptr)
2463       Вызывает Preload(ReplacementObject)
```

<a id="sym-1238821"></a>

## FLinkerLoad::ForceBlueprintFinalization

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2469 · function

```
void FLinkerLoad::ForceBlueprintFinalization()
```

AST · строки 2469–2475

```
2471 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2472   Вызывает check(!bForceBlueprintFinalization)
2473   Записывает в bForceBlueprintFinalization значение true
```

<a id="sym-1238822"></a>

## FLinkerLoad::IsBlueprintFinalizationPending

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2477 · function

```
bool FLinkerLoad::IsBlueprintFinalizationPending() const
```

AST · строки 2477–2484

```
2479 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2480   Возвращает (DeferredCDOIndex != INDEX_NONE) || bForceBlueprintFinalization
2481   Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2482     Возвращает false
```

<a id="sym-1238823"></a>

## FLinkerLoad::ForceRegenerateClass

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2486 · function

```
bool FLinkerLoad::ForceRegenerateClass(UClass * ImportClass)
```

AST · строки 2486–2510

```
2488 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2489   Если (FLinkerLoad* ClassLinker = ImportClass->GetLinker())
2495     Вызывает Preload(ImportClass)
2496     Вызывает DEFERRED_DEPENDENCY_CHECK(ImportClass->HasAnyFlags(RF_LoadCompleted))
2498     Если (ClassLinker->HasUnresolvedDependencies())
2500       Вызывает ClassLinker->ResolveDeferredDependencies(ImportClass)
2502     Если (ClassLinker->IsBlueprintFinalizationPending())
2504       Вызывает ClassLinker->FinalizeBlueprint(ImportClass)
2506     Возвращает true
2509 Возвращает false
```

<a id="sym-1238824"></a>

## FLinkerLoad::IsExportBeingResolved

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2512 · function

```
bool FLinkerLoad::IsExportBeingResolved(int32 ExportIndex)
```

AST · строки 2512–2536

```
2514 Объявляет — FObjectExport& Export = ExportMap[ExportIndex];
2515 Объявляет — bool bIsExportClassBeingForceRegened = FResolvingExportTracker::Get().IsLinkerExportBeingResolved(this, ExportIndex);
2517 Объявляет — FPackageIndex OuterIndex = Export.OuterIndex;
2520 Цикл с условием — while (!bIsExportClassBeingForceRegened && OuterIndex.IsExport())
2522   Объявляет — int32 OuterExportIndex = OuterIndex.ToExport();
2523   Если (OuterExportIndex != INDEX_NONE)
2525     Объявляет — FObjectExport& OuterExport = ExportMap[OuterExportIndex];
2526     Обновляет bIsExportClassBeingForceRegened операцией |= с FResolvingExportTracker::Get().IsLinkerExportBeingResolved(this, OuterExportIndex)
2528     Записывает в OuterIndex значение OuterExport.OuterIndex
2530   Иначе
2532     Выходит из ближайшего цикла или switch — break;
2535 Возвращает bIsExportClassBeingForceRegened
```

<a id="sym-1238825"></a>

## FLinkerLoad::ResetDeferredLoadingState

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2538 · function

```
void FLinkerLoad::ResetDeferredLoadingState()
```

AST · строки 2538–2550

```
2540 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2541   Записывает в DeferredCDOIndex значение INDEX_NONE
2542   Записывает в bForceBlueprintFinalization значение false
2543   Вызывает ResolvingPlaceholderStack.Empty()
2544   Вызывает ImportPlaceholders.Empty()
2545   Обновляет LoadFlags операцией &= с ~(LOAD_DeferDependencyLoads)
2547   Вызывает FResolvingExportTracker::Get().Reset(this)
2548   Вызывает FUnresolvedStructTracker::Reset(this)
```

<a id="sym-1238826"></a>

## FLinkerLoad::HasPerformedFullExportResolvePass

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2552 · function

```
bool FLinkerLoad::HasPerformedFullExportResolvePass()
```

AST · строки 2552–2560

```
2554 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2555   Возвращает FResolvingExportTracker::Get().HasPerformedFullExportResolvePass(this)
2556   Ветка препроцессора — #else
2557     Возвращает false
```

<a id="sym-1238827"></a>

## FLinkerLoad::RequestPlaceholderValue

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2562 · function

```
UObject * FLinkerLoad::RequestPlaceholderValue(const FProperty * Property,const UClass * ObjectType,const TCHAR * ObjectPath)
```

AST · строки 2562–2633

```
2564 Ветка препроцессора — #if !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2565   Возвращает nullptr
2566   Ветка препроцессора — #else
2567     Объявляет — FLinkerPlaceholderBase* Placeholder = nullptr;
2569     Если (FBlueprintSupport::UseDeferredDependencyLoading() && (LoadFlags & LOAD_DeferDependencyLoads))
2571       Объявляет — const FName ObjId(ObjectPath);
2572       Если (FLinkerPlaceholderBase** PlaceholderPtr = ImportPlaceholders.Find(ObjId))
2574         Записывает в Placeholder значение *PlaceholderPtr
2580       Иначе
2580         Если (ObjectType->IsChildOf<UClass>())
2585           Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
2587             Если (ClassProperty->MetaClass)
2590               Объявляет — const UClass* ValueType = ClassProperty->MetaClass->GetClass();
2591               Если (const ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(ClassProperty->MetaClass))
2594                 Записывает в ValueType значение PlaceholderClass->DeferredObjectType.Get()
2597               Если (ValueType)
2599                 Вызывает checkf(ValueType->IsChildOf(ObjectType), TEXT("Requesting an import placeholder object for a class value type (%s) that is not a derivative of the required object type (%s)."), *ValueType->GetName(), *ObjectType->GetName())
2604                 Записывает в ObjectType значение ValueType
2609           Объявляет — const FStringView ObjectPathStr(ObjectPath);
2612           Если (!FPackageName::IsScriptPackage(ObjectPathStr) && ObjectType->HasAnyClassFlags(CLASS_NeedsDeferredDependencyLoading))
2614             Объявляет — FPackageIndex ImportIndex;
2616             Если (FindImport(ObjectPathStr, ImportIndex))
2618               Объявляет — const FStringView ObjectName = FPackageName::ObjectPathToObjectName(ObjectPathStr);
2620               Записывает в Placeholder значение MakeImportPlaceholder<ULinkerPlaceholderClass>(LinkerRoot, ObjectType, ObjectName.GetData(), ImportIndex.ToImport())
2621               Вызывает ImportPlaceholders.Add(ObjId, Placeholder)
2623             Иначе
2625               Вызывает UE_LOGF(LogBlueprintSupport, Error, "'%ls' was not found in the import table for package '%ls'.", ObjectPathStr.GetData(), *LinkerRoot->GetFullName())
2631     Возвращает Placeholder ? Placeholder->GetPlaceholderAsUObject() : nullptr
```

<a id="sym-1238828"></a>

## FLinkerLoad::FindImport

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2635 · function

```
UObject * FLinkerLoad::FindImport(UClass * ImportClass,UObject * ImportOuter,const TCHAR * Name)
```

AST · строки 2635–2639

```
2637 Объявляет — UObject* Result = StaticFindObject(ImportClass, ImportOuter, Name);
2638 Возвращает Result
```

<a id="sym-1238829"></a>

## FLinkerLoad::FindImportFast

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2641 · function

```
UObject * FLinkerLoad::FindImportFast(UClass * ImportClass,UObject * ImportOuter,FName Name,bool bFindObjectbyName)
```

AST · строки 2641–2654

```
2643 Объявляет — UObject* Result = nullptr;
2644 Если (!bFindObjectbyName)
2646   Записывает в Result значение StaticFindObjectFast(ImportClass, ImportOuter, Name, EFindObjectFlags::None)
2648 Иначе
2650   Записывает в Result значение StaticFindFirstObject(ImportClass, *Name.ToString(), EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous, ELogVerbosity::Warning, TEXT("FindImportFast"))
2653 Возвращает Result
```

<a id="sym-1238830"></a>

## UObject::IsInBlueprint

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2660 · function

```
bool UObject::IsInBlueprint() const
```

AST · строки 2660–2682

```
2664 Объявляет — const UObject* TestObject = this;
2665 Цикл с условием — while (TestObject)
2667   Объявляет — const UClass *ClassObject = dynamic_cast<const UClass*>(TestObject);
2668   Если (ClassObject && ClassObject->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2670     Возвращает true
2672   Иначе
2672     Если (TestObject->HasAnyFlags(RF_ClassDefaultObject) && TestObject->GetClass() && TestObject->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2676       Возвращает true
2678   Записывает в TestObject значение TestObject->GetOuter()
2681 Возвращает false
```

<a id="sym-1238831"></a>

## UObject::DestroyNonNativeProperties

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2684 · function

```
void UObject::DestroyNonNativeProperties()
```

AST · строки 2684–2710

```
2686 Если (HasAnyInternalFlags(EInternalObjectFlags::AutoRTFMConstructionAborted))
2690   Завершает вызов без значения
2694 Вызывает GetClass()->DestroyPersistentUberGraphFrame(this)
2696 Цикл — for (FProperty* P = GetClass()->DestructorLink; P; P = P->DestructorLinkNext)
2698   Если (!P->GetOwnerClass()->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
2701     Вызывает P->DestroyValue_InContainer(this)
2703   Иначе
2707     Вызывает P->FinishDestroy_InContainer(this)
```

<a id="sym-1238832"></a>

## FObjectInitializer::InitNonNativeProperty

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2716 · function

```
bool FObjectInitializer::InitNonNativeProperty(FProperty * Property,UObject * Data)
```

AST · строки 2716–2731

```
2718 Если (!Property->GetOwnerClass()->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
2720   Если (!Property->HasAnyPropertyFlags(CPF_ZeroConstructor))
2722     Вызывает Property->InitializeValue_InContainer(Data)
2724   Возвращает true
2726 Иначе
2729   Возвращает false
```

<a id="sym-1238833"></a>

## FDeferredInitializationTrackerBase::Add

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2737 · function

```
FObjectInitializer * FDeferredInitializationTrackerBase::Add(const UObject * InitDependency,const FObjectInitializer & DeferringInitializer)
```

AST · строки 2737–2753

```
2739 Объявляет — FObjectInitializer* DeferredInitializerCopy = nullptr;
2741 Вызывает DEFERRED_DEPENDENCY_CHECK(InitDependency)
2742 Если (InitDependency)
2744   Объявляет — UObject* InstanceObj = DeferringInitializer.GetObj();
2745   Вызывает ArchetypeInstanceMap.AddUnique(InitDependency, InstanceObj)
2747   Вызывает DEFERRED_DEPENDENCY_CHECK(DeferredInitializers.Find(InstanceObj) == nullptr)
2750   Записывает в DeferredInitializerCopy значение &DeferredInitializers.Add(InstanceObj, DeferringInitializer)
2752 Возвращает DeferredInitializerCopy
```

<a id="sym-1238834"></a>

## FDeferredInitializationTrackerBase::ResolveArchetypeInstances

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2755 · function

```
void FDeferredInitializationTrackerBase::ResolveArchetypeInstances(UObject * InitDependency)
```

AST · строки 2755–2777

```
2757 Объявляет — TArray<UObject*> ArchetypeInstances;
2758 Вызывает ArchetypeInstanceMap.MultiFind(InitDependency, ArchetypeInstances)
2760 Перебор — for (UObject* Instance : ArchetypeInstances)
2762   Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingObjects.Contains(Instance) == false)
2763   Вызывает ResolvingObjects.Push(Instance)
2765   Если (ResolveDeferredInitialization(InitDependency, Instance))
2769     Вызывает PreloadDeferredDependents(Instance)
2772   Вызывает DEFERRED_DEPENDENCY_CHECK(ResolvingObjects.Top() == Instance)
2773   Вызывает ResolvingObjects.Pop()
2776 Вызывает ArchetypeInstanceMap.Remove(InitDependency)
```

<a id="sym-1238835"></a>

## FDeferredInitializationTrackerBase::IsInitializationDeferred

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2779 · function

```
bool FDeferredInitializationTrackerBase::IsInitializationDeferred(const UObject * Object) const
```

Возвращает результат DeferredInitializers.Contains с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2779–2782

```
2781 Возвращает DeferredInitializers.Contains(Object)
```

<a id="sym-1238836"></a>

## FDeferredInitializationTrackerBase::DeferPreload

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2784 · function

```
bool FDeferredInitializationTrackerBase::DeferPreload(UObject * Object)
```

AST · строки 2784–2792

```
2786 Объявляет — const bool bDeferPreload = IsInitializationDeferred(Object);
2787 Если (bDeferPreload && !IsResolving(Object))
2789   Вызывает DeferredPreloads.AddUnique(Object, Object)
2791 Возвращает bDeferPreload
```

<a id="sym-1238837"></a>

## FDeferredInitializationTrackerBase::IsResolving

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2794 · function

```
bool FDeferredInitializationTrackerBase::IsResolving(UObject * ArchetypeInstance) const
```

Возвращает результат ResolvingObjects.Contains с аргументами ArchetypeInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2794–2797

```
2796 Возвращает ResolvingObjects.Contains(ArchetypeInstance)
```

<a id="sym-1238838"></a>

## FDeferredInitializationTrackerBase::ResolveDeferredInitialization

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2799 · function

```
bool FDeferredInitializationTrackerBase::ResolveDeferredInitialization(UObject *,UObject * ArchetypeInstance)
```

AST · строки 2799–2811

```
2801 Если (FObjectInitializer* DeferredInitializer = DeferredInitializers.Find(ArchetypeInstance))
2805   Вызывает FScriptIntegrationObjectHelper::PostConstructInitObject(*DeferredInitializer)
2807   Вызывает DeferredInitializers.Remove(ArchetypeInstance)
2810 Возвращает true
```

<a id="sym-1238839"></a>

## FDeferredInitializationTrackerBase::PreloadDeferredDependents

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2813 · function

```
void FDeferredInitializationTrackerBase::PreloadDeferredDependents(UObject * ArchetypeInstance)
```

AST · строки 2813–2829

```
2815 Объявляет — TArray<UObject*> ObjsToPreload;
2816 Вызывает DeferredPreloads.MultiFind(ArchetypeInstance, ObjsToPreload)
2818 Перебор — for (UObject* Object : ObjsToPreload)
2820   Объявляет — FLinkerLoad* Linker = Object->GetLinker();
2821   Вызывает DEFERRED_DEPENDENCY_CHECK(Linker != nullptr)
2822   Если (Linker)
2824     Вызывает Linker->Preload(Object)
2828 Вызывает DeferredPreloads.Remove(ArchetypeInstance)
```

<a id="sym-1238840"></a>

## FDeferredCdoInitializationTracker::DeferPreload

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2835 · function

```
bool FDeferredCdoInitializationTracker::DeferPreload(UObject * Object)
```

AST · строки 2835–2898

```
2837 Объявляет — bool bDeferPostload = false;
2839 Если (Object->HasAnyFlags(RF_ClassDefaultObject))
2844   Записывает в bDeferPostload значение !IsResolving(Object) && IsInitializationDeferred(Object)
2846 Иначе
2848   Объявляет — auto ShouldDeferSubObjectPreload = [this, Object](UObject* OwnerObject)->bool { if (IsInitializationDeferred(OwnerObject)) { const bool bDeferSubObjPostload = !IsResolving(OwnerObject); if (bDeferSubObjPostload) { DeferredPreloads.AddUnique(OwnerObject, Object); } return bDeferSubObjPostload; } #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS else if (OwnerObject) { UObject* OwnerClass = OwnerObject->GetClass(); for (auto& DeferredCdo : DeferredInitializers) { // we used to index these by class, so to ensure the same behavior validate // our assumption that we can use the CDO object itself as the key (and that // using the class wouldn't find a match instead) DEFERRED_DEPENDENCY_CHECK(DeferredCdo.Key->GetClass() != OwnerClass); } } #endif // USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS return false; };
2875   Если (Object->HasAnyFlags(RF_DefaultSubObject))
2877     Объявляет — UObject* SubObjOuter = Object->GetOuter();
2884     Записывает в bDeferPostload значение ShouldDeferSubObjectPreload(SubObjOuter)
2886   Иначе
2886     Если (Object->HasAnyFlags(RF_InheritableComponentTemplate))
2888       Объявляет — UClass* OwningClass = Cast<UClass>(Object->GetOuter());
2890       Вызывает DEFERRED_DEPENDENCY_CHECK(OwningClass && OwningClass->GetDefaultObject(false))
2891       Если (OwningClass)
2893         Записывает в bDeferPostload значение ShouldDeferSubObjectPreload(OwningClass->GetDefaultObject(false))
2897 Возвращает bDeferPostload
```

<a id="sym-1238841"></a>

## FDeferredCdoInitializationTracker::DeferPreload::__anon7302bcad0b02

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2849 · function

```
bool FDeferredCdoInitializationTracker::DeferPreload::__anon7302bcad0b02(UObject* OwnerObject)
```

Лямбда AST · строки 2849–2873

```
2848 Захват лямбды — [this, Object]
2850 Если (IsInitializationDeferred(OwnerObject))
2852   Объявляет — const bool bDeferSubObjPostload = !IsResolving(OwnerObject);
2853   Если (bDeferSubObjPostload)
2855     Вызывает DeferredPreloads.AddUnique(OwnerObject, Object)
2857   Возвращает bDeferSubObjPostload
2859 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
2860   Вложенное определение — else if (OwnerObject)
2872 Возвращает false
```

<a id="sym-1238842"></a>

## FDeferredSubObjInitializationTracker::ResolveDeferredInitialization

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2904 · function

```
bool FDeferredSubObjInitializationTracker::ResolveDeferredInitialization(UObject * ResolvingObject,UObject * ArchetypeInstance)
```

AST · строки 2904–2945

```
2906 Объявляет — bool bInitializerRan = false;
2910 Если (ResolvingObject->HasAnyFlags(RF_ClassDefaultObject))
2912   Если (FObjectInitializer* DeferredInitializer = DeferredInitializers.Find(ArchetypeInstance))
2914     Объявляет — UObject* Archetype = DeferredInitializer->GetArchetype();
2919     Если (ArchetypeInstance->HasAnyFlags(RF_ClassDefaultObject))
2921       Записывает в Archetype значение UObject::GetArchetypeFromRequiredInfo(ArchetypeInstance->GetClass(), ArchetypeInstance->GetOuter(), ArchetypeInstance->GetFName(), ArchetypeInstance->GetFlags())
2924     Объявляет — const bool bArchetypeLoadPending = Archetype && (Archetype->HasAnyFlags(RF_NeedLoad) || (Archetype->HasAnyFlags(RF_WasLoaded) && !Archetype->HasAnyFlags(RF_LoadCompleted)));
2927     Если (bArchetypeLoadPending)
2930       Вызывает ArchetypeInstanceMap.Add(Archetype, ArchetypeInstance)
2933     Иначе
2935       Записывает в bInitializerRan значение FDeferredInitializationTrackerBase::ResolveDeferredInitialization(ResolvingObject, ArchetypeInstance)
2939 Иначе
2941   Записывает в bInitializerRan значение FDeferredInitializationTrackerBase::ResolveDeferredInitialization(ResolvingObject, ArchetypeInstance)
2944 Возвращает bInitializerRan
```

<a id="sym-1238843"></a>

## FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2951 · function

```
FObjectInitializer * FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded(const FObjectInitializer & DeferringInitializer)
```

AST · строки 2951–3072

```
2953 Объявляет — FObjectInitializer* DeferredInitializerCopy = nullptr;
2955 Объявляет — UObject* TargetObj = DeferringInitializer.GetObj();
2956 Если (TargetObj)
2958   Объявляет — auto IsSuperCdoReadyToBeCopied = [](FDeferredCdoInitializationTracker& InCdoInitDeferalSys, const UClass* LoadClass, const UObject* SuperCDO)->bool { // RF_WasLoaded indicates that this Super was loaded from disk (and hasn't been regenerated on load) // regenerated CDOs will not have the RF_LoadCompleted const bool bSuperCdoLoadPending = InCdoInitDeferalSys.IsInitializationDeferred(SuperCDO) || SuperCDO->HasAnyFlags(RF_NeedLoad) || (SuperCDO->HasAnyFlags(RF_WasLoaded) && !SuperCDO->HasAnyFlags(RF_LoadCompleted)); if (bSuperCdoLoadPending) { const FLinkerLoad* ObjLinker = LoadClass->GetLinker(); const bool bIsBpClassSerializing = ObjLinker && (ObjLinker->LoadFlags & LOAD_DeferDependencyLoads); const bool bIsResolvingDeferredObjs = LoadClass->HasAnyFlags(RF_LoadCompleted) && ObjLinker && ObjLinker->IsBlueprintFinalizationPending(); DEFERRED_DEPENDENCY_CHECK(bIsBpClassSerializing || bIsResolvingDeferredObjs); return !bIsBpClassSerializing && !bIsResolvingDeferredObjs; } return true; };
2978   Объявляет — auto IsObjectLoadPending = [](const UObject* InObject) { return InObject && (InObject->HasAnyFlags(RF_NeedLoad) || (InObject->HasAnyFlags(RF_WasLoaded) && !InObject->HasAnyFlags(RF_LoadCompleted))); };
2984   Объявляет — const bool bIsCDO = TargetObj->HasAnyFlags(RF_ClassDefaultObject);
2985   Если (bIsCDO)
2987     Объявляет — const UClass* CdoClass = DeferringInitializer.GetClass();
2988     Объявляет — UClass* SuperClass = CdoClass->GetSuperClass();
2990     Если (!CdoClass->IsNative() && !SuperClass->IsNative())
2992       Вызывает DEFERRED_DEPENDENCY_CHECK(CdoClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2993       Вызывает DEFERRED_DEPENDENCY_CHECK(SuperClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
2995       Объявляет — const UObject* SuperCDO = DeferringInitializer.GetArchetype();
2996       Вызывает DEFERRED_DEPENDENCY_CHECK(SuperCDO && SuperCDO->HasAnyFlags(RF_ClassDefaultObject))
2998       Записывает в SuperClass значение SuperCDO->GetClass()
3000       Объявляет — FDeferredCdoInitializationTracker& CdoInitDeferalSys = FDeferredCdoInitializationTracker::Get();
3001       Если (!IsSuperCdoReadyToBeCopied(CdoInitDeferalSys, CdoClass, SuperCDO))
3003         Записывает в DeferredInitializerCopy значение CdoInitDeferalSys.Add(SuperCDO, DeferringInitializer)
3012   Иначе
3012     Если (TargetObj->HasAnyFlags(RF_InheritableComponentTemplate))
3014       Объявляет — const UClass* OwnerClass = Cast<UClass>(TargetObj->GetOuter());
3015       Вызывает DEFERRED_DEPENDENCY_CHECK(OwnerClass && OwnerClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
3016       Объявляет — const UClass* SuperClass = OwnerClass->GetSuperClass();
3018       Если (SuperClass && !SuperClass->IsNative())
3025         Объявляет — const UObject* SuperCDO = SuperClass->GetDefaultObject(false);
3026         Объявляет — FDeferredCdoInitializationTracker& CdoInitDeferalSys = FDeferredCdoInitializationTracker::Get();
3027         Если (!IsSuperCdoReadyToBeCopied(CdoInitDeferalSys, OwnerClass, SuperCDO))
3029           Объявляет — FDeferredSubObjInitializationTracker& SubObjInitDeferalSys = FDeferredSubObjInitializationTracker::Get();
3030           Записывает в DeferredInitializerCopy значение SubObjInitDeferalSys.Add(SuperCDO, DeferringInitializer)
3035       Если (!DeferredInitializerCopy)
3037         Объявляет — UObject* Archetype = DeferringInitializer.GetArchetype();
3038         Если (IsObjectLoadPending(Archetype))
3040           Объявляет — FDeferredSubObjInitializationTracker& SubObjInitDeferalSys = FDeferredSubObjInitializationTracker::Get();
3041           Записывает в DeferredInitializerCopy значение SubObjInitDeferalSys.Add(Archetype, DeferringInitializer)
3045     Иначе
3045       Если (TargetObj->HasAnyFlags(RF_DefaultSubObject))
3052         Объявляет — const UClass* SubobjectClass = TargetObj->GetClass();
3053         Если (ensure(SubobjectClass) && !SubobjectClass->IsNative())
3055           Вызывает DEFERRED_DEPENDENCY_CHECK(SubobjectClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
3059           Объявляет — UObject* SubobjectCDO = SubobjectClass->GetDefaultObject(false);
3060           Вызывает DEFERRED_DEPENDENCY_CHECK(SubobjectCDO && SubobjectCDO->HasAnyFlags(RF_ClassDefaultObject))
3062           Если (IsObjectLoadPending(SubobjectCDO))
3064             Объявляет — FDeferredSubObjInitializationTracker& SubObjInitDeferalSys = FDeferredSubObjInitializationTracker::Get();
3065             Записывает в DeferredInitializerCopy значение SubObjInitDeferalSys.Add(SubobjectCDO, DeferringInitializer)
3071 Возвращает DeferredInitializerCopy
```

<a id="sym-1238844"></a>

## FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded::__anon7302bcad0c02

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2959 · function

```
bool FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded::__anon7302bcad0c02(FDeferredCdoInitializationTracker& InCdoInitDeferalSys, const UClass* LoadClass, const UObject* SuperCDO)
```

Лямбда AST · строки 2959–2976

```
2958 Захват лямбды — []
2962 Объявляет — const bool bSuperCdoLoadPending = InCdoInitDeferalSys.IsInitializationDeferred(SuperCDO) || SuperCDO->HasAnyFlags(RF_NeedLoad) || (SuperCDO->HasAnyFlags(RF_WasLoaded) && !SuperCDO->HasAnyFlags(RF_LoadCompleted));
2965 Если (bSuperCdoLoadPending)
2967   Объявляет — const FLinkerLoad* ObjLinker = LoadClass->GetLinker();
2968   Объявляет — const bool bIsBpClassSerializing = ObjLinker && (ObjLinker->LoadFlags & LOAD_DeferDependencyLoads);
2969   Объявляет — const bool bIsResolvingDeferredObjs = LoadClass->HasAnyFlags(RF_LoadCompleted) && ObjLinker && ObjLinker->IsBlueprintFinalizationPending();
2972   Вызывает DEFERRED_DEPENDENCY_CHECK(bIsBpClassSerializing || bIsResolvingDeferredObjs)
2973   Возвращает !bIsBpClassSerializing && !bIsResolvingDeferredObjs
2975 Возвращает true
```

<a id="sym-1238845"></a>

## FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded::__anon7302bcad0d02

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 2979 · function

```
FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded::__anon7302bcad0d02(const UObject* InObject)
```

Лямбда AST · строки 2979–2982

```
2978 Захват лямбды — []
2980 Возвращает InObject && (InObject->HasAnyFlags(RF_NeedLoad) || (InObject->HasAnyFlags(RF_WasLoaded) && !InObject->HasAnyFlags(RF_LoadCompleted)))
```

<a id="sym-1238846"></a>

## FDeferredObjInitializationHelper::DeferObjectPreload

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 3074 · function

```
bool FDeferredObjInitializationHelper::DeferObjectPreload(UObject * Object)
```

AST · строки 3074–3077

```
3076 Возвращает FDeferredCdoInitializationTracker::Get().DeferPreload(Object) || FDeferredSubObjInitializationTracker::Get().DeferPreload(Object)
```

<a id="sym-1238847"></a>

## FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 3079 · function

```
void FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype(UObject * Archetype)
```

AST · строки 3079–3114

```
3081 Объявляет — FDeferredCdoInitializationTracker& DeferredCdoTracker = FDeferredCdoInitializationTracker::Get();
3082 Объявляет — FDeferredSubObjInitializationTracker& DeferredSubObjTracker = FDeferredSubObjInitializationTracker::Get();
3084 Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
3085   Если (Archetype->HasAnyFlags(RF_ClassDefaultObject))
3089     Объявляет — auto IsDeferredByClass = [Archetype](const TMultiMap<const UObject*, UObject*>& ArchetypeMap)->bool { for (auto& DeferredObj : ArchetypeMap) { if (DeferredObj.Key->GetClass() == Archetype->GetClass()) { return true; } } return false; };
3101     Если (!DeferredCdoTracker.ArchetypeInstanceMap.Contains(Archetype))
3103       Вызывает DEFERRED_DEPENDENCY_CHECK(IsDeferredByClass(DeferredCdoTracker.ArchetypeInstanceMap) == false)
3105     Если (!DeferredSubObjTracker.ArchetypeInstanceMap.Contains(Archetype))
3107       Вызывает DEFERRED_DEPENDENCY_CHECK(IsDeferredByClass(DeferredSubObjTracker.ArchetypeInstanceMap) == false)
3112 Вызывает DeferredCdoTracker.ResolveArchetypeInstances(Archetype)
3113 Вызывает DeferredSubObjTracker.ResolveArchetypeInstances(Archetype)
```

<a id="sym-1238848"></a>

## FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype::__anon7302bcad0e02

Source/Runtime/CoreUObject/Private/Blueprint/BlueprintSupport.cpp, строка 3090 · function

```
bool FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype::__anon7302bcad0e02(const TMultiMap<const UObject*, UObject*>& ArchetypeMap)
```

Лямбда AST · строки 3090–3099

```
3089 Захват лямбды — [Archetype]
3091 Перебор — for (auto& DeferredObj : ArchetypeMap)
3093   Если (DeferredObj.Key->GetClass() == Archetype->GetClass())
3095     Возвращает true
3098 Возвращает false
```

<a id="sym-1238849"></a>

## UE::Cook::FBuildResultDependenciesMap::Add

Source/Runtime/CoreUObject/Private/Cooker/BuildResultDependenciesMap.cpp, строка 14 · function

```
void UE::Cook::FBuildResultDependenciesMap::Add(FName Name,UE::Cook::FCookDependency CookDependency)
```

AST · строки 14–17

```
16 Вызывает FindOrAdd(Name).Add(MoveTemp(CookDependency))
```

<a id="sym-1238850"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Private/Cooker/BuildResultDependenciesMap.cpp, строка 19 · function

```
void UE::Cook::FBuildResultDependenciesMap::Append(FName Name,TArray<UE::Cook::FCookDependency> CookDependencies)
```

AST · строки 19–22

```
21 Вызывает FindOrAdd(Name).Append(MoveTemp(CookDependencies))
```

<a id="sym-1238851"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Private/Cooker/BuildResultDependenciesMap.cpp, строка 24 · function

```
void UE::Cook::FBuildResultDependenciesMap::Append(const FBuildResultDependenciesMap & Other)
```

AST · строки 24–30

```
26 Перебор — for (const TPair<FName, TArray<FCookDependency>>& Pair: Other)
28   Вызывает FindOrAdd(Pair.Key).Append(Pair.Value)
```

<a id="sym-1238852"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Private/Cooker/BuildResultDependenciesMap.cpp, строка 32 · function

```
void UE::Cook::FBuildResultDependenciesMap::Append(FBuildResultDependenciesMap && Other)
```

AST · строки 32–38

```
34 Перебор — for (TPair<FName, TArray<FCookDependency>>& Pair : Other)
36   Вызывает FindOrAdd(Pair.Key).Append(MoveTemp(Pair.Value))
```

<a id="sym-1238853"></a>

## UE::Cook::FConsoleVariableData::FConsoleVariableData

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 16 · function

```
UE::Cook::FConsoleVariableData::FConsoleVariableData()
```

AST · строки 16–20

```
17 Инициализирует — : VariableName() , TargetPlatform(nullptr) , bFallbackToNonPlatformValue(false)
20 Пустое тело функции.
```

<a id="sym-1238854"></a>

## UE::Cook::FConsoleVariableData::FConsoleVariableData

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 22 · function

```
UE::Cook::FConsoleVariableData::FConsoleVariableData(const FStringView & InVariableName,const ITargetPlatform * InTargetPlatform,bool bInFallbackToNonPlatformValue)
```

AST · строки 22–26

```
23 Инициализирует — : VariableName(InVariableName) , TargetPlatform(InTargetPlatform) , bFallbackToNonPlatformValue(bInFallbackToNonPlatformValue)
26 Пустое тело функции.
```

<a id="sym-1238855"></a>

## UE::Cook::FConsoleVariableData::Save

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 28 · function

```
void UE::Cook::FConsoleVariableData::Save(FCbWriter & Writer) const
```

AST · строки 28–44

```
30 Вызывает Writer.BeginArray()
31 Операция — Writer << VariableName
33 Объявляет — bool bHasTargetPlatform = TargetPlatform != nullptr;
34 Операция — Writer << bHasTargetPlatform
36 Если (bHasTargetPlatform)
38   Операция — Writer << TargetPlatform->PlatformName()
41 Операция — Writer << bFallbackToNonPlatformValue
43 Вызывает Writer.EndArray()
```

<a id="sym-1238856"></a>

## UE::Cook::FConsoleVariableData::TryLoad

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 46 · function

```
bool UE::Cook::FConsoleVariableData::TryLoad(FCbFieldView Value)
```

AST · строки 46–88

```
48 Если (!Value.IsArray())
50   Возвращает false
53 Объявляет — FCbFieldViewIterator ArrayIterator = Value.CreateViewIterator();
55 Если (!LoadFromCompactBinary(ArrayIterator++, VariableName))
57   Возвращает false
60 Объявляет — bool bHasTargetPlatform = false;
61 Если (!LoadFromCompactBinary(ArrayIterator++, bHasTargetPlatform))
63   Возвращает false
66 Если (bHasTargetPlatform)
68   Объявляет — FString TargetPlatformName;
69   Если (!LoadFromCompactBinary(ArrayIterator++, TargetPlatformName))
71     Возвращает false
74   Объявляет — ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager();
75   Записывает в TargetPlatform значение TargetPlatformManager->FindTargetPlatform(TargetPlatformName)
76   Если (!TargetPlatform)
78     Возвращает false
82 Если (!LoadFromCompactBinary(ArrayIterator++, bFallbackToNonPlatformValue))
84   Возвращает false
87 Возвращает true
```

<a id="sym-1238857"></a>

## UE::Cook::FConsoleVariableData::GetConsoleVariableName

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 90 · function

```
FStringView UE::Cook::FConsoleVariableData::GetConsoleVariableName() const
```

AST · строки 90–93

```
92 Возвращает VariableName
```

<a id="sym-1238858"></a>

## UE::Cook::FConsoleVariableData::TryResolveValue

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 95 · function

```
bool UE::Cook::FConsoleVariableData::TryResolveValue(FString & Value) const
```

AST · строки 95–135

```
97 Объявляет — IConsoleVariable* VariableInstance = IConsoleManager::Get().FindConsoleVariable(*VariableName, false);
98 Если (VariableInstance == nullptr)
100   Возвращает false
103 Если (TargetPlatform)
105   Объявляет — FName IniPlatformName = *TargetPlatform->IniPlatformName();
108   Объявляет — bool bHasPlaftormValue = VariableInstance->HasPlatformValueVariable(IniPlatformName);
109   Если (bHasPlaftormValue)
111     Если (const IConsoleVariable* PlatformCVar = VariableInstance->GetPlatformValueVariable(IniPlatformName).Get())
113       Записывает в Value значение PlatformCVar->GetString()
115     Иначе
117       Возвращает false
120   Иначе
120     Если (bFallbackToNonPlatformValue)
122       Записывает в Value значение VariableInstance->GetString()
124     Иначе
126       Возвращает false
129 Иначе
131   Записывает в Value значение VariableInstance->GetString()
134 Возвращает true
```

<a id="sym-1238859"></a>

## UE::Cook::FConsoleVariableData::operator <

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 137 · function

```
bool UE::Cook::FConsoleVariableData::operator <(const FConsoleVariableData & Other) const
```

AST · строки 137–168

```
139 Объявляет — int32 CompareResult = VariableName.Compare(Other.VariableName);
140 Если (CompareResult != 0)
142   Возвращает CompareResult < 0
145 Если (TargetPlatform != Other.TargetPlatform)
147   Если (!TargetPlatform)
149     Возвращает true
151   Иначе
151     Если (!Other.TargetPlatform)
153       Возвращает false
155     Иначе
157       Записывает в CompareResult значение TargetPlatform->PlatformName().Compare(Other.TargetPlatform->PlatformName())
158       Возвращает CompareResult < 0
162 Если (bFallbackToNonPlatformValue != Other.bFallbackToNonPlatformValue)
164   Возвращает bFallbackToNonPlatformValue
167 Возвращает false
```

<a id="sym-1238860"></a>

## UE::Cook::FConsoleVariableData::operator ==

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.cpp, строка 170 · function

```
bool UE::Cook::FConsoleVariableData::operator ==(const FConsoleVariableData & Other) const
```

AST · строки 170–173

```
172 Возвращает VariableName == Other.VariableName && TargetPlatform == Other.TargetPlatform && bFallbackToNonPlatformValue == Other.bFallbackToNonPlatformValue
```

<a id="sym-1238861"></a>

## UE::Cook::FConsoleVariableData::FConsoleVariableData

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 20 · prototype

```
UE::Cook::FConsoleVariableData::FConsoleVariableData()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238853)

<a id="sym-1238862"></a>

## UE::Cook::FConsoleVariableData::FConsoleVariableData

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 21 · prototype

```
UE::Cook::FConsoleVariableData::FConsoleVariableData(const FStringView & InVariableName,const ITargetPlatform * InTargetPlatform,bool bInFallbackToNonPlatformValue)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238854)

<a id="sym-1238863"></a>

## UE::Cook::FConsoleVariableData::Save

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 23 · prototype

```
void UE::Cook::FConsoleVariableData::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238855)

<a id="sym-1238864"></a>

## UE::Cook::FConsoleVariableData::TryLoad

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 24 · prototype

```
bool UE::Cook::FConsoleVariableData::TryLoad(FCbFieldView Value)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238856)

<a id="sym-1238865"></a>

## UE::Cook::FConsoleVariableData::GetConsoleVariableName

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 26 · prototype

```
FStringView UE::Cook::FConsoleVariableData::GetConsoleVariableName() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238857)

<a id="sym-1238866"></a>

## UE::Cook::FConsoleVariableData::TryResolveValue

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 28 · prototype

```
bool UE::Cook::FConsoleVariableData::TryResolveValue(FString & Value) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238858)

<a id="sym-1238867"></a>

## UE::Cook::FConsoleVariableData::operator <

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 30 · prototype

```
bool UE::Cook::FConsoleVariableData::operator <(const FConsoleVariableData & Other) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238859)

<a id="sym-1238868"></a>

## UE::Cook::FConsoleVariableData::operator ==

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 31 · prototype

```
bool UE::Cook::FConsoleVariableData::operator ==(const FConsoleVariableData & Other) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238860)

<a id="sym-1238869"></a>

## UE::Cook::operator <<

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 38 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const UE::Cook::FConsoleVariableData & Data)
```

Границы Ctags · строки 38–42

```
40 Вызывает Data.Save(Writer)
41 Возвращает Writer
```

<a id="sym-1238870"></a>

## UE::Cook::LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/Cooker/ConsoleVariableData.h, строка 44 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Value,UE::Cook::FConsoleVariableData & Data)
```

Возвращает результат Data.TryLoad с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Data.TryLoad(Value)
```

<a id="sym-1238871"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Cooker/CookArtifact.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCookArtifact,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1238872"></a>

## UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment

Source/Runtime/CoreUObject/Private/Cooker/CookArtifact.cpp, строка 15 · function

```
void UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment(FName Key,FCbObject Value,EFieldStorage InFieldStorage)
```

AST · строки 15–22

```
17 Вызывает UE_CLOG(Entries.ContainsByPredicate([&](const FEntry& E) { return E.Key == Key; }), LogCookArtifact, Error, TEXT("Key '%s' already exists in FAppendPackageMetaDataContext"), *Key.ToString())
18 Объявляет — FEntry& NewEntry = Entries.AddDefaulted_GetRef();
19 Записывает в NewEntry.Key значение Key
20 Записывает в NewEntry.Value значение Value
21 Записывает в NewEntry.FieldStorage значение InFieldStorage
```

<a id="sym-1238873"></a>

## UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment::__anon3d0a89430102

Source/Runtime/CoreUObject/Private/Cooker/CookArtifact.cpp, строка 17 · function

```
UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment::__anon3d0a89430102(const FEntry& E)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [&]
17 Возвращает E.Key == Key
```

<a id="sym-1238874"></a>

## UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp

Source/Runtime/CoreUObject/Private/Cooker/CookArtifact.cpp, строка 28 · function

```
void UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp(FName OpName,FCbObject Object)
```

AST · строки 28–34

```
30 Вызывает check(!Entries.ContainsByPredicate([&](const FEntry& E) { return E.Key == OpName; }))
31 Объявляет — FEntry& NewEntry = Entries.AddDefaulted_GetRef();
32 Записывает в NewEntry.Key значение OpName
33 Записывает в NewEntry.Value значение Object
```

<a id="sym-1238875"></a>

## UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp::__anon3d0a89430202

Source/Runtime/CoreUObject/Private/Cooker/CookArtifact.cpp, строка 30 · function

```
UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp::__anon3d0a89430202(const FEntry& E)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [&]
30 Возвращает E.Key == OpName
```

<a id="sym-1238876"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::FAddPackageDependenciesScope

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.cpp, строка 9 · function

```
UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::FAddPackageDependenciesScope()
```

AST · строки 9–13

```
10 Инициализирует — : bPreviousValue(bAddPackageDependenciesEnabled)
12 Записывает в bAddPackageDependenciesEnabled значение true
```

<a id="sym-1238877"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::~FAddPackageDependenciesScope

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.cpp, строка 15 · function

```
UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::~FAddPackageDependenciesScope()
```

Выполняет присваивание bAddPackageDependenciesEnabled из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bAddPackageDependenciesEnabled значение bPreviousValue
```

<a id="sym-1238878"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::GetAddPackageDependenciesEnabled

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.cpp, строка 20 · function

```
bool UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::GetAddPackageDependenciesEnabled()
```

AST · строки 20–23

```
22 Возвращает bAddPackageDependenciesEnabled
```

<a id="sym-1238879"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::FIgnoreScope

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.cpp, строка 9 · function

```
UE::CookAssetRegistryAccessTracker::FIgnoreScope::FIgnoreScope()
```

AST · строки 9–13

```
10 Инициализирует — : bPreviousValue(bIgnoreAccessTracker)
12 Записывает в bIgnoreAccessTracker значение true
```

<a id="sym-1238880"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::~FIgnoreScope

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.cpp, строка 15 · function

```
UE::CookAssetRegistryAccessTracker::FIgnoreScope::~FIgnoreScope()
```

Выполняет присваивание bIgnoreAccessTracker из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bIgnoreAccessTracker значение bPreviousValue
```

<a id="sym-1238881"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::ShouldIgnoreAccessTracker

Source/Runtime/CoreUObject/Private/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.cpp, строка 20 · function

```
bool UE::CookAssetRegistryAccessTracker::FIgnoreScope::ShouldIgnoreAccessTracker()
```

AST · строки 20–23

```
22 Возвращает bIgnoreAccessTracker
```

<a id="sym-1238882"></a>

## UE::Cook::Dependency::Private::GetCookDependencyFunctions

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 40 · prototype

```
const TMap<FName,FCookDependencyFunction> & UE::Cook::Dependency::Private::GetCookDependencyFunctions()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238925)

Комментарий исходника

```
Return the map from Name to function created by UE_COOK_DEPENDENCY_FUNCTION macros.
Initialized when first called and afterwards immutable
```

<a id="sym-1238883"></a>

## UE::Cook::LexToString

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 47 · function

```
const TCHAR * UE::Cook::LexToString(ECookDependency CookDependency)
```

AST · строки 47–64

```
49 Выбор ветви — switch (CookDependency)
51   Ветка ECookDependency::None
51     Возвращает TEXT("None")
52   Ветка ECookDependency::File
52     Возвращает TEXT("File")
53   Ветка ECookDependency::ConsoleVariable
53     Возвращает TEXT("ConsoleVariable")
54   Ветка ECookDependency::NativeClass
54     Возвращает TEXT("NativeClass")
55   Ветка ECookDependency::Function
55     Возвращает TEXT("Function")
56   Ветка ECookDependency::TransitiveBuild
56     Возвращает TEXT("TransitiveBuild")
57   Ветка ECookDependency::Package
57     Возвращает TEXT("Package")
58   Ветка ECookDependency::Config
58     Возвращает TEXT("Config")
59   Ветка ECookDependency::SettingsObject
59     Возвращает TEXT("SettingsObject")
60   Ветка ECookDependency::AssetRegistryQuery
60     Возвращает TEXT("AssetRegistryQuery")
61   Ветка ECookDependency::RedirectionTarget
61     Возвращает TEXT("RedirectionTarget")
62   Ветка default
62     Возвращает TEXT("Invalid")
```

<a id="sym-1238884"></a>

## UE::Cook::FCookDependency::File

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 83 · function

```
FCookDependency UE::Cook::FCookDependency::File(FStringView InFileName)
```

AST · строки 83–88

```
85 Объявляет — FCookDependency Result(ECookDependency::File);
86 Записывает в Result.StringData значение InFileName
87 Возвращает Result
```

<a id="sym-1238885"></a>

## UE::Cook::FCookDependency::Function

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 90 · function

```
FCookDependency UE::Cook::FCookDependency::Function(FName InFunctionName,FCbFieldIterator && InArgs)
```

AST · строки 90–97

```
92 Объявляет — FCookDependency Result(ECookDependency::Function);
93 Записывает в Result.FunctionData.Name значение InFunctionName
94 Записывает в Result.FunctionData.Args значение MoveTemp(InArgs)
95 Вызывает Result.FunctionData.Args.MakeRangeOwned()
96 Возвращает Result
```

<a id="sym-1238886"></a>

## UE::Cook::FCookDependency::TransitiveBuild

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 99 · function

```
FCookDependency UE::Cook::FCookDependency::TransitiveBuild(FName PackageName)
```

AST · строки 99–104

```
101 Объявляет — FCookDependency Result(ECookDependency::TransitiveBuild);
102 Записывает в Result.TransitiveBuildData.PackageName значение PackageName
103 Возвращает Result
```

<a id="sym-1238887"></a>

## UE::Cook::FCookDependency::TransitiveBuildAndRuntime

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 106 · function

```
FCookDependency UE::Cook::FCookDependency::TransitiveBuildAndRuntime(FName PackageName)
```

AST · строки 106–114

```
108 Объявляет — FCookDependency Result(ECookDependency::TransitiveBuild);
109 Записывает в Result.TransitiveBuildData.PackageName значение PackageName
110 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
111 Записывает в Result.TransitiveBuildData.bAlsoAddRuntimeDependency значение true
112 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
113 Возвращает Result
```

<a id="sym-1238888"></a>

## UE::Cook::FCookDependency::Package

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 116 · function

```
FCookDependency UE::Cook::FCookDependency::Package(FName PackageName)
```

AST · строки 116–121

```
118 Объявляет — FCookDependency Result(ECookDependency::Package);
119 Записывает в Result.NameData значение PackageName
120 Возвращает Result
```

<a id="sym-1238889"></a>

## UE::Cook::FCookDependency::ConsoleVariable

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 123 · function

```
FCookDependency UE::Cook::FCookDependency::ConsoleVariable(const FStringView & VariableName)
```

Возвращает результат FCookDependency::ConsoleVariable с аргументами VariableName, nullptr, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FCookDependency::ConsoleVariable(VariableName, nullptr, false)
```

<a id="sym-1238890"></a>

## UE::Cook::FCookDependency::ConsoleVariable

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 128 · function

```
FCookDependency UE::Cook::FCookDependency::ConsoleVariable(const FStringView & VariableName,const ITargetPlatform * TargetPlatform,bool bFallbackToNonPlatform)
```

AST · строки 128–133

```
130 Объявляет — FCookDependency Result(ECookDependency::ConsoleVariable);
131 Записывает в Result.ConsoleVariableData значение MakeUnique<FConsoleVariableData>(VariableName, TargetPlatform, bFallbackToNonPlatform)
132 Возвращает Result
```

<a id="sym-1238891"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 135 · function

```
FCookDependency UE::Cook::FCookDependency::Config(UE::ConfigAccessTracking::FConfigAccessData AccessData)
```

AST · строки 135–140

```
137 Объявляет — FCookDependency Result(ECookDependency::Config);
138 Вызывает Result.ConfigAccessData.Reset(new UE::ConfigAccessTracking::FConfigAccessData(MoveTemp(AccessData)))
139 Возвращает Result
```

<a id="sym-1238892"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 142 · function

```
FCookDependency UE::Cook::FCookDependency::Config(UE::ConfigAccessTracking::ELoadType LoadType,FName Platform,FName FileName,FName SectionName,FName ValueName)
```

AST · строки 142–149

```
145 Объявляет — FCookDependency Result(ECookDependency::Config);
146 Вызывает Result.ConfigAccessData.Reset(new UE::ConfigAccessTracking::FConfigAccessData( LoadType, Platform, FileName, SectionName, ValueName, nullptr /* RequestPlatform */))
148 Возвращает Result
```

<a id="sym-1238893"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 151 · function

```
FCookDependency UE::Cook::FCookDependency::Config(FName FileName,FName SectionName,FName ValueName)
```

Возвращает результат Config с аргументами UE::ConfigAccessTracking::ELoadType::ConfigSystem, NAME_None, FileName, SectionName, ValueName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–155

```
153 Возвращает Config(UE::ConfigAccessTracking::ELoadType::ConfigSystem, NAME_None, FileName, SectionName, ValueName)
```

<a id="sym-1238894"></a>

## UE::Cook::FCookDependency::SettingsObject

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 157 · function

```
FCookDependency UE::Cook::FCookDependency::SettingsObject(const UObject * InObject)
```

AST · строки 157–196

```
159 Объявляет — FCookDependency Result(ECookDependency::SettingsObject);
160 Если (InObject)
162   Объявляет — const UClass* Class = Cast<const UClass>(InObject);
163   Если (Class)
165     Записывает в InObject значение Class->GetDefaultObject()
167   Иначе
169     Записывает в Class значение InObject->GetClass()
172   Если (!InObject->IsRooted())
174     Вызывает UE_LOGF(LogCore, Error, "Invalid FCookDependency::SettingsObject(%ls). The object is not in the root set and may be garbage collected. " "FCookDependency keeps a raw pointer to SettingsObjects and does not support pointers to objects that are not in the root set. " "The dependency will be ignored.", *InObject->GetPathName())
176     Записывает в InObject значение nullptr
178   Иначе
180     Если (!Class->HasAnyClassFlags(CLASS_Config | CLASS_PerObjectConfig))
182       Вызывает UE_LOGF(LogCore, Error, "Invalid FCookDependency::SettingsObject(%ls). The object's class %ls is not a config class. CookDependency::SettingsObject only supports config classes. " "The dependency will be ignored.", *InObject->GetPathName(), *Class->GetPathName())
184       Записывает в InObject значение nullptr
186     Иначе
186       Если (!Class->HasAnyClassFlags(CLASS_PerObjectConfig) && InObject != Class->GetDefaultObject())
188         Вызывает UE_LOGF(LogCore, Error, "Invalid FCookDependency::SettingsObject(%ls). The object is not the ClassDefaultObject and its class %ls is not a per-object-config class. " "CookDependency::SettingsObject only supports the CDO or per-object-config objects. " "The dependency will be ignored.", *InObject->GetPathName(), *Class->GetPathName())
190         Записывает в InObject значение nullptr
194 Записывает в Result.ObjectPtr значение InObject
195 Возвращает Result
```

<a id="sym-1238895"></a>

## UE::Cook::FCookDependency::NativeClass

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 198 · function

```
FCookDependency UE::Cook::FCookDependency::NativeClass(const UClass * InClass)
```

AST · строки 198–213

```
200 Если (InClass)
202   Цикл с условием — while (!InClass->IsNative())
204     Записывает в InClass значение InClass->GetSuperClass()
205     Вызывает check(InClass)
207   Возвращает NativeClass(InClass->GetPathName())
209 Иначе
211   Возвращает NativeClass(FStringView())
```

<a id="sym-1238896"></a>

## UE::Cook::FCookDependency::NativeClass

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 215 · function

```
FCookDependency UE::Cook::FCookDependency::NativeClass(FStringView ClassPath)
```

AST · строки 215–220

```
217 Объявляет — FCookDependency Result(ECookDependency::NativeClass);
218 Записывает в Result.StringData значение ClassPath
219 Возвращает Result
```

<a id="sym-1238897"></a>

## UE::Cook::FCookDependency::AssetRegistryQuery

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 222 · function

```
FCookDependency UE::Cook::FCookDependency::AssetRegistryQuery(FARFilter Filter)
```

AST · строки 222–237

```
224 Объявляет — FCookDependency Result(ECookDependency::AssetRegistryQuery);
225 Вызывает Filter.SortForSaving()
226 Если (!Filter.bIncludeOnlyOnDiskAssets)
228   Вызывает UE_LOGF(LogCore, Warning, "An AssetRegistryQuery dependency has an ARFilter with bIncludeOnlyOnDiskAssets=false. " "This will create cookindeterminism since the packages in can vary between cooks. Caller should set bIncludeOnlyOnDiskAssets=true. " "For the recorded dependency we are forcing bIncludeOnlyOnDiskAssets=true. Callstack of the AssetRegistryQuery construction: " )
231   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
232   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
235 Записывает в Result.ARFilter значение MakeUnique<FARFilter>(MoveTemp(Filter))
236 Возвращает Result
```

<a id="sym-1238898"></a>

## UE::Cook::FCookDependency::RedirectionTarget

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 239 · function

```
FCookDependency UE::Cook::FCookDependency::RedirectionTarget(FName PackageName)
```

AST · строки 239–244

```
241 Объявляет — FCookDependency Result(ECookDependency::RedirectionTarget);
242 Записывает в Result.NameData значение PackageName
243 Возвращает Result
```

<a id="sym-1238899"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 246 · function

```
UE::Cook::FCookDependency::FCookDependency()
```

AST · строки 246–249

```
247 Инициализирует — : Type(ECookDependency::None) , HashedValue()
249 Пустое тело функции.
```

<a id="sym-1238900"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 251 · function

```
UE::Cook::FCookDependency::FCookDependency(ECookDependency InType)
```

AST · строки 251–256

```
252 Инициализирует — : Type(InType) , HashedValue()
255 Вызывает Construct()
```

<a id="sym-1238901"></a>

## UE::Cook::FCookDependency::~FCookDependency

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 258 · function

```
UE::Cook::FCookDependency::~FCookDependency()
```

Передаёт управление Destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Destruct()
```

<a id="sym-1238902"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 263 · function

```
UE::Cook::FCookDependency::FCookDependency(const FCookDependency & Other)
```

AST · строки 263–267

```
264 Инициализирует — : Type(ECookDependency::None)
266 Записывает в *this значение Other
```

<a id="sym-1238903"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 269 · function

```
UE::Cook::FCookDependency::FCookDependency(FCookDependency && Other)
```

AST · строки 269–273

```
270 Инициализирует — : Type(ECookDependency::None)
272 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1238904"></a>

## UE::Cook::FCookDependency::operator =

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 275 · function

```
FCookDependency & UE::Cook::FCookDependency::operator =(const FCookDependency & Other)
```

Границы Ctags · строки 275–320

```
277 Вызывает Destruct()
278 Записывает в Type значение Other.Type
279 Записывает в HashedValue значение Other.HashedValue
280 Вызывает Construct()
281 Выбор ветви — switch (Type)
283   Ветка ECookDependency::None
284     Выходит из ближайшего цикла или switch — break;
285   Ветка ECookDependency::File
286   Ветка ECookDependency::NativeClass
287     Записывает в StringData значение Other.StringData
288     Выходит из ближайшего цикла или switch — break;
289   Ветка ECookDependency::ConsoleVariable
290     Вызывает ConsoleVariableData.Reset(new FConsoleVariableData(*Other.ConsoleVariableData))
291     Выходит из ближайшего цикла или switch — break;
292   Ветка ECookDependency::Function
293     Записывает в FunctionData значение Other.FunctionData
294     Выходит из ближайшего цикла или switch — break;
295   Ветка ECookDependency::TransitiveBuild
296     Записывает в TransitiveBuildData значение Other.TransitiveBuildData
297     Выходит из ближайшего цикла или switch — break;
298   Ветка ECookDependency::Package
299     Записывает в NameData значение Other.NameData
300     Выходит из ближайшего цикла или switch — break;
301   Ветка ECookDependency::Config
302     Вызывает ConfigAccessData.Reset(Other.ConfigAccessData.IsValid() ? new UE::ConfigAccessTracking::FConfigAccessData(*Other.ConfigAccessData) : nullptr)
305     Выходит из ближайшего цикла или switch — break;
306   Ветка ECookDependency::SettingsObject
307     Записывает в ObjectPtr значение Other.ObjectPtr
308     Выходит из ближайшего цикла или switch — break;
309   Ветка ECookDependency::AssetRegistryQuery
310     Вызывает ARFilter.Reset(Other.ARFilter.IsValid() ? new FARFilter(*Other.ARFilter) : nullptr)
311     Выходит из ближайшего цикла или switch — break;
312   Ветка ECookDependency::RedirectionTarget
313     Записывает в NameData значение Other.NameData
314     Выходит из ближайшего цикла или switch — break;
315   Ветка default
316     Вызывает checkNoEntry()
317     Выходит из ближайшего цикла или switch — break;
319 Возвращает *this
```

<a id="sym-1238905"></a>

## UE::Cook::FCookDependency::operator =

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 322 · function

```
FCookDependency & UE::Cook::FCookDependency::operator =(FCookDependency && Other)
```

Границы Ctags · строки 322–365

```
324 Вызывает Destruct()
325 Записывает в Type значение Other.Type
326 Записывает в HashedValue значение Other.HashedValue
327 Вызывает Construct()
328 Выбор ветви — switch (Type)
330   Ветка ECookDependency::None
331     Выходит из ближайшего цикла или switch — break;
332   Ветка ECookDependency::File
333   Ветка ECookDependency::NativeClass
334     Записывает в StringData значение MoveTemp(Other.StringData)
335     Выходит из ближайшего цикла или switch — break;
336   Ветка ECookDependency::ConsoleVariable
337     Записывает в ConsoleVariableData значение MoveTemp(Other.ConsoleVariableData)
338     Выходит из ближайшего цикла или switch — break;
339   Ветка ECookDependency::Function
340     Записывает в FunctionData значение MoveTemp(Other.FunctionData)
341     Выходит из ближайшего цикла или switch — break;
342   Ветка ECookDependency::TransitiveBuild
343     Записывает в TransitiveBuildData значение MoveTemp(Other.TransitiveBuildData)
344     Выходит из ближайшего цикла или switch — break;
345   Ветка ECookDependency::Package
346     Записывает в NameData значение MoveTemp(Other.NameData)
347     Выходит из ближайшего цикла или switch — break;
348   Ветка ECookDependency::Config
349     Записывает в ConfigAccessData значение MoveTemp(Other.ConfigAccessData)
350     Выходит из ближайшего цикла или switch — break;
351   Ветка ECookDependency::SettingsObject
352     Записывает в ObjectPtr значение Other.ObjectPtr
353     Выходит из ближайшего цикла или switch — break;
354   Ветка ECookDependency::AssetRegistryQuery
355     Записывает в ARFilter значение MoveTemp(Other.ARFilter)
356     Выходит из ближайшего цикла или switch — break;
357   Ветка ECookDependency::RedirectionTarget
358     Записывает в NameData значение MoveTemp(Other.NameData)
359     Выходит из ближайшего цикла или switch — break;
360   Ветка default
361     Вызывает checkNoEntry()
362     Выходит из ближайшего цикла или switch — break;
364 Возвращает *this
```

<a id="sym-1238906"></a>

## UE::Cook::FCookDependency::GetDebugIdentifier

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 367 · function

```
FString UE::Cook::FCookDependency::GetDebugIdentifier() const
```

AST · строки 367–396

```
369 Выбор ветви — switch (Type)
371   Ветка ECookDependency::None
372     Возвращает FString()
373   Ветка ECookDependency::File
374   Ветка ECookDependency::NativeClass
375     Возвращает StringData
376   Ветка ECookDependency::ConsoleVariable
377     Возвращает ConsoleVariableData.IsValid() ? FString(ConsoleVariableData->GetConsoleVariableName()) : FString()
378   Ветка ECookDependency::Function
379     Возвращает FunctionData.Name.ToString()
380   Ветка ECookDependency::TransitiveBuild
381     Возвращает TransitiveBuildData.PackageName.ToString()
382   Ветка ECookDependency::Package
383     Возвращает NameData.ToString()
384   Ветка ECookDependency::Config
385     Возвращает ConfigAccessData.IsValid() ? ConfigAccessData->FullPathToString() : FString()
386   Ветка ECookDependency::SettingsObject
387     Возвращает ObjectPtr ? ObjectPtr->GetPathName() : FString()
388   Ветка ECookDependency::AssetRegistryQuery
389     Возвращает FString()
390   Ветка ECookDependency::RedirectionTarget
391     Возвращает NameData.ToString()
392   Ветка default
393     Вызывает checkNoEntry()
394     Возвращает FString()
```

<a id="sym-1238907"></a>

## UE::Cook::FCookDependency::GetConfigAccessData

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 398 · function

```
UE::ConfigAccessTracking::FConfigAccessData UE::Cook::FCookDependency::GetConfigAccessData() const
```

AST · строки 398–402

```
400 Возвращает Type == ECookDependency::Config && ConfigAccessData.IsValid() ? *ConfigAccessData : UE::ConfigAccessTracking::FConfigAccessData()
```

<a id="sym-1238908"></a>

## UE::Cook::FCookDependency::GetConfigPath

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 404 · function

```
FString UE::Cook::FCookDependency::GetConfigPath() const
```

AST · строки 404–408

```
406 Возвращает Type == ECookDependency::Config && ConfigAccessData.IsValid() ? ConfigAccessData->FullPathToString() : FString()
```

<a id="sym-1238909"></a>

## UE::Cook::FCookDependency::UpdateHash

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 410 · function

```
void UE::Cook::FCookDependency::UpdateHash(FCookDependencyContext & Context,FBlake3Hash * OutCurrentValue) const
```

AST · строки 410–628

```
412 Выбор ветви — switch (GetType())
414   Ветка ECookDependency::None
416     Если (OutCurrentValue)
418       Записывает в *OutCurrentValue значение FBlake3Hash()
420     Завершает вызов без значения
421   Ветка ECookDependency::File
423     Объявляет — const TCHAR* LocalFilename = GetFileName().GetData();
424     Записывает в LocalFilename значение LocalFilename ? LocalFilename : TEXT("")
425     Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(LocalFilename, FILEREAD_Silent));
426     Если (!Ar)
428       Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::File('%s') failed to UpdateHash: could not read file."), LocalFilename))
431       Если (OutCurrentValue)
433         Записывает в *OutCurrentValue значение FBlake3Hash()
435       Завершает вызов без значения
437     Объявляет — TArray64<uint8> Buffer;
438     Вызывает Buffer.SetNumUninitialized(64 * 1024)
439     Объявляет — const int64 Size = Ar->TotalSize();
440     Объявляет — int64 Position = 0;
443     Объявляет — FBlake3 Hasher;
444     Цикл с условием — while (Position < Size)
446       Объявляет — const int64 ReadNum = FMath::Min(Size - Position, (int64)Buffer.Num());
447       Вызывает Ar->Serialize(Buffer.GetData(), static_cast<uint64>(ReadNum))
448       Вызывает Hasher.Update(Buffer.GetData(), ReadNum)
449       Обновляет Position операцией += с ReadNum
452     Объявляет — FBlake3Hash Hash = Hasher.Finalize();
453     Если (OutCurrentValue)
455       Записывает в *OutCurrentValue значение Hash
457     Вызывает Context.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
459     Выходит из ближайшего цикла или switch — break;
461   Ветка ECookDependency::Function
463     Объявляет — const TMap<FName, FCookDependencyFunction>& CookDependencyFunctions = UE::Cook::Dependency::Private::GetCookDependencyFunctions();
465     Объявляет — const FCookDependencyFunction* Function = CookDependencyFunctions.Find(GetFunctionName());
466     Если (!Function)
468       Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::Function('%s') failed to UpdateHash: Function not found."), *GetFunctionName().ToString()))
471       Если (OutCurrentValue)
473         Записывает в *OutCurrentValue значение FBlake3Hash()
475       Завершает вызов без значения
478     Объявляет — FCookDependencyContext::FErrorHandlerScope Scope = Context.ErrorHandlerScope([this](FString&& Message) { return FString::Printf(TEXT("FCookDependency::Function('%s') failed to UpdateHash: %s"), *GetFunctionName().ToString(), *Message); });
484     Объявляет — FBlake3 NewHasher;
485     Объявляет — void* OldHasher = Context.SetHasher(&NewHasher);
486     Вызывает (*Function)(GetFunctionArgs(), Context)
488     Вызывает Context.SetHasher(OldHasher)
490     Объявляет — FBlake3Hash Hash = NewHasher.Finalize();
491     Если (OutCurrentValue)
493       Записывает в *OutCurrentValue значение Hash
495     Вызывает Context.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
497     Завершает вызов без значения
499   Ветка ECookDependency::TransitiveBuild
502     Если (OutCurrentValue)
504       Записывает в *OutCurrentValue значение FBlake3Hash()
506     Завершает вызов без значения
507   Ветка ECookDependency::Package
508     Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::Package('%s') failed to UpdateHash: Package dependencies do not implement UpdateHash and it should not be called on them."), *NameData.ToString()))
511     Если (OutCurrentValue)
513       Записывает в *OutCurrentValue значение FBlake3Hash()
515     Завершает вызов без значения
516   Ветка ECookDependency::ConsoleVariable
518     Если (!ConsoleVariableData.IsValid())
520       Завершает вызов без значения
523     Объявляет — FString Value;
524     Объявляет — bool bVariableFound = ConsoleVariableData->TryResolveValue(Value);
526     Если (!bVariableFound)
528       Объявляет — FStringView ConsoleVariableName = ConsoleVariableData->GetConsoleVariableName();
529       Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::ConsoleVariable('%.*s') failed to UpdateHash: could not find console variable."), ConsoleVariableName.Len(), ConsoleVariableName.GetData()))
533       Если (OutCurrentValue)
535         Записывает в *OutCurrentValue значение FBlake3Hash()
537       Завершает вызов без значения
540     Объявляет — FBlake3Hash Hash = ConvertToHash(FUtf8String(Value));
541     Если (OutCurrentValue)
543       Записывает в *OutCurrentValue значение Hash
545     Вызывает Context.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
547     Завершает вызов без значения
549   Ветка ECookDependency::Config
550     Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::Config('%s') failed to UpdateHash: Config dependencies do not implement UpdateHash and it should not be called on them."), *GetConfigPath()))
553     Если (OutCurrentValue)
555       Записывает в *OutCurrentValue значение FBlake3Hash()
557     Завершает вызов без значения
558   Ветка ECookDependency::SettingsObject
559     Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::SettingsObject('%s') failed to UpdateHash: SettingsObject dependencies do not implement UpdateHash and it should not be called on them."), ObjectPtr ? *ObjectPtr->GetPathName() : TEXT("<null>")))
562     Если (OutCurrentValue)
564       Записывает в *OutCurrentValue значение FBlake3Hash()
566     Завершает вызов без значения
567   Ветка ECookDependency::NativeClass
568     Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::NativeClass('%s') failed to UpdateHash: NativeClass dependencies do not implement UpdateHash and it should not be called on them."), *StringData))
571     Если (OutCurrentValue)
573       Записывает в *OutCurrentValue значение FBlake3Hash()
575     Завершает вызов без значения
576   Ветка ECookDependency::AssetRegistryQuery
577     Если (ARFilter.IsValid())
579       Объявляет — IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr();
580       Если (AssetRegistry)
582         Объявляет — TArray<FName> PackageNames;
583         Если (!ARFilter->bIncludeOnlyOnDiskAssets)
585           Вызывает UE_LOGF(LogCore, Error, "An AssetRegistryQuery dependency has an ARFilter with bIncludeOnlyOnDiskAssets=false. " "This is supposed to be prevented on construction of FCookDependency::AssetRegistryQuery.")
587           Записывает в ARFilter->bIncludeOnlyOnDiskAssets значение true
589         Вызывает AssetRegistry->EnumerateAssets(*ARFilter, [&Context, &PackageNames](const FAssetData& AssetData) { PackageNames.Add(AssetData.PackageName); return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::None)
594         Вызывает PackageNames.Sort(FNameLexicalLess())
595         Вызывает PackageNames.SetNum(Algo::Unique(PackageNames))
596         Объявляет — TStringBuilder<256> PackageNameStr;
598         Объявляет — FBlake3 Hasher;
599         Перебор — for (FName PackageName : PackageNames)
601           Вызывает PackageNameStr.Reset()
602           Операция — PackageNameStr << PackageName
603           Вызывает Hasher.Update(*PackageNameStr, sizeof(**PackageNameStr) * PackageNameStr.Len())
606         Объявляет — FBlake3Hash Hash = Hasher.Finalize();
607         Если (OutCurrentValue)
609           Записывает в *OutCurrentValue значение Hash
611         Вызывает Context.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
614     Завершает вызов без значения
615   Ветка ECookDependency::RedirectionTarget
616     Вызывает Context.LogError(FString::Printf( TEXT("FCookDependency::RedirectionTarget('%s') failed to UpdateHash: RedirectionTarget dependencies do not implement UpdateHash and it should not be called on them."), *NameData.ToString()))
619     Если (OutCurrentValue)
621       Записывает в *OutCurrentValue значение FBlake3Hash()
623     Завершает вызов без значения
624   Ветка default
625     Вызывает checkNoEntry()
626     Завершает вызов без значения
```

<a id="sym-1238910"></a>

## UE::Cook::FCookDependency::UpdateHash::__anon7ffa11140102

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 479 · function

```
UE::Cook::FCookDependency::UpdateHash::__anon7ffa11140102(FString&& Message)
```

Лямбда AST · строки 479–482

```
478 Захват лямбды — [this]
480 Возвращает FString::Printf(TEXT("FCookDependency::Function('%s') failed to UpdateHash: %s"), *GetFunctionName().ToString(), *Message)
```

<a id="sym-1238911"></a>

## UE::Cook::FCookDependency::UpdateHash::__anon7ffa11140202

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 590 · function

```
UE::Cook::FCookDependency::UpdateHash::__anon7ffa11140202(const FAssetData& AssetData)
```

Лямбда AST · строки 590–593

```
589 Захват лямбды — [&Context, &PackageNames]
591 Вызывает PackageNames.Add(AssetData.PackageName)
592 Возвращает true
```

<a id="sym-1238912"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 630 · function

```
void UE::Cook::FCookDependency::SetValue(const FBlake3Hash & Hash)
```

AST · строки 630–634

```
632 Операция — static_assert(sizeof(Hash) == ValueSizeInBytes);
633 Записывает в HashedValue значение Hash
```

<a id="sym-1238913"></a>

## UE::Cook::FCookDependency::ConvertToHash

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 636 · function

```
FBlake3Hash UE::Cook::FCookDependency::ConvertToHash(const FIoHash & Hash)
```

AST · строки 636–648

```
638 Объявляет — FBlake3Hash OutHash;
639 Объявляет — constexpr size_t OutSize = sizeof(OutHash.GetBytes());
640 Операция — static_assert(sizeof(Hash) <= OutSize);
641 Вызывает FMemory::Memcpy(&OutHash.GetBytes(), &Hash, sizeof(Hash))
643 Если (sizeof(Hash) < OutSize)
645   Вызывает FMemory::Memzero(((uint8*)&OutHash.GetBytes()) + sizeof(Hash), OutSize - sizeof(Hash))
647 Возвращает OutHash
```

<a id="sym-1238914"></a>

## UE::Cook::FCookDependency::ConvertToHash

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 650 · function

```
FBlake3Hash UE::Cook::FCookDependency::ConvertToHash(const FUtf8String & String)
```

AST · строки 650–673

```
652 Объявляет — FBlake3Hash OutHash;
653 Объявляет — constexpr size_t OutSize = sizeof(OutHash.GetBytes());
655 Объявляет — SIZE_T StringNumBytes = String.NumBytesWithoutNull();
656 Если (StringNumBytes > OutSize)
658   Объявляет — FUtf8StringView View(String);
660   Объявляет — FBlake3 Hasher;
661   Записывает в OutHash значение Hasher.HashBuffer(View.GetData(), View.NumBytes())
663 Иначе
665   Вызывает FMemory::Memcpy(&OutHash.GetBytes(), String.GetCharArray().GetData(), StringNumBytes)
667   Если (StringNumBytes < OutSize)
669     Вызывает FMemory::Memzero(((uint8*) &OutHash.GetBytes()) + StringNumBytes, OutSize - StringNumBytes)
672 Возвращает OutHash
```

<a id="sym-1238915"></a>

## UE::Cook::FCookDependency::Construct

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 675 · function

```
void UE::Cook::FCookDependency::Construct()
```

AST · строки 675–716

```
677 Выбор ветви — switch (Type)
679   Ветка ECookDependency::None
680     Выходит из ближайшего цикла или switch — break;
681   Ветка ECookDependency::File
682   Ветка ECookDependency::NativeClass
683     Операция — new(&StringData) FString()
684     Выходит из ближайшего цикла или switch — break;
685   Ветка ECookDependency::ConsoleVariable
687     Операция — new(&ConsoleVariableData) TUniquePtr<FConsoleVariableData>(nullptr)
688     Выходит из ближайшего цикла или switch — break;
689   Ветка ECookDependency::Function
690     Операция — new(&FunctionData) FFunctionData()
691     Выходит из ближайшего цикла или switch — break;
692   Ветка ECookDependency::TransitiveBuild
693     Операция — new(&TransitiveBuildData) FTransitiveBuildData()
694     Выходит из ближайшего цикла или switch — break;
695   Ветка ECookDependency::Package
696     Операция — new(&NameData) FName()
697     Выходит из ближайшего цикла или switch — break;
698   Ветка ECookDependency::Config
700     Операция — new(&ConfigAccessData) TUniquePtr<UE::ConfigAccessTracking::FConfigAccessData>(nullptr)
701     Выходит из ближайшего цикла или switch — break;
702   Ветка ECookDependency::SettingsObject
703     Записывает в ObjectPtr значение nullptr
704     Выходит из ближайшего цикла или switch — break;
705   Ветка ECookDependency::AssetRegistryQuery
707     Операция — new(&ARFilter) TUniquePtr<FARFilter>(nullptr)
708     Выходит из ближайшего цикла или switch — break;
709   Ветка ECookDependency::RedirectionTarget
710     Операция — new(&NameData) FName()
711     Выходит из ближайшего цикла или switch — break;
712   Ветка default
713     Вызывает checkNoEntry()
714     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1238916"></a>

## UE::Cook::FCookDependency::Destruct

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 718 · function

```
void UE::Cook::FCookDependency::Destruct()
```

AST с фрагментами · строки 718–758

```
720 Выбор ветви — switch (Type)
722   Ветка ECookDependency::None
723     Выходит из ближайшего цикла или switch — break;
724   Ветка ECookDependency::File
725   Ветка ECookDependency::NativeClass
726     Вызывает StringData.~FString()
727     Выходит из ближайшего цикла или switch — break;
728   Ветка ECookDependency::ConsoleVariable
729     Операция — ConsoleVariableData.~TUniquePtr<FConsoleVariableData>()
730     Выходит из ближайшего цикла или switch — break;
731   Ветка ECookDependency::Function
732     Вызывает FunctionData.~FFunctionData()
733     Выходит из ближайшего цикла или switch — break;
734   Ветка ECookDependency::TransitiveBuild
735     Вызывает TransitiveBuildData.~FTransitiveBuildData()
736     Выходит из ближайшего цикла или switch — break;
737   Ветка ECookDependency::Package
738     Вызывает NameData.~FName()
739     Выходит из ближайшего цикла или switch — break;
740   Ветка ECookDependency::Config
742     Операция — ConfigAccessData.~TUniquePtr<UE::ConfigAccessTracking::FConfigAccessData>()
743     Выходит из ближайшего цикла или switch — break;
744   Ветка ECookDependency::SettingsObject
745     Записывает в ObjectPtr значение nullptr
746     Выходит из ближайшего цикла или switch — break;
747   Ветка ECookDependency::AssetRegistryQuery
749     Операция — ARFilter.~TUniquePtr<FARFilter>()
750     Выходит из ближайшего цикла или switch — break;
751   Ветка ECookDependency::RedirectionTarget
752     Вызывает NameData.~FName()
753     Выходит из ближайшего цикла или switch — break;
754   Ветка default
755     Вызывает checkNoEntry()
756     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1238917"></a>

## UE::Cook::FCookDependency::Save

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 760 · function

```
void UE::Cook::FCookDependency::Save(FCbWriter & Writer) const
```

AST · строки 760–825

```
762 Вызывает Writer.BeginArray()
763 Операция — Writer << static_cast<uint8>(Type)
764 Выбор ветви — switch (Type)
766   Ветка ECookDependency::None
767     Выходит из ближайшего цикла или switch — break;
768   Ветка ECookDependency::File
769   Ветка ECookDependency::NativeClass
770     Операция — Writer << StringData
771     Выходит из ближайшего цикла или switch — break;
772   Ветка ECookDependency::ConsoleVariable
774     Объявляет — bool bIsValid = ConsoleVariableData.IsValid();
775     Операция — Writer << bIsValid
777     Если (bIsValid)
779       Операция — Writer << *ConsoleVariableData
781     Выходит из ближайшего цикла или switch — break;
783   Ветка ECookDependency::Function
784     Операция — Writer << FunctionData.Name
785     Вызывает Writer.BeginArray()
786     Цикл — for (FCbFieldViewIterator Iter(FunctionData.Args); Iter; ++Iter)
788       Операция — Writer << Iter
790     Вызывает Writer.EndArray()
791     Выходит из ближайшего цикла или switch — break;
792   Ветка ECookDependency::TransitiveBuild
793     Операция — Writer << TransitiveBuildData.PackageName
794     Выходит из ближайшего цикла или switch — break;
795   Ветка ECookDependency::Package
796     Операция — Writer << NameData
797     Выходит из ближайшего цикла или switch — break;
798   Ветка ECookDependency::Config
799     Операция — Writer << GetConfigPath()
800     Выходит из ближайшего цикла или switch — break;
801   Ветка ECookDependency::SettingsObject
803     Выходит из ближайшего цикла или switch — break;
804   Ветка ECookDependency::AssetRegistryQuery
806     Объявляет — bool bValid = ARFilter.IsValid();
807     Операция — Writer << bValid
808     Если (bValid)
810       Операция — Writer << *ARFilter
812     Выходит из ближайшего цикла или switch — break;
814   Ветка ECookDependency::RedirectionTarget
815     Операция — Writer << NameData
816     Выходит из ближайшего цикла или switch — break;
817   Ветка default
818     Вызывает checkNoEntry()
819     Выходит из ближайшего цикла или switch — break;
822 Вызывает Writer.AddBinary(FMemoryView(RawValue, ValueSizeInBytes))
824 Вызывает Writer.EndArray()
```

<a id="sym-1238918"></a>

## UE::Cook::FCookDependency::Load

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 827 · function

```
bool UE::Cook::FCookDependency::Load(FCbFieldView Value)
```

AST · строки 827–1012

```
829 Записывает в *this значение FCookDependency(ECookDependency::None)
830 Объявляет — FCbArrayView ArrayView = Value.AsArrayView();
831 Если (ArrayView.Num() < 1)
833   Возвращает false
835 Объявляет — FCbFieldViewIterator Field(Value.CreateViewIterator());
836 Объявляет — int32 LocalTypeAsInt = Field.AsUInt8();
837 Если ((Field++).HasError() || LocalTypeAsInt >= static_cast<uint8>(ECookDependency::Count))
839   Возвращает false
841 Объявляет — ECookDependency LocalType = static_cast<ECookDependency>(LocalTypeAsInt);
843 Выбор ветви — switch (LocalType)
845   Ветка ECookDependency::None
846     Выходит из ближайшего цикла или switch — break;
848   Ветка ECookDependency::File
850     Объявляет — FUtf8StringView LocalFilename = Field.AsString();
851     Если ((Field++).HasError())
853       Возвращает false
855     Записывает в *this значение FCookDependency::File(WriteToString<256>(LocalFilename))
857     Выходит из ближайшего цикла или switch — break;
859   Ветка ECookDependency::Function
861     Объявляет — FName LocalFuncName;
862     Если (!LoadFromCompactBinary(Field++, LocalFuncName))
864       Возвращает false
867     Если (Field.IsArray())
869       Объявляет — FCbFieldViewIterator FunctionArgumentsIterator = Field.CreateViewIterator();
870       Записывает в *this значение FCookDependency::Function(LocalFuncName, FCbFieldIterator::CloneRange(FunctionArgumentsIterator))
871       Вызывает FunctionData.Args.MakeRangeOwned()
872       Операция — ++Field
874     Иначе
876       Записывает в *this значение FCookDependency::Function(LocalFuncName, FCbFieldIterator::CloneRange(Field))
877       Вызывает FunctionData.Args.MakeRangeOwned()
878       Вызывает Field.Reset()
881     Выходит из ближайшего цикла или switch — break;
883   Ветка ECookDependency::TransitiveBuild
885     Объявляет — FName LocalPackageName;
886     Если (!LoadFromCompactBinary(Field++, LocalPackageName))
888       Возвращает false
890     Записывает в *this значение FCookDependency::TransitiveBuild(LocalPackageName)
892     Выходит из ближайшего цикла или switch — break;
894   Ветка ECookDependency::Package
896     Объявляет — FName LocalPackageName;
897     Если (!LoadFromCompactBinary(Field++, LocalPackageName))
899       Возвращает false
901     Записывает в *this значение FCookDependency::Package(LocalPackageName)
903     Выходит из ближайшего цикла или switch — break;
905   Ветка ECookDependency::ConsoleVariable
907     Объявляет — bool bIsValid = false;
908     Если (!LoadFromCompactBinary(Field++, bIsValid))
910       Возвращает false
913     Если (!bIsValid)
915       Возвращает false
918     Объявляет — TUniquePtr<FConsoleVariableData> LocalConsoleVariableData = MakeUnique<FConsoleVariableData>();
919     Если (!LoadFromCompactBinary(Field++, *LocalConsoleVariableData))
921       Возвращает false
924     Записывает в *this значение FCookDependency(ECookDependency::ConsoleVariable)
925     Записывает в ConsoleVariableData значение MoveTemp(LocalConsoleVariableData)
927     Выходит из ближайшего цикла или switch — break;
929   Ветка ECookDependency::Config
931     Объявляет — FString LocalConfigPath;
932     Если (!LoadFromCompactBinary(Field++, LocalConfigPath))
934       Возвращает false
936     Если (LocalConfigPath.IsEmpty())
938       Записывает в *this значение FCookDependency(ECookDependency::Config)
940     Иначе
942       Записывает в *this значение FCookDependency::Config(UE::ConfigAccessTracking::FConfigAccessData::Parse(LocalConfigPath))
945     Выходит из ближайшего цикла или switch — break;
947   Ветка ECookDependency::SettingsObject
950     Записывает в *this значение FCookDependency::SettingsObject(nullptr)
952     Выходит из ближайшего цикла или switch — break;
954   Ветка ECookDependency::NativeClass
956     Объявляет — FString LocalClassPath;
957     Если (!LoadFromCompactBinary(Field++, LocalClassPath))
959       Возвращает false
961     Записывает в *this значение FCookDependency::NativeClass(LocalClassPath)
963     Выходит из ближайшего цикла или switch — break;
965   Ветка ECookDependency::AssetRegistryQuery
967     Объявляет — bool bValid;
968     Если (!LoadFromCompactBinary(Field++, bValid))
970       Возвращает false
972     Если (!bValid)
974       Записывает в *this значение FCookDependency(ECookDependency::AssetRegistryQuery)
976     Иначе
978       Объявляет — FARFilter LocalARFilter;
979       Если (!LoadFromCompactBinary(Field++, LocalARFilter))
981         Возвращает false
983       Записывает в *this значение FCookDependency::AssetRegistryQuery(MoveTemp(LocalARFilter))
986     Выходит из ближайшего цикла или switch — break;
988   Ветка ECookDependency::RedirectionTarget
990     Объявляет — FName LocalPackageName;
991     Если (!LoadFromCompactBinary(Field++, LocalPackageName))
993       Возвращает false
995     Записывает в *this значение FCookDependency::RedirectionTarget(LocalPackageName)
997     Выходит из ближайшего цикла или switch — break;
999   Ветка default
1000     Выходит из ближайшего цикла или switch — break;
1003 Объявляет — FMemoryView View = Field.AsBinaryView();
1004 Если (View.GetSize() != ValueSizeInBytes)
1006   Возвращает false
1009 Вызывает FMemory::Memcpy(RawValue, View.GetData(), ValueSizeInBytes)
1011 Возвращает true
```

<a id="sym-1238919"></a>

## UE::Cook::FCookDependency::ConfigAccessDataLessThan

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1014 · function

```
bool UE::Cook::FCookDependency::ConfigAccessDataLessThan(const UE::ConfigAccessTracking::FConfigAccessData & A,const UE::ConfigAccessTracking::FConfigAccessData & B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 1014–1018

```
1017 Возвращает A < B
```

<a id="sym-1238920"></a>

## UE::Cook::FCookDependency::ConfigAccessDataEqual

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1020 · function

```
bool UE::Cook::FCookDependency::ConfigAccessDataEqual(const UE::ConfigAccessTracking::FConfigAccessData & A,const UE::ConfigAccessTracking::FConfigAccessData & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1020–1024

```
1023 Возвращает A == B
```

<a id="sym-1238921"></a>

## UE::Cook::FCookDependency::ARFilterLessThan

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1026 · function

```
bool UE::Cook::FCookDependency::ARFilterLessThan(const FARFilter & A,const FARFilter & B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 1026–1029

```
1028 Возвращает A < B
```

<a id="sym-1238922"></a>

## UE::Cook::FCookDependency::ARFilterEqual

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1031 · function

```
bool UE::Cook::FCookDependency::ARFilterEqual(const FARFilter & A,const FARFilter & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1031–1034

```
1033 Возвращает A == B
```

<a id="sym-1238923"></a>

## UE::Cook::FCookDependency::ConsoleVariableDataLessThan

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1036 · function

```
bool UE::Cook::FCookDependency::ConsoleVariableDataLessThan(const FConsoleVariableData & A,const FConsoleVariableData & B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 1036–1039

```
1038 Возвращает A < B
```

<a id="sym-1238924"></a>

## UE::Cook::FCookDependency::ConsoleVariableDataEqual

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1041 · function

```
bool UE::Cook::FCookDependency::ConsoleVariableDataEqual(const FConsoleVariableData & A,const FConsoleVariableData & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1041–1044

```
1043 Возвращает A == B
```

<a id="sym-1238925"></a>

## UE::Cook::Dependency::Private::GetCookDependencyFunctions

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1055 · function

```
const TMap<FName,FCookDependencyFunction> & UE::Cook::Dependency::Private::GetCookDependencyFunctions()
```

Границы Ctags · строки 1055–1073

```
1057 Если (!bGCookDependencyFunctionsInitialized)
1059   Вызывает GCookDependencyFunctions.Empty()
1060   Объявляет — FCookDependencyFunctionRegistration* Reg = UE::Cook::Dependency::Private::List;
1061   Цикл с условием — while (Reg)
1063     Объявляет — FCookDependencyFunction& ExistingFunction = GCookDependencyFunctions.FindOrAdd(Reg->GetFName(), nullptr);
1064     Вызывает checkf(ExistingFunction == nullptr || ExistingFunction == Reg->Function, TEXT("UE_COOK_DEPENDENCY_FUNCTION name '%s' is duplicated. UE_COOK_DEPENDENCY_FUNCTION names must be unique."), *Reg->GetFName().ToString())
1067     Записывает в ExistingFunction значение Reg->Function
1068     Записывает в Reg значение Reg->Next
1070   Записывает в bGCookDependencyFunctionsInitialized значение true
1072 Возвращает GCookDependencyFunctions
```

<a id="sym-1238926"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::Construct

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1075 · function

```
void UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::Construct()
```

AST · строки 1075–1082

```
1077 Объявляет — using namespace UE::Cook::Dependency::Private;
1079 Записывает в Next значение UE::Cook::Dependency::Private::List
1080 Записывает в UE::Cook::Dependency::Private::List значение this
1081 Записывает в bGCookDependencyFunctionsInitialized значение false
```

<a id="sym-1238927"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::~FCookDependencyFunctionRegistration

Source/Runtime/CoreUObject/Private/Cooker/CookDependency.cpp, строка 1084 · function

```
UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::~FCookDependencyFunctionRegistration()
```

AST · строки 1084–1112

```
1086 Объявляет — using namespace UE::Cook::Dependency::Private;
1091 Если (!IsEngineExitRequested())
1093   Если (UE::Cook::Dependency::Private::List == this)
1095     Записывает в UE::Cook::Dependency::Private::List значение this->Next
1097   Иначе
1099     Объявляет — FCookDependencyFunctionRegistration* Current = UE::Cook::Dependency::Private::List;
1100     Цикл с условием — while (Current)
1102       Если (Current->Next == this)
1104         Записывает в Current->Next значение this->Next
1105         Выходит из ближайшего цикла или switch — break;
1107       Записывает в Current значение Current->Next
1110   Записывает в bGCookDependencyFunctionsInitialized значение false
```

<a id="sym-1238928"></a>

## UE::Cook::FCookDependencyContext::FCookDependencyContext

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 11 · function

```
UE::Cook::FCookDependencyContext::FCookDependencyContext(void * InHasher,TUniqueFunction<void (ELogVerbosity::Type,FString &&)> && InOnLog,TUniqueFunction<void (ELogVerbosity::Type)> && InOnInvalidated,FName InPackageName)
```

AST · строки 11–26

```
15 Инициализирует — : PackageName(InPackageName) , Hasher(InHasher)
18 Записывает в OnLog значение ([ParamOnLog = MoveTemp(InOnLog), ParamOnInvalidated = MoveTemp(InOnInvalidated)](ELogVerbosity::Type Type, FString&& Message, bool bInvalidated) { ParamOnLog(Type, MoveTemp(Message)); if (bInvalidated) { ParamOnInvalidated(Type); } })
```

<a id="sym-1238929"></a>

## UE::Cook::FCookDependencyContext::FCookDependencyContext::__anonbf1cbb790102

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 19 · function

```
UE::Cook::FCookDependencyContext::FCookDependencyContext::__anonbf1cbb790102(ELogVerbosity::Type Type, FString&& Message, bool bInvalidated)
```

Лямбда AST · строки 19–25

```
18 Захват лямбды — [ParamOnLog = MoveTemp(InOnLog), ParamOnInvalidated = MoveTemp(InOnInvalidated)]
20 Вызывает ParamOnLog(Type, MoveTemp(Message))
21 Если (bInvalidated)
23   Вызывает ParamOnInvalidated(Type)
```

<a id="sym-1238930"></a>

## UE::Cook::FCookDependencyContext::FCookDependencyContext

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 28 · function

```
UE::Cook::FCookDependencyContext::FCookDependencyContext(void * InHasher,TUniqueFunction<void (ELogVerbosity::Type,FString &&,bool)> && InOnLog,FName InPackageName)
```

AST · строки 28–34

```
31 Инициализирует — : OnLog(MoveTemp(InOnLog)) , PackageName(InPackageName) , Hasher(InHasher)
34 Пустое тело функции.
```

<a id="sym-1238931"></a>

## UE::Cook::FCookDependencyContext::LogError

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 36 · function

```
void UE::Cook::FCookDependencyContext::LogError(FString Message)
```

AST · строки 36–39

```
38 Вызывает Log(ELogVerbosity::Error, MoveTemp(Message), /*bInvalidated*/ true)
```

<a id="sym-1238932"></a>

## UE::Cook::FCookDependencyContext::LogInvalidated

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 41 · function

```
void UE::Cook::FCookDependencyContext::LogInvalidated(FString Message)
```

AST · строки 41–44

```
43 Вызывает Log(ELogVerbosity::Display, MoveTemp(Message), /*bInvalidated*/ true)
```

<a id="sym-1238933"></a>

## UE::Cook::FCookDependencyContext::Update

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 46 · function

```
void UE::Cook::FCookDependencyContext::Update(const void * Data,uint64 Size)
```

AST · строки 46–50

```
48 Объявляет — FBlake3& Blake3Hasher = *(reinterpret_cast<FBlake3*>(Hasher));
49 Вызывает Blake3Hasher.Update(Data, Size)
```

<a id="sym-1238934"></a>

## UE::Cook::FCookDependencyContext::ReportInvalidated

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 52 · function

```
void UE::Cook::FCookDependencyContext::ReportInvalidated()
```

Передаёт управление Log с аргументами ELogVerbosity::Display, "", /*bInvalidated*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Log(ELogVerbosity::Display, "", /*bInvalidated*/ true)
```

<a id="sym-1238935"></a>

## UE::Cook::FCookDependencyContext::ReportError

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 57 · function

```
void UE::Cook::FCookDependencyContext::ReportError()
```

Передаёт управление Log с аргументами ELogVerbosity::Error, "", /*bInvalidated*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Log(ELogVerbosity::Error, "", /*bInvalidated*/ true)
```

<a id="sym-1238936"></a>

## UE::Cook::FCookDependencyContext::Log

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 62 · function

```
void UE::Cook::FCookDependencyContext::Log(ELogVerbosity::Type Verbosity,FString Message,bool bInvalidated)
```

AST · строки 62–69

```
64 Перебор — for (TUniqueFunction<FString(FString&&)>& Handler : ErrorHandlers)
66   Записывает в Message значение Handler(MoveTemp(Message))
68 Вызывает OnLog(Verbosity, MoveTemp(Message), bInvalidated)
```

<a id="sym-1238937"></a>

## UE::Cook::FCookDependencyContext::SetHasher

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 71 · function

```
void * UE::Cook::FCookDependencyContext::SetHasher(void * NewHasher)
```

AST · строки 71–76

```
73 Объявляет — void* Temp = Hasher;
74 Записывает в Hasher значение NewHasher
75 Возвращает Temp
```

<a id="sym-1238938"></a>

## UE::Cook::FCookDependencyContext::FErrorHandlerScope::FErrorHandlerScope

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 78 · function

```
UE::Cook::FCookDependencyContext::FErrorHandlerScope::FErrorHandlerScope(FCookDependencyContext & InContext)
```

Границы Ctags · строки 78–80

```
80 Пустое тело функции.
```

<a id="sym-1238939"></a>

## UE::Cook::FCookDependencyContext::FErrorHandlerScope::~FErrorHandlerScope

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 82 · function

```
UE::Cook::FCookDependencyContext::FErrorHandlerScope::~FErrorHandlerScope()
```

Границы Ctags · строки 82–86

```
84 Вызывает check(!Context.ErrorHandlers.IsEmpty())
85 Вызывает Context.ErrorHandlers.Pop(EAllowShrinking::No)
```

<a id="sym-1238940"></a>

## UE::Cook::FCookDependencyContext::ErrorHandlerScope

Source/Runtime/CoreUObject/Private/Cooker/CookDependencyContext.cpp, строка 88 · function

```
FCookDependencyContext::FErrorHandlerScope UE::Cook::FCookDependencyContext::ErrorHandlerScope(TUniqueFunction<FString (FString &&)> && ErrorHandler)
```

AST · строки 88–94

```
91 Вызывает ErrorHandlers.Add(MoveTemp(ErrorHandler))
93 Возвращает FErrorHandlerScope(*this)
```

<a id="sym-1238941"></a>

## UE::Cook::FCookEventContext::AddLoadBuildDependency

Source/Runtime/CoreUObject/Private/Cooker/CookEvents.cpp, строка 17 · function

```
void UE::Cook::FCookEventContext::AddLoadBuildDependency(FCookDependency CookDependency)
```

AST · строки 17–20

```
19 Вызывает Data.BuildResultDependencies.Add(BuildResult::NAME_Load, MoveTemp(CookDependency))
```

<a id="sym-1238942"></a>

## UE::Cook::FCookEventContext::AddSaveBuildDependency

Source/Runtime/CoreUObject/Private/Cooker/CookEvents.cpp, строка 22 · function

```
void UE::Cook::FCookEventContext::AddSaveBuildDependency(FCookDependency CookDependency)
```

AST · строки 22–25

```
24 Вызывает Data.BuildResultDependencies.Add(BuildResult::NAME_Save, MoveTemp(CookDependency))
```

<a id="sym-1238943"></a>

## UE::Cook::FCookEventContext::AddRuntimeDependency

Source/Runtime/CoreUObject/Private/Cooker/CookEvents.cpp, строка 27 · function

```
void UE::Cook::FCookEventContext::AddRuntimeDependency(FSoftObjectPath ObjectName)
```

AST · строки 27–30

```
29 Вызывает Data.CookRuntimeDependencies.Add(MoveTemp(ObjectName))
```

<a id="sym-1238944"></a>

## UE::Cook::FCookEventContext::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Private/Cooker/CookEvents.cpp, строка 32 · function

```
void UE::Cook::FCookEventContext::HarvestCookRuntimeDependencies(UObject * HarvestReferencesFrom)
```

Передаёт управление UE::SavePackageUtilities::HarvestCookRuntimeDependencies с аргументами Data, HarvestReferencesFrom. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает UE::SavePackageUtilities::HarvestCookRuntimeDependencies(Data, HarvestReferencesFrom)
```

<a id="sym-1238945"></a>

## UE::Cook::FCookRand::FCookRand

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 18 · function

```
UE::Cook::FCookRand::FCookRand(int32 InSeed)
```

AST · строки 18–21

```
19 Инициализирует — : RandomStreamVar(InSeed)
20 Пустое тело функции.
```

<a id="sym-1238946"></a>

## UE::Cook::FCookRand::RandomGuid

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 23 · function

```
FGuid UE::Cook::FCookRand::RandomGuid() const
```

AST · строки 23–35

```
25 Объявляет — FBlake3 Builder;
29 Цикл — for (int32 WordIndex = 0; WordIndex < sizeof(FGuid) / sizeof(int32); ++WordIndex)
31   Объявляет — uint32 RandWord = RandomStreamVar.GetUnsignedInt();
32   Вызывает Builder.Update(&RandWord, sizeof(RandWord))
34 Возвращает FGuid::NewGuidFromHash(Builder.Finalize())
```

<a id="sym-1238947"></a>

## UE::Cook::FCookRand::GetThreadScope

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 37 · function

```
TRefCountPtr<FCookRand> UE::Cook::FCookRand::GetThreadScope()
```

AST · строки 37–40

```
39 Возвращает GCookRand
```

<a id="sym-1238948"></a>

## UE::Cook::FCookRand::ConstructSeed

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 42 · function

```
int32 UE::Cook::FCookRand::ConstructSeed(FStringView String)
```

AST · строки 42–69

```
46 Объявляет — TUtf8StringBuilder<1024> Normalized;
47 Перебор — for (TCHAR C : String)
49   Записывает в C значение FChar::ToLower(C)
52   Операция — Normalized << FStringView(&C, 1)
57 Объявляет — FBlake3 Builder;
58 Вызывает Builder.Update(*Normalized, Normalized.Len() * sizeof(**Normalized))
59 Объявляет — FBlake3Hash FullHash = Builder.Finalize();
64 Объявляет — int32 Result = 0;
65 Операция — static_assert(sizeof(FBlake3Hash::ByteArray) >= sizeof(Result));
67 Вызывает FMemory::Memcpy(&Result, FullHash.GetBytes(), sizeof(Result))
68 Возвращает Result
```

<a id="sym-1238949"></a>

## UE::Cook::FCookRandScope::FCookRandScope

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 71 · function

```
UE::Cook::FCookRandScope::FCookRandScope(int32 Seed,ECookRandScope RandScope)
```

AST · строки 71–79

```
73 Если (ShouldAddNewInCurrentScope(RandScope))
75   Записывает в bRestorePrevious значение true
76   Записывает в Previous значение MoveTemp(GCookRand)
77   Записывает в GCookRand значение MakeRefCount<FCookRand>(Seed)
```

<a id="sym-1238950"></a>

## UE::Cook::FCookRandScope::FCookRandScope

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 81 · function

```
UE::Cook::FCookRandScope::FCookRandScope(TRefCountPtr<FCookRand> CookRand,ECookRandScope RandScope)
```

AST · строки 81–89

```
83 Если (ShouldAddNewInCurrentScope(RandScope))
85   Записывает в bRestorePrevious значение true
86   Записывает в Previous значение MoveTemp(GCookRand)
87   Записывает в GCookRand значение MoveTemp(CookRand)
```

<a id="sym-1238951"></a>

## UE::Cook::FCookRandScope::~FCookRandScope

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 91 · function

```
UE::Cook::FCookRandScope::~FCookRandScope()
```

AST · строки 91–97

```
93 Если (bRestorePrevious)
95   Записывает в GCookRand значение MoveTemp(Previous)
```

<a id="sym-1238952"></a>

## UE::Cook::FCookRandScope::ShouldAddNewInCurrentScope

Source/Runtime/CoreUObject/Private/Cooker/CookRand.cpp, строка 99 · function

```
bool UE::Cook::FCookRandScope::ShouldAddNewInCurrentScope(ECookRandScope RandScope)
```

AST · строки 99–116

```
101 Выбор ветви — switch (RandScope)
103   Ветка ECookRandScope::FindOrAdd
104     Если (GCookRand)
106       Возвращает false
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ECookRandScope::Overwrite
110     Выходит из ближайшего цикла или switch — break;
111   Ветка default
112     Вызывает checkNoEntry()
113     Выходит из ближайшего цикла или switch — break;
115 Возвращает true
```

<a id="sym-1238953"></a>

## UE::Cook::PlatformToIntImpl

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 10 · function

```
uint8 UE::Cook::PlatformToIntImpl(const ITargetPlatform * Platform,TConstArrayView<const ITargetPlatform * > Platforms)
```

AST · строки 10–22

```
12 Если (Platform)
14   Объявляет — int32 Result = Platforms.IndexOfByKey(Platform);
15   Вызывает check(Result != INDEX_NONE && Result < static_cast<int32>(MAX_uint8))
16   Возвращает static_cast<uint8>(Result)
18 Иначе
20   Возвращает MAX_uint8
```

<a id="sym-1238954"></a>

## UE::Cook::IntToPlatformImpl

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 24 · function

```
const ITargetPlatform * UE::Cook::IntToPlatformImpl(uint8 PlatformAsInt,TConstArrayView<const ITargetPlatform * > Platforms)
```

AST · строки 24–32

```
26 Объявляет — int32 Index = static_cast<int32>(PlatformAsInt);
27 Если (Index < Platforms.Num())
29   Возвращает Platforms[Index]
31 Возвращает nullptr
```

<a id="sym-1238955"></a>

## UE::Cook::FMPCollectorClientTickContext::AddMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 34 · function

```
void UE::Cook::FMPCollectorClientTickContext::AddMessage(FCbObject Object)
```

Передаёт управление Messages.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Messages.Add(Object)
```

<a id="sym-1238956"></a>

## UE::Cook::FMPCollectorClientTickContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 39 · function

```
uint8 UE::Cook::FMPCollectorClientTickContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238957"></a>

## UE::Cook::FMPCollectorClientTickContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 44 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorClientTickContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238958"></a>

## UE::Cook::FMPCollectorServerTickContext::AddMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 49 · function

```
void UE::Cook::FMPCollectorServerTickContext::AddMessage(FCbObject Object)
```

Передаёт управление Messages.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Messages.Add(Object)
```

<a id="sym-1238959"></a>

## UE::Cook::FMPCollectorServerTickContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 54 · function

```
uint8 UE::Cook::FMPCollectorServerTickContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238960"></a>

## UE::Cook::FMPCollectorServerTickContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 59 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorServerTickContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238961"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 64 · function

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddMessage(FCbObject Object)
```

AST · строки 64–67

```
66 Вызывает Messages.Emplace(nullptr, MoveTemp(Object))
```

<a id="sym-1238962"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 69 · function

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncMessage(TFuture<FCbObject> && ObjectFuture)
```

AST · строки 69–72

```
71 Вызывает AsyncMessages.Emplace(nullptr, MoveTemp(ObjectFuture))
```

<a id="sym-1238963"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddPlatformMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 74 · function

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddPlatformMessage(const ITargetPlatform * TargetPlatform,FCbObject Object)
```

AST · строки 74–78

```
76 Вызывает check(TargetPlatform && Platforms.Contains(TargetPlatform))
77 Вызывает Messages.Emplace(TargetPlatform, MoveTemp(Object))
```

<a id="sym-1238964"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncPlatformMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 80 · function

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncPlatformMessage(const ITargetPlatform * TargetPlatform,TFuture<FCbObject> && ObjectFuture)
```

AST · строки 80–84

```
82 Вызывает check(TargetPlatform && Platforms.Contains(TargetPlatform))
83 Вызывает AsyncMessages.Emplace(TargetPlatform, MoveTemp(ObjectFuture))
```

<a id="sym-1238965"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 86 · function

```
uint8 UE::Cook::FMPCollectorClientTickPackageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238966"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 91 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorClientTickPackageContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238967"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::AddMessage

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 96 · function

```
void UE::Cook::FMPCollectorServerTickPackageContext::AddMessage(FCbObject Object)
```

AST · строки 96–99

```
98 Вызывает Messages.Emplace(MoveTemp(Object))
```

<a id="sym-1238968"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 101 · function

```
uint8 UE::Cook::FMPCollectorServerTickPackageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238969"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 106 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorServerTickPackageContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238970"></a>

## UE::Cook::FMPCollectorClientMessageContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 111 · function

```
uint8 UE::Cook::FMPCollectorClientMessageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238971"></a>

## UE::Cook::FMPCollectorClientMessageContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 116 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorClientMessageContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238972"></a>

## UE::Cook::FMPCollectorServerMessageContext::PlatformToInt

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 121 · function

```
uint8 UE::Cook::FMPCollectorServerMessageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

Возвращает результат PlatformToIntImpl с аргументами Platform, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает PlatformToIntImpl(Platform, Platforms)
```

<a id="sym-1238973"></a>

## UE::Cook::FMPCollectorServerMessageContext::IntToPlatform

Source/Runtime/CoreUObject/Private/Cooker/MPCollector.cpp, строка 126 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorServerMessageContext::IntToPlatform(uint8 PlatformAsInt) const
```

Возвращает результат IntToPlatformImpl с аргументами PlatformAsInt, Platforms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает IntToPlatformImpl(PlatformAsInt, Platforms)
```

<a id="sym-1238974"></a>

## FInstancedPropertyPath::Resolve

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UObject * FInstancedPropertyPath::Resolve(const UObject * Container) const
```

AST · строки 10–131

```
12 Объявляет — UStruct* CurrentContainerType = Container->GetClass();
14 Объявляет — const TArray<FPropertyLink>& PropChainRef = PropertyChain;
15 Объявляет — auto GetProperty = [&CurrentContainerType, &PropChainRef](int32 ChainIndex)->FProperty* { const FProperty* SrcProperty = PropChainRef[ChainIndex].PropertyPtr; return FindFProperty<FProperty>(CurrentContainerType, SrcProperty->GetFName()); };
21 Объявляет — auto GetArrayIndex = [&PropChainRef](int32 ChainIndex)->int32 { return PropChainRef[ChainIndex].ArrayIndex == INDEX_NONE ? 0 : PropChainRef[ChainIndex].ArrayIndex; };
26 Объявляет — const FProperty* CurrentProp = GetProperty(0);
27 Объявляет — const uint8* ValuePtr = (CurrentProp) ? CurrentProp->ContainerPtrToValuePtr<uint8>(Container, GetArrayIndex(0)) : nullptr;
29 Цикл — for (int32 ChainIndex = 1; CurrentProp && ChainIndex < PropertyChain.Num(); ++ChainIndex)
31   Объявляет — const FPropertyLink& PropertyLink = PropertyChain[ChainIndex];
33   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentProp))
35     Если (!PropertyLink.PropertyPtr->SameType(ArrayProperty->Inner))
37       Записывает в CurrentProp значение nullptr
38       Выходит из ближайшего цикла или switch — break;
41     Объявляет — const int32 TargetIndex = PropertyLink.ArrayIndex;
42     Вызывает check(TargetIndex != INDEX_NONE)
44     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ValuePtr);
45     Если (TargetIndex >= ArrayHelper.Num())
47       Записывает в CurrentProp значение nullptr
48       Выходит из ближайшего цикла или switch — break;
51     Записывает в CurrentProp значение ArrayProperty->Inner
52     Записывает в ValuePtr значение ArrayHelper.GetRawPtr(TargetIndex)
54   Иначе
54     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(CurrentProp))
56       Если (!PropertyLink.PropertyPtr->SameType(SetProperty->ElementProp))
58         Записывает в CurrentProp значение nullptr
59         Выходит из ближайшего цикла или switch — break;
62       Объявляет — FScriptSetHelper SetHelper(SetProperty, ValuePtr);
65       Объявляет — const int32 TargetIndex = SetHelper.FindInternalIndex(PropertyLink.ArrayIndex);
66       Если (SetHelper.IsValidIndex(TargetIndex))
68         Записывает в CurrentProp значение SetProperty->ElementProp
69         Записывает в ValuePtr значение SetHelper.GetElementPtr(TargetIndex)
71       Иначе
73         Записывает в CurrentProp значение nullptr
76     Иначе
76       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(CurrentProp))
78         Объявляет — FScriptMapHelper MapHelper(MapProperty, ValuePtr);
81         Объявляет — const int32 TargetIndex = MapHelper.FindInternalIndex(PropertyLink.ArrayIndex);
82         Если (!MapHelper.IsValidIndex(TargetIndex))
84           Записывает в CurrentProp значение nullptr
86         Иначе
86           Если (!PropertyLink.bIsMapValue && PropertyLink.PropertyPtr->SameType(MapProperty->KeyProp))
88             Записывает в ValuePtr значение MapHelper.GetKeyPtr(TargetIndex)
89             Записывает в CurrentProp значение MapProperty->KeyProp
91           Иначе
91             Если (PropertyLink.bIsMapValue && PropertyLink.PropertyPtr->SameType(MapProperty->ValueProp))
93               Записывает в ValuePtr значение MapHelper.GetValuePtr(TargetIndex)
94               Записывает в CurrentProp значение MapProperty->ValueProp
96             Иначе
98               Записывает в CurrentProp значение nullptr
101       Иначе
101         Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(CurrentProp))
103           Если (const uint8* InnerValuePtr = static_cast<const uint8*>(OptionalProperty->GetValuePointerForReadIfSet(ValuePtr)))
105             Записывает в ValuePtr значение InnerValuePtr
106             Записывает в CurrentProp значение OptionalProperty->GetValueProperty()
108           Иначе
110             Записывает в CurrentProp значение nullptr
113         Иначе
115           Если (const FStructProperty* StructProperty = CastField<FStructProperty>(CurrentProp))
117             Записывает в CurrentContainerType значение StructProperty->Struct
120           Записывает в CurrentProp значение GetProperty(ChainIndex)
121           Записывает в ValuePtr значение (CurrentProp) ? CurrentProp->ContainerPtrToValuePtr<uint8>(ValuePtr, GetArrayIndex(ChainIndex)) : nullptr
125 Объявляет — const FObjectProperty* TargetProperty = CastField<FObjectProperty>(CurrentProp);
126 Если (TargetProperty && TargetProperty->HasAnyPropertyFlags(CPF_InstancedReference))
128   Возвращает TargetProperty->GetObjectPropertyValue(ValuePtr)
130 Возвращает nullptr
```

<a id="sym-1238975"></a>

## FInstancedPropertyPath::Resolve::__anon640428600102

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 16 · function

```
FProperty * FInstancedPropertyPath::Resolve::__anon640428600102(int32 ChainIndex)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — [&CurrentContainerType, &PropChainRef]
17 Объявляет — const FProperty* SrcProperty = PropChainRef[ChainIndex].PropertyPtr;
18 Возвращает FindFProperty<FProperty>(CurrentContainerType, SrcProperty->GetFName())
```

<a id="sym-1238976"></a>

## FInstancedPropertyPath::Resolve::__anon640428600202

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 22 · function

```
int32 FInstancedPropertyPath::Resolve::__anon640428600202(int32 ChainIndex)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&PropChainRef]
23 Возвращает PropChainRef[ChainIndex].ArrayIndex == INDEX_NONE ? 0 : PropChainRef[ChainIndex].ArrayIndex
```

<a id="sym-1238977"></a>

## FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 134 · function

```
void FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject(FInstancedPropertyPath & PropertyPath,T ContainerAddress,TFunctionRef<void (const FInstancedSubObjRef &,T)> ObjRefFunc)
```

AST · строки 134–252

```
136 Вызывает check(ContainerAddress)
137 Объявляет — const FProperty* TargetProp = PropertyPath.Head();
139 Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(TargetProp))
142   Если (!ArrayProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference))
144     Завершает вызов без значения
147   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ContainerAddress);
148   Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ++ElementIndex)
150     Объявляет — T ValueAddress = ArrayHelper.GetRawPtr(ElementIndex);
152     Вызывает PropertyPath.Push(ArrayProperty->Inner, ElementIndex)
153     Вызывает ForEachInstancedSubObject(PropertyPath, ValueAddress, ObjRefFunc)
154     Вызывает PropertyPath.Pop()
157 Иначе
157   Если (const FMapProperty* MapProperty = CastField<const FMapProperty>(TargetProp))
160     Если (!MapProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference))
162       Завершает вызов без значения
165     Объявляет — FScriptMapHelper MapHelper(MapProperty, ContainerAddress);
166     Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
168       Объявляет — T KeyAddress = MapHelper.GetKeyPtr(It);
169       Объявляет — T ValueAddress = MapHelper.GetValuePtr(It);
172       Вызывает PropertyPath.Push(MapProperty->KeyProp, It.GetLogicalIndex())
173       Вызывает ForEachInstancedSubObject(PropertyPath, KeyAddress, ObjRefFunc)
174       Вызывает PropertyPath.Pop()
176       Вызывает PropertyPath.Push(MapProperty->ValueProp, It.GetLogicalIndex(), true)
177       Вызывает ForEachInstancedSubObject(PropertyPath, ValueAddress, ObjRefFunc)
178       Вызывает PropertyPath.Pop()
181   Иначе
181     Если (const FSetProperty* SetProperty = CastField<const FSetProperty>(TargetProp))
184       Если (!SetProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference))
186         Завершает вызов без значения
189       Объявляет — FScriptSetHelper SetHelper(SetProperty, ContainerAddress);
190       Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
192         Объявляет — T ValueAddress = SetHelper.GetElementPtr(It);
195         Вызывает PropertyPath.Push(SetProperty->ElementProp, It.GetLogicalIndex())
196         Вызывает ForEachInstancedSubObject(PropertyPath, ValueAddress, ObjRefFunc)
197         Вызывает PropertyPath.Pop()
200     Иначе
200       Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(TargetProp))
203         Если (!OptionalProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference))
205           Завершает вызов без значения
208         Если (T ValueAddress = static_cast<T>(OptionalProperty->GetValuePointerForReadOrReplaceIfSet(ContainerAddress)))
210           Вызывает PropertyPath.Push(OptionalProperty->GetValueProperty())
211           Вызывает ForEachInstancedSubObject(PropertyPath, ValueAddress, ObjRefFunc)
212           Вызывает PropertyPath.Pop()
215       Иначе
215         Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(TargetProp))
218           Если (!StructProperty->HasAnyPropertyFlags(CPF_ContainsInstancedReference) || !StructProperty->Struct)
220             Завершает вызов без значения
223           Цикл — for (FProperty* StructProp = StructProperty->Struct->RefLink; StructProp; StructProp = StructProp->NextRef)
225             Цикл — for (int32 ArrayIdx = 0; ArrayIdx < StructProp->ArrayDim; ++ArrayIdx)
227               Объявляет — T ValueAddress = StructProp->ContainerPtrToValuePtr<uint8>(ContainerAddress, ArrayIdx);
229               Вызывает PropertyPath.Push(StructProp, ArrayIdx)
230               Вызывает ForEachInstancedSubObject(PropertyPath, ValueAddress, ObjRefFunc)
231               Вызывает PropertyPath.Pop()
235         Иначе
235           Если (TargetProp->HasAllPropertyFlags(CPF_PersistentInstance))
237             Вызывает ensure(TargetProp->HasAllPropertyFlags(CPF_InstancedReference))
238             Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(TargetProp))
240               Если (UObject* ObjectValue = ObjectProperty->GetObjectPropertyValue(ContainerAddress))
243                 Вызывает ObjRefFunc(FInstancedSubObjRef(ObjectValue, PropertyPath), ContainerAddress)
246             Иначе
```

<a id="sym-1238978"></a>

## FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 254 · prototype

```
void FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject(FInstancedPropertyPath & PropertyPath,void * ContainerAddress,TFunctionRef<void (const FInstancedSubObjRef &,void *)> ObjRefFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238979"></a>

## FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 255 · prototype

```
void FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject(FInstancedPropertyPath & PropertyPath,const void * ContainerAddress,TFunctionRef<void (const FInstancedSubObjRef &,const void *)> ObjRefFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1238980"></a>

## FFindInstancedReferenceSubobjectHelper::Duplicate

Source/Runtime/CoreUObject/Private/InstancedReferenceSubobjectHelper.cpp, строка 257 · function

```
void FFindInstancedReferenceSubobjectHelper::Duplicate(UObject * OldObject,UObject * NewObject,TMap<UObject *,UObject * > & ReferenceReplacementMap,TArray<UObject * > & DuplicatedObjects,TMap<UObject *,UObject * > * OptionalMappings)
```

AST · строки 257–352

```
264 Если (OldObject->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference) && NewObject->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference))
267   Объявляет — TArray<FInstancedSubObjRef> OldInstancedSubObjects;
268   Вызывает GetInstancedSubObjects(OldObject, OldInstancedSubObjects)
269   Если (OldInstancedSubObjects.Num() > 0)
271     Объявляет — TArray<FInstancedSubObjRef> NewInstancedSubObjects;
272     Вызывает GetInstancedSubObjects(NewObject, NewInstancedSubObjects)
273     Перебор — for (const FInstancedSubObjRef& Obj : NewInstancedSubObjects)
275       Объявляет — const bool bNewObjectHasOldOuter = (Obj->GetOuter() == OldObject);
276       Если (bNewObjectHasOldOuter)
278         Объявляет — const bool bKeptByOld = OldInstancedSubObjects.Contains(Obj);
279         Объявляет — const bool bNotHandledYet = !ReferenceReplacementMap.Contains(Obj) && (!OptionalMappings || !OptionalMappings->Contains(Obj));
281         Если (bKeptByOld)
283           Если (bNotHandledYet)
289             Объявляет — UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewObject, Obj->GetFName());
290             Если (ExistingObject)
292               Вызывает ExistingObject->Rename( nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
298             Объявляет — UObject* NewEditInlineSubobject = StaticDuplicateObject(Obj, NewObject, Obj->GetFName());
299             Вызывает ReferenceReplacementMap.Add(Obj, NewEditInlineSubobject)
300             Если (OptionalMappings)
302               Вызывает OptionalMappings->Add(Obj, NewEditInlineSubobject)
310             Вызывает DuplicatedObjects.Add(NewEditInlineSubobject)
312           Иначе
315             Вызывает check(bNewObjectHasOldOuter)
316             Объявляет — UObject* RealNewSubobject = nullptr;
317             Если (OptionalMappings)
319               Объявляет — UObject* const* Entry = OptionalMappings->Find(Obj);
320               Если (Entry)
322                 Записывает в RealNewSubobject значение *Entry
326             Если (!RealNewSubobject)
328               Записывает в RealNewSubobject значение ReferenceReplacementMap.FindChecked(Obj)
330             Если (RealNewSubobject->GetOuter() != NewObject)
332               Объявляет — UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewObject, RealNewSubobject->GetFName());
333               Если (ExistingObject)
335                 Вызывает ExistingObject->Rename( nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
339                 Вызывает ReferenceReplacementMap.Add(ExistingObject, RealNewSubobject)
341               Вызывает RealNewSubobject->Rename( *(RealNewSubobject->GetName()), NewObject, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1238981"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogPackageLocalizationCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1238982"></a>

## FPackageLocalizationCultureCache::FPackageLocalizationCultureCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 12 · function

```
FPackageLocalizationCultureCache::FPackageLocalizationCultureCache(FPackageLocalizationCache * InOwnerCache,const FString & InCultureName)
```

AST · строки 12–27

```
13 Инициализирует — : OwnerCache(InOwnerCache)
15 Записывает в PrioritizedCultureNames значение FInternationalization::Get().GetPrioritizedCultureNames(InCultureName)
18 Перебор — for (const FString& PrioritizedCultureName : PrioritizedCultureNames)
20   Объявляет — FString VerseIdentifier = FCulture::CultureNameToVerseIdentifier(PrioritizedCultureName);
21   Если (PrioritizedCultureName != VerseIdentifier)
23     Вызывает PrioritizedCultureNamesAndVerseIdentifiers.Add(MoveTemp(VerseIdentifier))
25   Вызывает PrioritizedCultureNamesAndVerseIdentifiers.Add(PrioritizedCultureName)
```

<a id="sym-1238983"></a>

## FPackageLocalizationCultureCache::ConditionalUpdateCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 29 · function

```
void FPackageLocalizationCultureCache::ConditionalUpdateCache()
```

AST · строки 29–33

```
31 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
32 Вызывает ConditionalUpdateCache_NoLock()
```

<a id="sym-1238984"></a>

## FPackageLocalizationCultureCache::ConditionalUpdateCache_NoLock

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 35 · function

```
void FPackageLocalizationCultureCache::ConditionalUpdateCache_NoLock()
```

AST · строки 35–65

```
37 Если (PendingSourceRootPathsToSearch.Num() == 0)
39   Завершает вызов без значения
42 Вызывает SCOPED_BOOT_TIMING("FPackageLocalizationCultureCache::ConditionalUpdateCache_NoLock")
43 Объявляет — const double CacheStartTime = FPlatformTime::Seconds();
45 Объявляет — TMap<FString, TArray<FString>> NewSourceToLocalizedPaths;
46 Перебор — for (const FString& SourceRootPath : PendingSourceRootPathsToSearch)
48   Объявляет — TArray<FString>& LocalizedRootPaths = SourcePathsToLocalizedPaths.FindOrAdd(SourceRootPath);
49   Перебор — for (const FString& PrioritizedCultureName : PrioritizedCultureNamesAndVerseIdentifiers)
51     Объявляет — const FString LocalizedRootPath = SourceRootPath / TEXT("L10N") / PrioritizedCultureName;
52     Если (!LocalizedRootPaths.Contains(LocalizedRootPath))
54       Вызывает LocalizedRootPaths.Add(LocalizedRootPath)
55       Вызывает NewSourceToLocalizedPaths.FindOrAdd(SourceRootPath).Add(LocalizedRootPath)
57     Вызывает UE_LOGF(LogPackageLocalizationCache, Verbose, "Processing localized package path '%ls'...", *LocalizedRootPath)
60 Вызывает OwnerCache->FindLocalizedPackages(NewSourceToLocalizedPaths, SourcePackagesToLocalizedPackages)
62 Вызывает UE_LOGF(LogPackageLocalizationCache, Log, "Processed %d localized package path(s) for %d prioritized culture(s) in %0.6f seconds", PendingSourceRootPathsToSearch.Num(), PrioritizedCultureNames.Num(), FPlatformTime::Seconds() - CacheStartTime)
64 Вызывает PendingSourceRootPathsToSearch.Empty()
```

<a id="sym-1238985"></a>

## FPackageLocalizationCultureCache::AddRootSourcePath

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 67 · function

```
void FPackageLocalizationCultureCache::AddRootSourcePath(const FString & InRootPath)
```

AST · строки 67–73

```
69 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
72 Вызывает PendingSourceRootPathsToSearch.AddUnique(InRootPath)
```

<a id="sym-1238986"></a>

## FPackageLocalizationCultureCache::RemoveRootSourcePath

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 75 · function

```
void FPackageLocalizationCultureCache::RemoveRootSourcePath(const FString & InRootPath)
```

AST · строки 75–108

```
77 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
80 Вызывает PendingSourceRootPathsToSearch.Remove(InRootPath)
83 Объявляет — const FString RootPathWithSlash = InRootPath / FString();
86 Цикл — for (auto It = SourcePathsToLocalizedPaths.CreateIterator(); It; ++It)
88   Если (It->Key == InRootPath || It->Key.StartsWith(RootPathWithSlash))
90     Вызывает It.RemoveCurrent()
91     Переходит к следующей итерации — continue;
96 Объявляет — FNameBuilder SourcePackageName;
97 Цикл — for (auto It = SourcePackagesToLocalizedPackages.CreateIterator(); It; ++It)
99   Вызывает SourcePackageName.Reset()
100   Вызывает It->Key.AppendString(SourcePackageName)
102   Если (SourcePackageName.ToView().StartsWith(RootPathWithSlash))
104     Вызывает It.RemoveCurrent()
105     Переходит к следующей итерации — continue;
```

<a id="sym-1238987"></a>

## FPackageLocalizationCultureCache::AddPackage

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 110 · function

```
bool FPackageLocalizationCultureCache::AddPackage(const FString & InPackageName)
```

AST · строки 110–136

```
112 Если (!FPackageName::IsLocalizedPackage(InPackageName))
114   Возвращает false
117 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
120 Перебор — for (const auto& SourcePathToLocalizedPathsPair : SourcePathsToLocalizedPaths)
122   Перебор — for (const FString& LocalizedRootPath : SourcePathToLocalizedPathsPair.Value)
124     Если (InPackageName.StartsWith(LocalizedRootPath, ESearchCase::IgnoreCase))
126       Объявляет — const FName SourcePackageName = *(SourcePathToLocalizedPathsPair.Key / InPackageName.Mid(LocalizedRootPath.Len() + 1));
128       Объявляет — TArray<FName>& PrioritizedLocalizedPackageNames = SourcePackagesToLocalizedPackages.FindOrAdd(SourcePackageName);
129       Вызывает PrioritizedLocalizedPackageNames.AddUnique(*InPackageName)
130       Возвращает true
135 Возвращает false
```

<a id="sym-1238988"></a>

## FPackageLocalizationCultureCache::RemovePackage

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 138 · function

```
bool FPackageLocalizationCultureCache::RemovePackage(const FString & InPackageName)
```

AST · строки 138–167

```
140 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
142 Если (FPackageName::IsLocalizedPackage(InPackageName))
144   Объявляет — const FName LocalizedPackageName = *InPackageName;
148   Перебор — for (auto& SourcePackageToLocalizedPackagesPair : SourcePackagesToLocalizedPackages)
150     Объявляет — TArray<FName>& PrioritizedLocalizedPackageNames = SourcePackageToLocalizedPackagesPair.Value;
151     Если (PrioritizedLocalizedPackageNames.Remove(LocalizedPackageName) > 0)
153       Если (PrioritizedLocalizedPackageNames.Num() == 0)
155         Вызывает SourcePackagesToLocalizedPackages.Remove(SourcePackageToLocalizedPackagesPair.Key)
157       Возвращает true
161 Иначе
163   Возвращает SourcePackagesToLocalizedPackages.Remove(*InPackageName) > 0
166 Возвращает false
```

<a id="sym-1238989"></a>

## FPackageLocalizationCultureCache::Empty

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 169 · function

```
void FPackageLocalizationCultureCache::Empty()
```

AST · строки 169–176

```
171 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
173 Вызывает PendingSourceRootPathsToSearch.Empty()
174 Вызывает SourcePathsToLocalizedPaths.Empty()
175 Вызывает SourcePackagesToLocalizedPackages.Empty()
```

<a id="sym-1238990"></a>

## FPackageLocalizationCultureCache::FindLocalizedPackageName

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 178 · function

```
FName FPackageLocalizationCultureCache::FindLocalizedPackageName(const FName InSourcePackageName)
```

AST · строки 178–190

```
180 Объявляет — FScopeLock Lock(&LocalizedPackagesCS);
182 Вызывает ConditionalUpdateCache_NoLock()
184 Объявляет — const TArray<FName>* const FoundPrioritizedLocalizedPackageNames = SourcePackagesToLocalizedPackages.Find(InSourcePackageName);
185 Объявляет — const FName LocalizedPackageName = (FoundPrioritizedLocalizedPackageNames) ? (*FoundPrioritizedLocalizedPackageNames)[0] : NAME_None;
187 Вызывает UE_CLOGF(!LocalizedPackageName.IsNone(), LogPackageLocalizationCache, Verbose, "Found localized package '%ls' for source package '%ls'", *LocalizedPackageName.ToString(), *InSourcePackageName.ToString())
189 Возвращает LocalizedPackageName
```

<a id="sym-1238991"></a>

## FPackageLocalizationCache::FPackageLocalizationCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 192 · function

```
FPackageLocalizationCache::FPackageLocalizationCache()
```

AST · строки 192–237

```
196 Объявляет — auto ReadAssetGroupClassSettings = [this](const TCHAR* InConfigLogName, const FString& InConfigFilename) { // The config is Group=Class, but we want Class=Group if (const FConfigSection* AssetGroupClassesSection = GConfig->GetSection(TEXT("Internationalization.AssetGroupClasses"), false, InConfigFilename)) { for (const auto& SectionEntryPair : *AssetGroupClassesSection) { const FName GroupName = SectionEntryPair.Key; const FTopLevelAssetPath ClassName = UClass::TryConvertShortTypeNameToPathName<UStruct>(SectionEntryPair.Value.GetValue(), ELogVerbosity::Fatal, TEXT("ReadAssetGroupClassSettings")); const auto* AssetClassGroupPair = AssetClassesToAssetGroups.FindByPredicate([&](const TTuple<FTopLevelAssetPath, FName>& InAssetClassToAssetGroup) { return InAssetClassToAssetGroup.Key == ClassName; }); if (AssetClassGroupPair) { UE_CLOGF(AssetClassGroupPair->Value != ClassName.GetAssetName(), LogPackageLocalizationCache, Warning, "Class '%ls' was already assigned to asset group '%ls', ignoring request to assign it to '%ls' from the %ls configuration.", *ClassName.ToString(), *AssetClassGroupPair->Value.ToString(), *GroupName.ToString(), InConfigLogName); } else { AssetClassesToAssetGroups.Add(MakeTuple(ClassName, GroupName)); UE_LOGF(LogPackageLocalizationCache, Log, "Assigning class '%ls' to asset group '%ls' from the %ls configuration.", *ClassName.ToString(), *GroupName.ToString(), InConfigLogName); } } } };
224 Вызывает ReadAssetGroupClassSettings(TEXT("game"), GGameIni)
225 Вызывает ReadAssetGroupClassSettings(TEXT("engine"), GEngineIni)
227 Записывает в bPackageNameToAssetGroupDirty значение true
230 Объявляет — const FString CurrentCultureName = FInternationalization::Get().GetCurrentLanguage()->GetName();
231 Записывает в CurrentCultureCache значение FindOrAddCacheForCulture_NoLock(CurrentCultureName)
233 Вызывает FInternationalization::Get().OnCultureChanged().AddRaw(this, &FPackageLocalizationCache::HandleCultureChanged)
235 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FPackageLocalizationCache::HandleContentPathMounted)
236 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FPackageLocalizationCache::HandleContentPathDismounted)
```

<a id="sym-1238992"></a>

## FPackageLocalizationCache::FPackageLocalizationCache::__anon3ca09b850102

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 197 · function

```
FPackageLocalizationCache::FPackageLocalizationCache::__anon3ca09b850102(const TCHAR* InConfigLogName, const FString& InConfigFilename)
```

Лямбда AST · строки 197–222

```
196 Захват лямбды — [this]
199 Если (const FConfigSection* AssetGroupClassesSection = GConfig->GetSection(TEXT("Internationalization.AssetGroupClasses"), false, InConfigFilename))
201   Перебор — for (const auto& SectionEntryPair : *AssetGroupClassesSection)
203     Объявляет — const FName GroupName = SectionEntryPair.Key;
204     Объявляет — const FTopLevelAssetPath ClassName = UClass::TryConvertShortTypeNameToPathName<UStruct>(SectionEntryPair.Value.GetValue(), ELogVerbosity::Fatal, TEXT("ReadAssetGroupClassSettings"));
206     Объявляет — const auto* AssetClassGroupPair = AssetClassesToAssetGroups.FindByPredicate([&](const TTuple<FTopLevelAssetPath, FName>& InAssetClassToAssetGroup) { return InAssetClassToAssetGroup.Key == ClassName; });
211     Если (AssetClassGroupPair)
213       Вызывает UE_CLOGF(AssetClassGroupPair->Value != ClassName.GetAssetName(), LogPackageLocalizationCache, Warning, "Class '%ls' was already assigned to asset group '%ls', ignoring request to assign it to '%ls' from the %ls configuration.", *ClassName.ToString(), *AssetClassGroupPair->Value.ToString(), *GroupName.ToString(), InConfigLogName)
215     Иначе
217       Вызывает AssetClassesToAssetGroups.Add(MakeTuple(ClassName, GroupName))
218       Вызывает UE_LOGF(LogPackageLocalizationCache, Log, "Assigning class '%ls' to asset group '%ls' from the %ls configuration.", *ClassName.ToString(), *GroupName.ToString(), InConfigLogName)
```

<a id="sym-1238993"></a>

## FPackageLocalizationCache::FPackageLocalizationCache::__anon3ca09b850102::__anon3ca09b850202

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 207 · function

```
FPackageLocalizationCache::FPackageLocalizationCache::__anon3ca09b850102::__anon3ca09b850202(const TTuple<FTopLevelAssetPath, FName>& InAssetClassToAssetGroup)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&]
208 Возвращает InAssetClassToAssetGroup.Key == ClassName
```

<a id="sym-1238994"></a>

## FPackageLocalizationCache::~FPackageLocalizationCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 239 · function

```
FPackageLocalizationCache::~FPackageLocalizationCache()
```

AST · строки 239–248

```
241 Если (FInternationalization::IsAvailable())
243   Вызывает FInternationalization::Get().OnCultureChanged().RemoveAll(this)
246 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
247 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
```

<a id="sym-1238995"></a>

## FPackageLocalizationCache::InvalidateRootSourcePath

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 250 · function

```
void FPackageLocalizationCache::InvalidateRootSourcePath(const FString & InRootPath)
```

AST · строки 250–261

```
252 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
254 Перебор — for (auto& CultureCachePair : AllCultureCaches)
256   Вызывает CultureCachePair.Value->RemoveRootSourcePath(InRootPath)
257   Вызывает CultureCachePair.Value->AddRootSourcePath(InRootPath)
260 Записывает в bPackageNameToAssetGroupDirty значение true
```

<a id="sym-1238996"></a>

## FPackageLocalizationCache::ConditionalUpdateCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 263 · function

```
void FPackageLocalizationCache::ConditionalUpdateCache()
```

AST · строки 263–273

```
265 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
267 Перебор — for (auto& CultureCachePair : AllCultureCaches)
269   Вызывает CultureCachePair.Value->ConditionalUpdateCache()
272 Вызывает ConditionalUpdatePackageNameToAssetGroupCache_NoLock()
```

<a id="sym-1238997"></a>

## FPackageLocalizationCache::FindLocalizedPackageName

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 275 · function

```
FName FPackageLocalizationCache::FindLocalizedPackageName(const FName InSourcePackageName)
```

AST · строки 275–294

```
277 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
279 Вызывает ConditionalUpdatePackageNameToAssetGroupCache_NoLock()
281 Если (PackageNameToAssetGroup.Num() > 0)
283   Объявляет — const FName AssetGroupName = PackageNameToAssetGroup.FindRef(InSourcePackageName);
284   Если (!AssetGroupName.IsNone())
286     Объявляет — const FCultureRef PrimaryAssetCulture = FInternationalization::Get().GetCurrentAssetGroupCulture(AssetGroupName);
288     Объявляет — TSharedPtr<FPackageLocalizationCultureCache> CultureCache = FindOrAddCacheForCulture_NoLock(PrimaryAssetCulture->GetName());
289     Возвращает (CultureCache.IsValid()) ? CultureCache->FindLocalizedPackageName(InSourcePackageName) : NAME_None
293 Возвращает (CurrentCultureCache.IsValid()) ? CurrentCultureCache->FindLocalizedPackageName(InSourcePackageName) : NAME_None
```

<a id="sym-1238998"></a>

## FPackageLocalizationCache::FindLocalizedPackageNameForCulture

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 296 · function

```
FName FPackageLocalizationCache::FindLocalizedPackageNameForCulture(const FName InSourcePackageName,const FString & InCultureName)
```

AST · строки 296–302

```
298 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
300 Объявляет — TSharedPtr<FPackageLocalizationCultureCache> CultureCache = FindOrAddCacheForCulture_NoLock(InCultureName);
301 Возвращает (CultureCache.IsValid()) ? CultureCache->FindLocalizedPackageName(InSourcePackageName) : NAME_None
```

<a id="sym-1238999"></a>

## FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 304 · function

```
TSharedPtr<FPackageLocalizationCultureCache> FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock(const FString & InCultureName)
```

AST · строки 304–335

```
306 Если (InCultureName.IsEmpty())
308   Возвращает nullptr
312 Объявляет — auto* ExistingCache = AllCultureCaches.FindByPredicate([&](const TTuple<FString, TSharedPtr<FPackageLocalizationCultureCache>>& InCultureCachePair) { return InCultureCachePair.Key == InCultureName; });
317 Если (ExistingCache)
319   Возвращает ExistingCache->Value
323 Объявляет — TSharedPtr<FPackageLocalizationCultureCache> CultureCache = MakeShared<FPackageLocalizationCultureCache>(this, InCultureName);
326 Объявляет — TArray<FString> RootPaths;
327 Вызывает FPackageName::QueryRootContentPaths(RootPaths)
328 Перебор — for (const FString& RootPath : RootPaths)
330   Вызывает CultureCache->AddRootSourcePath(RootPath)
333 Вызывает AllCultureCaches.Add(MakeTuple(InCultureName, CultureCache))
334 Возвращает CultureCache
```

<a id="sym-1239000"></a>

## FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock::__anon3ca09b850302

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 313 · function

```
FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock::__anon3ca09b850302(const TTuple<FString, TSharedPtr<FPackageLocalizationCultureCache>>& InCultureCachePair)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&]
314 Возвращает InCultureCachePair.Key == InCultureName
```

