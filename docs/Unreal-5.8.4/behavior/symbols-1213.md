# Записи 1212001–1213000

[По модулям](README.md) · [Предыдущий том](symbols-1212.md) · [Следующий том](symbols-1214.md)

<a id="sym-1212001"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::Push

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 118 · function

```
void Experimental::RobinHoodHashTable_Private::TFreeList::Push(IndexType NodeIndex)
```

AST · строки 118–172

```
120 Операция — ++NumElements
123 Объявляет — int Index = 1;
124 Объявляет — int Size = FreeList.Num() - 1;
127 Цикл с условием — while (Size > 32)
129   Объявляет — const int LeftoverSize = Size % 2;
130   Записывает в Size значение Size / 2
132   Объявляет — const int CheckIndex = Index + Size;
133   Объявляет — const int IndexIfLess = CheckIndex + LeftoverSize;
135   Записывает в Index значение FreeList[CheckIndex].Start > NodeIndex ? IndexIfLess : Index
139 Объявляет — int ArrayEnd = FMath::Min(Index + Size + 1, FreeList.Num());
140 Цикл с условием — while (Index < ArrayEnd)
142   Если (FreeList[Index].Start < NodeIndex)
144     Выходит из ближайшего цикла или switch — break;
146   Операция — Index++
150 Если (Index < FreeList.Num() && FreeList[Index].End + 1 == NodeIndex)
152   Записывает в FreeList[Index].End значение NodeIndex
155   Если (FreeList[Index - 1].Start - 1 == NodeIndex)
157     Записывает в FreeList[Index - 1].Start значение FreeList[Index].Start
158     Вызывает FreeList.RemoveAt(Index)
160   Завершает вызов без значения
164 Если (FreeList[Index - 1].Start - 1 == NodeIndex)
166   Записывает в FreeList[Index - 1].Start значение NodeIndex
167   Завершает вызов без значения
171 Вызывает FreeList.Insert(FSpan{ NodeIndex , NodeIndex }, Index)
```

<a id="sym-1212002"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::Pop

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 174 · function

```
IndexType Experimental::RobinHoodHashTable_Private::TFreeList::Pop()
```

AST · строки 174–191

```
176 Операция — --NumElements
178 Объявляет — FSpan& Span = FreeList.Last();
179 Объявляет — IndexType Index = Span.Start;
180 Вызывает checkSlow(Index != INDEX_NONE)
181 Если (Span.Start == Span.End)
183   Вызывает FreeList.Pop()
184   Возвращает Index
186 Иначе
188   Операция — Span.Start++
189   Возвращает Index
```

<a id="sym-1212003"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::Contains

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 193 · function

```
bool Experimental::RobinHoodHashTable_Private::TFreeList::Contains(IndexType Index) const
```

AST · строки 193–204

```
195 Цикл — for (int i = FreeList.Num() - 1; i > -0; i--)
197   Объявляет — const FSpan& Span = FreeList[i];
198   Если (Index >= Span.Start && Index <= Span.End)
200     Возвращает true
203 Возвращает false
```

<a id="sym-1212004"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::Empty

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 206 · function

```
void Experimental::RobinHoodHashTable_Private::TFreeList::Empty()
```

AST · строки 206–212

```
208 Вызывает FreeList.Reset(1)
210 Вызывает FreeList.Push(FSpan{ INDEX_NONE, INDEX_NONE })
211 Записывает в NumElements значение 0
```

<a id="sym-1212005"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::Num

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 214 · function

```
int Experimental::RobinHoodHashTable_Private::TFreeList::Num() const
```

AST · строки 214–217

```
216 Возвращает NumElements
```

<a id="sym-1212006"></a>

## Experimental::RobinHoodHashTable_Private::TFreeList::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 219 · function

```
SIZE_T Experimental::RobinHoodHashTable_Private::TFreeList::GetAllocatedSize() const
```

Возвращает результат FreeList.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FreeList.GetAllocatedSize()
```

<a id="sym-1212007"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::TKeyValue

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 240 · function

```
Experimental::RobinHoodHashTable_Private::TKeyValue::TKeyValue(DeducedKeyType && InKey,DeducedValueType && InVal)
```

AST · строки 240–244

```
241 Инициализирует — : Pair(Forward<DeducedKeyType>(InKey) , Forward<DeducedValueType>(InVal))
243 Пустое тело функции.
```

<a id="sym-1212008"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 248 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl()
```

Применяет унарный оператор & к Pair.Value и возвращает результат.

AST · строки 248–251

```
250 Возвращает &Pair.Value
```

<a id="sym-1212009"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 253 · function

```
FindValueTypeConst Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl() const
```

Применяет унарный оператор & к Pair.Value и возвращает результат.

AST · строки 253–256

```
255 Возвращает &Pair.Value
```

<a id="sym-1212010"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 259 · function

```
void Experimental::RobinHoodHashTable_Private::TKeyValue::Update(DeducedValueType && InValue)
```

AST · строки 259–262

```
261 Записывает в Pair.Value значение Forward<DeducedValueType>(InValue)
```

<a id="sym-1212011"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 264 · function

```
ElementType & Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement()
```

Границы Ctags · строки 264–267

```
266 Возвращает Pair
```

<a id="sym-1212012"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 269 · function

```
const ElementType & Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement() const
```

Границы Ctags · строки 269–272

```
271 Возвращает Pair
```

<a id="sym-1212013"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::GetKey

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 274 · function

```
const KeyType & Experimental::RobinHoodHashTable_Private::TKeyValue::GetKey() const
```

Границы Ctags · строки 274–277

```
276 Возвращает Pair.Key
```

<a id="sym-1212014"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::TKeyValue

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 291 · function

```
Experimental::RobinHoodHashTable_Private::TKeyValue::TKeyValue(DeducedKeyType && InKey,FUnitType &&)
```

AST · строки 291–294

```
292 Инициализирует — : Key(Forward<DeducedKeyType>(InKey))
293 Пустое тело функции.
```

<a id="sym-1212015"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 298 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TKeyValue::FindImpl() const
```

Применяет унарный оператор & к Key и возвращает результат.

AST · строки 298–301

```
300 Возвращает &Key
```

<a id="sym-1212016"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 303 · function

```
ElementType & Experimental::RobinHoodHashTable_Private::TKeyValue::GetElement() const
```

Границы Ctags · строки 303–306

```
305 Возвращает Key
```

<a id="sym-1212017"></a>

## Experimental::RobinHoodHashTable_Private::TKeyValue::GetKey

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 308 · function

```
const KeyType & Experimental::RobinHoodHashTable_Private::TKeyValue::GetKey() const
```

Границы Ctags · строки 308–311

```
310 Возвращает Key
```

<a id="sym-1212018"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FData

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 332 · prototype

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FData()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212019"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FData

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 333 · prototype

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FData(const FData &)
```

Явное объявление · строки 333–333

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212020"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 334 · prototype

```
FData & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::operator =(const FData &)
```

Явное объявление · строки 334–334

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212021"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::~FData

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 335 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::~FData()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает Empty()
```

<a id="sym-1212022"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 340 · function

```
SizeType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::GetAllocatedSize() const
```

AST · строки 340–343

```
342 Возвращает KeyVals.GetAllocatedSize() + FreeList.GetAllocatedSize()
```

<a id="sym-1212023"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Allocate

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 346 · function

```
IndexType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Allocate(DeducedKeyType && Key,DeducedValueType && Val,FHashType Hash)
```

AST · строки 346–368

```
348 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
349 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
350 Объявляет — IndexType Index;
351 Если (FreeList.Num() > 0)
353   Записывает в Index значение FreeList.Pop()
354   Операция — ::new ((void*)&KeyVals[Index]) KeyValueType{ Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val) }
355   Записывает в Hashes[Index] значение Hash
358 Иначе
360   Записывает в Index значение KeyVals.Num()
361   Вызывает KeyVals.Push(KeyValueType{ Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val) })
362   Вызывает Hashes.Push(Hash)
364 Вызывает checkSlow(Index != InvalidIndex)
365 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
366 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
367 Возвращает Index
```

<a id="sym-1212024"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Deallocate

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 370 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Deallocate(IndexType Index)
```

AST · строки 370–387

```
372 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
373 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
374 Вызывает FreeList.Push(Index)
375 Записывает в Hashes[Index] значение FHashType()
376 Вызывает KeyVals[Index].~KeyValueType()
377 Ветка препроцессора — #if RUN_HASHTABLE_CONCURENCY_CHECKS
378   Вызывает memset(&KeyVals[Index], 0, sizeof(KeyValueType))
380 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
381 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
```

<a id="sym-1212025"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Contains

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 389 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Contains(IndexType Index) const
```

AST · строки 389–392

```
391 Возвращает Index < (IndexType)KeyVals.Num() && !FreeList.Contains(Index)
```

<a id="sym-1212026"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Get

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 394 · function

```
const KeyValueType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Get(IndexType Index) const
```

Границы Ctags · строки 394–402

```
396 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
397 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) >= 1)
398 Вызывает CHECK_CONCURRENT_ACCESS(Contains(Index))
399 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) >= 0)
400 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
401 Возвращает KeyVals[Index]
```

<a id="sym-1212027"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Get

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 404 · function

```
KeyValueType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Get(IndexType Index)
```

Границы Ctags · строки 404–412

```
406 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
407 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) >= 1)
408 Вызывает CHECK_CONCURRENT_ACCESS(Contains(Index))
409 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) >= 0)
410 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
411 Возвращает KeyVals[Index]
```

<a id="sym-1212028"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Num

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 414 · function

```
SizeType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Num() const
```

AST · строки 414–417

```
416 Возвращает SizeType(KeyVals.Num()) - SizeType(FreeList.Num())
```

<a id="sym-1212029"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::GetMaxIndex

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 419 · function

```
IndexType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::GetMaxIndex() const
```

Возвращает результат KeyVals.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает KeyVals.Num()
```

<a id="sym-1212030"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FIteratorState::operator ==

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 428 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FIteratorState::operator ==(const FIteratorState & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 428–431

```
430 Возвращает Index == Rhs.Index
```

<a id="sym-1212031"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FIteratorState::operator !=

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 433 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::FIteratorState::operator !=(const FIteratorState & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 433–436

```
435 Возвращает Index != Rhs.Index
```

<a id="sym-1212032"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Next

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 439 · function

```
FIteratorState Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Next(FIteratorState State) const
```

AST · строки 439–449

```
441 Цикл — for (;;)
443   Записывает в State.Index значение (State.Index + 1) & InvalidIndex
444   Если (State.Index >= uint32(KeyVals.Num()) || Hashes[State.Index].IsOccupied())
446     Возвращает FIteratorState{ State.Index }
```

<a id="sym-1212033"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Start

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 451 · function

```
FIteratorState Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Start() const
```

Возвращает результат Next с аргументами FIteratorState{ InvalidIndex }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает Next(FIteratorState{ InvalidIndex })
```

<a id="sym-1212034"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::End

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 456 · function

```
FIteratorState Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::End() const
```

AST · строки 456–459

```
458 Возвращает FIteratorState{ IndexType(KeyVals.Num()) }
```

<a id="sym-1212035"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Empty

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 461 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Empty()
```

AST · строки 461–474

```
463 Объявляет — FIteratorState Iter = Start();
464 Объявляет — FIteratorState EndIter = End();
465 Цикл с условием — while (Iter != EndIter)
467   Вызывает KeyVals[Iter.Index].~KeyValueType()
468   Записывает в Iter значение Next(Iter)
470 Вызывает KeyVals.SetNumUnsafeInternal(0)
471 Вызывает KeyVals.Empty()
472 Вызывает FreeList.Empty()
473 Вызывает Hashes.Empty()
```

<a id="sym-1212036"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Reserve

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 476 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FData::Reserve(SizeType ReserveNum)
```

Передаёт управление KeyVals.Reserve с аргументами ReserveNum. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает KeyVals.Reserve(ReserveNum)
```

<a id="sym-1212037"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ModTableSize

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 490 · function

```
IndexType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ModTableSize(IndexType HashValue) const
```

AST · строки 490–493

```
492 Возвращает HashValue & SizePow2Minus1
```

<a id="sym-1212038"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::InsertIntoTable

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 495 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::InsertIntoTable(IndexType Index,FHashType Hash)
```

AST · строки 495–538

```
497 Объявляет — IndexType InsertIndex = Index;
498 Объявляет — FHashType InsertHash = Hash;
499 Объявляет — IndexType CurrentBucket = ModTableSize(Hash.AsUInt());
500 Объявляет — IndexType InsertDistance = 0;
501 Цикл — for (;;)
503   Объявляет — IndexType OtherDistance = ModTableSize(CurrentBucket - HashData[CurrentBucket].AsUInt());
505   Вызывает checkSlow(HashData[CurrentBucket].IsFree() || OtherDistance <= MaximumDistance)
506   Вызывает checkSlow(CurrentBucket == (ModTableSize(ModTableSize(HashData[CurrentBucket].AsUInt()) + OtherDistance)))
508   Если (HashData[CurrentBucket].IsFree())
510     Если (InsertDistance > MaximumDistance)
512       Записывает в MaximumDistance значение InsertDistance
515     Записывает в IndexData[CurrentBucket] значение InsertIndex
516     Записывает в HashData[CurrentBucket] значение InsertHash
517     Выходит из ближайшего цикла или switch — break;
519   Иначе
519     Если (OtherDistance < InsertDistance)
521       Если (InsertDistance > MaximumDistance)
523         Записывает в MaximumDistance значение InsertDistance
526       Объявляет — IndexType OtherIndex = IndexData[CurrentBucket];
527       Объявляет — FHashType OtherHash = HashData[CurrentBucket];
528       Записывает в IndexData[CurrentBucket] значение InsertIndex
529       Записывает в HashData[CurrentBucket] значение InsertHash
531       Записывает в InsertDistance значение OtherDistance
532       Записывает в InsertIndex значение OtherIndex
533       Записывает в InsertHash значение OtherHash
535   Операция — InsertDistance++
536   Записывает в CurrentBucket значение ModTableSize(CurrentBucket + 1)
```

<a id="sym-1212039"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrUpdateIdByHashInternal

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 542 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrUpdateIdByHashInternal(FHashType HashValue,DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 542–599

```
544 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
545 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
547 Вызывает checkSlow(HashValue == ComputeHash(Key))
548 Объявляет — IndexType BucketIndex = ModTableSize(HashValue.AsUInt());
549 Объявляет — const IndexType EndBucketIndex = ModTableSize(HashValue.AsUInt() + MaximumDistance + 1);
550 Тело цикла — do
552   Если (HashValue == HashData[BucketIndex])
554     Если (Hasher::Matches(Key, KeyValueData.Get(IndexData[BucketIndex]).GetKey()))
556       Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
557       Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
558       Записывает в bIsAlreadyInMap значение true
559       Если (UpdateValue)
561         Вызывает KeyValueData.Get(IndexData[BucketIndex]).Update(Forward<DeducedValueType>(Val))
563       Возвращает IndexData[BucketIndex]
567   Записывает в BucketIndex значение ModTableSize(BucketIndex + 1)
550 Условие продолжения — (BucketIndex != EndBucketIndex)
570 Если ((KeyValueData.Num() * LoadFactorQuotient) >= (SizePow2Minus1 * LoadFactorDivisor))
572   Объявляет — TArray<IndexType, InlineOneAllocatorType> IndexDataOld = MoveTemp(IndexData);
573   Объявляет — TArray<FHashType, InlineOneAllocatorType> HashDataOld = MoveTemp(HashData);
574   Объявляет — IndexType OldSizePow2Minus1 = SizePow2Minus1;
575   Записывает в SizePow2Minus1 значение SizePow2Minus1 * 2 + 1
576   Записывает в MaximumDistance значение 0
577   Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
578   Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
579   Вызывает HashData.Reserve(SizePow2Minus1 + 1)
580   Вызывает HashData.AddDefaulted(SizePow2Minus1 + 1)
582   Цикл — for (IndexType Index = 0; Index <= OldSizePow2Minus1; Index++)
584     Если (HashDataOld[Index].IsOccupied())
586       Вызывает InsertIntoTable(IndexDataOld[Index], HashDataOld[Index])
591 Объявляет — IndexType InsertIndex = KeyValueData.Allocate(Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), HashValue);
592 Вызывает InsertIntoTable(InsertIndex, HashValue)
594 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
595 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
597 Записывает в bIsAlreadyInMap значение false
598 Возвращает FHashElementId(InsertIndex)
```

<a id="sym-1212040"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 603 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAddIdByHash(FHashType HashValue,DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 603–606

```
605 Возвращает FindOrUpdateIdByHashInternal<false>(HashValue, Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap)
```

<a id="sym-1212041"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 609 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAddId(DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 609–613

```
611 Объявляет — FHashType HashValue = ComputeHash(Key);
612 Возвращает FindOrAddIdByHash(HashValue, Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap)
```

<a id="sym-1212042"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 616 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindOrAdd(DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 616–620

```
618 Объявляет — FHashElementId Id = FindOrAddId(Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap);
619 Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
```

<a id="sym-1212043"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 623 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::UpdateIdByHash(FHashType HashValue,DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 623–626

```
625 Возвращает FindOrUpdateIdByHashInternal<true>(HashValue, Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap)
```

<a id="sym-1212044"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 629 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::UpdateId(DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 629–633

```
631 Объявляет — FHashType HashValue = ComputeHash(Key);
632 Возвращает UpdateIdByHash(HashValue, Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap)
```

<a id="sym-1212045"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 636 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Update(DeducedKeyType && Key,DeducedValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 636–640

```
638 Объявляет — FHashElementId Id = UpdateId(Forward<DeducedKeyType>(Key), Forward<DeducedValueType>(Val), bIsAlreadyInMap);
639 Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
```

<a id="sym-1212046"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 642 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable()
```

AST · строки 642–646

```
644 Вызывает IndexData.Reserve(1)
644 Вызывает IndexData.AddUninitialized()
645 Вызывает HashData.Reserve(1)
645 Вызывает HashData.AddDefaulted()
```

<a id="sym-1212047"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 648 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable(const TRobinHoodHashTable & Other)
```

AST · строки 648–664

```
650 Записывает в SizePow2Minus1 значение Other.SizePow2Minus1
651 Записывает в MaximumDistance значение Other.MaximumDistance
652 Записывает в KeyValueData значение Other.KeyValueData
654 Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
655 Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
656 Вызывает HashData.Reserve(SizePow2Minus1 + 1)
657 Вызывает HashData.AddUninitialized(SizePow2Minus1 + 1)
659 Цикл — for (uint32 Idx = 0; Idx <= SizePow2Minus1; Idx++)
661   Записывает в IndexData[Idx] значение Other.IndexData[Idx]
662   Записывает в HashData[Idx] значение Other.HashData[Idx]
```

<a id="sym-1212048"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 666 · function

```
TRobinHoodHashTable & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::operator =(const TRobinHoodHashTable & Other)
```

Границы Ctags · строки 666–687

```
668 Если (this != &Other)
670   Записывает в SizePow2Minus1 значение Other.SizePow2Minus1
671   Записывает в MaximumDistance значение Other.MaximumDistance
672   Записывает в KeyValueData значение Other.KeyValueData
674   Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
675   Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
676   Вызывает HashData.Reserve(SizePow2Minus1 + 1)
677   Вызывает HashData.AddUninitialized(SizePow2Minus1 + 1)
679   Цикл — for (uint32 Idx = 0; Idx <= SizePow2Minus1; Idx++)
681     Записывает в IndexData[Idx] значение Other.IndexData[Idx]
682     Записывает в HashData[Idx] значение Other.HashData[Idx]
686 Возвращает *this
```

<a id="sym-1212049"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 689 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::TRobinHoodHashTable(TRobinHoodHashTable && Other)
```

AST · строки 689–699

```
691 Записывает в SizePow2Minus1 значение Other.SizePow2Minus1
692 Записывает в MaximumDistance значение Other.MaximumDistance
693 Записывает в KeyValueData значение MoveTemp(Other.KeyValueData)
695 Записывает в IndexData значение MoveTemp(Other.IndexData)
696 Записывает в HashData значение MoveTemp(Other.HashData)
698 Вызывает Other.Empty()
```

<a id="sym-1212050"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 701 · function

```
TRobinHoodHashTable & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::operator =(TRobinHoodHashTable && Other)
```

Границы Ctags · строки 701–716

```
703 Если (this != &Other)
705   Записывает в SizePow2Minus1 значение Other.SizePow2Minus1
706   Записывает в MaximumDistance значение Other.MaximumDistance
707   Записывает в KeyValueData значение MoveTemp(Other.KeyValueData)
709   Записывает в IndexData значение MoveTemp(Other.IndexData)
710   Записывает в HashData значение MoveTemp(Other.HashData)
712   Вызывает Other.Empty()
715 Возвращает *this
```

<a id="sym-1212051"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ComputeHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 719 · function

```
FHashType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ComputeHash(const KeyType & Key)
```

AST · строки 719–724

```
721 Объявляет — typename FHashType::IntType HashValue = Hasher::GetKeyHash(Key);
722 Объявляет — constexpr typename FHashType::IntType HashBits = (~(1 << (sizeof(typename FHashType::IntType) * 8 - 1)));
723 Возвращает FHashType(HashValue & HashBits)
```

<a id="sym-1212052"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::FIteratorType

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 734 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::FIteratorType(FData & InData,bool bIsStartIterator)
```

AST · строки 734–744

```
734 Инициализирует — : Data(InData)
736 Если (bIsStartIterator)
738   Записывает в State значение Data.Start()
740 Иначе
742   Записывает в State значение Data.End()
```

<a id="sym-1212053"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator ==

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 747 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator ==(const FIteratorType & Rhs) const
```

AST · строки 747–750

```
749 Возвращает State == Rhs.State && &Data == &Rhs.Data
```

<a id="sym-1212054"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator !=

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 752 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator !=(const FIteratorType & Rhs) const
```

AST · строки 752–755

```
754 Возвращает State != Rhs.State || &Data != &Rhs.Data
```

<a id="sym-1212055"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator *

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 757 · function

```
ElementType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator *() const
```

Границы Ctags · строки 757–760

```
759 Возвращает Data.Get(State.Index).GetElement()
```

<a id="sym-1212056"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator ++

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 762 · function

```
FIteratorType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::operator ++()
```

Границы Ctags · строки 762–766

```
764 Записывает в State значение Data.Next(State)
765 Возвращает *this
```

<a id="sym-1212057"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::GetElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 768 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FIteratorType::GetElementId() const
```

Возвращает результат FHashElementId с аргументами State.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает FHashElementId(State.Index)
```

<a id="sym-1212058"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::begin

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 774 · function

```
FIteratorType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::begin()
```

Возвращает результат FIteratorType с аргументами KeyValueData, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает FIteratorType(KeyValueData, true)
```

<a id="sym-1212059"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::end

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 779 · function

```
FIteratorType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::end()
```

Возвращает результат FIteratorType с аргументами KeyValueData, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FIteratorType(KeyValueData, false)
```

<a id="sym-1212060"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::FConstIteratorType

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 792 · function

```
Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::FConstIteratorType(const FData & InData,bool bIsStartIterator)
```

AST · строки 792–802

```
792 Инициализирует — : Data(InData)
794 Если (bIsStartIterator)
796   Записывает в State значение Data.Start()
798 Иначе
800   Записывает в State значение Data.End()
```

<a id="sym-1212061"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator ==

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 805 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator ==(const FConstIteratorType & Rhs) const
```

AST · строки 805–808

```
807 Возвращает State == Rhs.State && &Data == &Rhs.Data
```

<a id="sym-1212062"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator !=

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 810 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator !=(const FConstIteratorType & Rhs) const
```

AST · строки 810–813

```
812 Возвращает State != Rhs.State || &Data != &Rhs.Data
```

<a id="sym-1212063"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator *

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 815 · function

```
const ElementType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator *() const
```

Границы Ctags · строки 815–818

```
817 Возвращает Data.Get(State.Index).GetElement()
```

<a id="sym-1212064"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator ++

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 820 · function

```
FConstIteratorType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::operator ++()
```

Границы Ctags · строки 820–824

```
822 Записывает в State значение Data.Next(State)
823 Возвращает *this
```

<a id="sym-1212065"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::GetElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 826 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FConstIteratorType::GetElementId() const
```

Возвращает результат FHashElementId с аргументами State.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает FHashElementId(State.Index)
```

<a id="sym-1212066"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::begin

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 832 · function

```
FConstIteratorType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::begin() const
```

Возвращает результат FConstIteratorType с аргументами KeyValueData, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает FConstIteratorType(KeyValueData, true)
```

<a id="sym-1212067"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::end

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 837 · function

```
FConstIteratorType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::end() const
```

Возвращает результат FConstIteratorType с аргументами KeyValueData, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает FConstIteratorType(KeyValueData, false)
```

<a id="sym-1212068"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 842 · function

```
SizeType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetAllocatedSize() const
```

AST · строки 842–845

```
844 Возвращает KeyValueData.GetAllocatedSize() + IndexData.GetAllocatedSize() + HashData.GetAllocatedSize()
```

<a id="sym-1212069"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Num

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 847 · function

```
int32 Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Num() const
```

AST · строки 847–850

```
849 Возвращает (int32)KeyValueData.Num()
```

<a id="sym-1212070"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetMaxIndex

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 852 · function

```
IndexType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetMaxIndex() const
```

Возвращает результат KeyValueData.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает KeyValueData.GetMaxIndex()
```

<a id="sym-1212071"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetByElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 857 · function

```
ElementType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetByElementId(FHashElementId Id)
```

Границы Ctags · строки 857–860

```
859 Возвращает KeyValueData.Get(Id.GetIndex()).GetElement()
```

<a id="sym-1212072"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetByElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 862 · function

```
const ElementType & Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::GetByElementId(FHashElementId Id) const
```

Границы Ctags · строки 862–865

```
864 Возвращает KeyValueData.Get(Id.GetIndex()).GetElement()
```

<a id="sym-1212073"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ContainsElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 867 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::ContainsElementId(FHashElementId Id) const
```

AST · строки 867–870

```
869 Возвращает KeyValueData.Contains(Id.GetIndex())
```

<a id="sym-1212074"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 872 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindIdByHash(const FHashType HashValue,const KeyType & ComparableKey) const
```

AST · строки 872–899

```
874 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
875 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) >= 1)
877 Вызывает checkSlow(HashValue == ComputeHash(ComparableKey))
878 Объявляет — IndexType BucketIndex = ModTableSize(HashValue.AsUInt());
879 Объявляет — const IndexType EndBucketIndex = ModTableSize(HashValue.AsUInt() + MaximumDistance + 1);
880 Тело цикла — do
882   Если (HashValue == HashData[BucketIndex])
884     Если (Hasher::Matches(ComparableKey, KeyValueData.Get(IndexData[BucketIndex]).GetKey()))
886       Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) >= 0)
887       Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
888       Возвращает FHashElementId(IndexData[BucketIndex])
892   Записывает в BucketIndex значение ModTableSize(BucketIndex + 1)
880 Условие продолжения — (BucketIndex != EndBucketIndex)
895 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) >= 0)
896 Вызывает CHECK_CONCURRENT_ACCESS(ConcurrentWriters == 0)
898 Возвращает FHashElementId()
```

<a id="sym-1212075"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 901 · function

```
FHashElementId Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindId(const KeyType & Key) const
```

AST · строки 901–905

```
903 Объявляет — const FHashType HashValue = ComputeHash(Key);
904 Возвращает FindIdByHash(HashValue, Key)
```

<a id="sym-1212076"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 907 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindByHash(const FHashType HashValue,const KeyType & Key)
```

AST · строки 907–916

```
909 Объявляет — FHashElementId Id = FindIdByHash(HashValue, Key);
910 Если (Id.IsValid())
912   Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
915 Возвращает nullptr
```

<a id="sym-1212077"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Find

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 918 · function

```
FindValueType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Find(const KeyType & Key)
```

AST · строки 918–927

```
920 Объявляет — FHashElementId Id = FindId(Key);
921 Если (Id.IsValid())
923   Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
926 Возвращает nullptr
```

<a id="sym-1212078"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 929 · function

```
const FindValueType Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::FindByHash(const FHashType HashValue,const KeyType & Key) const
```

AST · строки 929–938

```
931 Объявляет — FHashElementId Id = FindIdByHash(HashValue, Key);
932 Если (Id.IsValid())
934   Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
937 Возвращает nullptr
```

<a id="sym-1212079"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Find

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 940 · function

```
FindValueTypeConst Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Find(const KeyType & Key) const
```

AST · строки 940–949

```
942 Объявляет — FHashElementId Id = FindId(Key);
943 Если (Id.IsValid())
945   Возвращает KeyValueData.Get(Id.GetIndex()).FindImpl()
948 Возвращает nullptr
```

<a id="sym-1212080"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::RemoveByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 951 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::RemoveByHash(const FHashType HashValue,const KeyType & ComparableKey)
```

AST с фрагментами · строки 951–1001

```
953 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
954 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
956 Объявляет — bool bIsFoundInMap = false;
957 Вызывает checkSlow(HashValue == ComputeHash(ComparableKey))
958 Объявляет — IndexType BucketIndex = ModTableSize(HashValue.AsUInt());
959 Объявляет — const IndexType EndBucketIndex = ModTableSize(HashValue.AsUInt() + MaximumDistance + 1);
960 Тело цикла — do
962   Если (HashValue == HashData[BucketIndex])
964     Если (Hasher::Matches(ComparableKey, KeyValueData.Get(IndexData[BucketIndex]).GetKey()))
966       Вызывает KeyValueData.Deallocate(IndexData[BucketIndex])
967       Записывает в HashData[BucketIndex] значение FHashType()
968       Записывает в bIsFoundInMap значение true
969       Выходит из ближайшего цикла или switch — break;
973   Записывает в BucketIndex значение ModTableSize(BucketIndex + 1)
960 Условие продолжения — (BucketIndex != EndBucketIndex)
976 Если (bIsFoundInMap && (KeyValueData.Num() * LoadFactorQuotient * 4) < (SizePow2Minus1 * LoadFactorDivisor))
978   Объявляет — TArray<IndexType, InlineOneAllocatorType> IndexDataOld = MoveTemp(IndexData);
979   Объявляет — TArray<FHashType, InlineOneAllocatorType> HashDataOld = MoveTemp(HashData);
980   Объявляет — IndexType OldSizePow2Minus1 = SizePow2Minus1;
981   Записывает в SizePow2Minus1 значение SizePow2Minus1 / 2
982   Записывает в MaximumDistance значение 0
983   Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
984   Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
985   Вызывает HashData.Reserve(SizePow2Minus1 + 1)
986   Вызывает HashData.AddDefaulted(SizePow2Minus1 + 1)
988   Цикл — for (IndexType Index = 0; Index <= OldSizePow2Minus1; Index++)
990     Если (HashDataOld[Index].IsOccupied())
992       Вызывает InsertIntoTable(IndexDataOld[Index], HashDataOld[Index])
997 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
998 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
1000 Возвращает bIsFoundInMap
```

<a id="sym-1212081"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Remove

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1003 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Remove(const KeyType & Key)
```

AST · строки 1003–1007

```
1005 Объявляет — const FHashType HashValue = ComputeHash(Key);
1006 Возвращает RemoveByHash(HashValue, Key)
```

<a id="sym-1212082"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::RemoveByElementId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1009 · function

```
bool Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::RemoveByElementId(FHashElementId Id)
```

AST · строки 1009–1057

```
1011 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
1012 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
1014 Объявляет — bool bIsFoundInMap = false;
1015 Объявляет — FHashType HashValue = KeyValueData.Hashes[Id.GetIndex()];
1016 Объявляет — IndexType BucketIndex = ModTableSize(HashValue.AsUInt());
1017 Объявляет — const IndexType EndBucketIndex = ModTableSize(HashValue.AsUInt() + MaximumDistance + 1);
1018 Тело цикла — do
1020   Если (Id.GetIndex() == IndexData[BucketIndex])
1022     Вызывает checkSlow(HashData[BucketIndex] == HashValue)
1023     Вызывает KeyValueData.Deallocate(IndexData[BucketIndex])
1024     Записывает в HashData[BucketIndex] значение FHashType()
1025     Записывает в bIsFoundInMap значение true
1026     Выходит из ближайшего цикла или switch — break;
1029   Записывает в BucketIndex значение ModTableSize(BucketIndex + 1)
1018 Условие продолжения — (BucketIndex != EndBucketIndex)
1032 Если (bIsFoundInMap && (KeyValueData.Num() * LoadFactorQuotient * 4) < (SizePow2Minus1 * LoadFactorDivisor))
1034   Объявляет — TArray<IndexType, InlineOneAllocatorType> IndexDataOld = MoveTemp(IndexData);
1035   Объявляет — TArray<FHashType, InlineOneAllocatorType> HashDataOld = MoveTemp(HashData);
1036   Объявляет — IndexType OldSizePow2Minus1 = SizePow2Minus1;
1037   Записывает в SizePow2Minus1 значение SizePow2Minus1 / 2
1038   Записывает в MaximumDistance значение 0
1039   Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
1040   Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
1041   Вызывает HashData.Reserve(SizePow2Minus1 + 1)
1042   Вызывает HashData.AddDefaulted(SizePow2Minus1 + 1)
1044   Цикл — for (IndexType Index = 0; Index <= OldSizePow2Minus1; Index++)
1046     Если (HashDataOld[Index].IsOccupied())
1048       Вызывает InsertIntoTable(IndexDataOld[Index], HashDataOld[Index])
1053 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
1054 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
1056 Возвращает bIsFoundInMap
```

<a id="sym-1212083"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Empty

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1059 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Empty()
```

AST · строки 1059–1074

```
1061 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
1062 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
1064 Вызывает IndexData.Empty(1)
1065 Вызывает IndexData.AddUninitialized()
1066 Вызывает HashData.Empty(1)
1067 Вызывает HashData.AddDefaulted()
1068 Вызывает KeyValueData.Empty()
1069 Записывает в SizePow2Minus1 значение 0
1070 Записывает в MaximumDistance значение 0
1072 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
1073 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
```

<a id="sym-1212084"></a>

## Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Reserve

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1076 · function

```
void Experimental::RobinHoodHashTable_Private::TRobinHoodHashTable::Reserve(SizeType ReserveNum)
```

AST · строки 1076–1115

```
1078 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentWriters) == 1)
1079 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedIncrement(&ConcurrentReaders) == 1)
1081 Если (ReserveNum > KeyValueData.Num())
1083   Вызывает KeyValueData.Reserve(ReserveNum)
1085   Объявляет — IndexType NewSizePow2Minus1 = SizePow2Minus1;
1086   Цикл с условием — while ((ReserveNum * LoadFactorQuotient) >= (NewSizePow2Minus1 * LoadFactorDivisor))
1088     Записывает в NewSizePow2Minus1 значение NewSizePow2Minus1 * 2 + 1
1091   Если (NewSizePow2Minus1 > SizePow2Minus1)
1093     Объявляет — TArray<IndexType, InlineOneAllocatorType> IndexDataOld = MoveTemp(IndexData);
1094     Объявляет — TArray<FHashType, InlineOneAllocatorType> HashDataOld = MoveTemp(HashData);
1095     Объявляет — IndexType OldSizePow2Minus1 = SizePow2Minus1;
1096     Записывает в SizePow2Minus1 значение NewSizePow2Minus1
1097     Записывает в MaximumDistance значение 0
1098     Вызывает IndexData.Reserve(SizePow2Minus1 + 1)
1099     Вызывает IndexData.AddUninitialized(SizePow2Minus1 + 1)
1100     Вызывает HashData.Reserve(SizePow2Minus1 + 1)
1101     Вызывает HashData.AddDefaulted(SizePow2Minus1 + 1)
1103     Цикл — for (IndexType Index = 0; Index <= OldSizePow2Minus1; Index++)
1105       Если (HashDataOld[Index].IsOccupied())
1107         Вызывает InsertIntoTable(IndexDataOld[Index], HashDataOld[Index])
1113 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentReaders) == 0)
1114 Вызывает CHECK_CONCURRENT_ACCESS(FPlatformAtomics::InterlockedDecrement(&ConcurrentWriters) == 0)
```

<a id="sym-1212085"></a>

## Experimental::TRobinHoodHashMap::TRobinHoodHashMap

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1142 · function

```
Experimental::TRobinHoodHashMap::TRobinHoodHashMap()
```

AST · строки 1142–1145

```
1142 Инициализирует — : Base()
1144 Операция — static_assert(sizeof(Base) == sizeof(TRobinHoodHashMap), "This class should only limit the interface and not implement anything");
```

<a id="sym-1212086"></a>

## Experimental::TRobinHoodHashMap::TRobinHoodHashMap

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1147 · prototype

```
Experimental::TRobinHoodHashMap::TRobinHoodHashMap(const TRobinHoodHashMap & Other)
```

Явное объявление · строки 1147–1147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212087"></a>

## Experimental::TRobinHoodHashMap::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1148 · prototype

```
TRobinHoodHashMap & Experimental::TRobinHoodHashMap::operator =(const TRobinHoodHashMap & Other)
```

Явное объявление · строки 1148–1148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212088"></a>

## Experimental::TRobinHoodHashMap::TRobinHoodHashMap

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1149 · prototype

```
Experimental::TRobinHoodHashMap::TRobinHoodHashMap(TRobinHoodHashMap && Other)
```

Явное объявление · строки 1149–1149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212089"></a>

## Experimental::TRobinHoodHashMap::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1150 · prototype

```
TRobinHoodHashMap & Experimental::TRobinHoodHashMap::operator =(TRobinHoodHashMap && Other)
```

Явное объявление · строки 1150–1150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212090"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1152 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::FindOrAddIdByHash с аргументами HashValue, Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1155

```
1154 Возвращает Base::FindOrAddIdByHash(HashValue, Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212091"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1157 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1157–1160

```
1159 Возвращает Base::FindOrAddIdByHash(HashValue, Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212092"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1162 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1162–1165

```
1164 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212093"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1167 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1167–1170

```
1169 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212094"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1172 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::FindOrAddId с аргументами Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1175

```
1174 Возвращает Base::FindOrAddId(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212095"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1177 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1177–1180

```
1179 Возвращает Base::FindOrAddId(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212096"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1182 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1182–1185

```
1184 Возвращает Base::FindOrAddId(MoveTemp(Key), Val)
```

<a id="sym-1212097"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1187 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1187–1190

```
1189 Возвращает Base::FindOrAddId(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212098"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1192 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::FindOrAdd с аргументами Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1192–1195

```
1194 Возвращает Base::FindOrAdd(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212099"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1197 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1197–1200

```
1199 Возвращает Base::FindOrAdd(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212100"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1202 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1202–1205

```
1204 Возвращает Base::FindOrAdd(MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212101"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1207 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1207–1210

```
1209 Возвращает Base::FindOrAdd(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212102"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1212 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key,const ValueType & Val)
```

AST · строки 1212–1216

```
1214 Объявляет — bool bIsAlreadyInMap;
1215 Возвращает Base::FindOrAddIdByHash(HashValue, Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212103"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1218 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key,ValueType && Val)
```

AST · строки 1218–1222

```
1220 Объявляет — bool bIsAlreadyInMap;
1221 Возвращает Base::FindOrAddIdByHash(HashValue, Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212104"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1224 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,KeyType && Key,const ValueType & Val)
```

AST · строки 1224–1228

```
1226 Объявляет — bool bIsAlreadyInMap;
1227 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212105"></a>

## Experimental::TRobinHoodHashMap::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1230 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddIdByHash(FHashType HashValue,KeyType && Key,ValueType && Val)
```

AST · строки 1230–1234

```
1232 Объявляет — bool bIsAlreadyInMap;
1233 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212106"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1236 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(const KeyType & Key,const ValueType & Val)
```

AST · строки 1236–1240

```
1238 Объявляет — bool bIsAlreadyInMap;
1239 Возвращает Base::FindOrAddId(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212107"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1242 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(const KeyType & Key,ValueType && Val)
```

AST · строки 1242–1246

```
1244 Объявляет — bool bIsAlreadyInMap;
1245 Возвращает Base::FindOrAddId(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212108"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1248 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(KeyType && Key,const ValueType & Val)
```

AST · строки 1248–1252

```
1250 Объявляет — bool bIsAlreadyInMap;
1251 Возвращает Base::FindOrAddId(MoveTemp(Key), Val)
```

<a id="sym-1212109"></a>

## Experimental::TRobinHoodHashMap::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1254 · function

```
FHashElementId Experimental::TRobinHoodHashMap::FindOrAddId(KeyType && Key,ValueType && Val)
```

AST · строки 1254–1258

```
1256 Объявляет — bool bIsAlreadyInMap;
1257 Возвращает Base::FindOrAddId(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212110"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1260 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(const KeyType & Key,const ValueType & Val)
```

AST · строки 1260–1264

```
1262 Объявляет — bool bIsAlreadyInMap;
1263 Возвращает Base::FindOrAdd(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212111"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1266 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(const KeyType & Key,ValueType && Val)
```

AST · строки 1266–1270

```
1268 Объявляет — bool bIsAlreadyInMap;
1269 Возвращает Base::FindOrAdd(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212112"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1272 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(KeyType && Key,const ValueType & Val)
```

AST · строки 1272–1276

```
1274 Объявляет — bool bIsAlreadyInMap;
1275 Возвращает Base::FindOrAdd(MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212113"></a>

## Experimental::TRobinHoodHashMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1278 · function

```
FindValueType Experimental::TRobinHoodHashMap::FindOrAdd(KeyType && Key,ValueType && Val)
```

AST · строки 1278–1282

```
1280 Объявляет — bool bIsAlreadyInMap;
1281 Возвращает Base::FindOrAdd(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212114"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1284 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::UpdateIdByHash с аргументами HashValue, Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1284–1287

```
1286 Возвращает Base::UpdateIdByHash(HashValue, Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212115"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1289 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1289–1292

```
1291 Возвращает Base::UpdateIdByHash(HashValue, Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212116"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1294 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1294–1297

```
1296 Возвращает Base::UpdateIdByHash(HashValue, MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212117"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1299 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1299–1302

```
1301 Возвращает Base::UpdateIdByHash(HashValue, MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212118"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1304 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::UpdateId с аргументами Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1307

```
1306 Возвращает Base::UpdateId(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212119"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1309 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1309–1312

```
1311 Возвращает Base::UpdateId(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212120"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1314 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1314–1317

```
1316 Возвращает Base::UpdateId(MoveTemp(Key), Val)
```

<a id="sym-1212121"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1319 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1319–1322

```
1321 Возвращает Base::UpdateId(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212122"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1324 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(const KeyType & Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

Возвращает результат Base::Update с аргументами Key, Val, bIsAlreadyInMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает Base::Update(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212123"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1329 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(const KeyType & Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1329–1332

```
1331 Возвращает Base::Update(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212124"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1334 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(KeyType && Key,const ValueType & Val,bool & bIsAlreadyInMap)
```

AST · строки 1334–1337

```
1336 Возвращает Base::Update(MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212125"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1339 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(KeyType && Key,ValueType && Val,bool & bIsAlreadyInMap)
```

AST · строки 1339–1342

```
1341 Возвращает Base::Update(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212126"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1344 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,const KeyType & Key,const ValueType & Val)
```

AST · строки 1344–1348

```
1346 Объявляет — bool bIsAlreadyInMap;
1347 Возвращает Base::UpdateIdByHash(HashValue, Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212127"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1350 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,const KeyType & Key,ValueType && Val)
```

AST · строки 1350–1354

```
1352 Объявляет — bool bIsAlreadyInMap;
1353 Возвращает Base::UpdateIdByHash(HashValue, Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212128"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1356 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,KeyType && Key,const ValueType & Val)
```

AST · строки 1356–1360

```
1358 Объявляет — bool bIsAlreadyInMap;
1359 Возвращает Base::UpdateIdByHash(HashValue, MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212129"></a>

## Experimental::TRobinHoodHashMap::UpdateIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1362 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateIdByHash(FHashType HashValue,KeyType && Key,ValueType && Val)
```

AST · строки 1362–1366

```
1364 Объявляет — bool bIsAlreadyInMap;
1365 Возвращает Base::UpdateIdByHash(HashValue, MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212130"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1368 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(const KeyType & Key,const ValueType & Val)
```

AST · строки 1368–1372

```
1370 Объявляет — bool bIsAlreadyInMap;
1371 Возвращает Base::UpdateId(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212131"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1374 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(const KeyType & Key,ValueType && Val)
```

AST · строки 1374–1378

```
1376 Объявляет — bool bIsAlreadyInMap;
1377 Возвращает Base::UpdateId(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212132"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1380 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(KeyType && Key,const ValueType & Val)
```

AST · строки 1380–1384

```
1382 Объявляет — bool bIsAlreadyInMap;
1383 Возвращает Base::UpdateId(MoveTemp(Key), Val)
```

<a id="sym-1212133"></a>

## Experimental::TRobinHoodHashMap::UpdateId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1386 · function

```
FHashElementId Experimental::TRobinHoodHashMap::UpdateId(KeyType && Key,ValueType && Val)
```

AST · строки 1386–1390

```
1388 Объявляет — bool bIsAlreadyInMap;
1389 Возвращает Base::UpdateId(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212134"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1392 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(const KeyType & Key,const ValueType & Val)
```

AST · строки 1392–1396

```
1394 Объявляет — bool bIsAlreadyInMap;
1395 Возвращает Base::Update(Key, Val, bIsAlreadyInMap)
```

<a id="sym-1212135"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1398 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(const KeyType & Key,ValueType && Val)
```

AST · строки 1398–1402

```
1400 Объявляет — bool bIsAlreadyInMap;
1401 Возвращает Base::Update(Key, MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212136"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1404 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(KeyType && Key,const ValueType & Val)
```

AST · строки 1404–1408

```
1406 Объявляет — bool bIsAlreadyInMap;
1407 Возвращает Base::Update(MoveTemp(Key), Val, bIsAlreadyInMap)
```

<a id="sym-1212137"></a>

## Experimental::TRobinHoodHashMap::Update

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1410 · function

```
FindValueType Experimental::TRobinHoodHashMap::Update(KeyType && Key,ValueType && Val)
```

AST · строки 1410–1414

```
1412 Объявляет — bool bIsAlreadyInMap;
1413 Возвращает Base::Update(MoveTemp(Key), MoveTemp(Val), bIsAlreadyInMap)
```

<a id="sym-1212138"></a>

## Experimental::TRobinHoodHashSet::TRobinHoodHashSet

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1427 · function

```
Experimental::TRobinHoodHashSet::TRobinHoodHashSet()
```

AST · строки 1427–1430

```
1427 Инициализирует — : Base()
1429 Операция — static_assert(sizeof(Base) == sizeof(TRobinHoodHashSet), "This class should only limit the interface and not implement anything");
```

<a id="sym-1212139"></a>

## Experimental::TRobinHoodHashSet::TRobinHoodHashSet

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1432 · prototype

```
Experimental::TRobinHoodHashSet::TRobinHoodHashSet(const TRobinHoodHashSet & Other)
```

Явное объявление · строки 1432–1432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212140"></a>

## Experimental::TRobinHoodHashSet::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1433 · prototype

```
TRobinHoodHashSet & Experimental::TRobinHoodHashSet::operator =(const TRobinHoodHashSet & Other)
```

Явное объявление · строки 1433–1433

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212141"></a>

## Experimental::TRobinHoodHashSet::TRobinHoodHashSet

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1434 · prototype

```
Experimental::TRobinHoodHashSet::TRobinHoodHashSet(TRobinHoodHashSet && Other)
```

Явное объявление · строки 1434–1434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212142"></a>

## Experimental::TRobinHoodHashSet::operator =

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1435 · prototype

```
TRobinHoodHashSet & Experimental::TRobinHoodHashSet::operator =(TRobinHoodHashSet && Other)
```

Явное объявление · строки 1435–1435

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212143"></a>

## Experimental::TRobinHoodHashSet::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1437 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key,bool & bIsAlreadyInSet)
```

AST · строки 1437–1440

```
1439 Возвращает Base::FindOrAddIdByHash(HashValue, Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212144"></a>

## Experimental::TRobinHoodHashSet::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1442 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddIdByHash(FHashType HashValue,KeyType && Key,bool & bIsAlreadyInSet)
```

AST · строки 1442–1445

```
1444 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212145"></a>

## Experimental::TRobinHoodHashSet::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1447 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddId(const KeyType & Key,bool & bIsAlreadyInSet)
```

AST · строки 1447–1450

```
1449 Возвращает Base::FindOrAddId(Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212146"></a>

## Experimental::TRobinHoodHashSet::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1452 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddId(KeyType && Key,bool & bIsAlreadyInSet)
```

AST · строки 1452–1455

```
1454 Возвращает Base::FindOrAddId(MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212147"></a>

## Experimental::TRobinHoodHashSet::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1457 · function

```
FindValueType Experimental::TRobinHoodHashSet::FindOrAdd(const KeyType & Key,bool & bIsAlreadyInSet)
```

AST · строки 1457–1460

```
1459 Возвращает Base::FindOrAdd(Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212148"></a>

## Experimental::TRobinHoodHashSet::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1462 · function

```
FindValueType Experimental::TRobinHoodHashSet::FindOrAdd(KeyType && Key,bool & bIsAlreadyInSet)
```

AST · строки 1462–1465

```
1464 Возвращает Base::FindOrAdd(MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212149"></a>

## Experimental::TRobinHoodHashSet::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1467 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddIdByHash(FHashType HashValue,const KeyType & Key)
```

AST · строки 1467–1471

```
1469 Объявляет — bool bIsAlreadyInSet;
1470 Возвращает Base::FindOrAddIdByHash(HashValue, Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212150"></a>

## Experimental::TRobinHoodHashSet::FindOrAddIdByHash

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1473 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddIdByHash(FHashType HashValue,KeyType && Key)
```

AST · строки 1473–1477

```
1475 Объявляет — bool bIsAlreadyInSet;
1476 Возвращает Base::FindOrAddIdByHash(HashValue, MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212151"></a>

## Experimental::TRobinHoodHashSet::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1479 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddId(const KeyType & Key)
```

AST · строки 1479–1483

```
1481 Объявляет — bool bIsAlreadyInSet;
1482 Возвращает Base::FindOrAddId(Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212152"></a>

## Experimental::TRobinHoodHashSet::FindOrAddId

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1485 · function

```
FHashElementId Experimental::TRobinHoodHashSet::FindOrAddId(KeyType && Key)
```

AST · строки 1485–1489

```
1487 Объявляет — bool bIsAlreadyInSet;
1488 Возвращает Base::FindOrAddId(MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212153"></a>

## Experimental::TRobinHoodHashSet::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1491 · function

```
FindValueType Experimental::TRobinHoodHashSet::FindOrAdd(const KeyType & Key)
```

AST · строки 1491–1495

```
1493 Объявляет — bool bIsAlreadyInSet;
1494 Возвращает Base::FindOrAdd(Key, Unit(), bIsAlreadyInSet)
```

<a id="sym-1212154"></a>

## Experimental::TRobinHoodHashSet::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/RobinHoodHashTable.h, строка 1497 · function

```
FindValueType Experimental::TRobinHoodHashSet::FindOrAdd(KeyType && Key)
```

AST · строки 1497–1501

```
1499 Объявляет — bool bIsAlreadyInSet;
1500 Возвращает Base::FindOrAdd(MoveTemp(Key), Unit(), bIsAlreadyInSet)
```

<a id="sym-1212155"></a>

## Experimental::TSherwoodHashKeyFuncs::Matches

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 16 · function

```
bool Experimental::TSherwoodHashKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 16–19

```
18 Возвращает A == B
```

<a id="sym-1212156"></a>

## Experimental::TSherwoodHashKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 20 · function

```
uint32 Experimental::TSherwoodHashKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetTypeHash(Key)
```

<a id="sym-1212157"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 60 · prototype

```
Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212158"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 61 · prototype

```
Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable(const TSherwoodHashTable &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212159"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 62 · prototype

```
Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::TSherwoodHashTable(TSherwoodHashTable &&)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212160"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::operator =

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 63 · prototype

```
TSherwoodHashTable & Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::operator =(const TSherwoodHashTable &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212161"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::operator =

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 64 · prototype

```
TSherwoodHashTable & Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::operator =(TSherwoodHashTable &&)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212162"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::~TSherwoodHashTable

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 65 · function

```
Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::~TSherwoodHashTable()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Empty()
```

<a id="sym-1212163"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::AllocateUninitialized

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 71 · function

```
T * Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::AllocateUninitialized(uint32 Count)
```

AST · строки 71–74

```
73 Возвращает (T*)FMemory::Malloc(sizeof(T) * Count)
```

<a id="sym-1212164"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Deallocate

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 76 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Deallocate(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1212165"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::HasValue

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 83 · function

```
bool Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::HasValue(uint32 i) const
```

AST · строки 83–86

```
85 Возвращает Distances[i] >= 0
```

<a id="sym-1212166"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::IsEmpty

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 88 · function

```
bool Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::IsEmpty(uint32 i) const
```

AST · строки 88–91

```
90 Возвращает Distances[i] < 0
```

<a id="sym-1212167"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::AddAt

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 93 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::AddAt(uint32 i,int8 InDistance,KeyType InKey,ValueType InValue)
```

AST · строки 93–101

```
95 Записывает в Keys[i] значение InKey
96 Если (bIsMap)
98   Записывает в Values[i] значение InValue
100 Записывает в Distances[i] значение InDistance
```

<a id="sym-1212168"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::IsValid

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 103 · function

```
bool Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FData::IsValid() const
```

Результат определяет оператор != для левого операнда Distances и правого операнда nullptr.

AST · строки 103–103

```
103 Возвращает Distances != nullptr
```

<a id="sym-1212169"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::DeallocateData

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 116 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::DeallocateData(FData & Data)
```

AST · строки 116–126

```
118 Если (Data.IsValid())
122   Вызывает Deallocate(Data.Distances)
123   Вызывает Deallocate(Data.Keys)
124   Вызывает Deallocate(Data.Values)
```

<a id="sym-1212170"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Reset

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 128 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Reset()
```

AST · строки 128–135

```
130 Если (CurrentData.IsValid())
132   Вызывает FMemory::Memset(CurrentData.Distances, uint8(-1), CurrentData.AllocatedCount)
134 Записывает в NumElements значение 0
```

<a id="sym-1212171"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Empty

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 137 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Empty()
```

AST · строки 137–145

```
139 Вызывает DeallocateData(CurrentData)
141 Записывает в CurrentData значение FData()
142 Записывает в NumSlotsMinusOne значение 0
143 Записывает в MaxLookups значение 0
144 Записывает в NumElements значение 0
```

<a id="sym-1212172"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::NumSlots

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 147 · function

```
uint32 Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::NumSlots() const
```

AST · строки 147–150

```
149 Возвращает NumSlotsMinusOne ? NumSlotsMinusOne + 1 : 0
```

<a id="sym-1212173"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::ComputeMaxLookups

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 152 · function

```
uint8 Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::ComputeMaxLookups(uint32 InNumSlots)
```

AST · строки 152–156

```
154 Объявляет — uint32 Desired = (32-FMath::CountLeadingZeros(InNumSlots));
155 Возвращает uint8(FMath::Max(MinNumLookups, Desired))
```

<a id="sym-1212174"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::AllocateData

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 158 · function

```
FData Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::AllocateData(uint32 Count)
```

AST · строки 158–173

```
160 Объявляет — FData Result;
162 Записывает в Result.AllocatedCount значение Count
163 Записывает в Result.Distances значение AllocateUninitialized<int8>(Count)
164 Записывает в Result.Keys значение AllocateUninitialized<KeyType>(Count)
165 Если (bIsMap)
167   Записывает в Result.Values значение AllocateUninitialized<ValueType>(Count)
170 Вызывает FMemory::Memset(Result.Distances, uint8(-1), Count)
172 Возвращает Result
```

<a id="sym-1212175"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Find

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 175 · function

```
TTuple<const KeyType *,ValueType * > Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Find(KeyType Key) const
```

AST · строки 175–192

```
177 Если (CurrentData.IsValid())
179   Объявляет — int8 Distance = 0;
180   Объявляет — uint32 Cursor = KeyFuncs::GetKeyHash(Key) & NumSlotsMinusOne;
181   Цикл — for (; CurrentData.Distances[Cursor] >= Distance; ++Cursor, ++Distance)
183     Объявляет — const KeyType& KeyAtCursor = CurrentData.Keys[Cursor];
184     Если (KeyFuncs::Matches(Key, KeyAtCursor))
186       Возвращает TTuple<const KeyType*, ValueType*>(&KeyAtCursor, bIsMap ? &CurrentData.Values[Cursor] : nullptr)
191 Возвращает TTuple<const KeyType*, ValueType*>(nullptr, nullptr)
```

<a id="sym-1212176"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 194 · function

```
ValueType * Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FindOrAdd(KeyType Key,ValueType Value,bool * bIsAlreadyInContainerPtr=nullptr)
```

AST · строки 194–197

```
196 Возвращает FindOrAddByHash(Key, KeyFuncs::GetKeyHash(Key), Value, bIsAlreadyInContainerPtr)
```

<a id="sym-1212177"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FindOrAddByHash

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 199 · function

```
ValueType * Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::FindOrAddByHash(KeyType Key,HashType Hash,ValueType Value,bool * bIsAlreadyInContainerPtr=nullptr)
```

AST · строки 199–225

```
201 Объявляет — uint32 Cursor = Hash & NumSlotsMinusOne;
202 Объявляет — int8 Distance = 0;
204 Если (CurrentData.IsValid())
206   Цикл — for (; CurrentData.Distances[Cursor] >= Distance; ++Cursor, ++Distance)
208     Если (KeyFuncs::Matches(Key, CurrentData.Keys[Cursor]))
210       Если (bIsAlreadyInContainerPtr)
212         Записывает в *bIsAlreadyInContainerPtr значение true
214       Возвращает bIsMap ? &CurrentData.Values[Cursor] : nullptr
219 Если (bIsAlreadyInContainerPtr)
221   Записывает в *bIsAlreadyInContainerPtr значение false
224 Возвращает Add(Distance, CurrentData, Cursor, Key, Hash, Value)
```

<a id="sym-1212178"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Add

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 227 · function

```
FORCENOINLINE ValueType * Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Add(int8 Distance,FData & Data,uint32 Cursor,KeyType Key,HashType Hash,ValueType Value)
```

AST · строки 227–285

```
229 Если (Distance == MaxLookups || NumElements + 1 > int32(float(NumSlotsMinusOne + 1) * MaxLoadFactor))
231   Вызывает Grow()
232   Возвращает FindOrAddByHash(Key, Hash, Value)
234 Иначе
234   Если (Data.IsEmpty(Cursor))
236     Вызывает Data.AddAt(Cursor, Distance, Key, Value)
237     Операция — ++NumElements
238     Возвращает bIsMap ? &Data.Values[Cursor] : nullptr
241 Вызывает Swap(Distance, Data.Distances[Cursor])
242 Вызывает Swap(Key, Data.Keys[Cursor])
243 Если (bIsMap)
245   Вызывает Swap(Value, Data.Values[Cursor])
248 Объявляет — const uint32 ResultCursor = Cursor;
249 Операция — ++Distance
250 Операция — ++Cursor
251 Цикл — for (;;)
253   Если (Data.IsEmpty(Cursor))
255     Вызывает Data.AddAt(Cursor, Distance, Key, Value)
256     Операция — ++NumElements
257     Возвращает bIsMap ? &(Data.Values[ResultCursor]) : nullptr
259   Иначе
259     Если (Data.Distances[Cursor] < Distance)
261       Вызывает Swap(Distance, Data.Distances[Cursor])
262       Вызывает Swap(Key, Data.Keys[Cursor])
263       Если (bIsMap)
265         Вызывает Swap(Value, Data.Values[Cursor])
267       Операция — ++Distance
269     Иначе
271       Операция — ++Distance
272       Если (Distance == MaxLookups)
274         Вызывает Swap(Key, Data.Keys[ResultCursor])
275         Если (bIsMap)
277           Вызывает Swap(Value, Data.Values[ResultCursor])
279         Вызывает Grow()
280         Возвращает FindOrAdd(Key, Value)
283   Операция — ++Cursor
```

<a id="sym-1212179"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Rehash

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 287 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Rehash(uint32 DesiredNumSlots)
```

AST · строки 287–331

```
289 Записывает в DesiredNumSlots значение FMath::Max(DesiredNumSlots, uint32(FMath::CeilToInt(float(NumElements) / MaxLoadFactor)))
290 Если (DesiredNumSlots == 0)
292   Вызывает Empty()
293   Завершает вызов без значения
296 Записывает в DesiredNumSlots значение FMath::RoundUpToPowerOfTwo(DesiredNumSlots)
298 Если (DesiredNumSlots == NumSlots())
300   Завершает вызов без значения
303 Объявляет — const uint8 NewMaxLookups = ComputeMaxLookups(DesiredNumSlots);
305 Объявляет — FData OldData = CurrentData;
306 Объявляет — const uint32 OldNumSlotsMinusOne = NumSlotsMinusOne;
307 Объявляет — const uint32 OldMaxLookups = MaxLookups;
309 Записывает в CurrentData значение AllocateData(DesiredNumSlots + NewMaxLookups)
311 Записывает в NumSlotsMinusOne значение DesiredNumSlots - 1
312 Записывает в MaxLookups значение NewMaxLookups
313 Записывает в NumElements значение 0
315 Цикл — for (uint32 Index = 0, End = OldNumSlotsMinusOne + OldMaxLookups; Index != End; ++Index)
317   Если (OldData.HasValue(Index))
319     Если (bIsMap)
321       Вызывает FindOrAdd(OldData.Keys[Index], OldData.Values[Index])
323     Иначе
325       Вызывает FindOrAdd(OldData.Keys[Index], ValueType{})
330 Вызывает DeallocateData(OldData)
```

<a id="sym-1212180"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Grow

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 333 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Grow()
```

AST · строки 333–337

```
335 Объявляет — uint32 NextNumSlots = FMath::Max<uint32>(MinNumSlots, 2u * NumSlots());
336 Вызывает Rehash(NextNumSlots)
```

<a id="sym-1212181"></a>

## Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Reserve

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 339 · function

```
void Experimental::TSherwoodHashTable_Private::TSherwoodHashTable::Reserve(uint32 DesiredNumElements)
```

AST · строки 339–346

```
341 Объявляет — uint32 DesiredNumSlots = FMath::Max<uint32>(DesiredNumElements, uint32(FMath::CeilToInt(float(DesiredNumElements) / MaxLoadFactor)));
342 Если (DesiredNumSlots > NumSlots())
344   Вызывает Rehash(DesiredNumSlots)
```

<a id="sym-1212182"></a>

## Experimental::TSherwoodMap::FindOrAdd

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 354 · function

```
ValueType & Experimental::TSherwoodMap::FindOrAdd(KeyType Key,ValueType Value)
```

Границы Ctags · строки 354–357

```
356 Возвращает *Table.FindOrAdd(Key, Value)
```

<a id="sym-1212183"></a>

## Experimental::TSherwoodMap::Find

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 359 · function

```
ValueType * Experimental::TSherwoodMap::Find(KeyType Key)
```

AST · строки 359–362

```
361 Возвращает Table.Find(Key).Value
```

<a id="sym-1212184"></a>

## Experimental::TSherwoodMap::Find

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 364 · function

```
const ValueType * Experimental::TSherwoodMap::Find(KeyType Key) const
```

AST · строки 364–367

```
366 Возвращает Table.Find(Key).Value
```

<a id="sym-1212185"></a>

## Experimental::TSherwoodMap::Num

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 369 · function

```
int32 Experimental::TSherwoodMap::Num() const
```

AST · строки 369–372

```
371 Возвращает Table.NumElements
```

<a id="sym-1212186"></a>

## Experimental::TSherwoodMap::Empty

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 374 · function

```
void Experimental::TSherwoodMap::Empty()
```

Передаёт управление Table.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает Table.Empty()
```

<a id="sym-1212187"></a>

## Experimental::TSherwoodMap::Reset

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 379 · function

```
void Experimental::TSherwoodMap::Reset()
```

Передаёт управление Table.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает Table.Reset()
```

<a id="sym-1212188"></a>

## Experimental::TSherwoodMap::Reserve

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 384 · function

```
void Experimental::TSherwoodMap::Reserve(uint32 DesiredNumElements)
```

Передаёт управление Table.Reserve с аргументами DesiredNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает Table.Reserve(DesiredNumElements)
```

<a id="sym-1212189"></a>

## Experimental::TSherwoodSet::Add

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 396 · function

```
void Experimental::TSherwoodSet::Add(KeyType Key,bool * bIsAlreadyInSetPtr=nullptr)
```

Передаёт управление Table.FindOrAdd с аргументами Key, FNoopStruct{}, bIsAlreadyInSetPtr. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает Table.FindOrAdd(Key, FNoopStruct{}, bIsAlreadyInSetPtr)
```

<a id="sym-1212190"></a>

## Experimental::TSherwoodSet::Find

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 401 · function

```
const KeyType * Experimental::TSherwoodSet::Find(KeyType Key) const
```

AST · строки 401–404

```
403 Возвращает Table.Find(Key).Key
```

<a id="sym-1212191"></a>

## Experimental::TSherwoodSet::Num

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 406 · function

```
int32 Experimental::TSherwoodSet::Num() const
```

AST · строки 406–409

```
408 Возвращает Table.NumElements
```

<a id="sym-1212192"></a>

## Experimental::TSherwoodSet::Empty

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 411 · function

```
void Experimental::TSherwoodSet::Empty()
```

Передаёт управление Table.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает Table.Empty()
```

<a id="sym-1212193"></a>

## Experimental::TSherwoodSet::Reset

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 416 · function

```
void Experimental::TSherwoodSet::Reset()
```

Передаёт управление Table.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает Table.Reset()
```

<a id="sym-1212194"></a>

## Experimental::TSherwoodSet::Reserve

Source/Runtime/Core/Public/Experimental/Containers/SherwoodHashTable.h, строка 421 · function

```
void Experimental::TSherwoodSet::Reserve(uint32 DesiredNumElements)
```

Передаёт управление Table.Reserve с аргументами DesiredNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает Table.Reserve(DesiredNumElements)
```

<a id="sym-1212195"></a>

## TTwoWayMap::GetFirstToSecond

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 13 · function

```
const TMap<FirstType,SecondType> & TTwoWayMap::GetFirstToSecond()
```

Границы Ctags · строки 13–17

```
15 Вызывает InitIfNeeded()
16 Возвращает FirstToSecond
```

<a id="sym-1212196"></a>

## TTwoWayMap::GetSecondToFirst

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 19 · function

```
const TMap<SecondType,FirstType> & TTwoWayMap::GetSecondToFirst()
```

Границы Ctags · строки 19–23

```
21 Вызывает InitIfNeeded()
22 Возвращает SecondToFirst
```

<a id="sym-1212197"></a>

## TTwoWayMap::InitIfNeeded

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 24 · function

```
void TTwoWayMap::InitIfNeeded()
```

AST · строки 24–39

```
26 Если (FirstToSecond.Num() == 0 || SecondToFirst.Num() == 0)
28   Вызывает FirstToSecond.Reserve(ClassT::PairDefinitions.Num())
29   Вызывает SecondToFirst.Reserve(ClassT::PairDefinitions.Num())
31   Перебор — for (const TPair<FirstType, SecondType>& Pair : ClassT::PairDefinitions)
33     Вызывает FirstToSecond.Emplace(Pair.Key, Pair.Value)
34     Вызывает SecondToFirst.Emplace(Pair.Value, Pair.Key)
37   Вызывает ClassT::PairDefinitions.Reset()
```

<a id="sym-1212198"></a>

## TBijectionMaps::TBijectionMaps

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 57 · prototype

```
TBijectionMaps::TBijectionMaps()
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212199"></a>

## TBijectionMaps::TBijectionMaps

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 59 · function

```
TBijectionMaps::TBijectionMaps(const std::initializer_list<FPairValue> & InitList)
```

AST · строки 59–73

```
62 Перебор — for (const FPairValue& Pair : InitList)
64   Если (ensureAlwaysMsgf(!Image.Contains(Pair.X), TEXT("This cannot be a bijection if there is a duplicate domain entry")))
66     Вызывает Image.Emplace(Pair.X, Pair.Y)
68   Если (ensureAlwaysMsgf(!PreImage.Contains(Pair.Y), TEXT("This cannot be a bijection if there is a duplicate range entry")))
70     Вызывает PreImage.Emplace(Pair.Y, Pair.X)
```

<a id="sym-1212200"></a>

## TBijectionMaps::Find

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 75 · function

```
const DomainType * TBijectionMaps::Find(const RangeType & InValue) const
```

Возвращает результат PreImage.Find с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает PreImage.Find(InValue)
```

<a id="sym-1212201"></a>

## TBijectionMaps::FindChecked

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 80 · function

```
const DomainType & TBijectionMaps::FindChecked(const RangeType & InValue) const
```

Возвращает результат индексирования PreImage значением InValue. Проверка допустимости индекса внутри оператора [] зависит от типа PreImage.

Границы Ctags · строки 80–83

```
82 Возвращает PreImage[InValue]
```

<a id="sym-1212202"></a>

## TBijectionMaps::Find

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 85 · function

```
const RangeType * TBijectionMaps::Find(const DomainType & InValue) const
```

Возвращает результат Image.Find с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Image.Find(InValue)
```

<a id="sym-1212203"></a>

## TBijectionMaps::FindChecked

Source/Runtime/Core/Public/Experimental/Containers/TwoWayMap.h, строка 90 · function

```
const RangeType & TBijectionMaps::FindChecked(const DomainType & InValue) const
```

Возвращает результат индексирования Image значением InValue. Проверка допустимости индекса внутри оператора [] зависит от типа Image.

Границы Ctags · строки 90–93

```
92 Возвращает Image[InValue]
```

<a id="sym-1212204"></a>

## UE::Graph::FGraph::FGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 41 · prototype

```
UE::Graph::FGraph::FGraph()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212205"></a>

## UE::Graph::FGraph::FGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 43 · prototype

```
UE::Graph::FGraph::FGraph(const FGraph &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212206"></a>

## UE::Graph::FGraph::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 44 · prototype

```
FGraph & UE::Graph::FGraph::operator =(const FGraph &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1212207"></a>

## UE::Graph::FGraph::FGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 45 · prototype

```
UE::Graph::FGraph::FGraph(FGraph &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212208"></a>

## UE::Graph::FGraph::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 46 · prototype

```
FGraph & UE::Graph::FGraph::operator =(FGraph &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212209"></a>

## UE::Graph::FGraph::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 48 · function

```
SIZE_T UE::Graph::FGraph::GetAllocatedSize() const
```

AST · строки 48–51

```
50 Возвращает Buffer.GetAllocatedSize() + EdgeLists.GetAllocatedSize()
```

<a id="sym-1212210"></a>

## UE::Graph::FMappingOneToMany::FMappingOneToMany

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 65 · prototype

```
UE::Graph::FMappingOneToMany::FMappingOneToMany()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212211"></a>

## UE::Graph::FMappingOneToMany::FMappingOneToMany

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 67 · prototype

```
UE::Graph::FMappingOneToMany::FMappingOneToMany(const FMappingOneToMany &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212212"></a>

## UE::Graph::FMappingOneToMany::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 68 · prototype

```
FMappingOneToMany & UE::Graph::FMappingOneToMany::operator =(const FMappingOneToMany &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1212213"></a>

## UE::Graph::FMappingOneToMany::FMappingOneToMany

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 69 · prototype

```
UE::Graph::FMappingOneToMany::FMappingOneToMany(FMappingOneToMany &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212214"></a>

## UE::Graph::FMappingOneToMany::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 70 · prototype

```
FMappingOneToMany & UE::Graph::FMappingOneToMany::operator =(FMappingOneToMany &&)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212215"></a>

## UE::Graph::FMappingOneToMany::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 72 · function

```
SIZE_T UE::Graph::FMappingOneToMany::GetAllocatedSize() const
```

AST · строки 72–75

```
74 Возвращает Buffer.GetAllocatedSize() + Mapping.GetAllocatedSize()
```

<a id="sym-1212216"></a>

## UE::Graph::FMappingManyToOne::FMappingManyToOne

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 88 · prototype

```
UE::Graph::FMappingManyToOne::FMappingManyToOne()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212217"></a>

## UE::Graph::FMappingManyToOne::FMappingManyToOne

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 89 · prototype

```
UE::Graph::FMappingManyToOne::FMappingManyToOne(const FMappingManyToOne &)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212218"></a>

## UE::Graph::FMappingManyToOne::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 90 · prototype

```
FMappingManyToOne & UE::Graph::FMappingManyToOne::operator =(const FMappingManyToOne &)
```

Явное объявление · строки 90–90

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212219"></a>

## UE::Graph::FMappingManyToOne::FMappingManyToOne

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 91 · prototype

```
UE::Graph::FMappingManyToOne::FMappingManyToOne(FMappingManyToOne &&)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212220"></a>

## UE::Graph::FMappingManyToOne::operator =

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 92 · prototype

```
FMappingManyToOne & UE::Graph::FMappingManyToOne::operator =(FMappingManyToOne &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212221"></a>

## UE::Graph::FMappingManyToOne::GetAllocatedSize

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 94 · function

```
SIZE_T UE::Graph::FMappingManyToOne::GetAllocatedSize() const
```

Возвращает результат Mapping.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Mapping.GetAllocatedSize()
```

<a id="sym-1212222"></a>

## UE::Graph::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 106 · prototype

```
UE::Graph::ENUM_CLASS_FLAGS(EConvertToGraphOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212223"></a>

## UE::Graph::ConvertToGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 129 · function

```
FGraph UE::Graph::ConvertToGraph(const RangeType & UniqueKeys,GetKeyEdgesType GetKeyEdges,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 129–211

```
134 Операция — using KeyType = TElementType_T<RangeType>;
137 Объявляет — int32 NumVertices = GetNum(UniqueKeys);
138 Объявляет — TMap<KeyType, FVertex> VertexOfKey;
139 Вызывает VertexOfKey.Reserve(NumVertices)
140 Объявляет — FVertex Vertex = 0;
141 Перебор — for (const KeyType& Key : UniqueKeys)
143   Объявляет — FVertex& ExistingHandle = VertexOfKey.FindOrAdd(Key, InvalidVertex);
144   Вызывает check(ExistingHandle == InvalidVertex)
145   Если (ExistingHandle == InvalidVertex)
147     Записывает в ExistingHandle значение Vertex++
151 Объявляет — FGraph OutGraph;
152 Вызывает OutGraph.Buffer.Reset()
153 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
155   Вызывает OutGraph.EdgeLists.Empty(NumVertices)
157 Иначе
159   Вызывает OutGraph.EdgeLists.Reset(NumVertices)
163 Объявляет — FVertex* EdgeListBase = nullptr;
165 Записывает в Vertex значение 0
166 Перебор — for (const KeyType& Element : UniqueKeys)
168   Объявляет — int64 InitialOffset = OutGraph.Buffer.Num();
169   Перебор — for (const KeyType& Dependency : Invoke(GetKeyEdges, Element))
171     Объявляет — FVertex* TargetVertex = VertexOfKey.Find(Dependency);
172     Если (!TargetVertex)
174       Переходит к следующей итерации — continue;
178     Если (*TargetVertex == Vertex)
180       Переходит к следующей итерации — continue;
182     Вызывает OutGraph.Buffer.Add(*TargetVertex)
186   Объявляет — TArrayView64<FVertex> VertexEdges = TArrayView64<FVertex>(OutGraph.Buffer).Mid(InitialOffset);
187   Вызывает Algo::Sort(VertexEdges)
190   Записывает в VertexEdges значение VertexEdges.Left(Algo::Unique(VertexEdges))
191   Вызывает OutGraph.Buffer.SetNum(InitialOffset + VertexEdges.Num(), EAllowShrinking::No)
195   Вызывает OutGraph.EdgeLists.Emplace(EdgeListBase + InitialOffset, static_cast<int32>(VertexEdges.Num()))
197   Операция — ++Vertex
199 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
201   Вызывает OutGraph.Buffer.Shrink()
205 Объявляет — FVertex* NewBase = OutGraph.Buffer.GetData();
206 Перебор — for (TConstArrayView<FVertex>& EdgeList : OutGraph.EdgeLists)
208   Записывает в EdgeList значение TConstArrayView<FVertex>(NewBase + (EdgeList.GetData() - EdgeListBase), EdgeList.Num())
210 Возвращает OutGraph
```

<a id="sym-1212224"></a>

## UE::Graph::ConvertToSingleBufferGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 228 · function

```
FGraph UE::Graph::ConvertToSingleBufferGraph(RangeType && Graph,ProjectionType Proj,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 228–265

```
233 Операция — typedef TElementType_T<RangeType> InEdgeRangeType;
234 Операция — typedef decltype(Proj(std::declval<const InEdgeRangeType&>())) ProjectedEdgeRangeType;
236 Объявляет — int32 NumVertices = Graph.Num();
237 Объявляет — int64 NumEdges = 0;
238 Перебор — for (const InEdgeRangeType& VertexEdges : Graph)
240   Обновляет NumEdges операцией += с GetNum(Proj(VertexEdges))
243 Объявляет — FGraph OutGraph;
244 Если (EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink))
246   Вызывает OutGraph.Buffer.Empty(NumEdges)
247   Вызывает OutGraph.EdgeLists.Empty(NumVertices)
249 Иначе
251   Вызывает OutGraph.Buffer.Reset(NumEdges)
252   Вызывает OutGraph.EdgeLists.Reset(NumVertices)
255 Объявляет — FVertex* OutBufferData = OutGraph.Buffer.GetData();
256 Перебор — for (const InEdgeRangeType& InVertexEdges : Graph)
258   Объявляет — ProjectedEdgeRangeType VertexEdges = Proj(InVertexEdges);
259   Объявляет — int32 NumVertexEdges = GetNum(VertexEdges);
260   Вызывает OutGraph.EdgeLists.Emplace(OutBufferData + OutGraph.Buffer.Num(), NumVertexEdges)
261   Вызывает OutGraph.Buffer.Append(GetData(VertexEdges), NumVertexEdges)
263 Вызывает check(OutGraph.Buffer.GetData() == OutBufferData)
264 Возвращает OutGraph
```

<a id="sym-1212225"></a>

## UE::Graph::ConvertToSingleBufferGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 277 · function

```
FGraph UE::Graph::ConvertToSingleBufferGraph(RangeType Graph,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

AST · строки 277–281

```
280 Возвращает ConvertToSingleBufferGraph(Graph, FIdentityFunctor(), Options)
```

<a id="sym-1212226"></a>

## UE::Graph::ConstructTransposeGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 291 · prototype

```
FGraph UE::Graph::ConstructTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189568)

Комментарий исходника

```
Return a new buffer and graph with the same vertices but with each edge reversed. If and only if (i,j) is an edge
in the input Graph, (j,i) is an edge in the output TransposeGraph.

@param Graph A standard GraphConvert-format Graph. @see ConvertToGraph for a description of the format.
		  Entries in these edges lists must themselves be valid indices into Graph.
@param Options for the conversion, @see EConvertToGraphOptions.
```

<a id="sym-1212227"></a>

## UE::Graph::TryConstructCondensationGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 319 · prototype

```
bool UE::Graph::TryConstructCondensationGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,FGraph & OutGraph,FMappingOneToMany * OutCondensationVertexToInputVertex,FMappingManyToOne * OutInputVertexToCondensationVertex,EConvertToGraphOptions Options=EConvertToGraphOptions::None)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189569)

Комментарий исходника

```
Return a new graph where cycles in the input graph have been replaced by a single vertex. The new graph is 
topologically sorted from root to leaf. If the input graph has no cycles, the function returns false and the 
OutGraph is reset to empty.

After conversion you can iterate over the OutCondensationVertexToInputVertex mapping to go through the map topologically.

@param Graph The input graph, may contain cycles. @see ConvertToGraph for a description of the format.
@param OutGraph Output value that holds the graph. 
       It has no cycles and the vertices are topologically sorted from root to leaf.
@param OutCondensationVertexToInputVertex Output value, optional, can be null. If non-null, it is populated with a 
       mapping between the vertices in the condensation and the vertices in the input graph. See @FMappingOneToMany 
       for a description of the format. 
       Vertices in the condensation which correspond to input vertices which were not in a cycle map to single element.
       This value is populated even if the function returns false.
@param OutInputVertexToCondensationVertex Output value, optional, can be null. If non-null, it is populated with a
		  mapping from vertices in the input graph to vertices in the condensation. See @FMappingManyToOne for a description
       of the format.
@param Options for the conversion, @see EConvertToGraphOptions.

@return True if the input graph had any cycles, false otherwise. If false is returned, OutGraph is reset to empty,
		   but the other output variables are still populated if present.
```

<a id="sym-1212228"></a>

## UE::Graph::ConstructPartialTransposeGraph

Source/Runtime/Core/Public/Experimental/Graph/GraphConvert.h, строка 337 · prototype

```
FGraph UE::Graph::ConstructPartialTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArrayView<FVertex> InVertices,int64 MaxOutGraphEdges,TArray<FVertex> & OutInputVerticesPresentInOutputGraph)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189570)

Комментарий исходника

```
Construct the TransposeGraph (see @ConstructTransposeGraph), but only include edges in the original graph
from the given vertices (in the transpose graph, edges will be present to the given vertices).
Additionally, limit the number of edges in the returned graph, and report which InVertices were added.
This is used to create a partial ReachedBy graph from a large Reachability graph.

@param InVertices Vertices in the input graph, edges from which will be included in the output.
       This list will be modified: vertices will be sorted from largest number of edges to smallest.
@param OutInputVerticesPresentInOutputGraph Output value. Populated with a list of which vertices from 
       InVertices were used when constructing the output graph.
```

<a id="sym-1212229"></a>

## UE_DECLARE_ERROR_MODULE

Source/Runtime/Core/Public/Experimental/IO/IoStatusError.h, строка 11 · prototype

```
UE_DECLARE_ERROR_MODULE(UE_API,UE::IoStore)
```

[Одноимённые определения макроса](macros.md#macro-1921)

<a id="sym-1212230"></a>

## UE::IoStore::ConvertError

Source/Runtime/Core/Public/Experimental/IO/IoStatusError.h, строка 44 · prototype

```
UE_API UE::UnifiedError::FError UE::IoStore::ConvertError(const FIoStatus & Status)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189612)

<a id="sym-1212231"></a>

## IExecutionResource::~IExecutionResource

Source/Runtime/Core/Public/Experimental/Misc/ExecutionResource.h, строка 12 · prototype

```
IExecutionResource::~IExecutionResource()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212232"></a>

## FExecutionResourceContext::Get

Source/Runtime/Core/Public/Experimental/Misc/ExecutionResource.h, строка 22 · prototype

```
TRefCountPtr<IExecutionResource> FExecutionResourceContext::Get()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189623)

<a id="sym-1212233"></a>

## FExecutionResourceContextScope::FExecutionResourceContextScope

Source/Runtime/Core/Public/Experimental/Misc/ExecutionResource.h, строка 31 · prototype

```
FExecutionResourceContextScope::FExecutionResourceContextScope(TRefCountPtr<IExecutionResource> InExecutionResource)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189617)

<a id="sym-1212234"></a>

## FExecutionResourceContextScope::~FExecutionResourceContextScope

Source/Runtime/Core/Public/Experimental/Misc/ExecutionResource.h, строка 32 · prototype

```
FExecutionResourceContextScope::~FExecutionResourceContextScope()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189618)

<a id="sym-1212235"></a>

## UE::Core::IsCancellationError

Source/Runtime/Core/Public/Experimental/UnifiedError/CoreErrorTypes.h, строка 15 · prototype

```
bool UE::Core::IsCancellationError(const UE::UnifiedError::FError & Error)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189627)

<a id="sym-1212236"></a>

## UE::UnifiedError::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 229 · prototype

```
UE::UnifiedError::ENUM_CLASS_FLAGS(EDetailFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212237"></a>

## UE::UnifiedError::FError::FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 249 · prototype

```
UE::UnifiedError::FError::FError(int32 InModuleId,int32 InErrorCode,const FMandatoryErrorDetails * InErrorDetails)
```

[Разбор связанной реализации](symbols-1213.md#sym-1212264)

Комментарий исходника

```
Primary constructor. Adds a ref count to the provided error details
```

<a id="sym-1212238"></a>

## UE::UnifiedError::FError::FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 254 · prototype

```
UE::UnifiedError::FError::FError(FError && InError)
```

[Разбор связанной реализации](symbols-1213.md#sym-1212265)

Комментарий исходника

```
Move constructor. Errors can be moved from, which removes all details so the error can
no longer be correctly formatted as text etc.
```

<a id="sym-1212239"></a>

## UE::UnifiedError::FError::FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 255 · prototype

```
UE::UnifiedError::FError::FError(const FError & InError)
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212240"></a>

## UE::UnifiedError::FError::~FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 256 · prototype

```
UE::UnifiedError::FError::~FError()
```

[Разбор связанной реализации](symbols-1213.md#sym-1212266)

<a id="sym-1212241"></a>

## UE::UnifiedError::FError::GetErrorCode

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 259 · prototype

```
int32 UE::UnifiedError::FError::GetErrorCode() const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212267)

Комментарий исходника

```
Return the code for this error which is unique within its module
```

<a id="sym-1212242"></a>

## UE::UnifiedError::FError::GetModuleId

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 261 · prototype

```
int32 UE::UnifiedError::FError::GetModuleId() const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212268)

Комментарий исходника

```
Return the id for this module which is unique within this process
```

<a id="sym-1212243"></a>

## UE::UnifiedError::FError::CreateErrorMessage

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 269 · prototype

```
FText UE::UnifiedError::FError::CreateErrorMessage(bool bAppendContext=false) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189633)

Комментарий исходника

```
Format this error as localized text. Includes details tagged with IncludeInLogMessage by default,
and optionally those tagged with IncludeInContextLogMessage

@param bAppendContext Whether to append additional context added by intermediate error handlers.
```

<a id="sym-1212244"></a>

## UE::UnifiedError::FError::GetErrorMessage

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 273 · function

```
FText UE::UnifiedError::FError::GetErrorMessage(bool bAppendContext=false) const
```

Возвращает результат CreateErrorMessage с аргументами bAppendContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает CreateErrorMessage(bAppendContext)
```

<a id="sym-1212245"></a>

## UE::UnifiedError::FError::PushErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 291 · prototype

```
requires CErrorContext<RemoveCVRef_T<T>> FError & UE::UnifiedError::FError::PushErrorContext(T && InErrorStruct,const EDetailFilter & InDetailFilter=EDetailFilter::Default)
```

[Разбор связанной реализации](symbols-1213.md#sym-1212270)

Комментарий исходника

```
Add additional context to this error. This method is intended to allow errors to gather additional
information as they bubble up the callstack from their origin, through different layers of abstraction.

e.g. An error is created in low level filesystem code, specifiying the information available at the time.
When the error returns to the caller, it adds additional context such as the asset it was attempting to load.

Returns *this so callers can chain construction and context attachment in a single expression,
e.g.
return MakeError(UE::Core::SomeError(FieldValue).PushErrorContext(MoveTemp(Ctx)));
```

<a id="sym-1212246"></a>

## UE::UnifiedError::FError::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 305 · prototype

```
const T * UE::UnifiedError::FError::GetErrorContext() const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212271)

Комментарий исходника

```
Returns context information previously added with PushErrorContext, or the original data the error was created with.
The type parameter should be based on the declaration from UE_DECLARE_ERROR or UE_DECLARE_ERROR_CONTEXT.

e.g. UE_DECLARE_ERROR(..., MyModule, MyError, ...)
GetErrorContext<MyModule::FMyError>();

Note that this only returns the original error data or data added with `PushErrorContext`. If you use a struct
declared with UE_DECLARE_ERROR_CONTEXT as a field in `UE_DECLARE_ERROR`, that field will not be returned from
this method.
```

<a id="sym-1212247"></a>

## UE::UnifiedError::FError::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 314 · prototype

```
const decltype(Declaration) ::PayloadType * UE::UnifiedError::FError::GetErrorContext() const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212272)

Комментарий исходника

```
Helper for getting context information using the name of the error as declared rather than the name of the payload struct.

e.g. UE_DECLARE_ERROR(..., MyModule, MyError, ...)
GetErrorContext<MyModule::MyError>();
```

<a id="sym-1212248"></a>

## UE::UnifiedError::FError::GetErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 322 · prototype

```
FUtf8StringView UE::UnifiedError::FError::GetErrorCodeString() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189631)

Комментарий исходника

```
Returns the name of the error as declared in UE_DECLARE_ERROR.

e.g. for UE_DECLARE_ERROR(..., MyModule, MyError, ...)
returns UTF8TEXTVIEW("MyError")
```

<a id="sym-1212249"></a>

## UE::UnifiedError::FError::GetModuleIdString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 330 · prototype

```
FUtf8StringView UE::UnifiedError::FError::GetModuleIdString() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189632)

Комментарий исходника

```
Returns the name of the module in which this error was declared in UE_DECLARE_ERROR.

e.g. for UE_DECLARE_ERROR(..., MyModule, MyError, ...)
returns UTF8TEXTVIEW("MyModule")
```

<a id="sym-1212250"></a>

## UE::UnifiedError::FError::GetModuleIdAndErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 339 · prototype

```
FUtf8StringView UE::UnifiedError::FError::GetModuleIdAndErrorCodeString() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189630)

Комментарий исходника

```
Returns the name of the module in which this error was declared in UE_DECLARE_ERROR and its 
name, joined with the namespace operator

e.g. for UE_DECLARE_ERROR(..., MyModule, MyError, ...)
returns UTF8TEXTVIEW("MyModule::MyError")
```

<a id="sym-1212251"></a>

## UE::UnifiedError::FError::SerializeToCompactBinary

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 358 · prototype

```
void UE::UnifiedError::FError::SerializeToCompactBinary(FCbWriter & InWriter,EDetailFilter InFilter) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189634)

Комментарий исходника

```
Writes this error to compact binary, filtering out details based on the passed in filter.
Note that as detailed in @see FCbWriter, a compact binary document is a sequence of fields
and not necessarily an object. This function writes the fields without a outer object wrapping them.

Serializes the following fields in an unspecified order:
$type - a string field with the value UE::UnifiedError::FError
$format - a format string to print this error as unlocalized text
$locformat, $locns, $lockey - format string and localization key & namespace to print this error as localized text
ErrorCode - the numeric code assigned to the error in UE_DECLARE_ERROR
ModuleId - a numeric code associated automatically with the module during compilation of the binary containing the error module declaration
ErrorCodeString - The name of the error as declared in UE_DECLARE_ERROR
ModuleIdString - The namespace of the error as declared in UE_DECLARE_ERROR / UE_DECLARE_ERROR_MODULE
Details - an array containing the details of the initial error used to create this error, and any additional details added with PushErrorContext.
 	Each details object is serialized according to its declaration with UE_DECLARE_ERROR / UE_DECLARE_ERROR_CONTEXT.
	The details are filtered according to the EDetailFilter argument.
```

<a id="sym-1212252"></a>

## UE::UnifiedError::FError::SerializeToJsonForAnalytics

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 365 · prototype

```
FString UE::UnifiedError::FError::SerializeToJsonForAnalytics() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189637)

Комментарий исходника

```
Write this error to json for analytics. The format is the same as @see SerializeToCompactBinary
except that the fields are wrapped in a top level object.
The details serialized are filtered by EDetailFilter::IncludeInAnalytics.
```

<a id="sym-1212253"></a>

## UE::UnifiedError::FError::IsValid

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 370 · prototype

```
UE_FORCEINLINE_HINT bool UE::UnifiedError::FError::IsValid() const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212273)

Комментарий исходника

```
Returns true if this error was correctly constructed and has not been moved from or invalidated.
```

<a id="sym-1212254"></a>

## UE::UnifiedError::FError::Invalidate

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 375 · prototype

```
void UE::UnifiedError::FError::Invalidate()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189628)

Комментарий исходника

```
Invalidates this error and discards all details as if it was moved from.
```

<a id="sym-1212255"></a>

## UE::UnifiedError::FError::Equals

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 382 · prototype

```
bool UE::UnifiedError::FError::Equals(int32 InModuleId,int32 InErrorCodeId) const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212269)

Комментарий исходника

```
Comparison against ids from statically declared error. Supports comparison against error name in namespace
e.g. FMyError Err = UE::Core::SomeError();
check(Err == UE::Core::SomeError);
```

<a id="sym-1212256"></a>

## UE::UnifiedError::FError::UEOpEquals

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 385 · prototype

```
bool UE::UnifiedError::FError::UEOpEquals(const FError & Other) const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212274)

Комментарий исходника

```
Comparison support via global operators for UEOpEquals. Only compares declared module and error code, no details.
```

<a id="sym-1212257"></a>

## UE::UnifiedError::FError::SerializeDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 403 · prototype

```
const FMandatoryErrorDetails * UE::UnifiedError::FError::SerializeDetails(FCbWriter & Writer,const EDetailFilter DetailFilter,bool bIncludeRoot=true) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189635)

Комментарий исходника

```
Serialize all attached error details to the given FCbWriter
Serializes an array field named "Details". See SerializeToCompactBinary for full format.
Returns the mandatory error details if the error is valid (i.e. has not been moved from)
```

<a id="sym-1212258"></a>

## UE::UnifiedError::FError::SerializeToJsonString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 404 · prototype

```
FString UE::UnifiedError::FError::SerializeToJsonString(const EDetailFilter DetailFilter) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189636)

<a id="sym-1212259"></a>

## UE::UnifiedError::FError::GetMandatoryErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 411 · prototype

```
const FMandatoryErrorDetails * UE::UnifiedError::FError::GetMandatoryErrorDetails() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189629)

Комментарий исходника

```
Returns the original details this error was created with, if the error has not been invalidated.
If the error had no payload, this is an object shared by all instances of this error, otherwise 
it is an object on the heap.
```

<a id="sym-1212260"></a>

## UE::UnifiedError::FError::GetErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 414 · prototype

```
TRefCountPtr<const IErrorDetails> UE::UnifiedError::FError::GetErrorDetails(uint64 DeclarationHash) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189638)

Комментарий исходника

```
Search the error details for an object with the matching declaration hash and return it if found
```

<a id="sym-1212261"></a>

## UE::UnifiedError::UE_OPS_NAMESPACE_VISIBLE

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 417 · prototype

```
UE::UnifiedError::UE_OPS_NAMESPACE_VISIBLE(FError)
```

[Одноимённые определения макроса](macros.md#macro-1970)

<a id="sym-1212262"></a>

## UE::UnifiedError::SerializeForLog

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 420 · prototype

```
void UE::UnifiedError::SerializeForLog(FCbWriter & Writer,const class FError & Error)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189639)

Комментарий исходника

```
Integration for structured logging, serializing default details and wrapping the data in an object as structured logging expects.
```

<a id="sym-1212263"></a>

## LexToString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 424 · function

```
FString LexToString(const UE::UnifiedError::FError & InError)
```

AST · строки 424–427

```
426 Возвращает InError.CreateErrorMessage().ToString()
```

<a id="sym-1212264"></a>

## UE::UnifiedError::FError::FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 435 · function

```
UE::UnifiedError::FError::FError(int32 InModuleId,int32 InErrorCode,const FMandatoryErrorDetails * InErrorDetails)
```

AST · строки 435–440

```
436 Инициализирует — : ErrorCode(InErrorCode) , ModuleId(InModuleId) , ErrorDetails(InErrorDetails, /* bAddRef */ true)
439 Пустое тело функции.
```

<a id="sym-1212265"></a>

## UE::UnifiedError::FError::FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 442 · function

```
UE::UnifiedError::FError::FError(FError && InError)
```

AST · строки 442–451

```
444 Записывает в ErrorCode значение InError.ErrorCode
445 Записывает в ModuleId значение InError.ModuleId
446 Если (InError.ErrorDetails)
448   Записывает в ErrorDetails значение MoveTemp(InError.ErrorDetails)
450 Вызывает InError.Invalidate()
```

<a id="sym-1212266"></a>

## UE::UnifiedError::FError::~FError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 453 · function

```
UE::UnifiedError::FError::~FError()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает Invalidate()
```

<a id="sym-1212267"></a>

## UE::UnifiedError::FError::GetErrorCode

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 458 · function

```
int32 UE::UnifiedError::FError::GetErrorCode() const
```

AST · строки 458–461

```
460 Возвращает ErrorCode
```

<a id="sym-1212268"></a>

## UE::UnifiedError::FError::GetModuleId

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 463 · function

```
int32 UE::UnifiedError::FError::GetModuleId() const
```

AST · строки 463–466

```
465 Возвращает ModuleId
```

<a id="sym-1212269"></a>

## UE::UnifiedError::FError::Equals

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 468 · function

```
bool UE::UnifiedError::FError::Equals(int32 InModuleId,int32 InErrorCodeId) const
```

AST · строки 468–471

```
470 Возвращает ModuleId == InModuleId && ErrorCode == InErrorCodeId
```

<a id="sym-1212270"></a>

## UE::UnifiedError::FError::PushErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 474 · function

```
requires CErrorContext<RemoveCVRef_T<T>> FError & UE::UnifiedError::FError::PushErrorContext(T && InErrorStruct,const EDetailFilter & InDetailFilter)
```

Границы Ctags · строки 474–479

```
476 Вызывает check(ErrorDetails)
477 Записывает в ErrorDetails значение new TErrorDetails<RemoveCVRef_T<T>>(ErrorDetails, Forward<T>(InErrorStruct), InDetailFilter)
478 Возвращает *this
```

<a id="sym-1212271"></a>

## UE::UnifiedError::FError::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 482 · function

```
const T * UE::UnifiedError::FError::GetErrorContext() const
```

AST · строки 482–495

```
484 Объявляет — TRefCountPtr<const IErrorDetails> Details = GetErrorDetails(T::DeclarationHash);
485 Если (Details)
487   Объявляет — FMemoryView Data = Details->GetErrorContext();
488   Если (!Data.IsEmpty())
490     Вызывает checkf(Data.GetSize() == sizeof(T), TEXT("Size mismatch fetching error payload"))
491     Возвращает reinterpret_cast<const T*>(Data.GetData())
494 Возвращает nullptr
```

<a id="sym-1212272"></a>

## UE::UnifiedError::FError::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 498 · function

```
const decltype(Declaration) ::PayloadType * UE::UnifiedError::FError::GetErrorContext() const
```

AST · строки 498–501

```
500 Возвращает GetErrorContext<typename decltype(Declaration)::PayloadType>()
```

<a id="sym-1212273"></a>

## UE::UnifiedError::FError::IsValid

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 503 · function

```
UE_FORCEINLINE_HINT bool UE::UnifiedError::FError::IsValid() const
```

Результат определяет оператор != для левого операнда ErrorDetails и правого операнда nullptr.

AST · строки 503–506

```
505 Возвращает ErrorDetails != nullptr
```

<a id="sym-1212274"></a>

## UE::UnifiedError::FError::UEOpEquals

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedError.h, строка 509 · function

```
bool UE::UnifiedError::FError::UEOpEquals(const FError & Other) const
```

AST · строки 509–512

```
511 Возвращает ModuleId == Other.ModuleId && ErrorCode == Other.ErrorCode
```

<a id="sym-1212275"></a>

## UE::SerializeForError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 28 · function

```
void UE::SerializeForError(FCbWriter & Writer,ValueType && Value)
```

AST · строки 28–31

```
30 Вызывает UE::CallSerializeForLog(Writer, (ValueType&&)Value)
```

<a id="sym-1212276"></a>

## UE::CSerializableForError::Requires

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 37 · prototype

```
decltype(SerializeForError (Writer,(ValueType &&)Value)) UE::CSerializableForError::Requires(FCbWriter & Writer,ValueType && Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1212277"></a>

## UE::CallSerializeForError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 44 · function

```
void UE::CallSerializeForError(FCbWriter & Writer,ValueType && Value)
```

AST · строки 44–47

```
46 Вызывает SerializeForError(Writer, (ValueType&&)Value)
```

<a id="sym-1212278"></a>

## SerializeForError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 53 · prototype

```
void SerializeForError(FCbWriter & Writer,const FText & Value)
```

Комментарий исходника

```
Error serializer for FText. Writes the current-locale string form so that FText can be used
as a field type in UE_DECLARE_ERROR / UE_DECLARE_ERROR_CONTEXT. For localized format templates
use UE::SerializeLogFormat in StructuredLogFormat.h instead.
```

<a id="sym-1212279"></a>

## SerializeForError

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 59 · function

```
void SerializeForError(FCbWriter & Writer,const TArray<ValueType,AllocatorType> & Array)
```

AST · строки 59–67

```
61 Вызывает Writer.BeginArray()
62 Перебор — for (const ValueType& Element : Array)
64   Вызывает UE::CallSerializeForError(Writer, Element)
66 Вызывает Writer.EndArray()
```

<a id="sym-1212280"></a>

## UE::UnifiedError::CompileTimeHashString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 79 · function

```
uint64 UE::UnifiedError::CompileTimeHashString(const UTF8CHAR * String)
```

AST · строки 79–88

```
82 Объявляет — uint64 Result = 5381;
83 Цикл с условием — while (char Ch = *String++)
85   Записывает в Result значение ((Result << 5) + Result) + Ch
87 Возвращает Result
```

<a id="sym-1212281"></a>

## UE::UnifiedError::ErrorRegistry::RegisterModule

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 304 · prototype

```
uint32 UE::UnifiedError::ErrorRegistry::RegisterModule(FUtf8StringView ModuleName)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189647)

<a id="sym-1212282"></a>

## UE::UnifiedError::ErrorRegistry::RegisterErrorCode

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 306 · prototype

```
int32 UE::UnifiedError::ErrorRegistry::RegisterErrorCode(FUtf8StringView ErrorName,int32 ModuleId,int32 ErrorCode)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189648)

<a id="sym-1212283"></a>

## UE::UnifiedError::IErrorDetails::~IErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 312 · prototype

```
UE::UnifiedError::IErrorDetails::~IErrorDetails()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212284"></a>

## UE::UnifiedError::IErrorDetails::GetInnerErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 317 · prototype

```
TRefCountPtr<const IErrorDetails> UE::UnifiedError::IErrorDetails::GetInnerErrorDetails() const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212285"></a>

## UE::UnifiedError::IErrorDetails::GetErrorDetailsTypeId

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 323 · prototype

```
uint64 UE::UnifiedError::IErrorDetails::GetErrorDetailsTypeId() const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212286"></a>

## UE::UnifiedError::IErrorDetails::SerializeToCompactBinary

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 328 · prototype

```
void UE::UnifiedError::IErrorDetails::SerializeToCompactBinary(FCbWriter & Writer) const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212287"></a>

## UE::UnifiedError::IErrorDetails::ShouldInclude

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 331 · prototype

```
bool UE::UnifiedError::IErrorDetails::ShouldInclude(const EDetailFilter DetailFilter) const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212288"></a>

## UE::UnifiedError::IErrorDetails::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 334 · prototype

```
FMemoryView UE::UnifiedError::IErrorDetails::GetErrorContext() const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212289"></a>

## UE::UnifiedError::FMandatoryErrorDetails::ShouldInclude

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 340 · function

```
bool UE::UnifiedError::FMandatoryErrorDetails::ShouldInclude(const EDetailFilter DetailFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–343

```
342 Возвращает true
```

<a id="sym-1212290"></a>

## UE::UnifiedError::FMandatoryErrorDetails::GetInnerErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 344 · function

```
TRefCountPtr<const IErrorDetails> UE::UnifiedError::FMandatoryErrorDetails::GetInnerErrorDetails() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 344–347

```
346 Возвращает nullptr
```

<a id="sym-1212291"></a>

## UE::UnifiedError::FMandatoryErrorDetails::GetErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 348 · prototype

```
FUtf8StringView UE::UnifiedError::FMandatoryErrorDetails::GetErrorCodeString(const FError & Error) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212292"></a>

## UE::UnifiedError::FMandatoryErrorDetails::GetModuleIdString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 349 · prototype

```
FUtf8StringView UE::UnifiedError::FMandatoryErrorDetails::GetModuleIdString(const FError & Error) const
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212293"></a>

## UE::UnifiedError::FMandatoryErrorDetails::GetModuleIdAndErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 350 · prototype

```
FUtf8StringView UE::UnifiedError::FMandatoryErrorDetails::GetModuleIdAndErrorCodeString(const FError & Error) const
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212294"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::AddRef

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 359 · function

```
void UE::UnifiedError::TMandatoryErrorDetailsRefCounting::AddRef() const
```

Передаёт управление FRefCountedObject::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает FRefCountedObject::AddRef()
```

<a id="sym-1212295"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::Release

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 363 · function

```
FReturnedRefCountValue UE::UnifiedError::TMandatoryErrorDetailsRefCounting::Release() const
```

Возвращает результат FRefCountedObject::Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает FRefCountedObject::Release()
```

<a id="sym-1212296"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::GetRefCount

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 367 · function

```
FReturnedRefCountValue UE::UnifiedError::TMandatoryErrorDetailsRefCounting::GetRefCount() const
```

Возвращает результат FRefCountedObject::GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает FRefCountedObject::GetRefCount()
```

<a id="sym-1212297"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::AddRef

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 379 · function

```
void UE::UnifiedError::TMandatoryErrorDetailsRefCounting::AddRef() const
```

AST · строки 379–381

```
380 Пустое тело функции.
```

<a id="sym-1212298"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::Release

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 382 · function

```
FReturnedRefCountValue UE::UnifiedError::TMandatoryErrorDetailsRefCounting::Release() const
```

AST · строки 382–386

```
385 Возвращает FReturnedRefCountValue{ 10 }
```

<a id="sym-1212299"></a>

## UE::UnifiedError::TMandatoryErrorDetailsRefCounting::GetRefCount

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 387 · function

```
FReturnedRefCountValue UE::UnifiedError::TMandatoryErrorDetailsRefCounting::GetRefCount() const
```

AST · строки 387–390

```
389 Возвращает FReturnedRefCountValue{ 10 }
```

<a id="sym-1212300"></a>

## UE::UnifiedError::TMandatoryErrorDetails::TMandatoryErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 403 · function

```
UE::UnifiedError::TMandatoryErrorDetails::TMandatoryErrorDetails(PayloadType && InPayload)
```

AST · строки 403–406

```
404 Инициализирует — : Payload(MoveTemp(InPayload))
405 Пустое тело функции.
```

<a id="sym-1212301"></a>

## UE::UnifiedError::TMandatoryErrorDetails::GetErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 408 · function

```
FUtf8StringView UE::UnifiedError::TMandatoryErrorDetails::GetErrorCodeString(const FError & Error) const
```

AST · строки 408–411

```
410 Возвращает ErrorDeclarationType::StaticErrorName
```

<a id="sym-1212302"></a>

## UE::UnifiedError::TMandatoryErrorDetails::GetModuleIdString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 412 · function

```
FUtf8StringView UE::UnifiedError::TMandatoryErrorDetails::GetModuleIdString(const FError & Error) const
```

AST · строки 412–415

```
414 Возвращает ErrorDeclarationType::StaticModuleName
```

<a id="sym-1212303"></a>

## UE::UnifiedError::TMandatoryErrorDetails::GetModuleIdAndErrorCodeString

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 416 · function

```
FUtf8StringView UE::UnifiedError::TMandatoryErrorDetails::GetModuleIdAndErrorCodeString(const FError & Error) const
```

AST · строки 416–419

```
418 Возвращает ErrorDeclarationType::StaticFullErrorName
```

<a id="sym-1212304"></a>

## UE::UnifiedError::TMandatoryErrorDetails::GetErrorDetailsTypeId

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 420 · function

```
uint64 UE::UnifiedError::TMandatoryErrorDetails::GetErrorDetailsTypeId() const
```

AST · строки 420–423

```
422 Возвращает ErrorDeclarationType::DeclarationHash
```

<a id="sym-1212305"></a>

## UE::UnifiedError::TMandatoryErrorDetails::SerializeToCompactBinary

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 424 · function

```
void UE::UnifiedError::TMandatoryErrorDetails::SerializeToCompactBinary(FCbWriter & Writer) const
```

Передаёт управление UE::CallSerializeForError с аргументами Writer, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 424–427

```
426 Вызывает UE::CallSerializeForError(Writer, Payload)
```

<a id="sym-1212306"></a>

## UE::UnifiedError::TMandatoryErrorDetails::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 428 · function

```
FMemoryView UE::UnifiedError::TMandatoryErrorDetails::GetErrorContext() const
```

AST · строки 428–438

```
430 Если (ErrorDeclarationType::bPayloadHasFields)
432   Возвращает MakeMemoryView(&Payload, sizeof(Payload))
434 Иначе
436   Возвращает FMemoryView{}
```

<a id="sym-1212307"></a>

## UE::UnifiedError::Private::GetSharedStaticErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 452 · function

```
const FMandatoryErrorDetails * UE::UnifiedError::Private::GetSharedStaticErrorDetails()
```

AST с фрагментами · строки 452–463

```
454 Если (!ErrorDeclarationType::bPayloadHasFields)
456   Вложенное определение — static TMandatoryErrorDetails<ErrorDeclarationType> Details{typename ErrorDeclarationType::PayloadType{}}
456   Операция — ;
457   Возвращает &Details
459 Иначе
461   Возвращает nullptr
```

<a id="sym-1212308"></a>

## UE::UnifiedError::FErrorDetailsRegistry::FErrorDetailsRegistry

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 476 · function

```
UE::UnifiedError::FErrorDetailsRegistry::FErrorDetailsRegistry()
```

AST · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-1212309"></a>

## UE::UnifiedError::FErrorDetailsRegistry::Get

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 478 · function

```
FErrorDetailsRegistry & UE::UnifiedError::FErrorDetailsRegistry::Get()
```

Границы Ctags · строки 478–482

```
480 Объявляет — static FErrorDetailsRegistry Registry;
481 Возвращает Registry
```

<a id="sym-1212310"></a>

## UE::UnifiedError::FErrorDetailsRegistry::RegisterDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 484 · prototype

```
void UE::UnifiedError::FErrorDetailsRegistry::RegisterDetails(uint64 DeclarationHash,FUtf8StringView ErrorDetailsName,TFunction<IErrorDetails * ()> CreationFunction)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189641)

<a id="sym-1212311"></a>

## UE::UnifiedError::TErrorDetails::TErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 492 · function

```
requires std::is_same_v<RemoveCVRef_T<U>,T> UE::UnifiedError::TErrorDetails::TErrorDetails(TRefCountPtr<const IErrorDetails> InNext,U && InPayload,const EDetailFilter InDetailFilterMask)
```

AST · строки 492–497

```
493 Инициализирует — : Payload(Forward<U>(InPayload)) , DetailFilterMask(InDetailFilterMask) , InnerErrorDetails(MoveTemp(InNext))
496 Пустое тело функции.
```

<a id="sym-1212312"></a>

## UE::UnifiedError::TErrorDetails::GetInnerErrorDetails

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 499 · function

```
TRefCountPtr<const IErrorDetails> UE::UnifiedError::TErrorDetails::GetInnerErrorDetails() const
```

AST · строки 499–502

```
501 Возвращает InnerErrorDetails
```

<a id="sym-1212313"></a>

## UE::UnifiedError::TErrorDetails::GetErrorDetailsTypeId

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 504 · function

```
uint64 UE::UnifiedError::TErrorDetails::GetErrorDetailsTypeId() const
```

AST · строки 504–507

```
506 Возвращает T::DeclarationHash
```

<a id="sym-1212314"></a>

## UE::UnifiedError::TErrorDetails::ShouldInclude

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 509 · function

```
bool UE::UnifiedError::TErrorDetails::ShouldInclude(const EDetailFilter InDetailFilter) const
```

Возвращает результат EnumHasAnyFlags с аргументами InDetailFilter, DetailFilterMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает EnumHasAnyFlags(InDetailFilter, DetailFilterMask)
```

<a id="sym-1212315"></a>

## UE::UnifiedError::TErrorDetails::AddRef

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 514 · function

```
void UE::UnifiedError::TErrorDetails::AddRef() const
```

Передаёт управление FRefCountedObject::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает FRefCountedObject::AddRef()
```

<a id="sym-1212316"></a>

## UE::UnifiedError::TErrorDetails::Release

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 518 · function

```
FReturnedRefCountValue UE::UnifiedError::TErrorDetails::Release() const
```

Возвращает результат FRefCountedObject::Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FRefCountedObject::Release()
```

<a id="sym-1212317"></a>

## UE::UnifiedError::TErrorDetails::GetRefCount

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 522 · function

```
FReturnedRefCountValue UE::UnifiedError::TErrorDetails::GetRefCount() const
```

Возвращает результат FRefCountedObject::GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает FRefCountedObject::GetRefCount()
```

<a id="sym-1212318"></a>

## UE::UnifiedError::TErrorDetails::GetErrorContext

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 533 · function

```
FMemoryView UE::UnifiedError::TErrorDetails::GetErrorContext() const
```

AST · строки 533–536

```
535 Возвращает FMemoryView(&Payload, sizeof(Payload))
```

<a id="sym-1212319"></a>

## UE::UnifiedError::TErrorDetails::SerializeToCompactBinary

Source/Runtime/Core/Public/Experimental/UnifiedError/UnifiedErrorDetails.h, строка 538 · function

```
void UE::UnifiedError::TErrorDetails::SerializeToCompactBinary(FCbWriter & Writer) const
```

Передаёт управление UE::CallSerializeForError с аргументами Writer, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает UE::CallSerializeForError(Writer, Payload)
```

<a id="sym-1212320"></a>

## IModularFeatures::Get

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 24 · prototype

```
IModularFeatures & IModularFeatures::Get()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189649)

Комментарий исходника

```
Static: Access singleton instance

@return	Reference to the singleton object
```

<a id="sym-1212321"></a>

## IModularFeatures::~IModularFeatures

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 27 · prototype

```
IModularFeatures::~IModularFeatures()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212322"></a>

## IModularFeatures::IsModularFeatureAvailable

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 37 · function

```
bool IModularFeatures::IsModularFeatureAvailable(const FName Type)
```

AST · строки 37–40

```
39 Возвращает GetModularFeatureImplementationCount( Type ) > 0
```

<a id="sym-1212323"></a>

## IModularFeatures::GetModularFeature

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 52 · function

```
TModularFeature & IModularFeatures::GetModularFeature(const FName Type)
```

Границы Ctags · строки 52–55

```
54 Возвращает static_cast<TModularFeature&>( *GetModularFeatureImplementation( Type, 0 ) )
```

<a id="sym-1212324"></a>

## IModularFeatures::GetModularFeatureImplementations

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 66 · function

```
TArray<TModularFeature * > IModularFeatures::GetModularFeatureImplementations(const FName Type)
```

AST · строки 66–75

```
68 Объявляет — TArray< TModularFeature* > FeatureImplementations;
69 Объявляет — const int32 NumImplementations = GetModularFeatureImplementationCount( Type );
70 Цикл — for( int32 CurImplementation = 0; CurImplementation < NumImplementations; ++CurImplementation )
72   Вызывает FeatureImplementations.Add( static_cast<TModularFeature*>( GetModularFeatureImplementation( Type, CurImplementation ) ) )
74 Возвращает FeatureImplementations
```

<a id="sym-1212325"></a>

## IModularFeatures::LockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 81 · prototype

```
void IModularFeatures::LockModularFeatureList()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212326"></a>

## IModularFeatures::UnlockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 84 · prototype

```
void IModularFeatures::UnlockModularFeatureList()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212327"></a>

## IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 88 · function

```
IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList()
```

AST · строки 88–88

```
88 Вызывает IModularFeatures::Get().LockModularFeatureList()
```

<a id="sym-1212328"></a>

## IModularFeatures::FScopedLockModularFeatureList::~FScopedLockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 89 · function

```
IModularFeatures::FScopedLockModularFeatureList::~FScopedLockModularFeatureList()
```

AST · строки 89–89

```
89 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
```

<a id="sym-1212329"></a>

## IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 92 · prototype

```
IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList(const FScopedLockModularFeatureList &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212330"></a>

## IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 93 · prototype

```
IModularFeatures::FScopedLockModularFeatureList::FScopedLockModularFeatureList(FScopedLockModularFeatureList &&)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212331"></a>

## IModularFeatures::FScopedLockModularFeatureList::operator =

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 94 · prototype

```
FScopedLockModularFeatureList & IModularFeatures::FScopedLockModularFeatureList::operator =(const FScopedLockModularFeatureList &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212332"></a>

## IModularFeatures::FScopedLockModularFeatureList::operator =

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 95 · prototype

```
FScopedLockModularFeatureList & IModularFeatures::FScopedLockModularFeatureList::operator =(FScopedLockModularFeatureList &&)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212333"></a>

## IModularFeatures::GetModularFeatureImplementationCount

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 105 · prototype

```
int32 IModularFeatures::GetModularFeatureImplementationCount(const FName Type)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212334"></a>

## IModularFeatures::GetModularFeatureImplementation

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 116 · prototype

```
class:IModularFeature * IModularFeatures::GetModularFeatureImplementation(const FName Type,const int32 Index)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212335"></a>

## IModularFeatures::RegisterModularFeature

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 124 · prototype

```
void IModularFeatures::RegisterModularFeature(const FName Type,class IModularFeature * ModularFeature)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212336"></a>

## IModularFeatures::UnregisterModularFeature

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 133 · prototype

```
void IModularFeatures::UnregisterModularFeature(const FName Type,class IModularFeature * ModularFeature)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212337"></a>

## IModularFeatures::DECLARE_EVENT_TwoParams

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 140 · prototype

```
IModularFeatures::DECLARE_EVENT_TwoParams(IModularFeatures,FOnModularFeatureRegistered,const FName &,class IModularFeature *)
```

Явное объявление · строки 140–140

```
Объявляет событие. Аргументы объявления — (IModularFeatures,FOnModularFeatureRegistered,const FName &,class IModularFeature *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1212338"></a>

## IModularFeatures::OnModularFeatureRegistered

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 141 · prototype

```
FOnModularFeatureRegistered & IModularFeatures::OnModularFeatureRegistered()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212339"></a>

## IModularFeatures::DECLARE_EVENT_TwoParams

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 148 · prototype

```
IModularFeatures::DECLARE_EVENT_TwoParams(IModularFeatures,FOnModularFeatureUnregistered,const FName &,class IModularFeature *)
```

Явное объявление · строки 148–148

```
Объявляет событие. Аргументы объявления — (IModularFeatures,FOnModularFeatureUnregistered,const FName &,class IModularFeature *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1212340"></a>

## IModularFeatures::OnModularFeatureUnregistered

Source/Runtime/Core/Public/Features/IModularFeatures.h, строка 149 · prototype

```
FOnModularFeatureUnregistered & IModularFeatures::OnModularFeatureUnregistered()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212341"></a>

## FFileCachePreloadEntry::FFileCachePreloadEntry

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 18 · function

```
FFileCachePreloadEntry::FFileCachePreloadEntry()
```

AST · строки 18–18

```
18 Инициализирует — : Offset(0), Size(0)
18 Пустое тело функции.
```

<a id="sym-1212342"></a>

## FFileCachePreloadEntry::FFileCachePreloadEntry

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 19 · function

```
FFileCachePreloadEntry::FFileCachePreloadEntry(int64 InOffset,int64 InSize)
```

AST · строки 19–19

```
19 Инициализирует — : Offset(InOffset), Size(InSize)
19 Пустое тело функции.
```

<a id="sym-1212343"></a>

## IFileCacheHandle::EvictAll

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 34 · prototype

```
void IFileCacheHandle::EvictAll()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189751)

<a id="sym-1212344"></a>

## IFileCacheHandle::CreateFileCacheHandle

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 42 · prototype

```
IFileCacheHandle * IFileCacheHandle::CreateFileCacheHandle(const TCHAR * InFileName,int64 InBaseOffset=0)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189752)

Комментарий исходника

```
Create a IFileCacheHandle from a filename.
@param	InFileName			A path to a file.
@return	A IFileCacheHandle that can be used to make read requests. This will be a nullptr if the target file can not be accessed
		for any given reason.
```

<a id="sym-1212345"></a>

## IFileCacheHandle::CreateFileCacheHandle

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 49 · prototype

```
IFileCacheHandle * IFileCacheHandle::CreateFileCacheHandle(IAsyncReadFileHandle * FileHandle,int64 InBaseOffset=0)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189753)

Комментарий исходника

```
Create a IFileCacheHandle from a IAsyncReadFileHandle.
@param	FileHandle			A valid IAsyncReadFileHandle that has already been created elsewhere.
@return	A IFileCacheHandle that can be used to make read requests. This will be a nullptr if the FileHandle was not valid.
```

<a id="sym-1212346"></a>

## IFileCacheHandle::~IFileCacheHandle

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 51 · prototype

```
IFileCacheHandle::~IFileCacheHandle()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212347"></a>

## IFileCacheHandle::GetFileCacheSize

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 54 · prototype

```
int64 IFileCacheHandle::GetFileCacheSize()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189754)

Комментарий исходника

```
Return size of underlying file cache in bytes.
```

<a id="sym-1212348"></a>

## IFileCacheHandle::ReadData

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 63 · prototype

```
IMemoryReadStreamRef IFileCacheHandle::ReadData(FGraphEventArray & OutCompletionEvents,int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212349"></a>

## IFileCacheHandle::PreloadData

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 65 · prototype

```
FGraphEventRef IFileCacheHandle::PreloadData(const FFileCachePreloadEntry * PreloadEntries,int32 NumEntries,EAsyncIOPriorityAndFlags Priority)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212350"></a>

## IFileCacheHandle::WaitAll

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 70 · prototype

```
void IFileCacheHandle::WaitAll()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212351"></a>

## FileCache_PostIoStoreCompressionBlockSize

Source/Runtime/Core/Public/FileCache/FileCache.h, строка 78 · prototype

```
void FileCache_PostIoStoreCompressionBlockSize(uint32 InCompressionBlockSize,FString const & InContainerFilePath)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189713)

Комментарий исходника

```

Called by the IoStore system to inform the FileCache of used compression block sizes,
for usage warning purposes. (FFileIoStoreReader::ReadContainerHeader)
```

<a id="sym-1212352"></a>

## FramePro_QueryPerformanceCounter

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1171 · prototype

```
FRAMEPRO_API __int64 FramePro_QueryPerformanceCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1212353"></a>

## FramePro_QueryPerformanceCounter

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1217 · prototype

```
__int64 FramePro_QueryPerformanceCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1212354"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1424 · prototype

```
int64 FramePro::Platform::GetTimerFrequency()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190499) · [вариант 2](symbols-1191.md#sym-1190557) · [вариант 3](symbols-1191.md#sym-1190616) · [вариант 4](symbols-1191.md#sym-1190673) · [вариант 5](symbols-1191.md#sym-1190790)

<a id="sym-1212355"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1426 · prototype

```
void FramePro::Platform::DebugBreak()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190500) · [вариант 2](symbols-1191.md#sym-1190558) · [вариант 3](symbols-1191.md#sym-1190617) · [вариант 4](symbols-1191.md#sym-1190674) · [вариант 5](symbols-1191.md#sym-1190791)

<a id="sym-1212356"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1428 · prototype

```
int FramePro::Platform::GetCore()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190501) · [вариант 2](symbols-1191.md#sym-1190559) · [вариант 3](symbols-1191.md#sym-1190618) · [вариант 4](symbols-1191.md#sym-1190675) · [вариант 5](symbols-1191.md#sym-1190792)

<a id="sym-1212357"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1430 · prototype

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190530) · [вариант 2](symbols-1191.md#sym-1190588) · [вариант 3](symbols-1191.md#sym-1190642) · [вариант 4](symbols-1191.md#sym-1190699) · [вариант 5](symbols-1191.md#sym-1190824)

<a id="sym-1212358"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1432 · prototype

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190502) · [вариант 2](symbols-1191.md#sym-1190560) · [вариант 3](symbols-1191.md#sym-1190619) · [вариант 4](symbols-1191.md#sym-1190676) · [вариант 5](symbols-1191.md#sym-1190793)

<a id="sym-1212359"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1434 · prototype

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190503) · [вариант 2](symbols-1191.md#sym-1190561) · [вариант 3](symbols-1191.md#sym-1190668) · [вариант 4](symbols-1191.md#sym-1190725) · [вариант 5](symbols-1191.md#sym-1190794)

<a id="sym-1212360"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1436 · prototype

```
void FramePro::Platform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190504) · [вариант 2](symbols-1191.md#sym-1190562) · [вариант 3](symbols-1191.md#sym-1190669) · [вариант 4](symbols-1191.md#sym-1190726) · [вариант 5](symbols-1191.md#sym-1190795)

<a id="sym-1212361"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1438 · prototype

```
bool FramePro::Platform::StartRecordingContextSitches(void * p_context_switch_recorder,ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190796)

<a id="sym-1212362"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1440 · prototype

```
void FramePro::Platform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190506) · [вариант 2](symbols-1191.md#sym-1190564) · [вариант 3](symbols-1191.md#sym-1190671) · [вариант 4](symbols-1191.md#sym-1190728) · [вариант 5](symbols-1191.md#sym-1190797)

<a id="sym-1212363"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1442 · prototype

```
void FramePro::Platform::FlushContextSwitches(void * p_context_switch_recorder)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190507) · [вариант 2](symbols-1191.md#sym-1190565) · [вариант 3](symbols-1191.md#sym-1190672) · [вариант 4](symbols-1191.md#sym-1190729) · [вариант 5](symbols-1191.md#sym-1190798)

<a id="sym-1212364"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1444 · prototype

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190508) · [вариант 2](symbols-1191.md#sym-1190566) · [вариант 3](symbols-1191.md#sym-1190620) · [вариант 4](symbols-1191.md#sym-1190677) · [вариант 5](symbols-1191.md#sym-1190801)

<a id="sym-1212365"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1446 · prototype

```
bool FramePro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190509) · [вариант 2](symbols-1191.md#sym-1190567) · [вариант 3](symbols-1191.md#sym-1190621) · [вариант 4](symbols-1191.md#sym-1190678) · [вариант 5](symbols-1191.md#sym-1190802)

<a id="sym-1212366"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1448 · prototype

```
int FramePro::Platform::GetCurrentThreadId()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190529) · [вариант 2](symbols-1191.md#sym-1190587) · [вариант 3](symbols-1191.md#sym-1190641) · [вариант 4](symbols-1191.md#sym-1190698) · [вариант 5](symbols-1191.md#sym-1190823)

<a id="sym-1212367"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1450 · prototype

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190520) · [вариант 2](symbols-1191.md#sym-1190578) · [вариант 3](symbols-1191.md#sym-1190632) · [вариант 4](symbols-1191.md#sym-1190689) · [вариант 5](symbols-1191.md#sym-1190813)

<a id="sym-1212368"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1452 · prototype

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190525) · [вариант 2](symbols-1191.md#sym-1190583) · [вариант 3](symbols-1191.md#sym-1190637) · [вариант 4](symbols-1191.md#sym-1190694) · [вариант 5](symbols-1191.md#sym-1190819)

<a id="sym-1212369"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1454 · prototype

```
int FramePro::Platform::GetCurrentProcessId()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190526) · [вариант 2](symbols-1191.md#sym-1190584) · [вариант 3](symbols-1191.md#sym-1190638) · [вариант 4](symbols-1191.md#sym-1190695) · [вариант 5](symbols-1191.md#sym-1190820)

<a id="sym-1212370"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1456 · prototype

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190527) · [вариант 2](symbols-1191.md#sym-1190585) · [вариант 3](symbols-1191.md#sym-1190639) · [вариант 4](symbols-1191.md#sym-1190696) · [вариант 5](symbols-1191.md#sym-1190821)

<a id="sym-1212371"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1458 · prototype

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190528) · [вариант 2](symbols-1191.md#sym-1190586) · [вариант 3](symbols-1191.md#sym-1190640) · [вариант 4](symbols-1191.md#sym-1190697) · [вариант 5](symbols-1191.md#sym-1190822)

<a id="sym-1212372"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1460 · prototype

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190521) · [вариант 2](symbols-1191.md#sym-1190579) · [вариант 3](symbols-1191.md#sym-1190633) · [вариант 4](symbols-1191.md#sym-1190690) · [вариант 5](symbols-1191.md#sym-1190815)

<a id="sym-1212373"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1462 · prototype

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190522) · [вариант 2](symbols-1191.md#sym-1190580) · [вариант 3](symbols-1191.md#sym-1190634) · [вариант 4](symbols-1191.md#sym-1190691) · [вариант 5](symbols-1191.md#sym-1190816)

<a id="sym-1212374"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1464 · prototype

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190523) · [вариант 2](symbols-1191.md#sym-1190581) · [вариант 3](symbols-1191.md#sym-1190635) · [вариант 4](symbols-1191.md#sym-1190692) · [вариант 5](symbols-1191.md#sym-1190817)

<a id="sym-1212375"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1466 · prototype

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190524) · [вариант 2](symbols-1191.md#sym-1190582) · [вариант 3](symbols-1191.md#sym-1190636) · [вариант 4](symbols-1191.md#sym-1190693) · [вариант 5](symbols-1191.md#sym-1190818)

<a id="sym-1212376"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1468 · prototype

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190531) · [вариант 2](symbols-1191.md#sym-1190589) · [вариант 3](symbols-1191.md#sym-1190643) · [вариант 4](symbols-1191.md#sym-1190700) · [вариант 5](symbols-1191.md#sym-1190826)

<a id="sym-1212377"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1470 · prototype

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190532) · [вариант 2](symbols-1191.md#sym-1190590) · [вариант 3](symbols-1191.md#sym-1190644) · [вариант 4](symbols-1191.md#sym-1190701) · [вариант 5](symbols-1191.md#sym-1190827)

<a id="sym-1212378"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1472 · prototype

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190533) · [вариант 2](symbols-1191.md#sym-1190591) · [вариант 3](symbols-1191.md#sym-1190645) · [вариант 4](symbols-1191.md#sym-1190702) · [вариант 5](symbols-1191.md#sym-1190828)

Употребления имени в той же области · [строка 484](symbols-1191.md#sym-1190826)

<a id="sym-1212379"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1474 · prototype

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190534) · [вариант 2](symbols-1191.md#sym-1190592) · [вариант 3](symbols-1191.md#sym-1190646) · [вариант 4](symbols-1191.md#sym-1190703) · [вариант 5](symbols-1191.md#sym-1190829)

<a id="sym-1212380"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1476 · prototype

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190535) · [вариант 2](symbols-1191.md#sym-1190593) · [вариант 3](symbols-1191.md#sym-1190647) · [вариант 4](symbols-1191.md#sym-1190704) · [вариант 5](symbols-1191.md#sym-1190830)

<a id="sym-1212381"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1478 · prototype

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190536) · [вариант 2](symbols-1191.md#sym-1190594) · [вариант 3](symbols-1191.md#sym-1190650) · [вариант 4](symbols-1191.md#sym-1190707) · [вариант 5](symbols-1191.md#sym-1190831)

<a id="sym-1212382"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1480 · prototype

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190537) · [вариант 2](symbols-1191.md#sym-1190595) · [вариант 3](symbols-1191.md#sym-1190651) · [вариант 4](symbols-1191.md#sym-1190708) · [вариант 5](symbols-1191.md#sym-1190832)

<a id="sym-1212383"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1482 · prototype

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190538) · [вариант 2](symbols-1191.md#sym-1190596) · [вариант 3](symbols-1191.md#sym-1190648) · [вариант 4](symbols-1191.md#sym-1190705) · [вариант 5](symbols-1191.md#sym-1190833)

<a id="sym-1212384"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1484 · prototype

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190539) · [вариант 2](symbols-1191.md#sym-1190597) · [вариант 3](symbols-1191.md#sym-1190649) · [вариант 4](symbols-1191.md#sym-1190706) · [вариант 5](symbols-1191.md#sym-1190834)

<a id="sym-1212385"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1486 · prototype

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190540) · [вариант 2](symbols-1191.md#sym-1190598) · [вариант 3](symbols-1191.md#sym-1190652) · [вариант 4](symbols-1191.md#sym-1190709) · [вариант 5](symbols-1191.md#sym-1190835)

<a id="sym-1212386"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1488 · prototype

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190541) · [вариант 2](symbols-1191.md#sym-1190599) · [вариант 3](symbols-1191.md#sym-1190653) · [вариант 4](symbols-1191.md#sym-1190710) · [вариант 5](symbols-1191.md#sym-1190836)

<a id="sym-1212387"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1490 · prototype

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190542) · [вариант 2](symbols-1191.md#sym-1190600) · [вариант 3](symbols-1191.md#sym-1190654) · [вариант 4](symbols-1191.md#sym-1190711) · [вариант 5](symbols-1191.md#sym-1190837)

<a id="sym-1212388"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1492 · prototype

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190543) · [вариант 2](symbols-1191.md#sym-1190601) · [вариант 3](symbols-1191.md#sym-1190655) · [вариант 4](symbols-1191.md#sym-1190712) · [вариант 5](symbols-1191.md#sym-1190838)

<a id="sym-1212389"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1494 · prototype

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190544) · [вариант 2](symbols-1191.md#sym-1190602) · [вариант 3](symbols-1191.md#sym-1190656) · [вариант 4](symbols-1191.md#sym-1190713) · [вариант 5](symbols-1191.md#sym-1190839)

<a id="sym-1212390"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1496 · prototype

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190545) · [вариант 2](symbols-1191.md#sym-1190603) · [вариант 3](symbols-1191.md#sym-1190657) · [вариант 4](symbols-1191.md#sym-1190714) · [вариант 5](symbols-1191.md#sym-1190840)

<a id="sym-1212391"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1498 · prototype

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190546) · [вариант 2](symbols-1191.md#sym-1190604) · [вариант 3](symbols-1191.md#sym-1190658) · [вариант 4](symbols-1191.md#sym-1190715) · [вариант 5](symbols-1191.md#sym-1190841)

<a id="sym-1212392"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1500 · prototype

```
void FramePro::Platform::HandleSocketError()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190547) · [вариант 2](symbols-1191.md#sym-1190605) · [вариант 3](symbols-1191.md#sym-1190659) · [вариант 4](symbols-1191.md#sym-1190716) · [вариант 5](symbols-1191.md#sym-1190842)

<a id="sym-1212393"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1502 · prototype

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190548) · [вариант 2](symbols-1191.md#sym-1190606) · [вариант 3](symbols-1191.md#sym-1190660) · [вариант 4](symbols-1191.md#sym-1190717) · [вариант 5](symbols-1191.md#sym-1190847)

<a id="sym-1212394"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1509 · prototype

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190549) · [вариант 2](symbols-1191.md#sym-1190607) · [вариант 3](symbols-1191.md#sym-1190661) · [вариант 4](symbols-1191.md#sym-1190718) · [вариант 5](symbols-1191.md#sym-1190848)

<a id="sym-1212395"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1511 · prototype

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190550) · [вариант 2](symbols-1191.md#sym-1190608) · [вариант 3](symbols-1191.md#sym-1190662) · [вариант 4](symbols-1191.md#sym-1190719) · [вариант 5](symbols-1191.md#sym-1190849)

<a id="sym-1212396"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1513 · prototype

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int affinity)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190551) · [вариант 2](symbols-1191.md#sym-1190609) · [вариант 3](symbols-1191.md#sym-1190663) · [вариант 4](symbols-1191.md#sym-1190720) · [вариант 5](symbols-1191.md#sym-1190850)

<a id="sym-1212397"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1515 · prototype

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190512) · [вариант 2](symbols-1191.md#sym-1190570) · [вариант 3](symbols-1191.md#sym-1190624) · [вариант 4](symbols-1191.md#sym-1190681) · [вариант 5](symbols-1191.md#sym-1190805)

<a id="sym-1212398"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1517 · prototype

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190513) · [вариант 2](symbols-1191.md#sym-1190571) · [вариант 3](symbols-1191.md#sym-1190625) · [вариант 4](symbols-1191.md#sym-1190682) · [вариант 5](symbols-1191.md#sym-1190806)

<a id="sym-1212399"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1519 · prototype

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190514) · [вариант 2](symbols-1191.md#sym-1190572) · [вариант 3](symbols-1191.md#sym-1190626) · [вариант 4](symbols-1191.md#sym-1190683) · [вариант 5](symbols-1191.md#sym-1190807)

<a id="sym-1212400"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1521 · prototype

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190515) · [вариант 2](symbols-1191.md#sym-1190573) · [вариант 3](symbols-1191.md#sym-1190627) · [вариант 4](symbols-1191.md#sym-1190684) · [вариант 5](symbols-1191.md#sym-1190808)

<a id="sym-1212401"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1523 · prototype

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190516) · [вариант 2](symbols-1191.md#sym-1190574) · [вариант 3](symbols-1191.md#sym-1190628) · [вариант 4](symbols-1191.md#sym-1190685) · [вариант 5](symbols-1191.md#sym-1190809)

<a id="sym-1212402"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1525 · prototype

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190517) · [вариант 2](symbols-1191.md#sym-1190575) · [вариант 3](symbols-1191.md#sym-1190629) · [вариант 4](symbols-1191.md#sym-1190686) · [вариант 5](symbols-1191.md#sym-1190810)

<a id="sym-1212403"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1527 · prototype

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190518) · [вариант 2](symbols-1191.md#sym-1190576) · [вариант 3](symbols-1191.md#sym-1190630) · [вариант 4](symbols-1191.md#sym-1190687) · [вариант 5](symbols-1191.md#sym-1190811)

<a id="sym-1212404"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1529 · prototype

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190519) · [вариант 2](symbols-1191.md#sym-1190577) · [вариант 3](symbols-1191.md#sym-1190631) · [вариант 4](symbols-1191.md#sym-1190688) · [вариант 5](symbols-1191.md#sym-1190812)

<a id="sym-1212405"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1531 · prototype

```
uint FramePro::Platform::AllocateTLSSlot()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190552) · [вариант 2](symbols-1191.md#sym-1190610) · [вариант 3](symbols-1191.md#sym-1190664) · [вариант 4](symbols-1191.md#sym-1190721) · [вариант 5](symbols-1191.md#sym-1190851)

<a id="sym-1212406"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1533 · prototype

```
void * FramePro::Platform::GetTLSValue(uint slot)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190852)

<a id="sym-1212407"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1535 · prototype

```
void FramePro::Platform::SetTLSValue(uint slot,void * p_value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190853)

<a id="sym-1212408"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1537 · prototype

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190555) · [вариант 2](symbols-1191.md#sym-1190613) · [вариант 3](symbols-1191.md#sym-1190667) · [вариант 4](symbols-1191.md#sym-1190724) · [вариант 5](symbols-1191.md#sym-1190854)

<a id="sym-1212409"></a>

## FramePro::DebugBreak

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1582 · prototype

```
FRAMEPRO_API void FramePro::DebugBreak()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190157)

<a id="sym-1212410"></a>

## FramePro::RelaxedAtomic::RelaxedAtomic

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1589 · function

```
FramePro::RelaxedAtomic::RelaxedAtomic()
```

AST · строки 1589–1589

```
1589 Операция — static_assert(sizeof(T) <= sizeof(size_t), "bad template arg");
1589 Вызывает FRAMEPRO_ASSERT((((FramePro::uint64)this) % sizeof(T) == 0))
```

<a id="sym-1212411"></a>

## FramePro::RelaxedAtomic::RelaxedAtomic

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1590 · function

```
FramePro::RelaxedAtomic::RelaxedAtomic(T value)
```

AST · строки 1590–1590

```
1590 Инициализирует — : m_Value(value)
1590 Операция — static_assert(sizeof(T) <= sizeof(size_t), "bad template arg");
1590 Вызывает FRAMEPRO_ASSERT((((FramePro::uint64)this) % sizeof(T) == 0))
```

<a id="sym-1212412"></a>

## FramePro::RelaxedAtomic::operator =

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1591 · function

```
void FramePro::RelaxedAtomic::operator =(T value)
```

Выполняет присваивание m_Value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1591–1591

```
1591 Записывает в m_Value значение value
```

<a id="sym-1212413"></a>

## FramePro::RelaxedAtomic::operator T

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1592 · function

```
FramePro::RelaxedAtomic::operator T() const
```

Границы Ctags · строки 1592–1592

```
1592 Возвращает m_Value
```

<a id="sym-1212414"></a>

## FramePro::IsConnected

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1610 · function

```
bool FramePro::IsConnected()
```

AST · строки 1610–1610

```
1610 Возвращает g_Connected
```

<a id="sym-1212415"></a>

## FramePro::GetConditionalScopeMinTime

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1612 · function

```
unsigned int FramePro::GetConditionalScopeMinTime()
```

AST · строки 1612–1612

```
1612 Возвращает g_ConditionalScopeMinTime
```

<a id="sym-1212416"></a>

## FramePro::Shutdown

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1614 · prototype

```
FRAMEPRO_API void FramePro::Shutdown()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190158)

<a id="sym-1212417"></a>

## FramePro::SetPort

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1616 · prototype

```
FRAMEPRO_API void FramePro::SetPort(int port)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190199)

<a id="sym-1212418"></a>

## FramePro::DebugBreak

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1618 · prototype

```
FRAMEPRO_API void FramePro::DebugBreak()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190157)

<a id="sym-1212419"></a>

## FramePro::SendSessionInfo

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1620 · prototype

```
FRAMEPRO_API void FramePro::SendSessionInfo(const char * p_name,const char * p_value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190200)

<a id="sym-1212420"></a>

## FramePro::SendSessionInfo

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1622 · prototype

```
FRAMEPRO_API void FramePro::SendSessionInfo(const wchar_t * p_name,const wchar_t * p_value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190201)

<a id="sym-1212421"></a>

## FramePro::SetAllocator

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1624 · prototype

```
FRAMEPRO_API void FramePro::SetAllocator(class Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190156)

<a id="sym-1212422"></a>

## FramePro::FrameStart

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1626 · prototype

```
FRAMEPRO_API void FramePro::FrameStart()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190159)

<a id="sym-1212423"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1628 · prototype

```
FRAMEPRO_API void FramePro::AddTimeSpan(const char * p_name_file_and_line,int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190162)

<a id="sym-1212424"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1630 · prototype

```
FRAMEPRO_API void FramePro::AddTimeSpan(const wchar_t * p_name_file_and_line,int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190163)

<a id="sym-1212425"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1632 · prototype

```
FRAMEPRO_API void FramePro::AddTimeSpan(const char * p_name,const char * p_file_and_line,int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190166)

<a id="sym-1212426"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1634 · prototype

```
FRAMEPRO_API void FramePro::AddTimeSpan(StringId name_id,const char * p_file_and_line,int64 start_time,int64 end_time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1191.md#sym-1190735) · [строка 1813](symbols-1213.md#sym-1212500) · [строка 1848](symbols-1213.md#sym-1212502) · [строка 1894](symbols-1213.md#sym-1212504)

<a id="sym-1212427"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1636 · prototype

```
FRAMEPRO_API void FramePro::AddTimeSpan(StringId name_id,const char * p_file_and_line,int64 start_time,int64 end_time,int thread_id,int core)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190165)

<a id="sym-1212428"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1638 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const char * p_name,int value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190167)

<a id="sym-1212429"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1640 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const char * p_name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190168)

<a id="sym-1212430"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1642 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const char * p_name,float value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190169)

<a id="sym-1212431"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1644 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const char * p_name,double value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190170)

<a id="sym-1212432"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1646 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const wchar_t * p_name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190171)

<a id="sym-1212433"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1648 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const wchar_t * p_name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190172)

<a id="sym-1212434"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1650 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const wchar_t * p_name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190173)

<a id="sym-1212435"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1652 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(const wchar_t * p_name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190174)

<a id="sym-1212436"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1654 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190175)

<a id="sym-1212437"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1656 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190176)

<a id="sym-1212438"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1658 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,float value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190177)

<a id="sym-1212439"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1660 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,double value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190178)

<a id="sym-1212440"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1662 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190179)

<a id="sym-1212441"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1664 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190180)

<a id="sym-1212442"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1666 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190181)

<a id="sym-1212443"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1668 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190182)

<a id="sym-1212444"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1670 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190183)

<a id="sym-1212445"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1672 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,int64 value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190184)

<a id="sym-1212446"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1674 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,float value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190185)

<a id="sym-1212447"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1676 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStat(StringId name,double value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190186)

<a id="sym-1212448"></a>

## FramePro::AddEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1678 · prototype

```
FRAMEPRO_API void FramePro::AddEvent(const char * p_name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190210)

<a id="sym-1212449"></a>

## FramePro::AddWaitEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1680 · prototype

```
FRAMEPRO_API void FramePro::AddWaitEvent(int64 event_id,int64 start_time,int start_core,int64 end_time,int end_core)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190211)

<a id="sym-1212450"></a>

## FramePro::TriggerWaitEvent

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1682 · prototype

```
FRAMEPRO_API void FramePro::TriggerWaitEvent(int64 event_id)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190212)

<a id="sym-1212451"></a>

## FramePro::SetThreadName

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1684 · prototype

```
FRAMEPRO_API void FramePro::SetThreadName(const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190187)

<a id="sym-1212452"></a>

## FramePro::SetThreadName

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1686 · prototype

```
FRAMEPRO_API void FramePro::SetThreadName(int thread_id,const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190188)

<a id="sym-1212453"></a>

## FramePro::SetThreadOrder

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1688 · prototype

```
FRAMEPRO_API void FramePro::SetThreadOrder(StringId thread_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190189)

<a id="sym-1212454"></a>

## FramePro::RegisterString

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1690 · prototype

```
FRAMEPRO_API StringId FramePro::RegisterString(const char * p_str)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190190)

<a id="sym-1212455"></a>

## FramePro::RegisterString

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1692 · prototype

```
FRAMEPRO_API StringId FramePro::RegisterString(const wchar_t * p_str)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190191)

<a id="sym-1212456"></a>

## FramePro::RegisterConnectionChangedCallback

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1694 · prototype

```
FRAMEPRO_API void FramePro::RegisterConnectionChangedCallback(ConnectionChangedCallback p_callback,void * p_context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190160)

<a id="sym-1212457"></a>

## FramePro::UnregisterConnectionChangedcallback

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1696 · prototype

```
FRAMEPRO_API void FramePro::UnregisterConnectionChangedcallback(ConnectionChangedCallback p_callback)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190161)

<a id="sym-1212458"></a>

## FramePro::StartRecording

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1698 · prototype

```
FRAMEPRO_API void FramePro::StartRecording(const char * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190192)

<a id="sym-1212459"></a>

## FramePro::StartRecording

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1700 · prototype

```
FRAMEPRO_API void FramePro::StartRecording(const wchar_t * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190193)

<a id="sym-1212460"></a>

## FramePro::StopRecording

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1702 · prototype

```
FRAMEPRO_API void FramePro::StopRecording()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190194)

<a id="sym-1212461"></a>

## FramePro::SetThreadPriority

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1704 · prototype

```
FRAMEPRO_API void FramePro::SetThreadPriority(int priority)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190195)

<a id="sym-1212462"></a>

## FramePro::SetThreadAffinity

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1706 · prototype

```
FRAMEPRO_API void FramePro::SetThreadAffinity(int affinity)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190196)

<a id="sym-1212463"></a>

## FramePro::BlockSockets

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1708 · prototype

```
FRAMEPRO_API void FramePro::BlockSockets()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190197)

<a id="sym-1212464"></a>

## FramePro::UnblockSockets

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1710 · prototype

```
FRAMEPRO_API void FramePro::UnblockSockets()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190198)

<a id="sym-1212465"></a>

## FramePro::AddCustomStatTimer

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1712 · prototype

```
FRAMEPRO_API void FramePro::AddCustomStatTimer(class CustomStatTimer * p_timer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190202)

<a id="sym-1212466"></a>

## FramePro::CleanupThread

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1714 · prototype

```
FRAMEPRO_API void FramePro::CleanupThread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190203)

<a id="sym-1212467"></a>

## FramePro::PushConditionalParentScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1716 · prototype

```
FRAMEPRO_API void FramePro::PushConditionalParentScope(const char * p_name,int64 pre_duration,int64 post_duration)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190204)

<a id="sym-1212468"></a>

## FramePro::PopConditionalParentScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1718 · prototype

```
FRAMEPRO_API void FramePro::PopConditionalParentScope(bool add_children)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190205)

<a id="sym-1212469"></a>

## FramePro::CallConditionalParentScopeCallback

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1720 · prototype

```
FRAMEPRO_API bool FramePro::CallConditionalParentScopeCallback(ConditionalParentScopeCallback p_callback,const char * p_name,int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190206)

<a id="sym-1212470"></a>

## FramePro::StartHiResTimer

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1722 · prototype

```
FRAMEPRO_API void FramePro::StartHiResTimer(const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190207)

<a id="sym-1212471"></a>

## FramePro::StopHiResTimer

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1724 · prototype

```
FRAMEPRO_API void FramePro::StopHiResTimer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190208)

<a id="sym-1212472"></a>

## FramePro::Log

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1726 · prototype

```
FRAMEPRO_API void FramePro::Log(const char * p_message)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190209)

<a id="sym-1212473"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1728 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const char * p_name,int value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190216)

<a id="sym-1212474"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1730 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const wchar_t * p_name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190217)

<a id="sym-1212475"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1732 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(StringId name,int value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190218)

<a id="sym-1212476"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1734 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const char * p_name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190213)

<a id="sym-1212477"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1736 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const wchar_t * p_name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190214)

<a id="sym-1212478"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1738 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(StringId name,int64 value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190215)

<a id="sym-1212479"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1740 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const char * p_name,float value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190219)

<a id="sym-1212480"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1742 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const wchar_t * p_name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190220)

<a id="sym-1212481"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1744 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(StringId name,float value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190221)

<a id="sym-1212482"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1746 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const char * p_name,double value,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190222)

<a id="sym-1212483"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1748 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(const wchar_t * p_name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190223)

<a id="sym-1212484"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1750 · prototype

```
FRAMEPRO_API void FramePro::SetScopeCustomStat(StringId name,double value,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190224)

<a id="sym-1212485"></a>

## FramePro::SetConditionalScopeMinTimeInMicroseconds

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1752 · prototype

```
FRAMEPRO_API void FramePro::SetConditionalScopeMinTimeInMicroseconds(int64 value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190225)

<a id="sym-1212486"></a>

## FramePro::SetScopeColour

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1754 · prototype

```
FRAMEPRO_API void FramePro::SetScopeColour(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190226)

<a id="sym-1212487"></a>

## FramePro::SetCustomStatGraph

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1756 · prototype

```
FRAMEPRO_API void FramePro::SetCustomStatGraph(StringId name,StringId graph)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190227)

<a id="sym-1212488"></a>

## FramePro::SetCustomStatUnit

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1758 · prototype

```
FRAMEPRO_API void FramePro::SetCustomStatUnit(StringId name,StringId unit)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190228)

<a id="sym-1212489"></a>

## FramePro::SetCustomStatColour

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1760 · prototype

```
FRAMEPRO_API void FramePro::SetCustomStatColour(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190229)

<a id="sym-1212490"></a>

## FramePro::SendScopeCallstack

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1762 · prototype

```
FRAMEPRO_API void FramePro::SendScopeCallstack()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190230)

<a id="sym-1212491"></a>

## FramePro::GetCore

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1764 · prototype

```
FRAMEPRO_API int FramePro::GetCore()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190231)

<a id="sym-1212492"></a>

## FramePro::StartScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1767 · prototype

```
FRAMEPRO_API void FramePro::StartScope()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190232)

<a id="sym-1212493"></a>

## FramePro::StopScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1768 · prototype

```
FRAMEPRO_API void FramePro::StopScope()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190233)

<a id="sym-1212494"></a>

## FramePro::StartScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1770 · function

```
void FramePro::StartScope()
```

AST · строки 1770–1770

```
1770 Пустое тело функции.
```

<a id="sym-1212495"></a>

## FramePro::StopScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1771 · function

```
void FramePro::StopScope()
```

AST · строки 1771–1771

```
1771 Пустое тело функции.
```

<a id="sym-1212496"></a>

## FramePro::Allocator::Alloc

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1783 · prototype

```
void * FramePro::Allocator::Alloc(size_t size)
```

Явное объявление · строки 1783–1783

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212497"></a>

## FramePro::Allocator::Free

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1784 · prototype

```
void FramePro::Allocator::Free(void * p)
```

Явное объявление · строки 1784–1784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212498"></a>

## FramePro::Allocator::~Allocator

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1785 · prototype

```
FramePro::Allocator::~Allocator()
```

Явное объявление · строки 1785–1785

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212499"></a>

## FramePro::TimerScope::TimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1792 · function

```
FramePro::TimerScope::TimerScope(const char * p_name_and_source_info)
```

AST · строки 1792–1805

```
1794 Если (FramePro::IsConnected())
1796   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
1797   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1798   Вызывает FramePro::StartScope()
1800 Иначе
1802   Записывает в mp_NameAndSourceInfo значение nullptr
1803   Записывает в m_StartTime значение 0
```

<a id="sym-1212500"></a>

## FramePro::TimerScope::~TimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1807 · function

```
FramePro::TimerScope::~TimerScope()
```

AST · строки 1807–1816

```
1809 Если (mp_NameAndSourceInfo)
1811   Объявляет — int64 end_time = 0;
1812   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
1813   Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
1814   Вызывает FramePro::StopScope()
```

<a id="sym-1212501"></a>

## FramePro::TimerScopeW::TimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1827 · function

```
FramePro::TimerScopeW::TimerScopeW(const wchar_t * p_name_and_source_info)
```

AST · строки 1827–1840

```
1829 Если (FramePro::IsConnected())
1831   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
1832   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1833   Вызывает FramePro::StartScope()
1835 Иначе
1837   Записывает в mp_NameAndSourceInfo значение nullptr
1838   Записывает в m_StartTime значение 0
```

<a id="sym-1212502"></a>

## FramePro::TimerScopeW::~TimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1842 · function

```
FramePro::TimerScopeW::~TimerScopeW()
```

AST · строки 1842–1851

```
1844 Если (mp_NameAndSourceInfo)
1846   Объявляет — int64 end_time = 0;
1847   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
1848   Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
1849   Вызывает FramePro::StopScope()
```

<a id="sym-1212503"></a>

## FramePro::ConditionalParentTimerScope::ConditionalParentTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1862 · function

```
FramePro::ConditionalParentTimerScope::ConditionalParentTimerScope(const char * p_name,const char * p_source_info,ConditionalParentScopeCallback p_callback,int64 pre_duration,int64 post_duration)
```

AST · строки 1862–1882

```
1863 Инициализирует — : mp_Callback(p_callback)
1865 Если (FramePro::IsConnected())
1867   Записывает в mp_Name значение p_name
1868   Записывает в mp_SourceInfo значение p_source_info
1870   Вызывает FramePro::PushConditionalParentScope(p_name, pre_duration, post_duration)
1872   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1874   Вызывает FramePro::StartScope()
1876 Иначе
1878   Записывает в mp_Name значение nullptr
1879   Записывает в mp_SourceInfo значение nullptr
1880   Записывает в m_StartTime значение 0
```

<a id="sym-1212504"></a>

## FramePro::ConditionalParentTimerScope::~ConditionalParentTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1884 · function

```
FramePro::ConditionalParentTimerScope::~ConditionalParentTimerScope()
```

AST · строки 1884–1898

```
1886 Если (mp_SourceInfo)
1888   Объявляет — int64 end_time = 0;
1889   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
1891   Объявляет — bool add_children = FramePro::CallConditionalParentScopeCallback(mp_Callback, mp_Name, m_StartTime, end_time);
1892   Вызывает FramePro::PopConditionalParentScope(add_children)
1894   Вызывает FramePro::AddTimeSpan(mp_Name, mp_SourceInfo, m_StartTime, end_time)
1896   Вызывает FramePro::StopScope()
```

<a id="sym-1212505"></a>

## FramePro::IdTimerScope::IdTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1912 · function

```
FramePro::IdTimerScope::IdTimerScope(StringId name,const char * p_source_info)
```

AST · строки 1912–1927

```
1914 Если (FramePro::IsConnected())
1916   Записывает в m_Name значение name
1917   Записывает в mp_SourceInfo значение p_source_info
1918   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1919   Вызывает FramePro::StartScope()
1921 Иначе
1923   Записывает в m_Name значение 0
1924   Записывает в mp_SourceInfo значение nullptr
1925   Записывает в m_StartTime значение 0
```

<a id="sym-1212506"></a>

## FramePro::IdTimerScope::~IdTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1929 · function

```
FramePro::IdTimerScope::~IdTimerScope()
```

AST · строки 1929–1938

```
1931 Если (mp_SourceInfo)
1933   Объявляет — int64 end_time = 0;
1934   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
1935   Вызывает FramePro::AddTimeSpan(m_Name, mp_SourceInfo, m_StartTime, end_time)
1936   Вызывает FramePro::StopScope()
```

<a id="sym-1212507"></a>

## FramePro::StringLiteralNamedTimerScope::StringLiteralNamedTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1951 · function

```
FramePro::StringLiteralNamedTimerScope::StringLiteralNamedTimerScope(const char * p_name,const char * p_source_info)
```

AST · строки 1951–1966

```
1953 Если (FramePro::IsConnected())
1955   Записывает в mp_Name значение p_name
1956   Записывает в mp_SourceInfo значение p_source_info
1957   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1958   Вызывает FramePro::StartScope()
1960 Иначе
1962   Записывает в mp_Name значение nullptr
1963   Записывает в mp_SourceInfo значение nullptr
1964   Записывает в m_StartTime значение 0
```

<a id="sym-1212508"></a>

## FramePro::StringLiteralNamedTimerScope::~StringLiteralNamedTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1968 · function

```
FramePro::StringLiteralNamedTimerScope::~StringLiteralNamedTimerScope()
```

AST · строки 1968–1977

```
1970 Если (mp_SourceInfo)
1972   Объявляет — int64 end_time = 0;
1973   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
1974   Вызывает FramePro::AddTimeSpan(mp_Name, mp_SourceInfo, m_StartTime, end_time)
1975   Вызывает FramePro::StopScope()
```

<a id="sym-1212509"></a>

## FramePro::ConditionalTimerScope::ConditionalTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 1989 · function

```
FramePro::ConditionalTimerScope::ConditionalTimerScope(const char * p_name_and_source_info)
```

AST · строки 1989–2002

```
1991 Если (FramePro::IsConnected())
1993   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
1994   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
1995   Вызывает FramePro::StartScope()
1997 Иначе
1999   Записывает в mp_NameAndSourceInfo значение nullptr
2000   Записывает в m_StartTime значение 0
```

<a id="sym-1212510"></a>

## FramePro::ConditionalTimerScope::~ConditionalTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2004 · function

```
FramePro::ConditionalTimerScope::~ConditionalTimerScope()
```

AST · строки 2004–2014

```
2006 Если (mp_NameAndSourceInfo)
2008   Объявляет — int64 end_time = 0;
2009   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2010   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2011     Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
2012   Вызывает FramePro::StopScope()
```

<a id="sym-1212511"></a>

## FramePro::ConditionalTimerScopeId::ConditionalTimerScopeId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2025 · function

```
FramePro::ConditionalTimerScopeId::ConditionalTimerScopeId(StringId name,const char * p_source_info)
```

AST · строки 2025–2040

```
2027 Если (FramePro::IsConnected())
2029   Записывает в m_Name значение name
2030   Записывает в mp_SourceInfo значение p_source_info
2031   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2032   Вызывает FramePro::StartScope()
2034 Иначе
2036   Записывает в m_Name значение 0
2037   Записывает в mp_SourceInfo значение nullptr
2038   Записывает в m_StartTime значение 0
```

<a id="sym-1212512"></a>

## FramePro::ConditionalTimerScopeId::~ConditionalTimerScopeId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2042 · function

```
FramePro::ConditionalTimerScopeId::~ConditionalTimerScopeId()
```

AST · строки 2042–2052

```
2044 Если (mp_SourceInfo)
2046   Объявляет — int64 end_time = 0;
2047   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2048   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2049     Вызывает FramePro::AddTimeSpan(m_Name, mp_SourceInfo, m_StartTime, end_time)
2050   Вызывает FramePro::StopScope()
```

<a id="sym-1212513"></a>

## FramePro::ConditionalTimerScopeW::ConditionalTimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2064 · function

```
FramePro::ConditionalTimerScopeW::ConditionalTimerScopeW(const wchar_t * p_name_and_source_info)
```

AST · строки 2064–2077

```
2066 Если (FramePro::IsConnected())
2068   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
2069   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2070   Вызывает FramePro::StartScope()
2072 Иначе
2074   Записывает в mp_NameAndSourceInfo значение nullptr
2075   Записывает в m_StartTime значение 0
```

<a id="sym-1212514"></a>

## FramePro::ConditionalTimerScopeW::~ConditionalTimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2079 · function

```
FramePro::ConditionalTimerScopeW::~ConditionalTimerScopeW()
```

AST · строки 2079–2089

```
2081 Если (mp_NameAndSourceInfo)
2083   Объявляет — int64 end_time = 0;
2084   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2085   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2086     Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
2087   Вызывает FramePro::StopScope()
```

<a id="sym-1212515"></a>

## FramePro::ConditionalBoolTimerScope::ConditionalBoolTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2100 · function

```
FramePro::ConditionalBoolTimerScope::ConditionalBoolTimerScope(const char * p_name_and_source_info,bool b)
```

AST · строки 2100–2113

```
2102 Если (b && FramePro::IsConnected())
2104   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
2105   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2106   Вызывает FramePro::StartScope()
2108 Иначе
2110   Записывает в mp_NameAndSourceInfo значение nullptr
2111   Записывает в m_StartTime значение 0
```

<a id="sym-1212516"></a>

## FramePro::ConditionalBoolTimerScope::~ConditionalBoolTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2115 · function

```
FramePro::ConditionalBoolTimerScope::~ConditionalBoolTimerScope()
```

AST · строки 2115–2125

```
2117 Если (mp_NameAndSourceInfo)
2119   Объявляет — int64 end_time = 0;
2120   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2121   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2122     Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
2123   Вызывает FramePro::StopScope()
```

<a id="sym-1212517"></a>

## FramePro::ConditionalBoolTimerScopeId::ConditionalBoolTimerScopeId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2136 · function

```
FramePro::ConditionalBoolTimerScopeId::ConditionalBoolTimerScopeId(StringId name,const char * p_source_info,bool b)
```

AST · строки 2136–2151

```
2138 Если (b && FramePro::IsConnected())
2140   Записывает в m_Name значение name
2141   Записывает в mp_SourceInfo значение p_source_info
2142   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2143   Вызывает FramePro::StartScope()
2145 Иначе
2147   Записывает в m_Name значение 0
2148   Записывает в mp_SourceInfo значение nullptr
2149   Записывает в m_StartTime значение 0
```

<a id="sym-1212518"></a>

## FramePro::ConditionalBoolTimerScopeId::~ConditionalBoolTimerScopeId

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2153 · function

```
FramePro::ConditionalBoolTimerScopeId::~ConditionalBoolTimerScopeId()
```

AST · строки 2153–2163

```
2155 Если (mp_SourceInfo)
2157   Объявляет — int64 end_time = 0;
2158   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2159   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2160     Вызывает FramePro::AddTimeSpan(m_Name, mp_SourceInfo, m_StartTime, end_time)
2161   Вызывает FramePro::StopScope()
```

<a id="sym-1212519"></a>

## FramePro::ConditionalBoolTimerScopeW::ConditionalBoolTimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2175 · function

```
FramePro::ConditionalBoolTimerScopeW::ConditionalBoolTimerScopeW(const wchar_t * p_name_and_source_info,bool b)
```

AST · строки 2175–2188

```
2177 Если (b && FramePro::IsConnected())
2179   Записывает в mp_NameAndSourceInfo значение p_name_and_source_info
2180   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2181   Вызывает FramePro::StartScope()
2183 Иначе
2185   Записывает в mp_NameAndSourceInfo значение nullptr
2186   Записывает в m_StartTime значение 0
```

<a id="sym-1212520"></a>

## FramePro::ConditionalBoolTimerScopeW::~ConditionalBoolTimerScopeW

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2190 · function

```
FramePro::ConditionalBoolTimerScopeW::~ConditionalBoolTimerScopeW()
```

AST · строки 2190–2200

```
2192 Если (mp_NameAndSourceInfo)
2194   Объявляет — int64 end_time = 0;
2195   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2196   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2197     Вызывает FramePro::AddTimeSpan(mp_NameAndSourceInfo, m_StartTime, end_time)
2198   Вызывает FramePro::StopScope()
```

<a id="sym-1212521"></a>

## FramePro::StringLiteralNamedConditionalTimerScope::StringLiteralNamedConditionalTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2211 · function

```
FramePro::StringLiteralNamedConditionalTimerScope::StringLiteralNamedConditionalTimerScope(const char * p_name,const char * p_source_info)
```

AST · строки 2211–2226

```
2213 Если (FramePro::IsConnected())
2215   Записывает в mp_Name значение p_name
2216   Записывает в mp_SourceInfo значение p_source_info
2217   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2218   Вызывает FramePro::StartScope()
2220 Иначе
2222   Записывает в mp_Name значение nullptr
2223   Записывает в mp_SourceInfo значение nullptr
2224   Записывает в m_StartTime значение 0
```

<a id="sym-1212522"></a>

## FramePro::StringLiteralNamedConditionalTimerScope::~StringLiteralNamedConditionalTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2228 · function

```
FramePro::StringLiteralNamedConditionalTimerScope::~StringLiteralNamedConditionalTimerScope()
```

AST · строки 2228–2238

```
2230 Если (mp_SourceInfo)
2232   Объявляет — int64 end_time = 0;
2233   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2234   Если (end_time - m_StartTime > FramePro::GetConditionalScopeMinTime())
2235     Вызывает FramePro::AddTimeSpan(mp_Name, mp_SourceInfo, m_StartTime, end_time)
2236   Вызывает FramePro::StopScope()
```

<a id="sym-1212523"></a>

## FramePro::CustomStatTimer::CustomStatTimer

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2250 · function

```
FramePro::CustomStatTimer::CustomStatTimer(const char * p_name)
```

AST · строки 2250–2256

```
2251 Инициализирует — : m_Value(0), mp_Next(NULL)
2254 Записывает в mp_Name значение p_name
2255 Вызывает FramePro::AddCustomStatTimer(this)
```

<a id="sym-1212524"></a>

## FramePro::CustomStatTimer::Add

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2258 · function

```
void FramePro::CustomStatTimer::Add(uint value)
```

AST · строки 2258–2277

```
2260 Если (mp_Name)
2262   Объявляет — uint64 existing_value = m_Value.load(std::memory_order_relaxed);
2263   Объявляет — uint64 new_value;
2264   Тело цикла — do
2266     Объявляет — uint64 duration = existing_value & 0xffffffffff;
2267     Объявляет — uint64 count = (existing_value >> 40) & 0xffffff;
2268     Обновляет duration операцией += с value
2269     Операция — ++count
2270     Записывает в new_value значение (count << 40) | duration
2272     Вызывает FRAMEPRO_ASSERT(count <= 0xffffff)
2273     Вызывает FRAMEPRO_ASSERT(duration <= 0xffffffffffL)
2264   Условие продолжения — (!m_Value.compare_exchange_weak(existing_value, new_value, std::memory_order_relaxed, std::memory_order_relaxed))
```

<a id="sym-1212525"></a>

## FramePro::CustomStatTimer::GetAndClear

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2279 · function

```
void FramePro::CustomStatTimer::GetAndClear(uint64 & value,uint & count)
```

AST · строки 2279–2287

```
2281 Объявляет — uint64 existing_value = m_Value.load(std::memory_order_relaxed);
2282 Цикл с условием — while (!m_Value.compare_exchange_weak(existing_value, 0, std::memory_order_relaxed, std::memory_order_relaxed))
2283   Операция — ;
2285 Записывает в value значение existing_value & 0xffffffffff
2286 Записывает в count значение (existing_value >> 40) & 0xffffff
```

<a id="sym-1212526"></a>

## FramePro::CustomStatTimer::SetNext

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2289 · function

```
void FramePro::CustomStatTimer::SetNext(CustomStatTimer * p_next)
```

Выполняет присваивание mp_Next из p_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2289–2289

```
2289 Записывает в mp_Next значение p_next
```

<a id="sym-1212527"></a>

## FramePro::CustomStatTimer::GetNext

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2291 · function

```
CustomStatTimer * FramePro::CustomStatTimer::GetNext() const
```

AST · строки 2291–2291

```
2291 Возвращает mp_Next
```

<a id="sym-1212528"></a>

## FramePro::CustomStatTimer::GetName

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2293 · function

```
const char * FramePro::CustomStatTimer::GetName() const
```

AST · строки 2293–2293

```
2293 Возвращает mp_Name
```

<a id="sym-1212529"></a>

## FramePro::CustomStatTimerScope::CustomStatTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2307 · function

```
FramePro::CustomStatTimerScope::CustomStatTimerScope(CustomStatTimer & timer)
```

AST · строки 2307–2318

```
2309 Если (FramePro::IsConnected())
2311   Записывает в mp_Timer значение &timer
2312   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2314 Иначе
2316   Записывает в mp_Timer значение nullptr
```

<a id="sym-1212530"></a>

## FramePro::CustomStatTimerScope::~CustomStatTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2320 · function

```
FramePro::CustomStatTimerScope::~CustomStatTimerScope()
```

AST · строки 2320–2329

```
2322 Если (mp_Timer)
2324   Объявляет — int64 end_time;
2325   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2327   Вызывает mp_Timer->Add((uint)(end_time - m_StartTime))
```

<a id="sym-1212531"></a>

## FramePro::CustomStatTimerScope::CustomStatTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2332 · prototype

```
FramePro::CustomStatTimerScope::CustomStatTimerScope(const CustomStatTimerScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1212532"></a>

## FramePro::CustomStatTimerScope::operator =

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2333 · prototype

```
CustomStatTimerScope & FramePro::CustomStatTimerScope::operator =(const CustomStatTimerScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1212533"></a>

## FramePro::HiResTimerScope::HiResTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2343 · function

```
FramePro::HiResTimerScope::HiResTimerScope(const char * p_name)
```

AST · строки 2343–2350

```
2345 Объявляет — bool connected = FramePro::IsConnected();
2346 Записывает в m_Connected значение connected
2348 Если (connected)
2349   Вызывает FramePro::StartHiResTimer(p_name)
```

<a id="sym-1212534"></a>

## FramePro::HiResTimerScope::~HiResTimerScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2352 · function

```
FramePro::HiResTimerScope::~HiResTimerScope()
```

AST · строки 2352–2356

```
2354 Если (m_Connected)
2355   Вызывает FramePro::StopHiResTimer()
```

<a id="sym-1212535"></a>

## FramePro::ThreadScope::ThreadScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2366 · function

```
FramePro::ThreadScope::ThreadScope(const char * p_thread_name)
```

Передаёт управление SetThreadName с аргументами p_thread_name. Сам вызов записан как отдельная инструкция.

AST · строки 2366–2369

```
2368 Вызывает SetThreadName(p_thread_name)
```

<a id="sym-1212536"></a>

## FramePro::ThreadScope::~ThreadScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2371 · function

```
FramePro::ThreadScope::~ThreadScope()
```

Передаёт управление CleanupThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2371–2374

```
2373 Вызывает CleanupThread()
```

<a id="sym-1212537"></a>

## FramePro::WaitEventScope::WaitEventScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2381 · function

```
FramePro::WaitEventScope::WaitEventScope(int64 event_id)
```

AST · строки 2381–2395

```
2383 Если (FramePro::IsConnected())
2385   Записывает в m_EventId значение event_id
2386   Записывает в m_StartCore значение FramePro::GetCore()
2387   Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_StartTime)
2389 Иначе
2391   Записывает в m_EventId значение 0
2392   Записывает в m_StartCore значение 0
2393   Записывает в m_StartTime значение 0
```

<a id="sym-1212538"></a>

## FramePro::WaitEventScope::~WaitEventScope

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2397 · function

```
FramePro::WaitEventScope::~WaitEventScope()
```

AST · строки 2397–2406

```
2399 Если (m_EventId)
2401   Объявляет — int64 end_time;
2402   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
2404   Вызывает FramePro::AddWaitEvent(m_EventId, m_StartTime, m_StartCore, end_time, FramePro::GetCore())
```

<a id="sym-1212539"></a>

## FramePro::GetHashAndStackSize

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2415 · function

```
unsigned int FramePro::GetHashAndStackSize(void ** p_stack,int & stack_size)
```

AST · строки 2415–2448

```
2417 Ветка препроцессора — #if FRAMEPRO_X64
2418   Объявляет — const unsigned int prime = 0x01000193;
2419   Объявляет — unsigned int hash = prime;
2420   Записывает в stack_size значение 0
2421   Объявляет — void** p = p_stack;
2422   Цикл с условием — while(*p)
2424     Объявляет — uint64 key = (uint64)(*p++);
2425     Записывает в key значение (~key) + (key << 18)
2426     Записывает в key значение key ^ (key >> 31)
2427     Записывает в key значение key * 21
2428     Записывает в key значение key ^ (key >> 11)
2429     Записывает в key значение key + (key << 6)
2430     Записывает в key значение key ^ (key >> 22)
2431     Записывает в hash значение hash ^ (unsigned int)key
2432     Операция — ++stack_size
2435   Возвращает hash
2436   Ветка препроцессора — #else
2437     Объявляет — const unsigned int prime = 0x01000193;
2438     Объявляет — unsigned int hash = prime;
2439     Записывает в stack_size значение 0
2440     Цикл с условием — while(p_stack[stack_size])
2442       Записывает в hash значение (hash * prime) ^ (unsigned int)p_stack[stack_size]
2443       Операция — ++stack_size
2446     Возвращает hash
```

<a id="sym-1212540"></a>

## FramePro::Array::Array

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2558 · function

```
FramePro::Array::Array()
```

AST · строки 2558–2564

```
2559 Инициализирует — : mp_Array(NULL), m_Count(0), m_Capacity(0), mp_Allocator(NULL)
2563 Пустое тело функции.
```

<a id="sym-1212541"></a>

## FramePro::Array::~Array

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2567 · function

```
FramePro::Array::~Array()
```

Передаёт управление FRAMEPRO_ASSERT с аргументами !mp_Array. Сам вызов записан как отдельная инструкция.

AST · строки 2567–2570

```
2569 Вызывает FRAMEPRO_ASSERT(!mp_Array)
```

<a id="sym-1212542"></a>

## FramePro::Array::GetCount

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2573 · function

```
int FramePro::Array::GetCount() const
```

AST · строки 2573–2576

```
2575 Возвращает m_Count
```

<a id="sym-1212543"></a>

## FramePro::Array::Clear

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2579 · function

```
void FramePro::Array::Clear()
```

AST · строки 2579–2589

```
2581 Если (mp_Array)
2583   Вызывает mp_Allocator->Free(mp_Array)
2584   Записывает в mp_Array значение NULL
2587 Записывает в m_Count значение 0
2588 Записывает в m_Capacity значение 0
```

<a id="sym-1212544"></a>

## FramePro::Array::ClearNoFree

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2592 · function

```
void FramePro::Array::ClearNoFree()
```

Выполняет присваивание m_Count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2592–2595

```
2594 Записывает в m_Count значение 0
```

<a id="sym-1212545"></a>

## FramePro::Array::SetAllocator

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2598 · function

```
void FramePro::Array::SetAllocator(Allocator * p_allocator)
```

AST · строки 2598–2602

```
2600 Вызывает FRAMEPRO_ASSERT(mp_Allocator == p_allocator || !(mp_Allocator != NULL && p_allocator != NULL))
2601 Записывает в mp_Allocator значение p_allocator
```

<a id="sym-1212546"></a>

## FramePro::Array::Add

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2605 · function

```
bool FramePro::Array::Add(const T & value)
```

AST · строки 2605–2617

```
2607 Если (m_Count == m_Capacity)
2609   Если (!Grow())
2610     Возвращает false
2613 Записывает в mp_Array[m_Count] значение value
2614 Операция — ++m_Count
2616 Возвращает true
```

<a id="sym-1212547"></a>

## FramePro::Array::operator []

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2620 · function

```
const T & FramePro::Array::operator [](int index) const
```

Границы Ctags · строки 2620–2624

```
2622 Вызывает FRAMEPRO_ASSERT(index >= 0 && index < m_Count)
2623 Возвращает mp_Array[index]
```

<a id="sym-1212548"></a>

## FramePro::Array::operator []

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2627 · function

```
T & FramePro::Array::operator [](int index)
```

Границы Ctags · строки 2627–2631

```
2629 Вызывает FRAMEPRO_ASSERT(index >= 0 && index < m_Count)
2630 Возвращает mp_Array[index]
```

<a id="sym-1212549"></a>

## FramePro::Array::RemoveAt

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2634 · function

```
void FramePro::Array::RemoveAt(int index)
```

AST · строки 2634–2642

```
2636 Вызывает FRAMEPRO_ASSERT(index >= 0 && index < m_Count)
2638 Если (index < m_Count - 1)
2639   Вызывает memmove(mp_Array + index, mp_Array + index + 1, (m_Count - 1 - index) * sizeof(T))
2641 Операция — --m_Count
```

<a id="sym-1212550"></a>

## FramePro::Array::RemoveLast

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2645 · function

```
T FramePro::Array::RemoveLast()
```

AST · строки 2645–2650

```
2647 Вызывает FRAMEPRO_ASSERT(m_Count)
2649 Возвращает mp_Array[--m_Count]
```

<a id="sym-1212551"></a>

## FramePro::Array::Contains

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2653 · function

```
bool FramePro::Array::Contains(const T & value) const
```

AST · строки 2653–2659

```
2655 Цикл — for(int i=0; i<m_Count; ++i)
2656   Если (mp_Array[i] == value)
2657     Возвращает true
2658 Возвращает false
```

<a id="sym-1212552"></a>

## FramePro::Array::Resize

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2662 · function

```
bool FramePro::Array::Resize(int count)
```

AST · строки 2662–2688

```
2664 Объявляет — int new_capacity = m_Count + count;
2666 Если (new_capacity > m_Capacity)
2668   Записывает в m_Capacity значение m_Capacity ? 2 * m_Capacity : 32
2669   Цикл с условием — while (m_Capacity < new_capacity)
2670     Обновляет m_Capacity операцией *= с 2
2672   Объявляет — T* p_new_array = (T*)mp_Allocator->Alloc(sizeof(T)*m_Capacity);
2673   Если (!p_new_array)
2675     Записывает в mp_Array значение NULL
2676     Возвращает false
2679   Если (mp_Array)
2680     Вызывает memcpy(p_new_array, mp_Array, sizeof(T)*m_Count)
2681   Вызывает mp_Allocator->Free(mp_Array)
2682   Записывает в mp_Array значение p_new_array
2685 Записывает в m_Count значение count
2687 Возвращает true
```

<a id="sym-1212553"></a>

## FramePro::Array::Grow

Source/Runtime/Core/Public/FramePro/FramePro.h, строка 2692 · function

```
bool FramePro::Array::Grow()
```

AST · строки 2692–2710

```
2694 Записывает в m_Capacity значение m_Capacity ? 2*m_Capacity : 32
2696 Объявляет — T* p_new_array = (T*)mp_Allocator->Alloc(sizeof(T)*m_Capacity);
2697 Если (!p_new_array)
2699   Записывает в mp_Array значение NULL
2700   Возвращает false
2703 Если (mp_Array)
2704   Вызывает memcpy(p_new_array, mp_Array, sizeof(T)*m_Count)
2706 Вызывает mp_Allocator->Free(mp_Array)
2707 Записывает в mp_Array значение p_new_array
2709 Возвращает true
```

<a id="sym-1212554"></a>

## FFrameProProfiler::Initialize

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 13 · prototype

```
void FFrameProProfiler::Initialize()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190754)

<a id="sym-1212555"></a>

## FFrameProProfiler::TearDown

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 14 · prototype

```
void FFrameProProfiler::TearDown()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190755)

<a id="sym-1212556"></a>

## FFrameProProfiler::FrameStart

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 17 · prototype

```
void FFrameProProfiler::FrameStart()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190757)

Комментарий исходника

```
Called to mark the start of each frame
```

<a id="sym-1212557"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 20 · prototype

```
void FFrameProProfiler::PushEvent()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190758)

Комментарий исходника

```
Begin a named event
```

<a id="sym-1212558"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 21 · prototype

```
void FFrameProProfiler::PushEvent(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190760)

<a id="sym-1212559"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 22 · prototype

```
void FFrameProProfiler::PushEvent(const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190759)

<a id="sym-1212560"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 25 · prototype

```
void FFrameProProfiler::PopEvent()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190761)

Комментарий исходника

```
End currently active named event
```

<a id="sym-1212561"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 26 · prototype

```
void FFrameProProfiler::PopEvent(const TCHAR * Override)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190762)

<a id="sym-1212562"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 27 · prototype

```
void FFrameProProfiler::PopEvent(const ANSICHAR * Override)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190763)

<a id="sym-1212563"></a>

## FFrameProProfiler::StartFrameProRecordingFromCommand

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 29 · prototype

```
void FFrameProProfiler::StartFrameProRecordingFromCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190764)

<a id="sym-1212564"></a>

## FFrameProProfiler::StartFrameProRecording

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 30 · prototype

```
FString FFrameProProfiler::StartFrameProRecording(const FString & FilenameRoot,int32 MinScopeTime,bool bAppendDateTime=true)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190765)

<a id="sym-1212565"></a>

## FFrameProProfiler::StopFrameProRecording

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 31 · prototype

```
void FFrameProProfiler::StopFrameProRecording()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190766)

<a id="sym-1212566"></a>

## FFrameProProfiler::IsFrameProRecording

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 33 · prototype

```
bool FFrameProProfiler::IsFrameProRecording()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190767)

<a id="sym-1212567"></a>

## FFrameProProfiler::IsThreadContextReady

Source/Runtime/Core/Public/FramePro/FrameProProfiler.h, строка 34 · prototype

```
bool FFrameProProfiler::IsThreadContextReady()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190756)

<a id="sym-1212568"></a>

## FramePro::StartRecording

Source/Runtime/Core/Public/FramePro/FrameProUE4.h, строка 93 · prototype

```
FRAMEPRO_API void FramePro::StartRecording(const FString & filename,bool context_switches,int64 max_file_size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190855)

Комментарий исходника

```
convenience function that takes an FString and no callstacks bool
```

<a id="sym-1212569"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 43 · prototype

```
ENUM_CLASS_FLAGS(EThreadCreateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212570"></a>

## FGenericPlatformAffinity::GetMainGameMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 48 · function

```
const uint64 FGenericPlatformAffinity::GetMainGameMask()
```

AST · строки 48–51

```
50 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212571"></a>

## FGenericPlatformAffinity::GetRenderingThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 53 · function

```
const uint64 FGenericPlatformAffinity::GetRenderingThreadMask()
```

AST · строки 53–56

```
55 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212572"></a>

## FGenericPlatformAffinity::GetRHIThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 58 · function

```
const uint64 FGenericPlatformAffinity::GetRHIThreadMask()
```

AST · строки 58–61

```
60 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212573"></a>

## FGenericPlatformAffinity::GetRHIFrameOffsetThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 63 · function

```
const uint64 FGenericPlatformAffinity::GetRHIFrameOffsetThreadMask()
```

AST · строки 63–66

```
65 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212574"></a>

## FGenericPlatformAffinity::GetRTHeartBeatMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 68 · function

```
const uint64 FGenericPlatformAffinity::GetRTHeartBeatMask()
```

AST · строки 68–71

```
70 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212575"></a>

## FGenericPlatformAffinity::GetPoolThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 73 · function

```
const uint64 FGenericPlatformAffinity::GetPoolThreadMask()
```

AST · строки 73–76

```
75 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212576"></a>

## FGenericPlatformAffinity::GetTaskGraphThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 78 · function

```
const uint64 FGenericPlatformAffinity::GetTaskGraphThreadMask()
```

AST · строки 78–81

```
80 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212577"></a>

## FGenericPlatformAffinity::GetAudioRenderThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 83 · function

```
const uint64 FGenericPlatformAffinity::GetAudioRenderThreadMask()
```

AST · строки 83–86

```
85 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212578"></a>

## FGenericPlatformAffinity::GetNoAffinityMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 88 · function

```
const uint64 FGenericPlatformAffinity::GetNoAffinityMask()
```

AST · строки 88–91

```
90 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212579"></a>

## FGenericPlatformAffinity::GetTaskGraphBackgroundTaskMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 93 · function

```
const uint64 FGenericPlatformAffinity::GetTaskGraphBackgroundTaskMask()
```

AST · строки 93–96

```
95 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212580"></a>

## FGenericPlatformAffinity::GetTaskGraphHighPriorityTaskMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 98 · function

```
const uint64 FGenericPlatformAffinity::GetTaskGraphHighPriorityTaskMask()
```

AST · строки 98–101

```
100 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212581"></a>

## FGenericPlatformAffinity::GetAsyncLoadingThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 103 · function

```
const uint64 FGenericPlatformAffinity::GetAsyncLoadingThreadMask()
```

AST · строки 103–106

```
105 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212582"></a>

## FGenericPlatformAffinity::GetIoDispatcherThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 108 · function

```
const uint64 FGenericPlatformAffinity::GetIoDispatcherThreadMask()
```

AST · строки 108–111

```
110 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212583"></a>

## FGenericPlatformAffinity::GetTraceThreadMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 113 · function

```
const uint64 FGenericPlatformAffinity::GetTraceThreadMask()
```

AST · строки 113–116

```
115 Возвращает 0xFFFFFFFFFFFFFFFF
```

<a id="sym-1212584"></a>

## FGenericPlatformAffinity::GetRenderingThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 120 · function

```
EThreadPriority FGenericPlatformAffinity::GetRenderingThreadPriority()
```

AST · строки 120–123

```
122 Возвращает TPri_Normal
```

<a id="sym-1212585"></a>

## FGenericPlatformAffinity::GetRenderingThreadFlags

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 125 · function

```
EThreadCreateFlags FGenericPlatformAffinity::GetRenderingThreadFlags()
```

AST · строки 125–128

```
127 Возвращает EThreadCreateFlags::None
```

<a id="sym-1212586"></a>

## FGenericPlatformAffinity::GetRHIThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 130 · function

```
EThreadPriority FGenericPlatformAffinity::GetRHIThreadPriority()
```

AST · строки 130–133

```
132 Возвращает TPri_Normal
```

<a id="sym-1212587"></a>

## FGenericPlatformAffinity::GetGameThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 135 · function

```
EThreadPriority FGenericPlatformAffinity::GetGameThreadPriority()
```

AST · строки 135–138

```
137 Возвращает TPri_Normal
```

<a id="sym-1212588"></a>

## FGenericPlatformAffinity::GetRHIThreadFlags

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 140 · function

```
EThreadCreateFlags FGenericPlatformAffinity::GetRHIThreadFlags()
```

AST · строки 140–143

```
142 Возвращает EThreadCreateFlags::None
```

<a id="sym-1212589"></a>

## FGenericPlatformAffinity::GetTaskThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 145 · function

```
EThreadPriority FGenericPlatformAffinity::GetTaskThreadPriority()
```

AST · строки 145–148

```
147 Возвращает TPri_SlightlyBelowNormal
```

<a id="sym-1212590"></a>

## FGenericPlatformAffinity::GetTaskBPThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAffinity.h, строка 150 · function

```
EThreadPriority FGenericPlatformAffinity::GetTaskBPThreadPriority()
```

AST · строки 150–153

```
152 Возвращает TPri_BelowNormal
```

<a id="sym-1212591"></a>

## FGenericPlatformAtomics::CanUseCompareExchange128

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAtomics.h, строка 297 · function

```
bool FGenericPlatformAtomics::CanUseCompareExchange128()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 297–300

```
299 Возвращает false
```

<a id="sym-1212592"></a>

## FGenericPlatformAtomics::IsAligned

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformAtomics.h, строка 310 · function

```
bool FGenericPlatformAtomics::IsAligned(const volatile void * Ptr,const uint32 Alignment=sizeof (void *))
```

AST · строки 310–313

```
312 Возвращает !(PTRINT(Ptr) & (Alignment - 1))
```

<a id="sym-1212593"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkInstaller,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1212594"></a>

## IPlatformChunkInstallModule::GetPlatformChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 88 · prototype

```
IPlatformChunkInstall * IPlatformChunkInstallModule::GetPlatformChunkInstall()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212595"></a>

## IPlatformChunkInstallManifest::HasManifest

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 97 · prototype

```
bool IPlatformChunkInstallManifest::HasManifest() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212596"></a>

## IPlatformChunkInstallManifest::GetChunkIDFromPakchunkIndex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 98 · prototype

```
int32 IPlatformChunkInstallManifest::GetChunkIDFromPakchunkIndex(int32 PakchunkIndex) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212597"></a>

## IPlatformChunkInstallManifest::GetPakFilesInChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 99 · prototype

```
TArray<FString> IPlatformChunkInstallManifest::GetPakFilesInChunk(int32 ChunkID) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212598"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 104 · prototype

```
DECLARE_DELEGATE_TwoParams(FPlatformChunkInstallDelegate,uint32,bool)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (FPlatformChunkInstallDelegate,uint32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1212599"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPlatformChunkInstallMultiDelegate,uint32,bool)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformChunkInstallMultiDelegate,uint32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1212600"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 108 · prototype

```
DECLARE_DELEGATE_OneParam(FPlatformNamedChunkCompleteDelegate,const FNamedChunkCompleteCallbackParam &)
```

Явное объявление · строки 108–108

```
Объявляет одноадресный делегат. Аргументы объявления — (FPlatformNamedChunkCompleteDelegate,const FNamedChunkCompleteCallbackParam &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1212601"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPlatformNamedChunkCompleteMultiDelegate,const FNamedChunkCompleteCallbackParam &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlatformNamedChunkCompleteMultiDelegate,const FNamedChunkCompleteCallbackParam &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1212602"></a>

## IPlatformChunkInstall::~IPlatformChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 133 · prototype

```
IPlatformChunkInstall::~IPlatformChunkInstall()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212603"></a>

## IPlatformChunkInstall::AsyncInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 139 · prototype

```
void IPlatformChunkInstall::AsyncInit(TFunction<void (bool)> OnInitComplete)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212604"></a>

## IPlatformChunkInstall::IsAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 144 · prototype

```
bool IPlatformChunkInstall::IsAvailable() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212605"></a>

## IPlatformChunkInstall::GetPakchunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 151 · prototype

```
EChunkLocation::Type IPlatformChunkInstall::GetPakchunkLocation(int32 PakchunkIndex)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212606"></a>

## IPlatformChunkInstall::GetProgressReportingTypeSupported

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 158 · prototype

```
bool IPlatformChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212607"></a>

## IPlatformChunkInstall::GetChunkProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 166 · prototype

```
float IPlatformChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212608"></a>

## IPlatformChunkInstall::GetInstallSpeed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 172 · prototype

```
EChunkInstallSpeed::Type IPlatformChunkInstall::GetInstallSpeed()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212609"></a>

## IPlatformChunkInstall::SetInstallSpeed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 178 · prototype

```
bool IPlatformChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212610"></a>

## IPlatformChunkInstall::PrioritizePakchunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 186 · prototype

```
bool IPlatformChunkInstall::PrioritizePakchunk(int32 PakchunkIndex,EChunkPriority::Type Priority)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212611"></a>

## IPlatformChunkInstall::DebugStartNextChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 193 · prototype

```
bool IPlatformChunkInstall::DebugStartNextChunk()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212612"></a>

## IPlatformChunkInstall::ExternalNotifyChunkAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 202 · prototype

```
void IPlatformChunkInstall::ExternalNotifyChunkAvailable(uint32 InChunkID)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212613"></a>

## IPlatformChunkInstall::AddChunkInstallDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 209 · prototype

```
FDelegateHandle IPlatformChunkInstall::AddChunkInstallDelegate(FPlatformChunkInstallDelegate Delegate)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212614"></a>

## IPlatformChunkInstall::RemoveChunkInstallDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 215 · prototype

```
void IPlatformChunkInstall::RemoveChunkInstallDelegate(FDelegateHandle Delegate)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212615"></a>

## IPlatformChunkInstall::SupportsNamedChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 222 · prototype

```
bool IPlatformChunkInstall::SupportsNamedChunkInstall() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212616"></a>

## IPlatformChunkInstall::IsNamedChunkInProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 229 · prototype

```
bool IPlatformChunkInstall::IsNamedChunkInProgress(const FName NamedChunk)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212617"></a>

## IPlatformChunkInstall::InstallNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 236 · prototype

```
bool IPlatformChunkInstall::InstallNamedChunk(const FName NamedChunk)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212618"></a>

## IPlatformChunkInstall::UninstallNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 243 · prototype

```
bool IPlatformChunkInstall::UninstallNamedChunk(const FName NamedChunk)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212619"></a>

## IPlatformChunkInstall::InstallNamedChunks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 250 · prototype

```
bool IPlatformChunkInstall::InstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212620"></a>

## IPlatformChunkInstall::UninstallNamedChunks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 257 · prototype

```
bool IPlatformChunkInstall::UninstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212621"></a>

## IPlatformChunkInstall::GetNamedChunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 264 · prototype

```
EChunkLocation::Type IPlatformChunkInstall::GetNamedChunkLocation(const FName NamedChunk)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212622"></a>

## IPlatformChunkInstall::GetNamedChunkProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 272 · prototype

```
float IPlatformChunkInstall::GetNamedChunkProgress(const FName NamedChunk,EChunkProgressReportingType::Type ReportType)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212623"></a>

## IPlatformChunkInstall::PrioritizeNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 280 · prototype

```
bool IPlatformChunkInstall::PrioritizeNamedChunk(const FName NamedChunk,EChunkPriority::Type Priority)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212624"></a>

## IPlatformChunkInstall::CancelNamedChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 287 · prototype

```
bool IPlatformChunkInstall::CancelNamedChunkInstall(const FName NamedChunk)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212625"></a>

## IPlatformChunkInstall::CancelNamedChunksInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 294 · prototype

```
bool IPlatformChunkInstall::CancelNamedChunksInstall(const TArrayView<const FName> & NamedChunks)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212626"></a>

## IPlatformChunkInstall::GetNamedChunkType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 301 · prototype

```
ENamedChunkType IPlatformChunkInstall::GetNamedChunkType(const FName NamedChunk) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212627"></a>

## IPlatformChunkInstall::GetNamedChunksByType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 308 · prototype

```
TArray<FName> IPlatformChunkInstall::GetNamedChunksByType(ENamedChunkType NamedChunkType) const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212628"></a>

## IPlatformChunkInstall::AddNamedChunkCompleteDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 315 · prototype

```
FDelegateHandle IPlatformChunkInstall::AddNamedChunkCompleteDelegate(FPlatformNamedChunkCompleteDelegate Delegate)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212629"></a>

## IPlatformChunkInstall::RemoveNamedChunkCompleteDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 321 · prototype

```
void IPlatformChunkInstall::RemoveNamedChunkCompleteDelegate(FDelegateHandle Delegate)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212630"></a>

## IPlatformChunkInstall::SupportsBundleSource

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 328 · prototype

```
bool IPlatformChunkInstall::SupportsBundleSource() const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212631"></a>

## IPlatformChunkInstall::SetAutoPakMountingEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 335 · prototype

```
bool IPlatformChunkInstall::SetAutoPakMountingEnabled(bool bEnabled)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212632"></a>

## IPlatformChunkInstall::GetPakFilesInNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 343 · prototype

```
bool IPlatformChunkInstall::GetPakFilesInNamedChunk(const FName NamedChunk,TArray<FString> & OutFilesInChunk) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212633"></a>

## IPlatformChunkInstall::GetNamedChunkInstallationStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 351 · prototype

```
bool IPlatformChunkInstall::GetNamedChunkInstallationStatus(const FName NamedChunk,FChunkInstallationStatusDetail & OutChunkStatusDetail) const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212634"></a>

## IPlatformChunkInstall::IsNamedChunkForCurrentLocale

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 358 · prototype

```
bool IPlatformChunkInstall::IsNamedChunkForCurrentLocale(const FName NamedChunk) const
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212635"></a>

## IPlatformChunkInstall::GetChunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 368 · prototype

```
EChunkLocation::Type IPlatformChunkInstall::GetChunkLocation(uint32 ChunkID)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212636"></a>

## IPlatformChunkInstall::PrioritizeChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 376 · prototype

```
bool IPlatformChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212637"></a>

## FGenericPlatformChunkInstall::AsyncInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 387 · prototype

```
void FGenericPlatformChunkInstall::AsyncInit(TFunction<void (bool)> OnInitComplete)
```

Реализация для этой записи пока не установлена.

<a id="sym-1212638"></a>

## FGenericPlatformChunkInstall::IsAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 389 · function

```
bool FGenericPlatformChunkInstall::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 389–392

```
391 Возвращает true
```

<a id="sym-1212639"></a>

## FGenericPlatformChunkInstall::GetPakchunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 394 · function

```
EChunkLocation::Type FGenericPlatformChunkInstall::GetPakchunkLocation(int32 PakchunkIndex)
```

Возвращает результат GetChunkLocation с аргументами PakchunkIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает GetChunkLocation(PakchunkIndex)
```

<a id="sym-1212640"></a>

## FGenericPlatformChunkInstall::PrioritizePakchunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 399 · function

```
bool FGenericPlatformChunkInstall::PrioritizePakchunk(int32 PakchunkIndex,EChunkPriority::Type Priority)
```

Возвращает результат PrioritizeChunk с аргументами PakchunkIndex, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает PrioritizeChunk(PakchunkIndex, Priority)
```

<a id="sym-1212641"></a>

## FGenericPlatformChunkInstall::GetProgressReportingTypeSupported

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 404 · function

```
bool FGenericPlatformChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

AST · строки 404–412

```
406 Если (ReportType == EChunkProgressReportingType::PercentageComplete)
408   Возвращает true
411 Возвращает false
```

<a id="sym-1212642"></a>

## FGenericPlatformChunkInstall::GetChunkProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 414 · function

```
float FGenericPlatformChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

AST · строки 414–421

```
416 Если (ReportType == EChunkProgressReportingType::PercentageComplete)
418   Возвращает 100.0f
420 Возвращает 0.0f
```

<a id="sym-1212643"></a>

## FGenericPlatformChunkInstall::GetInstallSpeed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 423 · function

```
EChunkInstallSpeed::Type FGenericPlatformChunkInstall::GetInstallSpeed()
```

AST · строки 423–426

```
425 Возвращает EChunkInstallSpeed::Paused
```

<a id="sym-1212644"></a>

## FGenericPlatformChunkInstall::SetInstallSpeed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 428 · function

```
bool FGenericPlatformChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 428–431

```
430 Возвращает false
```

<a id="sym-1212645"></a>

## FGenericPlatformChunkInstall::PrioritizeChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 433 · function

```
bool FGenericPlatformChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 433–436

```
435 Возвращает false
```

<a id="sym-1212646"></a>

## FGenericPlatformChunkInstall::DebugStartNextChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 438 · function

```
bool FGenericPlatformChunkInstall::DebugStartNextChunk()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 438–441

```
440 Возвращает true
```

<a id="sym-1212647"></a>

## FGenericPlatformChunkInstall::ExternalNotifyChunkAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 443 · function

```
void FGenericPlatformChunkInstall::ExternalNotifyChunkAvailable(uint32 InChunkID)
```

Передаёт управление InstallDelegate.Broadcast с аргументами InChunkID, true. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает InstallDelegate.Broadcast(InChunkID, true)
```

<a id="sym-1212648"></a>

## FGenericPlatformChunkInstall::AddChunkInstallDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 448 · function

```
FDelegateHandle FGenericPlatformChunkInstall::AddChunkInstallDelegate(FPlatformChunkInstallDelegate Delegate)
```

Возвращает результат InstallDelegate.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает InstallDelegate.Add(Delegate)
```

<a id="sym-1212649"></a>

## FGenericPlatformChunkInstall::RemoveChunkInstallDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 453 · function

```
void FGenericPlatformChunkInstall::RemoveChunkInstallDelegate(FDelegateHandle Delegate)
```

Передаёт управление InstallDelegate.Remove с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает InstallDelegate.Remove(Delegate)
```

<a id="sym-1212650"></a>

## FGenericPlatformChunkInstall::SupportsNamedChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 458 · function

```
bool FGenericPlatformChunkInstall::SupportsNamedChunkInstall() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 458–461

```
460 Возвращает false
```

<a id="sym-1212651"></a>

## FGenericPlatformChunkInstall::IsNamedChunkInProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 463 · function

```
bool FGenericPlatformChunkInstall::IsNamedChunkInProgress(const FName NamedChunk)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 463–466

```
465 Возвращает false
```

<a id="sym-1212652"></a>

## FGenericPlatformChunkInstall::InstallNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 468 · function

```
bool FGenericPlatformChunkInstall::InstallNamedChunk(const FName NamedChunk)
```

AST · строки 468–471

```
470 Возвращает InstallNamedChunks(MakeArrayView(&NamedChunk,1))
```

<a id="sym-1212653"></a>

## FGenericPlatformChunkInstall::UninstallNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 473 · function

```
bool FGenericPlatformChunkInstall::UninstallNamedChunk(const FName NamedChunk)
```

AST · строки 473–476

```
475 Возвращает UninstallNamedChunks(MakeArrayView(&NamedChunk,1))
```

<a id="sym-1212654"></a>

## FGenericPlatformChunkInstall::InstallNamedChunks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 478 · function

```
bool FGenericPlatformChunkInstall::InstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 478–481

```
480 Возвращает false
```

<a id="sym-1212655"></a>

## FGenericPlatformChunkInstall::UninstallNamedChunks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 483 · function

```
bool FGenericPlatformChunkInstall::UninstallNamedChunks(const TArrayView<const FName> & NamedChunks)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 483–486

```
485 Возвращает false
```

<a id="sym-1212656"></a>

## FGenericPlatformChunkInstall::CancelNamedChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 488 · function

```
bool FGenericPlatformChunkInstall::CancelNamedChunkInstall(const FName NamedChunk)
```

AST · строки 488–491

```
490 Возвращает CancelNamedChunksInstall(MakeArrayView(&NamedChunk, 1))
```

<a id="sym-1212657"></a>

## FGenericPlatformChunkInstall::CancelNamedChunksInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 493 · function

```
bool FGenericPlatformChunkInstall::CancelNamedChunksInstall(const TArrayView<const FName> & NamedChunks)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 493–496

```
495 Возвращает false
```

<a id="sym-1212658"></a>

## FGenericPlatformChunkInstall::GetNamedChunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 498 · function

```
EChunkLocation::Type FGenericPlatformChunkInstall::GetNamedChunkLocation(const FName NamedChunk)
```

AST · строки 498–501

```
500 Возвращает EChunkLocation::NotAvailable
```

<a id="sym-1212659"></a>

## FGenericPlatformChunkInstall::GetNamedChunkProgress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 503 · function

```
float FGenericPlatformChunkInstall::GetNamedChunkProgress(const FName NamedChunk,EChunkProgressReportingType::Type ReportType)
```

AST · строки 503–506

```
505 Возвращает 0.0f
```

<a id="sym-1212660"></a>

## FGenericPlatformChunkInstall::PrioritizeNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 508 · function

```
bool FGenericPlatformChunkInstall::PrioritizeNamedChunk(const FName NamedChunk,EChunkPriority::Type Priority)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 508–511

```
510 Возвращает false
```

<a id="sym-1212661"></a>

## FGenericPlatformChunkInstall::GetNamedChunkType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 513 · function

```
ENamedChunkType FGenericPlatformChunkInstall::GetNamedChunkType(const FName NamedChunk) const
```

AST · строки 513–516

```
515 Возвращает ENamedChunkType::Invalid
```

<a id="sym-1212662"></a>

## FGenericPlatformChunkInstall::GetNamedChunksByType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 518 · function

```
TArray<FName> FGenericPlatformChunkInstall::GetNamedChunksByType(ENamedChunkType NamedChunkType) const
```

AST · строки 518–521

```
520 Возвращает TArray<FName>()
```

<a id="sym-1212663"></a>

## FGenericPlatformChunkInstall::RemoveNamedChunkCompleteDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 523 · function

```
void FGenericPlatformChunkInstall::RemoveNamedChunkCompleteDelegate(FDelegateHandle Delegate)
```

Передаёт управление NamedChunkCompleteDelegate.Remove с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает NamedChunkCompleteDelegate.Remove(Delegate)
```

<a id="sym-1212664"></a>

## FGenericPlatformChunkInstall::AddNamedChunkCompleteDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 528 · function

```
FDelegateHandle FGenericPlatformChunkInstall::AddNamedChunkCompleteDelegate(FPlatformNamedChunkCompleteDelegate Delegate)
```

Возвращает результат NamedChunkCompleteDelegate.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает NamedChunkCompleteDelegate.Add(Delegate)
```

<a id="sym-1212665"></a>

## FGenericPlatformChunkInstall::SupportsBundleSource

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 534 · function

```
bool FGenericPlatformChunkInstall::SupportsBundleSource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 534–537

```
536 Возвращает false
```

<a id="sym-1212666"></a>

## FGenericPlatformChunkInstall::SetAutoPakMountingEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 539 · function

```
bool FGenericPlatformChunkInstall::SetAutoPakMountingEnabled(bool bEnabled)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-1212667"></a>

## FGenericPlatformChunkInstall::GetPakFilesInNamedChunk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 544 · function

```
bool FGenericPlatformChunkInstall::GetPakFilesInNamedChunk(const FName NamedChunk,TArray<FString> & OutFilesInChunk) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–547

```
546 Возвращает false
```

<a id="sym-1212668"></a>

## FGenericPlatformChunkInstall::GetNamedChunkInstallationStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 549 · function

```
bool FGenericPlatformChunkInstall::GetNamedChunkInstallationStatus(const FName NamedChunk,FChunkInstallationStatusDetail & OutChunkStatusDetail) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–552

```
551 Возвращает false
```

<a id="sym-1212669"></a>

## FGenericPlatformChunkInstall::IsNamedChunkForCurrentLocale

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 554 · function

```
bool FGenericPlatformChunkInstall::IsNamedChunkForCurrentLocale(const FName NamedChunk) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 554–557

```
556 Возвращает true
```

<a id="sym-1212670"></a>

## FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 561 · prototype

```
void FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks(const FName NamedChunk,EChunkLocation::Type Location,bool bHasSucceeded) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190858)

<a id="sym-1212671"></a>

## FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 562 · prototype

```
void FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks(const TArrayView<const FName> & NamedChunks,EChunkLocation::Type Location,bool bHasSucceeded) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190859)

<a id="sym-1212672"></a>

## FGenericPlatformChunkInstall::GetChunkLocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformChunkInstall.h, строка 568 · function

```
EChunkLocation::Type FGenericPlatformChunkInstall::GetChunkLocation(uint32 ChunkID)
```

AST · строки 568–571

```
570 Возвращает EChunkLocation::LocalFast
```

<a id="sym-1212673"></a>

## FCrashStackFrame::FCrashStackFrame

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 96 · function

```
FCrashStackFrame::FCrashStackFrame(FString ModuleNameIn,uint64 BaseAddressIn,uint64 OffsetIn)
```

AST · строки 96–101

```
97 Инициализирует — : ModuleName(MoveTemp(ModuleNameIn)) , BaseAddress(BaseAddressIn) , Offset(OffsetIn)
100 Пустое тело функции.
```

<a id="sym-1212674"></a>

## AttendedStatusToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 146 · prototype

```
const TCHAR * AttendedStatusToString(const EUnattendedStatus Status)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190868)

<a id="sym-1212675"></a>

## FCrashContextExtendedWriter::~FCrashContextExtendedWriter

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 303 · prototype

```
FCrashContextExtendedWriter::~FCrashContextExtendedWriter()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212676"></a>

## FCrashContextExtendedWriter::AddBuffer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 306 · prototype

```
void FCrashContextExtendedWriter::AddBuffer(const TCHAR * Identifier,const uint8 * Data,uint32 DataSize)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212677"></a>

## FCrashContextExtendedWriter::AddString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 309 · prototype

```
void FCrashContextExtendedWriter::AddString(const TCHAR * Identifier,const TCHAR * DataStr)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212678"></a>

## FCrashContextExtendedWriter::MoveFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 315 · prototype

```
bool FCrashContextExtendedWriter::MoveFile(const TCHAR * FromFilePath)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212679"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 319 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAdditionalCrashContextDelegate,FCrashContextExtendedWriter &)
```

Явное объявление · строки 319–319

```
Объявляет многоадресный делегат. Аргументы объявления — (FAdditionalCrashContextDelegate,FCrashContextExtendedWriter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1212680"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 327 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FAdditionalCrashContextDelegateEx,FCrashContextExtendedWriter &,const FAdditionalCrashContextParams & Params)
```

Явное объявление · строки 327–327

```
Объявляет многоадресный делегат. Аргументы объявления — (FAdditionalCrashContextDelegateEx,FCrashContextExtendedWriter &,const FAdditionalCrashContextParams & Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1212681"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 332 · prototype

```
DECLARE_MULTICAST_DELEGATE(FEngineDataResetDelegate)
```

Явное объявление · строки 332–332

```
Объявляет многоадресный делегат. Аргументы объявления — (FEngineDataResetDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1212682"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 333 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FEngineDataSetDelegate,const FString &,const FString &)
```

Явное объявление · строки 333–333

```
Объявляет многоадресный делегат. Аргументы объявления — (FEngineDataSetDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1212683"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 335 · prototype

```
DECLARE_MULTICAST_DELEGATE(FGameDataResetDelegate)
```

Явное объявление · строки 335–335

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameDataResetDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1212684"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 336 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FGameDataSetDelegate,const FString &,const FString &)
```

Явное объявление · строки 336–336

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameDataSetDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1212685"></a>

## FGPUBreadcrumbCrashData::FQueueData::operator bool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 376 · function

```
FGPUBreadcrumbCrashData::FQueueData::operator bool() const
```

Границы Ctags · строки 376–376

```
376 Возвращает !BreadcrumbString.IsEmpty()
```

<a id="sym-1212686"></a>

## FGPUBreadcrumbCrashData::FSerializer::Sanitize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 389 · prototype

```
FString FGPUBreadcrumbCrashData::FSerializer::Sanitize(FString const & Name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190869)

Комментарий исходника

```
Sanitize the event name string to remove characters that are used as delimiters for parsing.
```

<a id="sym-1212687"></a>

## FGPUBreadcrumbCrashData::FSerializer::SanitizeForHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 392 · prototype

```
FString FGPUBreadcrumbCrashData::FSerializer::SanitizeForHash(FString const & Name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190870)

Комментарий исходника

```
Event names include parameters, mostly numeric (e.g. "Frame 1234"), that should be ignored when computing the hash.
```

<a id="sym-1212688"></a>

## FGPUBreadcrumbCrashData::FSerializer::BeginNode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 395 · prototype

```
void FGPUBreadcrumbCrashData::FSerializer::BeginNode(FString const & Name,EState State)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190871)

<a id="sym-1212689"></a>

## FGPUBreadcrumbCrashData::FSerializer::EndNode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 396 · prototype

```
void FGPUBreadcrumbCrashData::FSerializer::EndNode()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190872)

<a id="sym-1212690"></a>

## FGPUBreadcrumbCrashData::FSerializer::GetResult

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 398 · prototype

```
FQueueData FGPUBreadcrumbCrashData::FSerializer::GetResult()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190873)

<a id="sym-1212691"></a>

## FGPUBreadcrumbCrashData::FGPUBreadcrumbCrashData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 401 · function

```
FGPUBreadcrumbCrashData::FGPUBreadcrumbCrashData(TCHAR const * InSourceName,TCHAR const * InVersion=CurrentVersion)
```

AST · строки 401–403

```
402 Инициализирует — : SourceName(InSourceName), Version(InVersion)
403 Пустое тело функции.
```

<a id="sym-1212692"></a>

## FGenericCrashContext::Initialize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 480 · prototype

```
void FGenericCrashContext::Initialize()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190878)

Комментарий исходника

```
Initializes crash context related platform specific data that can be impossible to obtain after a crash.
```

<a id="sym-1212693"></a>

## FGenericCrashContext::InitializeFromContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 483 · prototype

```
void FGenericCrashContext::InitializeFromContext(const FSessionContext & Context,const TCHAR * EnabledPlugins,const TCHAR * EngineData,const TCHAR * GameData,const TCHAR * FilePathData,const FGPUBreadcrumbsSharedContext * GPUBreadcrumbs)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190888)

Комментарий исходника

```
Initialized crash context, using a crash context (e.g. shared from another process).
```

<a id="sym-1212694"></a>

## FGenericCrashContext::GetCachedSessionContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 486 · prototype

```
const FSessionContext & FGenericCrashContext::GetCachedSessionContext()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190889)

Комментарий исходника

```
Get the current cached session context
```

<a id="sym-1212695"></a>

## FGenericCrashContext::GetGameName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 489 · prototype

```
FString FGenericCrashContext::GetGameName()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190890)

Комментарий исходника

```
Gets the current standardized game name for use in a Crash Reporter report.
```

<a id="sym-1212696"></a>

## FGenericCrashContext::IsInitalized

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 494 · function

```
bool FGenericCrashContext::IsInitalized()
```

AST · строки 494–497

```
496 Возвращает bIsInitialized
```

<a id="sym-1212697"></a>

## FGenericCrashContext::IsOutOfProcessCrashReporter

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 503 · function

```
bool FGenericCrashContext::IsOutOfProcessCrashReporter()
```

Результат определяет оператор != для левого операнда OutOfProcessCrashReporterPid и правого операнда 0.

AST · строки 503–506

```
505 Возвращает OutOfProcessCrashReporterPid != 0
```

<a id="sym-1212698"></a>

## FGenericCrashContext::GetOutOfProcessCrashReporterProcessId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 511 · function

```
uint32 FGenericCrashContext::GetOutOfProcessCrashReporterProcessId()
```

AST · строки 511–514

```
513 Возвращает OutOfProcessCrashReporterPid
```

<a id="sym-1212699"></a>

## FGenericCrashContext::SetOutOfProcessCrashReporterPid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 522 · function

```
void FGenericCrashContext::SetOutOfProcessCrashReporterPid(uint32 ProcessId)
```

Выполняет присваивание OutOfProcessCrashReporterPid из ProcessId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 522–525

```
524 Записывает в OutOfProcessCrashReporterPid значение ProcessId
```

<a id="sym-1212700"></a>

## FGenericCrashContext::SetOutOfProcessCrashReporterExitCode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 533 · prototype

```
void FGenericCrashContext::SetOutOfProcessCrashReporterExitCode(int32 ExitCode)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190903)

Комментарий исходника

```
Set the out of process crash reporter exit code if known. The out of process reporter is expected to run in background, waiting for a signal to handle a
crashes/ensures/assert, but sometimes it crashes. If the engine detects that its associated out of process crash reporter died and if the child process exit
code can be retrieved, it can be exposed through this function.
@see GetOutOfProcessCrashReporterExitCode
```

<a id="sym-1212701"></a>

## FGenericCrashContext::GetOutOfProcessCrashReporterExitCode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 540 · prototype

```
TOptional<int32> FGenericCrashContext::GetOutOfProcessCrashReporterExitCode()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190902)

Комментарий исходника

```
Return the out-of-process crash reporter exit code if available. The exit code is available if crash reporter process died while the application it monitors was still running.
Then engine periodically poll the health of the crash reporter process and try to read its exit code if it unexpectedly died.
@note This function is useful to try diagnose why the crash reporter died (crashed/killed/asserted) and gather data for the analytics.
```

<a id="sym-1212702"></a>

## FGenericCrashContext::FGenericCrashContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 543 · prototype

```
FGenericCrashContext::FGenericCrashContext(ECrashContextType InType,const TCHAR * ErrorMessage)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190898)

Комментарий исходника

```
Default constructor. Optionally pass a process handle if building a crash context for a process other then current.
```

<a id="sym-1212703"></a>

## FGenericCrashContext::~FGenericCrashContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 545 · prototype

```
FGenericCrashContext::~FGenericCrashContext()
```

Явное объявление · строки 545–545

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212704"></a>

## FGenericCrashContext::GetTempSessionContextFilePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 548 · prototype

```
FString FGenericCrashContext::GetTempSessionContextFilePath(uint64 ProcessID)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190899)

Комментарий исходника

```
Get the file path to the temporary session context file that we create for the given process.
```

<a id="sym-1212705"></a>

## FGenericCrashContext::CleanupTempSessionContextFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 551 · prototype

```
void FGenericCrashContext::CleanupTempSessionContextFiles(const FTimespan & ExpirationAge)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190900)

Комментарий исходника

```
Clean up expired context files that were left-over on the user disks (because the consumer crashed and/or failed to delete it).
```

<a id="sym-1212706"></a>

## FGenericCrashContext::SerializeContentToBuffer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 554 · prototype

```
void FGenericCrashContext::SerializeContentToBuffer() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190907)

Комментарий исходника

```
Serializes all data to the buffer.
```

<a id="sym-1212707"></a>

## FGenericCrashContext::GetBuffer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 559 · function

```
const FString & FGenericCrashContext::GetBuffer() const
```

Границы Ctags · строки 559–562

```
561 Возвращает CommonBuffer
```

<a id="sym-1212708"></a>

## FGenericCrashContext::GetUniqueCrashName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 567 · prototype

```
void FGenericCrashContext::GetUniqueCrashName(TCHAR * GUIDBuffer,int32 BufferSize) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190915)

Комментарий исходника

```
@return a globally unique crash name.
```

<a id="sym-1212709"></a>

## FGenericCrashContext::IsFullCrashDump

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 572 · prototype

```
const bool FGenericCrashContext::IsFullCrashDump() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190916)

Комментарий исходника

```
@return whether this crash is a full memory minidump
```

<a id="sym-1212710"></a>

## FGenericCrashContext::SerializeAsXML

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 575 · prototype

```
void FGenericCrashContext::SerializeAsXML(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190917)

Комментарий исходника

```
Serializes crash's informations to the specified filename. Should be overridden for platforms where using FFileHelper is not safe, all POSIX platforms.
```

<a id="sym-1212711"></a>

## FGenericCrashContext::SerializeSessionContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 581 · prototype

```
void FGenericCrashContext::SerializeSessionContext(FString & Buffer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190905)

Комментарий исходника

```
Serializes session context to the given buffer. 
NOTE: Assumes that the buffer already has a header and section open.
```

<a id="sym-1212712"></a>

## FGenericCrashContext::AddCrashProperty

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 584 · function

```
void FGenericCrashContext::AddCrashProperty(const TCHAR * PropertyName,const Type & Value) const
```

Передаёт управление AddCrashPropertyInternal с аргументами CommonBuffer, PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает AddCrashPropertyInternal(CommonBuffer, PropertyName, Value)
```

<a id="sym-1212713"></a>

## FGenericCrashContext::AddCrashProperty

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 590 · function

```
void FGenericCrashContext::AddCrashProperty(FString & Buffer,const TCHAR * PropertyName,const Type & Value)
```

Передаёт управление AddCrashPropertyInternal с аргументами Buffer, PropertyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает AddCrashPropertyInternal(Buffer, PropertyName, Value)
```

<a id="sym-1212714"></a>

## FGenericCrashContext::AppendEscapedXMLString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 596 · prototype

```
void FGenericCrashContext::AppendEscapedXMLString(FString & OutBuffer,FStringView Text)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190931)

Комментарий исходника

```
Escapes and appends specified text to XML string
```

<a id="sym-1212715"></a>

## FGenericCrashContext::AppendEscapedXMLString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 597 · prototype

```
void FGenericCrashContext::AppendEscapedXMLString(FStringBuilderBase & OutBuffer,FStringView Text)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190932)

<a id="sym-1212716"></a>

## FGenericCrashContext::AppendPortableCallstack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 599 · prototype

```
void FGenericCrashContext::AppendPortableCallstack(FString & OutBuffer,TConstArrayView<FCrashStackFrame> StackFrames)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190922)

<a id="sym-1212717"></a>

## FGenericCrashContext::UnescapeXMLString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 602 · prototype

```
FString FGenericCrashContext::UnescapeXMLString(const FString & Text)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190933)

Комментарий исходника

```
Unescapes a specified XML string, naive implementation.
```

<a id="sym-1212718"></a>

## FGenericCrashContext::GetCrashTypeString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 605 · prototype

```
const TCHAR * FGenericCrashContext::GetCrashTypeString(ECrashContextType Type)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190935)

Комментарий исходника

```
Helper to get the standard string for the crash type based on crash event bool values.
```

<a id="sym-1212719"></a>

## FGenericCrashContext::GetCrashGameName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 608 · prototype

```
FString FGenericCrashContext::GetCrashGameName()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190934)

Комментарий исходника

```
Get the Game Name of the crash
```

<a id="sym-1212720"></a>

## FGenericCrashContext::GetCrashConfigFilePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 611 · prototype

```
const TCHAR * FGenericCrashContext::GetCrashConfigFilePath()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190936)

Комментарий исходника

```
Helper to get the crash report client config filepath saved by this instance and copied to each crash report folder.
```

<a id="sym-1212721"></a>

## FGenericCrashContext::GetCrashConfigFolder

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 614 · prototype

```
const TCHAR * FGenericCrashContext::GetCrashConfigFolder()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190937)

Комментарий исходника

```
Helper to get the crash report client config folder used by GetCrashConfigFilePath().
```

<a id="sym-1212722"></a>

## FGenericCrashContext::PurgeOldCrashConfig

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 617 · prototype

```
void FGenericCrashContext::PurgeOldCrashConfig()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190938)

Комментарий исходника

```
Helper to clean out old files in the crash report client config folder.
```

<a id="sym-1212723"></a>

## FGenericCrashContext::SetEpicAccountId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 620 · prototype

```
void FGenericCrashContext::SetEpicAccountId(const FString & EpicAccountId)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190939)

Комментарий исходника

```
Set or change the epic account id associated with the crash session. Will override the epic account id stored in the registry for reporting when present.
```

<a id="sym-1212724"></a>

## FGenericCrashContext::ResetEngineData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 623 · prototype

```
void FGenericCrashContext::ResetEngineData()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190940)

Комментарий исходника

```
Clears the engine data dictionary
```

<a id="sym-1212725"></a>

## FGenericCrashContext::OnEngineDataResetDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 626 · function

```
FEngineDataResetDelegate & FGenericCrashContext::OnEngineDataResetDelegate()
```

Границы Ctags · строки 626–626

```
626 Возвращает OnEngineDataReset
```

<a id="sym-1212726"></a>

## FGenericCrashContext::SetEngineData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 629 · prototype

```
void FGenericCrashContext::SetEngineData(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190941)

Комментарий исходника

```
Updates (or adds if not already present) arbitrary engine data to the crash context (will remove the key if passed an empty string)
```

<a id="sym-1212727"></a>

## FGenericCrashContext::SetGPUBreadcrumbs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 632 · prototype

```
void FGenericCrashContext::SetGPUBreadcrumbs(FGPUBreadcrumbCrashData && Data)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190942)

Комментарий исходника

```
Updates (or adds if not already present) GPU breadcrumb data.
```

<a id="sym-1212728"></a>

## FGenericCrashContext::OnEngineDataSetDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 635 · function

```
FEngineDataSetDelegate & FGenericCrashContext::OnEngineDataSetDelegate()
```

Границы Ctags · строки 635–635

```
635 Возвращает OnEngineDataSet
```

<a id="sym-1212729"></a>

## FGenericCrashContext::GetEngineData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 638 · prototype

```
const TMap<FString,FString> & FGenericCrashContext::GetEngineData()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190943)

Комментарий исходника

```
Get the engine data dictionary
```

<a id="sym-1212730"></a>

## FGenericCrashContext::ResetGameData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 641 · prototype

```
void FGenericCrashContext::ResetGameData()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190945)

Комментарий исходника

```
Clears the game data dictionary
```

<a id="sym-1212731"></a>

## FGenericCrashContext::OnGameDataResetDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 644 · function

```
FGameDataResetDelegate & FGenericCrashContext::OnGameDataResetDelegate()
```

Границы Ctags · строки 644–644

```
644 Возвращает OnGameDataReset
```

<a id="sym-1212732"></a>

## FGenericCrashContext::SetGameData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 647 · prototype

```
void FGenericCrashContext::SetGameData(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190946)

Комментарий исходника

```
Updates (or adds if not already present) arbitrary game data to the crash context (will remove the key if passed an empty string)
```

<a id="sym-1212733"></a>

## FGenericCrashContext::OnGameDataSetDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 650 · function

```
FGameDataSetDelegate & FGenericCrashContext::OnGameDataSetDelegate()
```

Границы Ctags · строки 650–650

```
650 Возвращает OnGameDataSet
```

<a id="sym-1212734"></a>

## FGenericCrashContext::GetGameData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 653 · prototype

```
const TMap<FString,FString> & FGenericCrashContext::GetGameData()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190947)

Комментарий исходника

```
Get the game data dictionary
```

<a id="sym-1212735"></a>

## FGenericCrashContext::AddPlugin

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 656 · prototype

```
void FGenericCrashContext::AddPlugin(const FString & PluginDesc)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190949)

Комментарий исходника

```
Adds a plugin descriptor string to the enabled plugins list in the crash context
```

<a id="sym-1212736"></a>

## FGenericCrashContext::AddFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 659 · prototype

```
void FGenericCrashContext::AddFile(const FString & AbsoluteSourcePath)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190950)

Комментарий исходника

```
Adds a file to bundle with the crash report
```

<a id="sym-1212737"></a>

## FGenericCrashContext::DumpLog

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 662 · prototype

```
FString FGenericCrashContext::DumpLog(const FString & CrashFolderAbsolute)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190951)

Комментарий исходника

```
Flushes the logs. In the case of in memory logs is used on this configuration, dumps them to file. Returns the name of the file
```

<a id="sym-1212738"></a>

## FGenericCrashContext::DumpAdditionalContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 666 · prototype

```
void FGenericCrashContext::DumpAdditionalContext(const TCHAR * CrashFolderAbsolute)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190974)

Комментарий исходника

```
Collects additional crash context providers. See FAdditionalCrashContextStack.
```

<a id="sym-1212739"></a>

## FGenericCrashContext::DumpAdditionalContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 669 · prototype

```
void FGenericCrashContext::DumpAdditionalContext(const TCHAR * CrashFolderAbsolute,const FAdditionalCrashContextParams & Params)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190975)

Комментарий исходника

```
Collects additional crash context providers. See FAdditionalCrashContextStack.
```

<a id="sym-1212740"></a>

## FGenericCrashContext::CopySharedCrashContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 672 · prototype

```
void FGenericCrashContext::CopySharedCrashContext(FSharedCrashContext & Dst)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190891)

Комментарий исходника

```
Initializes a shared crash context from current state. Will not set all fields in Dst.
```

<a id="sym-1212741"></a>

## FGenericCrashContext::SetMemoryStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 677 · prototype

```
void FGenericCrashContext::SetMemoryStats(const FPlatformMemoryStats & MemoryStats)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190892)

Комментарий исходника

```
We can't gather memory stats in crash handling function, so we gather them just before raising
exception and use in crash reporting.
```

<a id="sym-1212742"></a>

## FGenericCrashContext::SetAnticheatProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 680 · prototype

```
void FGenericCrashContext::SetAnticheatProvider(const FString & AnticheatProvider)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190895)

Комментарий исходника

```
Sets the Anticheat client provider.
```

<a id="sym-1212743"></a>

## FGenericCrashContext::OnThreadStuck

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 684 · prototype

```
void FGenericCrashContext::OnThreadStuck(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190896)

Комментарий исходника

```
Sets a flag that one of the threads is stuck.
 This is meant to be bound to the ThreadHeartBeat::OnThreadStuck delegate. Not all platforms register to save this flag.
```

<a id="sym-1212744"></a>

## FGenericCrashContext::OnThreadUnstuck

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 688 · prototype

```
void FGenericCrashContext::OnThreadUnstuck(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190897)

Комментарий исходника

```
Clears the stuck flag.
 This is meant to be bound to the ThreadHeartBeat::OnThreadUnstuck delegate. Not all platforms register to save this flag.
```

<a id="sym-1212745"></a>

## FGenericCrashContext::CreateCrashReportDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 691 · prototype

```
bool FGenericCrashContext::CreateCrashReportDirectory(const TCHAR * CrashGUIDRoot,int32 CrashIndex,FString & OutCrashDirectoryAbsolute)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190976)

Комментарий исходника

```
Attempts to create the output report directory.
```

<a id="sym-1212746"></a>

## FGenericCrashContext::SetEngineExit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 694 · prototype

```
void FGenericCrashContext::SetEngineExit(bool bIsRequestExit)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190909)

Комментарий исходника

```
Notify the crash context exit has been requested.
```

<a id="sym-1212747"></a>

## FGenericCrashContext::OnAdditionalCrashContextDelegate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 698 · function

```
FAdditionalCrashContextDelegate & FGenericCrashContext::OnAdditionalCrashContextDelegate()
```

Границы Ctags · строки 698–701

```
700 Возвращает AdditionalCrashContextDelegate
```

<a id="sym-1212748"></a>

## FGenericCrashContext::OnAdditionalCrashContextDelegateEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 704 · function

```
FAdditionalCrashContextDelegateEx & FGenericCrashContext::OnAdditionalCrashContextDelegateEx()
```

Границы Ctags · строки 704–707

```
706 Возвращает AdditionalCrashContextDelegateEx
```

<a id="sym-1212749"></a>

## FGenericCrashContext::SetCrashedProcess

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 711 · function

```
void FGenericCrashContext::SetCrashedProcess(const FProcHandle & Process)
```

Выполняет присваивание ProcessHandle из Process. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 711–714

```
713 Записывает в ProcessHandle значение Process
```

<a id="sym-1212750"></a>

## FGenericCrashContext::SetCrashedThreadId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 717 · function

```
void FGenericCrashContext::SetCrashedThreadId(uint32 InId)
```

Выполняет присваивание CrashedThreadId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 717–720

```
719 Записывает в CrashedThreadId значение InId
```

<a id="sym-1212751"></a>

## FGenericCrashContext::GetCrashedThreadId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 723 · function

```
uint32 FGenericCrashContext::GetCrashedThreadId() const
```

AST · строки 723–726

```
725 Возвращает CrashedThreadId
```

<a id="sym-1212752"></a>

## FGenericCrashContext::SetNumMinidumpFramesToIgnore

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 729 · prototype

```
void FGenericCrashContext::SetNumMinidumpFramesToIgnore(int32 InNumMinidumpFramesToIgnore)
```

Комментарий исходника

```
Sets the number of stack frames to ignore when symbolicating from a minidump
```

<a id="sym-1212753"></a>

## FGenericCrashContext::CapturePortableCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 736 · prototype

```
void FGenericCrashContext::CapturePortableCallStack(void * ErrorProgramCounter,void * Context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190952)

Комментарий исходника

```
Generate raw call stack for crash report (image base + offset) for the calling thread
@param ErrorProgramCounter The program counter of where the occur occurred in the callstack being captured
@param Context Optional thread context information
```

<a id="sym-1212754"></a>

## FGenericCrashContext::CaptureThreadPortableCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 743 · prototype

```
void FGenericCrashContext::CaptureThreadPortableCallStack(const uint64 ThreadId,void * Context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190953)

Комментарий исходника

```
Generate raw call stack for crash report (image base + offset) for a different thread
@param InThreadId The thread id of the thread to capture the callstack for
@param Context Optional thread context information
```

<a id="sym-1212755"></a>

## FGenericCrashContext::SetPortableCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 746 · prototype

```
void FGenericCrashContext::SetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190954)

Комментарий исходника

```
Sets the portable callstack to a specified stack
```

<a id="sym-1212756"></a>

## FGenericCrashContext::GetPortableCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 749 · prototype

```
void FGenericCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190955)

Комментарий исходника

```
Gets the portable callstack to a specified stack and puts it into OutCallStack
```

<a id="sym-1212757"></a>

## FGenericCrashContext::CaptureModules

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 752 · prototype

```
void FGenericCrashContext::CaptureModules()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190958)

Комментарий исходника

```
Store info about loaded modules
```

<a id="sym-1212758"></a>

## FGenericCrashContext::GetModules

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 755 · prototype

```
void FGenericCrashContext::GetModules(TArray<FStackWalkModuleInfo> & OutModules) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190959)

Комментарий исходника

```
Gets info about loaded modules and stores it in the given array
```

<a id="sym-1212759"></a>

## FGenericCrashContext::AddPortableThreadCallStacks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 758 · prototype

```
void FGenericCrashContext::AddPortableThreadCallStacks(TConstArrayView<FThreadCallStack> Threads)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190956)

Комментарий исходника

```
Adds a portable callstack for a thread
```

<a id="sym-1212760"></a>

## FGenericCrashContext::AddPortableThreadCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 759 · prototype

```
void FGenericCrashContext::AddPortableThreadCallStack(uint32 ThreadId,const TCHAR * ThreadName,const uint64 * StackFrames,int32 NumStackFrames)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190957)

<a id="sym-1212761"></a>

## FGenericCrashContext::GenerateFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 762 · prototype

```
void FGenericCrashContext::GenerateFiles(const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190960)

Комментарий исходника

```
Generates files required to be created in the crashing process
```

<a id="sym-1212762"></a>

## FGenericCrashContext::CopyPlatformSpecificFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 765 · prototype

```
void FGenericCrashContext::CopyPlatformSpecificFiles(const TCHAR * OutputDirectory,void * Context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190961)

Комментарий исходника

```
Allows platform implementations to copy files to report directory.
```

<a id="sym-1212763"></a>

## FGenericCrashContext::CleanupPlatformSpecificFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 768 · prototype

```
void FGenericCrashContext::CleanupPlatformSpecificFiles()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187432)

Комментарий исходника

```
Cleanup platform specific files - called on startup, implemented per platform
```

<a id="sym-1212764"></a>

## FGenericCrashContext::GetType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 773 · function

```
ECrashContextType FGenericCrashContext::GetType() const
```

AST · строки 773–773

```
773 Возвращает Type
```

<a id="sym-1212765"></a>

## FGenericCrashContext::IsTypeContinuable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 778 · function

```
bool FGenericCrashContext::IsTypeContinuable(ECrashContextType Type)
```

AST · строки 778–799

```
780 Выбор ветви — switch (Type)
784   Ветка ECrashContextType::VerseRuntimeError
785   Ветка ECrashContextType::Ensure
786   Ветка ECrashContextType::Stall
787     Возвращает true
789   Ветка ECrashContextType::Crash
790   Ветка ECrashContextType::Assert
791   Ветка ECrashContextType::GPUCrash
792   Ветка ECrashContextType::Hang
793   Ветка ECrashContextType::OutOfMemory
794   Ветка ECrashContextType::AbnormalShutdown
795   Ветка ECrashContextType::Max
796   Ветка default
797     Возвращает false
```

<a id="sym-1212766"></a>

## FGenericCrashContext::SetDeploymentName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 804 · prototype

```
void FGenericCrashContext::SetDeploymentName(const FString & EpicApp)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190911)

Комментарий исходника

```
Set the current deployment name (ie. EpicApp)
```

<a id="sym-1212767"></a>

## FGenericCrashContext::GetDeploymentName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 809 · prototype

```
const TCHAR * FGenericCrashContext::GetDeploymentName()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190912)

Комментарий исходника

```
Get the current deployment name (ie. EpicApp)
```

<a id="sym-1212768"></a>

## FGenericCrashContext::SetCrashTrigger

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 814 · prototype

```
void FGenericCrashContext::SetCrashTrigger(ECrashTrigger Type)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190913)

Комментарий исходника

```
Sets the type of crash triggered. Used to distinguish crashes caused for debugging purposes.
```

<a id="sym-1212769"></a>

## FGenericCrashContext::GetCrashTrigger

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 819 · prototype

```
ECrashTrigger FGenericCrashContext::GetCrashTrigger()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190914)

Комментарий исходника

```
Returns the type of crash triggered, defaulting to ECrashTrigger::Normal when nothing set one.
```

<a id="sym-1212770"></a>

## FGenericCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 826 · function

```
bool FGenericCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 826–826

```
826 Возвращает false
```

<a id="sym-1212771"></a>

## FGenericCrashContext::GetCallstackProperty

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 838 · prototype

```
const TCHAR * FGenericCrashContext::GetCallstackProperty() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190908)

Комментарий исходника

```
Allow platform implementations to provide a callstack property. Primarily used when non-native code triggers a crash.
```

<a id="sym-1212772"></a>

## FGenericCrashContext::GetEngineData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 841 · prototype

```
const FString * FGenericCrashContext::GetEngineData(const FString & Key)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190944)

Комментарий исходника

```
Get arbitrary engine data from the crash context
```

<a id="sym-1212773"></a>

## FGenericCrashContext::GetGameData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 844 · prototype

```
const FString * FGenericCrashContext::GetGameData(const FString & Key)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190948)

Комментарий исходника

```
Get arbitrary game data from the crash context
```

<a id="sym-1212774"></a>

## FGenericCrashContext::GenerateNewCrashGuidBase

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 847 · prototype

```
FString FGenericCrashContext::GenerateNewCrashGuidBase()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190877)

Комментарий исходника

```
Generate a new crash guid base string.
```

<a id="sym-1212775"></a>

## FGenericCrashContext::SerializeTempCrashContextToFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 852 · prototype

```
void FGenericCrashContext::SerializeTempCrashContextToFile()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190904)

Комментарий исходника

```
Serializes the session context section of the crash context to a temporary file.
```

<a id="sym-1212776"></a>

## FGenericCrashContext::SerializeUserSettings

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 855 · prototype

```
void FGenericCrashContext::SerializeUserSettings(FString & Buffer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190906)

Комментарий исходника

```
Serializes the current user setting struct to a buffer.
```

<a id="sym-1212777"></a>

## FGenericCrashContext::AddCrashPropertyInternal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 858 · prototype

```
void FGenericCrashContext::AddCrashPropertyInternal(FString & Buffer,FStringView PropertyName,FStringView PropertyValue)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190918)

Комментарий исходника

```
Writes a common property to the buffer.
```

<a id="sym-1212778"></a>

## FGenericCrashContext::AddCrashPropertyInternal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 862 · function

```
void FGenericCrashContext::AddCrashPropertyInternal(FString & Buffer,FStringView PropertyName,const Type & Value)
```

AST · строки 862–865

```
864 Вызывает AddCrashPropertyInternal(Buffer, PropertyName, FStringView(TTypeToString<Type>::ToString(Value)))
```

<a id="sym-1212779"></a>

## FGenericCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 868 · prototype

```
void FGenericCrashContext::AddPlatformSpecificProperties() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190919)

Комментарий исходника

```
Serializes platform specific properties to the buffer.
```

<a id="sym-1212780"></a>

## FGenericCrashContext::AddPortableCallStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 871 · prototype

```
void FGenericCrashContext::AddPortableCallStack() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190923)

Комментарий исходника

```
Add callstack information to the crash report xml
```

<a id="sym-1212781"></a>

## FGenericCrashContext::AddPortableCallStackHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 874 · prototype

```
void FGenericCrashContext::AddPortableCallStackHash() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190921)

Комментарий исходника

```
Produces a hash based on the offsets of the portable callstack and adds it to the xml
```

<a id="sym-1212782"></a>

## FGenericCrashContext::ShouldIncludeInPortableCallStackHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 877 · prototype

```
bool FGenericCrashContext::ShouldIncludeInPortableCallStackHash(const FCrashStackFrame & Frame) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190920)

Комментарий исходника

```
Whether the given portable callstack frame should contribute to PCallStackHash.
```

<a id="sym-1212783"></a>

## FGenericCrashContext::AddGPUBreadcrumbs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 880 · prototype

```
void FGenericCrashContext::AddGPUBreadcrumbs() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190924)

Комментарий исходника

```
Add GPU breadcrumbs information to the crash report xml
```

<a id="sym-1212784"></a>

## FGenericCrashContext::AddModules

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 883 · prototype

```
void FGenericCrashContext::AddModules() const
```

Комментарий исходника

```
Add module/pdb information to the crash report xml
```

<a id="sym-1212785"></a>

## FGenericCrashContext::AddHeader

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 887 · prototype

```
void FGenericCrashContext::AddHeader(FString & Buffer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190925)

Комментарий исходника

```
Writes header information to the buffer.
```

<a id="sym-1212786"></a>

## FGenericCrashContext::AddFooter

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 890 · prototype

```
void FGenericCrashContext::AddFooter(FString & Buffer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190926)

Комментарий исходника

```
Writes footer to the buffer.
```

<a id="sym-1212787"></a>

## FGenericCrashContext::BeginSection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 892 · prototype

```
void FGenericCrashContext::BeginSection(FString & Buffer,const TCHAR * SectionName)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190927)

<a id="sym-1212788"></a>

## FGenericCrashContext::EndSection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 893 · prototype

```
void FGenericCrashContext::EndSection(FString & Buffer,const TCHAR * SectionName)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190928)

<a id="sym-1212789"></a>

## FGenericCrashContext::AddSection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 894 · prototype

```
void FGenericCrashContext::AddSection(FString & Buffer,const TCHAR * SectionName,const FString & SectionContent)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190929)

<a id="sym-1212790"></a>

## FGenericCrashContext::InitializeFromConfig

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 898 · prototype

```
void FGenericCrashContext::InitializeFromConfig()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190893)

Комментарий исходника

```
Called once when GConfig is initialized. Opportunity to cache values from config.
```

<a id="sym-1212791"></a>

## FGenericCrashContext::UpdateLocalizedStrings

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 901 · prototype

```
void FGenericCrashContext::UpdateLocalizedStrings()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190894)

Комментарий исходника

```
Called to update any localized strings in the crash context
```

<a id="sym-1212792"></a>

## FGenericCrashContext::FGenericCrashContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 935 · prototype

```
FGenericCrashContext::FGenericCrashContext(const FGenericCrashContext &)
```

Явное объявление · строки 935–935

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212793"></a>

## FGenericCrashContext::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 936 · prototype

```
FGenericCrashContext & FGenericCrashContext::operator =(const FGenericCrashContext &)
```

Явное объявление · строки 936–936

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1212794"></a>

## RecoveryService::GetRecoveryServerName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 945 · prototype

```
FString RecoveryService::GetRecoveryServerName()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190977)

Комментарий исходника

```
Generates a name for the disaster recovery service embedded in the CrashReporterClientEditor.
```

<a id="sym-1212795"></a>

## RecoveryService::MakeSessionName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 948 · prototype

```
FString RecoveryService::MakeSessionName()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190978)

Комментарий исходника

```
Generates a name for the disaster recovery session.
```

<a id="sym-1212796"></a>

## RecoveryService::TokenizeSessionName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 951 · prototype

```
bool RecoveryService::TokenizeSessionName(const FString & SessionName,FString * OutServerName,int32 * SeqNum,FString * ProjName,FDateTime * DateTime)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190979)

Комментарий исходника

```
Tokenize the session name into its components.
```

<a id="sym-1212797"></a>

## FAdditionalCrashContextStack::GetThreadContextProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 961 · prototype

```
FAdditionalCrashContextStack & FAdditionalCrashContextStack::GetThreadContextProvider()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190962)

<a id="sym-1212798"></a>

## FAdditionalCrashContextStack::PushProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 962 · prototype

```
void FAdditionalCrashContextStack::PushProvider(struct FScopedAdditionalCrashContextProvider * Provider)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190963)

<a id="sym-1212799"></a>

## FAdditionalCrashContextStack::PopProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 963 · prototype

```
void FAdditionalCrashContextStack::PopProvider()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190964)

<a id="sym-1212800"></a>

## FAdditionalCrashContextStack::ExecuteProviders

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 965 · prototype

```
void FAdditionalCrashContextStack::ExecuteProviders(FCrashContextExtendedWriter & Writer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190968)

<a id="sym-1212801"></a>

## FAdditionalCrashContextStack::FAdditionalCrashContextStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 973 · prototype

```
FAdditionalCrashContextStack::FAdditionalCrashContextStack()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190966)

<a id="sym-1212802"></a>

## FAdditionalCrashContextStack::~FAdditionalCrashContextStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 974 · prototype

```
FAdditionalCrashContextStack::~FAdditionalCrashContextStack()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190967)

<a id="sym-1212803"></a>

## FAdditionalCrashContextStack::PushProviderInternal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 976 · function

```
void FAdditionalCrashContextStack::PushProviderInternal(const FScopedAdditionalCrashContextProvider * Provider)
```

AST · строки 976–980

```
978 Вызывает check(StackIndex < MaxStackDepth)
979 Записывает в Stack[StackIndex++] значение Provider
```

<a id="sym-1212804"></a>

## FAdditionalCrashContextStack::PopProviderInternal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 982 · function

```
void FAdditionalCrashContextStack::PopProviderInternal()
```

AST · строки 982–986

```
984 Вызывает check(StackIndex > 0)
985 Записывает в Stack[--StackIndex] значение nullptr
```

<a id="sym-1212805"></a>

## FScopedAdditionalCrashContextProvider::FScopedAdditionalCrashContextProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 992 · function

```
FScopedAdditionalCrashContextProvider::FScopedAdditionalCrashContextProvider(TUniqueFunction<void (FCrashContextExtendedWriter &)> InFunc)
```

AST · строки 992–996

```
993 Инициализирует — : Func(MoveTemp(InFunc))
995 Вызывает FAdditionalCrashContextStack::PushProvider(this)
```

<a id="sym-1212806"></a>

## FScopedAdditionalCrashContextProvider::~FScopedAdditionalCrashContextProvider

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 998 · function

```
FScopedAdditionalCrashContextProvider::~FScopedAdditionalCrashContextProvider()
```

Передаёт управление FAdditionalCrashContextStack::PopProvider без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 998–1001

```
1000 Вызывает FAdditionalCrashContextStack::PopProvider()
```

<a id="sym-1212807"></a>

## FScopedAdditionalCrashContextProvider::Execute

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformCrashContext.h, строка 1003 · function

```
void FScopedAdditionalCrashContextProvider::Execute(FCrashContextExtendedWriter & Writer) const
```

Передаёт управление Func с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает Func(Writer)
```

<a id="sym-1212808"></a>

## FDriverVersion::FDriverVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 21 · prototype

```
FDriverVersion::FDriverVersion()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212809"></a>

## FDriverVersion::FDriverVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 23 · function

```
FDriverVersion::FDriverVersion(const FString & DriverVersionString)
```

Передаёт управление Parse с аргументами DriverVersionString. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Parse(DriverVersionString)
```

<a id="sym-1212810"></a>

## FDriverVersion::Parse

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 28 · function

```
void FDriverVersion::Parse(const FString & DriverVersionString)
```

AST · строки 28–40

```
30 Вызывает Values.Empty()
31 Объявляет — FString RemainingString = DriverVersionString;
32 Объявляет — FString CurrentVersionNumber;
34 Объявляет — uint32_t CurrentVersionNumberIdx = 0;
35 Цикл с условием — while (RemainingString.Split(TEXT("."), &CurrentVersionNumber, &RemainingString))
37   Вызывает Values.Add(FCString::Atoi(*CurrentVersionNumber))
39 Вызывает Values.Add(FCString::Atoi(*RemainingString))
```

<a id="sym-1212811"></a>

## FDriverVersion::operator >

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 42 · function

```
bool FDriverVersion::operator >(const FDriverVersion & Other) const
```

AST · строки 42–57

```
44 Цикл — for (int32 Idx = 0; Idx < Values.Num(); ++Idx)
46   Если (Values[Idx] > Other.Values[Idx])
48     Возвращает true
50   Если (Values[Idx] < Other.Values[Idx])
52     Возвращает false
56 Возвращает false
```

<a id="sym-1212812"></a>

## FDriverVersion::operator ==

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 59 · function

```
bool FDriverVersion::operator ==(const FDriverVersion & Other) const
```

AST · строки 59–62

```
61 Возвращает !(*this > Other) && !(Other > *this)
```

<a id="sym-1212813"></a>

## FDriverVersion::operator <

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 63 · function

```
bool FDriverVersion::operator <(const FDriverVersion & Other) const
```

AST · строки 63–66

```
65 Возвращает Other > *this
```

<a id="sym-1212814"></a>

## FDriverVersion::operator !=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 67 · function

```
bool FDriverVersion::operator !=(const FDriverVersion & Other) const
```

AST · строки 67–70

```
69 Возвращает !(*this == Other)
```

<a id="sym-1212815"></a>

## FDriverVersion::operator >=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 71 · function

```
bool FDriverVersion::operator >=(const FDriverVersion & Other) const
```

AST · строки 71–74

```
73 Возвращает (*this == Other) || (*this > Other)
```

<a id="sym-1212816"></a>

## FDriverVersion::operator <=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 75 · function

```
bool FDriverVersion::operator <=(const FDriverVersion & Other) const
```

AST · строки 75–78

```
77 Возвращает (*this == Other) || (*this < Other)
```

<a id="sym-1212817"></a>

## FDriverVersion::GetVersionValue

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 81 · function

```
uint32 FDriverVersion::GetVersionValue(uint32 Index) const
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 81–84

```
83 Возвращает Values[Index]
```

<a id="sym-1212818"></a>

## FDriverVersion::GetVersionValues

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 86 · function

```
const TArray<uint32> & FDriverVersion::GetVersionValues() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Values
```

<a id="sym-1212819"></a>

## ParseComparisonOp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 103 · function

```
EComparisonOp ParseComparisonOp(const TCHAR * & In)
```

AST · строки 103–136

```
105 Если (In[0] == '=' && In[1] == '=')
107   Обновляет In операцией += с 2
108   Возвращает ECO_Equal
110 Если (In[0] == '!' && In[1] == '=')
112   Обновляет In операцией += с 2
113   Возвращает ECO_NotEqual
115 Если (*In == '>')
117   Операция — ++In
118   Если (*In == '=')
120     Операция — ++In
121     Возвращает ECO_GreaterOrEqual
123   Возвращает ECO_Greater
125 Если (*In == '<')
127   Операция — ++In
128   Если (*In == '=')
130     Операция — ++In
131     Возвращает ECO_LessOrEqual
133   Возвращает ECO_Less
135 Возвращает ECO_Equal
```

<a id="sym-1212820"></a>

## CompareWithOp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 140 · function

```
bool CompareWithOp(const T & A,EComparisonOp Op,const T & B)
```

AST · строки 140–153

```
142 Выбор ветви — switch (Op)
144   Ветка ECO_Equal
144     Возвращает A == B
145   Ветка ECO_NotEqual
145     Возвращает A != B
146   Ветка ECO_Greater
146     Возвращает A > B
147   Ветка ECO_GreaterOrEqual
147     Возвращает A >= B
148   Ветка ECO_Less
148     Возвращает A < B
149   Ветка ECO_LessOrEqual
149     Возвращает A <= B
151 Вызывает check(0)
152 Возвращает false
```

<a id="sym-1212821"></a>

## FGPUDriverInfo::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 181 · function

```
bool FGPUDriverInfo::IsValid() const
```

AST · строки 181–187

```
183 Возвращает !DeviceDescription.IsEmpty() && VendorId && (InternalDriverVersion != TEXT("Unknown")) // If driver detection code fails. && (InternalDriverVersion != TEXT(""))
```

<a id="sym-1212822"></a>

## FGPUDriverInfo::SetAMD

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 189 · function

```
void FGPUDriverInfo::SetAMD()
```

AST · строки 189–189

```
189 Записывает в VendorId значение 0x1002
```

<a id="sym-1212823"></a>

## FGPUDriverInfo::SetIntel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 190 · function

```
void FGPUDriverInfo::SetIntel()
```

AST · строки 190–190

```
190 Записывает в VendorId значение 0x8086
```

<a id="sym-1212824"></a>

## FGPUDriverInfo::SetNVIDIA

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 191 · function

```
void FGPUDriverInfo::SetNVIDIA()
```

AST · строки 191–191

```
191 Записывает в VendorId значение 0x10DE
```

<a id="sym-1212825"></a>

## FGPUDriverInfo::SetQualcomm

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 192 · function

```
void FGPUDriverInfo::SetQualcomm()
```

AST · строки 192–192

```
192 Записывает в VendorId значение 0x4D4F4351
```

<a id="sym-1212826"></a>

## FGPUDriverInfo::IsAMD

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 194 · function

```
bool FGPUDriverInfo::IsAMD() const
```

AST · строки 194–194

```
194 Возвращает VendorId == 0x1002
```

<a id="sym-1212827"></a>

## FGPUDriverInfo::IsIntel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 195 · function

```
bool FGPUDriverInfo::IsIntel() const
```

AST · строки 195–195

```
195 Возвращает VendorId == 0x8086
```

<a id="sym-1212828"></a>

## FGPUDriverInfo::IsNVIDIA

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 196 · function

```
bool FGPUDriverInfo::IsNVIDIA() const
```

AST · строки 196–196

```
196 Возвращает VendorId == 0x10DE
```

<a id="sym-1212829"></a>

## FGPUDriverInfo::IsQualcomm

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 197 · function

```
bool FGPUDriverInfo::IsQualcomm() const
```

AST · строки 197–202

```
201 Возвращает VendorId == 0x5143 || VendorId == 0x4D4F4351
```

<a id="sym-1212830"></a>

## FGPUDriverInfo::IsAdapterGenerationKnown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 204 · function

```
bool FGPUDriverInfo::IsAdapterGenerationKnown() const
```

Результат определяет оператор != для левого операнда AdapterGeneration и правого операнда 0.

AST · строки 204–207

```
206 Возвращает AdapterGeneration != 0
```

<a id="sym-1212831"></a>

## FGPUDriverInfo::IsSameDriverVersionGeneration

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 209 · function

```
bool FGPUDriverInfo::IsSameDriverVersionGeneration(const FDriverVersion & UnifiedDriverVersion) const
```

AST · строки 209–222

```
211 Если (IsIntel())
213   Объявляет — FDriverVersion ThisVersion(GetUnifiedDriverVersion());
218   Возвращает (ThisVersion.GetVersionValue(0) >= 100) == (UnifiedDriverVersion.GetVersionValue(0) >= 100)
221 Возвращает true
```

<a id="sym-1212832"></a>

## FGPUDriverInfo::GetNVIDIAUnifiedVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 224 · function

```
FString FGPUDriverInfo::GetNVIDIAUnifiedVersion(const FString & InternalVersion)
```

AST · строки 224–238

```
229 Если (InternalVersion.Len() < 6)
231   Возвращает InternalVersion
234 Объявляет — FString RightPart = InternalVersion.Right(6);
235 Записывает в RightPart значение RightPart.Replace(TEXT("."), TEXT(""))
236 Вызывает RightPart.InsertAt(3, TEXT("."))
237 Возвращает RightPart
```

<a id="sym-1212833"></a>

## FGPUDriverInfo::GetIntelUnifiedVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 240 · function

```
FString FGPUDriverInfo::GetIntelUnifiedVersion(const FString & InternalVersion)
```

AST · строки 240–255

```
245 Объявляет — int32 DotIndex = InternalVersion.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart);
246 Если (DotIndex != INDEX_NONE)
248   Записывает в DotIndex значение InternalVersion.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart, DotIndex + 1)
249   Если (DotIndex != INDEX_NONE)
251     Возвращает InternalVersion.RightChop(DotIndex + 1)
254 Возвращает InternalVersion
```

<a id="sym-1212834"></a>

## FGPUDriverInfo::GetUnifiedDriverVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 257 · function

```
FString FGPUDriverInfo::GetUnifiedDriverVersion() const
```

AST · строки 257–272

```
261 Объявляет — const FString& FullVersion = InternalDriverVersion;
263 Если (IsNVIDIA() && (InternalDriverVersion != UserDriverVersion))
265   Возвращает GetNVIDIAUnifiedVersion(FullVersion)
267 Иначе
267   Если (IsIntel())
269     Возвращает GetIntelUnifiedVersion(FullVersion)
271 Возвращает FullVersion
```

<a id="sym-1212835"></a>

## ParseMonthDayYearDate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 275 · function

```
FDateTime ParseMonthDayYearDate(const FString & DateString)
```

AST · строки 275–281

```
277 Объявляет — FString Month, DayYear, Day, Year;
278 Вызывает DateString.Split(TEXT("-"), &Month, &DayYear)
279 Вызывает DayYear.Split(TEXT("-"), &Day, &Year)
280 Возвращает FDateTime(FCString::Atoi(*Year), FCString::Atoi(*Month), FCString::Atoi(*Day))
```

<a id="sym-1212836"></a>

## FDriverConfigEntryConstraints::FIntegerConstraint::FromString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 292 · function

```
FIntegerConstraint FDriverConfigEntryConstraints::FIntegerConstraint::FromString(const FString & IntegerConstraintString)
```

AST · строки 292–299

```
294 Объявляет — FIntegerConstraint Constraint;
295 Объявляет — const TCHAR* Chars = *IntegerConstraintString;
296 Записывает в Constraint.ComparisonOp значение ParseComparisonOp(Chars)
297 Записывает в Constraint.Value значение FCString::Atoi(Chars)
298 Возвращает Constraint
```

<a id="sym-1212837"></a>

## FDriverConfigEntryConstraints::FDriverConfigEntryConstraints

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 306 · prototype

```
FDriverConfigEntryConstraints::FDriverConfigEntryConstraints()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212838"></a>

## FDriverConfigEntryConstraints::FDriverConfigEntryConstraints

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 308 · function

```
FDriverConfigEntryConstraints::FDriverConfigEntryConstraints(const TCHAR * Entry)
```

AST · строки 308–330

```
310 Объявляет — FString RHINameString;
311 Вызывает FParse::Value(Entry, TEXT("RHI="), RHINameString)
312 Если (!RHINameString.IsEmpty())
314   Записывает в RHINameConstraint значение RHINameString
317 Объявляет — FString AdapterNameRegexString;
318 Вызывает FParse::Value(Entry, TEXT("AdapterNameRegex="), AdapterNameRegexString)
319 Если (!AdapterNameRegexString.IsEmpty())
321   Вызывает AdapterNameRegexConstraint.Emplace(AdapterNameRegexString)
324 Объявляет — FString AdapterGenerationString;
325 Вызывает FParse::Value(Entry, TEXT("AdapterGeneration="), AdapterGenerationString)
326 Если (!AdapterGenerationString.IsEmpty())
328   Записывает в AdapterGenerationConstraint значение FIntegerConstraint::FromString(AdapterGenerationString)
```

<a id="sym-1212839"></a>

## FDriverConfigEntryConstraints::AreConstraintsSatisfied

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 332 · function

```
bool FDriverConfigEntryConstraints::AreConstraintsSatisfied(const FGPUDriverInfo & Info,uint32 & OutNumSatisfiedConstraints) const
```

AST · строки 332–365

```
334 Записывает в OutNumSatisfiedConstraints значение 0
336 Если (RHINameConstraint)
338   Если (*RHINameConstraint != Info.RHIName)
340     Возвращает false
342   Операция — OutNumSatisfiedConstraints++
345 Если (AdapterNameRegexConstraint)
347   Объявляет — FRegexMatcher Matcher(*AdapterNameRegexConstraint, Info.DeviceDescription);
348   Если (!Matcher.FindNext())
350     Возвращает false
352   Операция — OutNumSatisfiedConstraints++
355 Если (AdapterGenerationConstraint)
357   Если (!Info.IsAdapterGenerationKnown() || !CompareWithOp(Info.AdapterGeneration, AdapterGenerationConstraint->ComparisonOp, AdapterGenerationConstraint->Value))
359     Возвращает false
361   Операция — OutNumSatisfiedConstraints++
364 Возвращает true
```

<a id="sym-1212840"></a>

## FDriverConfigEntryConstraints::HasConstraints

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 367 · function

```
bool FDriverConfigEntryConstraints::HasConstraints()
```

AST · строки 367–370

```
369 Возвращает RHINameConstraint || AdapterNameRegexConstraint || AdapterGenerationConstraint
```

<a id="sym-1212841"></a>

## FDriverDenyListEntry::FDriverDateDenyListEntry::FromString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 385 · function

```
FDriverDateDenyListEntry FDriverDenyListEntry::FDriverDateDenyListEntry::FromString(const FString & DriverDateStringWithComparisonOp)
```

AST · строки 385–392

```
387 Объявляет — FDriverDateDenyListEntry Entry;
388 Объявляет — const TCHAR* Chars = *DriverDateStringWithComparisonOp;
389 Записывает в Entry.ComparisonOp значение ParseComparisonOp(Chars)
390 Записывает в Entry.Date значение ParseMonthDayYearDate(FString(Chars))
391 Возвращает Entry
```

<a id="sym-1212842"></a>

## FDriverDenyListEntry::FDriverVersionDenyListEntry::FromString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 399 · function

```
FDriverVersionDenyListEntry FDriverDenyListEntry::FDriverVersionDenyListEntry::FromString(const FString & DriverVersionStringWithComparisonOp)
```

AST · строки 399–406

```
401 Объявляет — FDriverVersionDenyListEntry Entry;
402 Объявляет — const TCHAR* Chars = *DriverVersionStringWithComparisonOp;
403 Записывает в Entry.ComparisonOp значение ParseComparisonOp(Chars)
404 Вызывает Entry.Version.Parse(Chars)
405 Возвращает Entry
```

<a id="sym-1212843"></a>

## FDriverDenyListEntry::FDriverDenyListEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 409 · prototype

```
FDriverDenyListEntry::FDriverDenyListEntry()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212844"></a>

## FDriverDenyListEntry::FDriverDenyListEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 411 · function

```
FDriverDenyListEntry::FDriverDenyListEntry(const TCHAR * Entry)
```

AST · строки 411–432

```
412 Инициализирует — : FDriverConfigEntryConstraints(Entry)
414 Объявляет — FString DriverVersionString;
415 Вызывает FParse::Value(Entry, TEXT("DriverVersion="), DriverVersionString)
416 Если (!DriverVersionString.IsEmpty())
418   Записывает в DriverVersion значение FDriverVersionDenyListEntry::FromString(DriverVersionString)
421 Объявляет — FString DriverDateString;
422 Вызывает FParse::Value(Entry, TEXT("DriverDate="), DriverDateString)
423 Если (!DriverDateString.IsEmpty())
425   Записывает в DriverDate значение FDriverDateDenyListEntry::FromString(DriverDateString)
428 Вызывает ensureMsgf(IsValid(), TEXT("Exactly one of driver date or driver version must be specified in a driver denylist entry"))
430 Вызывает FParse::Value(Entry, TEXT("Reason="), DenylistReason)
431 Вызывает ensure(!DenylistReason.IsEmpty())
```

<a id="sym-1212845"></a>

## FDriverDenyListEntry::AppliesToDriver

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 436 · function

```
bool FDriverDenyListEntry::AppliesToDriver(const FGPUDriverInfo & Info,uint32 & OutNumSatisfiedConstraints) const
```

AST · строки 436–465

```
438 Записывает в OutNumSatisfiedConstraints значение 0
440 Если (!IsValid())
442   Возвращает false
447 Если (!AreConstraintsSatisfied(Info, OutNumSatisfiedConstraints))
449   Возвращает false
452 Если (DriverVersion && Info.IsSameDriverVersionGeneration(DriverVersion->Version))
454   Объявляет — FDriverVersion CurrentDriverVersion(Info.GetUnifiedDriverVersion());
455   Возвращает CompareWithOp(CurrentDriverVersion, DriverVersion->ComparisonOp, DriverVersion->Version)
458 Если (DriverDate)
460   Объявляет — FDateTime CurrentDriverDate = ParseMonthDayYearDate(Info.DriverDate);
461   Возвращает CompareWithOp(CurrentDriverDate, DriverDate->ComparisonOp, DriverDate->Date)
464 Возвращает false
```

<a id="sym-1212846"></a>

## FDriverDenyListEntry::AppliesToLatestDrivers

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 469 · function

```
bool FDriverDenyListEntry::AppliesToLatestDrivers()
```

AST · строки 469–480

```
471 Если (DriverVersion)
473   Возвращает DriverVersion->ComparisonOp == ECO_Greater || DriverVersion->ComparisonOp == ECO_GreaterOrEqual
475 Если (DriverDate)
477   Возвращает DriverDate->ComparisonOp == ECO_Greater || DriverDate->ComparisonOp == ECO_GreaterOrEqual
479 Возвращает false
```

<a id="sym-1212847"></a>

## FDriverDenyListEntry::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 482 · function

```
bool FDriverDenyListEntry::IsValid() const
```

AST · строки 482–485

```
484 Возвращает DriverVersion.IsSet() != DriverDate.IsSet()
```

<a id="sym-1212848"></a>

## FSuggestedDriverEntry::FSuggestedDriverEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 498 · prototype

```
FSuggestedDriverEntry::FSuggestedDriverEntry()
```

Явное объявление · строки 498–498

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212849"></a>

## FSuggestedDriverEntry::FSuggestedDriverEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 499 · function

```
FSuggestedDriverEntry::FSuggestedDriverEntry(const TCHAR * Entry)
```

AST · строки 499–509

```
500 Инициализирует — : FDriverConfigEntryConstraints(Entry)
504 Вызывает FParse::Value(Entry, TEXT("DriverVersion="), SuggestedDriverVersion)
505 Если (SuggestedDriverVersion.IsEmpty() && !HasConstraints() && !FString(Entry).Contains(TEXT("=")))
507   Записывает в SuggestedDriverVersion значение Entry
```

<a id="sym-1212850"></a>

## FSuggestedDriverEntry::AppliesToDriver

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 513 · function

```
bool FSuggestedDriverEntry::AppliesToDriver(const FGPUDriverInfo & Info,uint32 & OutNumSatisfiedConstraints)
```

AST · строки 513–516

```
515 Возвращает IsValid() && AreConstraintsSatisfied(Info, OutNumSatisfiedConstraints)
```

<a id="sym-1212851"></a>

## FSuggestedDriverEntry::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 518 · function

```
bool FSuggestedDriverEntry::IsValid()
```

AST · строки 518–521

```
520 Возвращает !SuggestedDriverVersion.IsEmpty()
```

<a id="sym-1212852"></a>

## FSuggestedDriverListEntry::FSuggestedDriverListEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 530 · prototype

```
FSuggestedDriverListEntry::FSuggestedDriverListEntry()
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212853"></a>

## FSuggestedDriverListEntry::FSuggestedDriverListEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 532 · function

```
FSuggestedDriverListEntry::FSuggestedDriverListEntry(const TCHAR * Entry)
```

AST · строки 532–538

```
533 Инициализирует — : FDriverConfigEntryConstraints(Entry)
535 Вызывает FParse::Value(Entry, TEXT("DriverVersion="), DriverVersion)
537 Вызывает ensureMsgf(IsValid(), TEXT("DriverVersion must be specified in a suggested driver list entry"))
```

<a id="sym-1212854"></a>

## FSuggestedDriverListEntry::AppliesToDriver

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 542 · function

```
bool FSuggestedDriverListEntry::AppliesToDriver(const FGPUDriverInfo & Info,uint32 & OutNumSatisfiedConstraints) const
```

AST · строки 542–547

```
544 Записывает в OutNumSatisfiedConstraints значение 0
546 Возвращает IsValid() && AreConstraintsSatisfied(Info, OutNumSatisfiedConstraints)
```

<a id="sym-1212855"></a>

## FSuggestedDriverListEntry::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 549 · function

```
bool FSuggestedDriverListEntry::IsValid() const
```

AST · строки 549–552

```
551 Возвращает !DriverVersion.IsEmpty()
```

<a id="sym-1212856"></a>

## FGPUDriverHelper::FGPUDriverHelper

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 560 · function

```
FGPUDriverHelper::FGPUDriverHelper(const FGPUDriverInfo & InDriverInfo)
```

AST · строки 560–563

```
561 Инициализирует — : DriverInfo(InDriverInfo)
562 Пустое тело функции.
```

<a id="sym-1212857"></a>

## FGPUDriverHelper::FindSuggestedDriverVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 566 · function

```
FString FGPUDriverHelper::FindSuggestedDriverVersion() const
```

AST · строки 566–581

```
568 Объявляет — TOptional<FSuggestedDriverListEntry> ListEntry = GetBestConfigEntry<FSuggestedDriverListEntry>(TEXT("SuggestedDriverList"));
569 Если (ListEntry.IsSet())
571   Возвращает ListEntry->DriverVersion
574 Объявляет — TOptional<FSuggestedDriverEntry> Entry = GetBestConfigEntry<FSuggestedDriverEntry>(TEXT("SuggestedDriverVersion"));
575 Если (Entry.IsSet())
577   Возвращает Entry->SuggestedDriverVersion
580 Возвращает FString()
```

<a id="sym-1212858"></a>

## FGPUDriverHelper::FindDriverDenyListEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 584 · function

```
TOptional<FDriverDenyListEntry> FGPUDriverHelper::FindDriverDenyListEntry() const
```

AST · строки 584–587

```
586 Возвращает GetBestConfigEntry<FDriverDenyListEntry>(TEXT("DriverDenyList"))
```

<a id="sym-1212859"></a>

## FGPUDriverHelper::GetBestConfigEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 591 · function

```
TOptional<TEntryType> FGPUDriverHelper::GetBestConfigEntry(const TCHAR * ConfigEntryName) const
```

AST · строки 591–627

```
593 Объявляет — const FString Section = GetVendorSectionName();
595 Если (Section.IsEmpty())
597   Возвращает {}
603 Объявляет — TPair<TEntryType, uint32> MostRelevantEntry;
605 Объявляет — TArray<FString> EntryStrings;
606 Вызывает GConfig->GetArray(*Section, ConfigEntryName, EntryStrings, GHardwareIni)
607 Перебор — for (const FString& EntryString : EntryStrings)
609   Вызывает ensure(!EntryString.IsEmpty())
610   Объявляет — TEntryType Entry(*EntryString);
612   Объявляет — uint32 NumSatisfiedConstraints = 0;
613   Если (Entry.AppliesToDriver(DriverInfo, NumSatisfiedConstraints))
615     Если (NumSatisfiedConstraints >= MostRelevantEntry.Value)
617       Записывает в MostRelevantEntry значение { Entry, NumSatisfiedConstraints }
622 Если (MostRelevantEntry.Key.IsValid())
624   Возвращает MostRelevantEntry.Key
626 Возвращает {}
```

<a id="sym-1212860"></a>

## FGPUDriverHelper::GetVendorSectionName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformDriver.h, строка 631 · function

```
FString FGPUDriverHelper::GetVendorSectionName() const
```

AST · строки 631–657

```
633 Объявляет — const TCHAR* Section = nullptr;
635 Если (DriverInfo.IsNVIDIA())
637   Записывает в Section значение TEXT("GPU_NVIDIA")
639 Если (DriverInfo.IsAMD())
641   Записывает в Section значение TEXT("GPU_AMD")
643 Иначе
643   Если (DriverInfo.IsIntel())
645     Записывает в Section значение TEXT("GPU_Intel")
647   Иначе
647     Если (DriverInfo.IsQualcomm())
649       Записывает в Section значение TEXT("GPU_Qualcomm")
651 Если (!Section)
653   Возвращает TEXT("")
656 Возвращает FString::Printf(TEXT("%s %s"), Section, ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()))
```

<a id="sym-1212861"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 53 · prototype

```
ENUM_CLASS_FLAGS(EAsyncIOPriorityAndFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212862"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 64 · prototype

```
ENUM_CLASS_FLAGS(EPlatformFileRead)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212863"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 76 · prototype

```
ENUM_CLASS_FLAGS(EPlatformFileWrite)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212864"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 97 · prototype

```
ENUM_CLASS_FLAGS(EDirectoryVisitorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212865"></a>

## IFileHandle::~IFileHandle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 121 · prototype

```
IFileHandle::~IFileHandle()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212866"></a>

## IFileHandle::Tell

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 124 · prototype

```
int64 IFileHandle::Tell()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212867"></a>

## IFileHandle::Seek

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 130 · prototype

```
bool IFileHandle::Seek(int64 NewPosition)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212868"></a>

## IFileHandle::SeekFromEnd

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 137 · prototype

```
bool IFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212869"></a>

## IFileHandle::Read

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 148 · prototype

```
bool IFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212870"></a>

## IFileHandle::ReadAt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 150 · prototype

```
bool IFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212871"></a>

## IFileHandle::Write

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 158 · prototype

```
bool IFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212872"></a>

## IFileHandle::Flush

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 166 · prototype

```
bool IFileHandle::Flush(const bool bFullFlush=false)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212873"></a>

## IFileHandle::Truncate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 173 · prototype

```
bool IFileHandle::Truncate(int64 NewSize)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212874"></a>

## IFileHandle::ShrinkBuffers

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 178 · function

```
void IFileHandle::ShrinkBuffers()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-1212875"></a>

## IFileHandle::Size

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 186 · prototype

```
int64 IFileHandle::Size()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191027)

Комментарий исходника

```
Return the total size of the file *
```

<a id="sym-1212876"></a>

## FFileStatData::FFileStatData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 195 · function

```
FFileStatData::FFileStatData()
```

AST · строки 195–204

```
196 Инициализирует — : CreationTime(FDateTime::MinValue()) , AccessTime(FDateTime::MinValue()) , ModificationTime(FDateTime::MinValue()) , FileSize(-1) , bIsDirectory(false) , bIsReadOnly(false) , bIsValid(false)
203 Пустое тело функции.
```

<a id="sym-1212877"></a>

## FFileStatData::FFileStatData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 206 · function

```
FFileStatData::FFileStatData(FDateTime InCreationTime,FDateTime InAccessTime,FDateTime InModificationTime,const int64 InFileSize,const bool InIsDirectory,const bool InIsReadOnly)
```

AST · строки 206–215

```
207 Инициализирует — : CreationTime(InCreationTime) , AccessTime(InAccessTime) , ModificationTime(InModificationTime) , FileSize(InFileSize) , bIsDirectory(InIsDirectory) , bIsReadOnly(InIsReadOnly) , bIsValid(true)
214 Пустое тело функции.
```

<a id="sym-1212878"></a>

## FFileJournalFileHandle::operator ==

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 257 · prototype

```
bool FFileJournalFileHandle::operator ==(const FFileJournalFileHandle & Other) const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212994)

<a id="sym-1212879"></a>

## FFileJournalFileHandle::operator !=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 258 · prototype

```
bool FFileJournalFileHandle::operator !=(const FFileJournalFileHandle & Other) const
```

[Разбор связанной реализации](symbols-1213.md#sym-1212995)

<a id="sym-1212880"></a>

## FFileJournalFileHandle::ToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 259 · prototype

```
FString FFileJournalFileHandle::ToString()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191063)

<a id="sym-1212881"></a>

## GetTypeHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 263 · prototype

```
uint32 GetTypeHash(const FFileJournalFileHandle &)
```

[Разбор связанной реализации](symbols-1213.md#sym-1212993)

<a id="sym-1212882"></a>

## FFileJournalData::FFileJournalData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 271 · prototype

```
FFileJournalData::FFileJournalData()
```

[Разбор связанной реализации](symbols-1213.md#sym-1212996)

<a id="sym-1212883"></a>

## FFileSystemError::FFileSystemError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 285 · prototype

```
FFileSystemError::FFileSystemError()
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212884"></a>

## FFileSystemError::FFileSystemError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 287 · prototype

```
FFileSystemError::FFileSystemError(const FFileSystemError &)
```

Явное объявление · строки 287–287

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1212885"></a>

## FFileSystemError::FFileSystemError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 288 · prototype

```
FFileSystemError::FFileSystemError(FFileSystemError &&)
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212886"></a>

## FFileSystemError::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 289 · prototype

```
FFileSystemError & FFileSystemError::operator =(const FFileSystemError &)
```

Явное объявление · строки 289–289

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1212887"></a>

## FFileSystemError::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 290 · prototype

```
FFileSystemError & FFileSystemError::operator =(FFileSystemError &&)
```

Явное объявление · строки 290–290

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1212888"></a>

## FFileSystemError::FFileSystemError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 292 · function

```
FFileSystemError::FFileSystemError(FString && InErrorMessage,int32 InSystemErrorCode=0)
```

AST · строки 292–296

```
293 Инициализирует — : ErrorMessage(MoveTemp(InErrorMessage)) , SystemErrorCode(InSystemErrorCode)
295 Пустое тело функции.
```

<a id="sym-1212889"></a>

## FFileSystemError::GetMessage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 299 · function

```
FString FFileSystemError::GetMessage()
```

AST · строки 299–312

```
301 Если (SystemErrorCode != 0)
303   Объявляет — TCHAR FormattedErrorMsg[MAX_SPRINTF] = { 0 };
304   Вызывает FPlatformMisc::GetSystemErrorMessage(FormattedErrorMsg, UE_ARRAY_COUNT(FormattedErrorMsg), SystemErrorCode)
306   Возвращает FString::Printf(TEXT("%s [%s (%d)]"), *ErrorMessage, FormattedErrorMsg, SystemErrorCode)
308 Иначе
310   Возвращает ErrorMessage
```

<a id="sym-1212890"></a>

## operator <<

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 316 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FFileSystemError & Error)
```

Границы Ctags · строки 316–323

```
318 Объявляет — TCHAR FormattedErrorMsg[MAX_SPRINTF] = { 0 };
319 Вызывает FPlatformMisc::GetSystemErrorMessage(FormattedErrorMsg, UE_ARRAY_COUNT(FormattedErrorMsg), Error.SystemErrorCode)
321 Операция — Builder << Error.ErrorMessage << TEXT(" [") << FormattedErrorMsg << TEXT(" (") << Error.SystemErrorCode << TEXT(")]")
322 Возвращает Builder
```

<a id="sym-1212891"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 344 · prototype

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187602) · [вариант 2](symbols-1195.md#sym-1194535) · [вариант 3](symbols-1197.md#sym-1196658) · [вариант 4](symbols-1197.md#sym-1196986) · [вариант 5](symbols-1205.md#sym-1204908)

Комментарий исходника

```
Physical file system of the _platform_, never wrapped. *
```

<a id="sym-1212892"></a>

## IPlatformFile::GetPhysicalTypeName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 346 · prototype

```
const TCHAR * IPlatformFile::GetPhysicalTypeName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191028)

Комментарий исходника

```
Returns the name of the physical platform file type.
```

<a id="sym-1212893"></a>

## IPlatformFile::IPlatformFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 348 · prototype

```
IPlatformFile::IPlatformFile()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191012)

Комментарий исходника

```
Constructor/Destructor.
```

<a id="sym-1212894"></a>

## IPlatformFile::~IPlatformFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 349 · prototype

```
IPlatformFile::~IPlatformFile()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191013)

<a id="sym-1212895"></a>

## IPlatformFile::SetSandboxEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 356 · function

```
void IPlatformFile::SetSandboxEnabled(bool bInEnabled)
```

AST · строки 356–358

```
357 Пустое тело функции.
```

<a id="sym-1212896"></a>

## IPlatformFile::IsSandboxEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 365 · function

```
bool IPlatformFile::IsSandboxEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 365–368

```
367 Возвращает false
```

<a id="sym-1212897"></a>

## IPlatformFile::ShouldBeUsed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 374 · function

```
bool IPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–377

```
376 Возвращает false
```

<a id="sym-1212898"></a>

## IPlatformFile::Initialize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 385 · prototype

```
bool IPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212899"></a>

## IPlatformFile::InitializeAfterSetActive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 390 · function

```
void IPlatformFile::InitializeAfterSetActive()
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1212900"></a>

## IPlatformFile::InitializeAfterProjectFilePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 395 · function

```
void IPlatformFile::InitializeAfterProjectFilePath()
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1212901"></a>

## IPlatformFile::MakeUniquePakFilesForTheseFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 400 · function

```
void IPlatformFile::MakeUniquePakFilesForTheseFiles(const TArray<TArray<FString>> & InFiles)
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1212902"></a>

## IPlatformFile::InitializeNewAsyncIO

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 405 · function

```
void IPlatformFile::InitializeNewAsyncIO()
```

AST · строки 405–405

```
405 Пустое тело функции.
```

<a id="sym-1212903"></a>

## IPlatformFile::AddLocalDirectories

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 410 · function

```
void IPlatformFile::AddLocalDirectories(TArray<FString> & LocalDirectories)
```

AST · строки 410–416

```
412 Если (GetLowerLevel())
414   Вызывает GetLowerLevel()->AddLocalDirectories(LocalDirectories)
```

<a id="sym-1212904"></a>

## IPlatformFile::BypassSecurity

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 418 · function

```
void IPlatformFile::BypassSecurity(bool bInBypass)
```

AST · строки 418–424

```
420 Если (GetLowerLevel() != nullptr)
422   Вызывает GetLowerLevel()->BypassSecurity(bInBypass)
```

<a id="sym-1212905"></a>

## IPlatformFile::Tick

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 427 · function

```
void IPlatformFile::Tick()
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1212906"></a>

## IPlatformFile::GetLowerLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 429 · prototype

```
IPlatformFile * IPlatformFile::GetLowerLevel()
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212907"></a>

## IPlatformFile::SetLowerLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 431 · prototype

```
void IPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212908"></a>

## IPlatformFile::GetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 433 · prototype

```
const TCHAR * IPlatformFile::GetName() const
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212909"></a>

## IPlatformFile::FileExists

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 435 · prototype

```
bool IPlatformFile::FileExists(const TCHAR * Filename)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212910"></a>

## IPlatformFile::FileSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 437 · prototype

```
int64 IPlatformFile::FileSize(const TCHAR * Filename)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212911"></a>

## IPlatformFile::DeleteFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 439 · prototype

```
bool IPlatformFile::DeleteFile(const TCHAR * Filename)
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212912"></a>

## IPlatformFile::DeleteFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 441 · function

```
bool IPlatformFile::DeleteFiles(const TArrayView<const TCHAR * > & Filenames)
```

AST · строки 441–451

```
443 Объявляет — bool bOneFailed = false;
445 Перебор — for (const TCHAR* File : Filenames)
447   Обновляет bOneFailed операцией |= с !DeleteFile(File)
450 Возвращает !bOneFailed
```

<a id="sym-1212913"></a>

## IPlatformFile::IsReadOnly

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 453 · prototype

```
bool IPlatformFile::IsReadOnly(const TCHAR * Filename)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212914"></a>

## IPlatformFile::MoveFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 455 · prototype

```
bool IPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212915"></a>

## IPlatformFile::SetReadOnly

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 457 · prototype

```
bool IPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212916"></a>

## IPlatformFile::GetTimeStamp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 459 · prototype

```
FDateTime IPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212917"></a>

## IPlatformFile::SetTimeStamp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 461 · prototype

```
void IPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212918"></a>

## IPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 463 · prototype

```
FDateTime IPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212919"></a>

## IPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 465 · prototype

```
FString IPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212920"></a>

## IPlatformFile::IsSymlink

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 468 · function

```
ESymlinkResult IPlatformFile::IsSymlink(const TCHAR * Filename)
```

AST · строки 468–475

```
470 Если (GetLowerLevel())
472   Возвращает GetLowerLevel()->IsSymlink(Filename)
474 Возвращает ESymlinkResult::Unimplemented
```

<a id="sym-1212921"></a>

## IPlatformFile::HasMarkOfTheWeb

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 486 · function

```
bool IPlatformFile::HasMarkOfTheWeb(FStringView Filename,FString * OutSourceURL=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 486–486

```
486 Возвращает false
```

<a id="sym-1212922"></a>

## IPlatformFile::SetMarkOfTheWeb

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 498 · function

```
bool IPlatformFile::SetMarkOfTheWeb(FStringView Filename,bool bNewStatus,const FString * InSourceURL=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 498–498

```
498 Возвращает false
```

<a id="sym-1212923"></a>

## IPlatformFile::OpenRead

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 524 · prototype

```
FFileOpenResult IPlatformFile::OpenRead(const TCHAR * Filename,EOpenReadFlags Flags)
```

Комментарий исходника

```
Open a file handle for reading.

@param Filename	The file to be opened
@param Flags		Allows specialization of the open operation, @see EOpenReadFlags

@return	The return value will either contain the valid file handle or an error message. @see FFileOpenResult
```

<a id="sym-1212924"></a>

## IPlatformFile::OpenRead

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 535 · prototype

```
IFileHandle * IPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212925"></a>

## IPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 537 · function

```
FFileOpenResult IPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,EOpenReadFlags Flags)
```

Возвращает результат OpenRead с аргументами Filename, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает OpenRead(Filename, Flags)
```

<a id="sym-1212926"></a>

## IPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 542 · function

```
IFileHandle * IPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,bool bAllowWrite=false)
```

Возвращает результат OpenRead с аргументами Filename, bAllowWrite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает OpenRead(Filename, bAllowWrite)
```

<a id="sym-1212927"></a>

## IPlatformFile::OpenWrite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 570 · prototype

```
IFileHandle * IPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191019)

Комментарий исходника

```
Attempt to open a file for writing.
NOTE: Physical IPlatformFile Implementations should override exactly one overload of OpenWrite, preferrably the version with flags.
This overload will be removed in a future revision.
This default implementation calls the Flags overload.

@param Filename		The file to be opened
@param bAppend		Append to file.
@param bAllowRead	Allow the returned handle to be read from. On certain platforms allow other handles/processes to read from this file as well.

@return	If successful will return a non-nullptr pointer. Close the file by deleting the handle.
```

<a id="sym-1212928"></a>

## IPlatformFile::OpenWrite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 581 · prototype

```
FFileOpenResult IPlatformFile::OpenWrite(const TCHAR * Filename,EOpenWriteFlags Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191020)

Комментарий исходника

```
Open a file handle for writing.
NOTE: Physical IPlatformFile Implementations should override exactly one overload of OpenWrite, preferrably this one.
This default implementation calls the Bools overload.

@param Filename	The file to be opened
@param Flags		Allows specialization of the open operation, @see EOpenWriteFlags

@return	The return value will either contain the valid file handle or an error message. @see FFileOpenResult
```

<a id="sym-1212929"></a>

## IPlatformFile::DirectoryExists

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 584 · prototype

```
bool IPlatformFile::DirectoryExists(const TCHAR * Directory)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212930"></a>

## IPlatformFile::CreateDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 586 · prototype

```
bool IPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212931"></a>

## IPlatformFile::DeleteDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 588 · prototype

```
bool IPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212932"></a>

## IPlatformFile::GetStatData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 591 · prototype

```
FFileStatData IPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212933"></a>

## IPlatformFile::FDirectoryVisitor::FDirectoryVisitor

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 597 · function

```
IPlatformFile::FDirectoryVisitor::FDirectoryVisitor(EDirectoryVisitorFlags InDirectoryVisitorFlags=EDirectoryVisitorFlags::None)
```

AST · строки 597–600

```
598 Инициализирует — : DirectoryVisitorFlags(InDirectoryVisitorFlags)
599 Пустое тело функции.
```

<a id="sym-1212934"></a>

## IPlatformFile::FDirectoryVisitor::~FDirectoryVisitor

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 602 · prototype

```
IPlatformFile::FDirectoryVisitor::~FDirectoryVisitor()
```

Явное объявление · строки 602–602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212935"></a>

## IPlatformFile::FDirectoryVisitor::ShouldVisitLeafPathname

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 609 · function

```
bool IPlatformFile::FDirectoryVisitor::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–612

```
611 Возвращает true
```

<a id="sym-1212936"></a>

## IPlatformFile::FDirectoryVisitor::Visit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 620 · prototype

```
bool IPlatformFile::FDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212937"></a>

## IPlatformFile::FDirectoryVisitor::CallShouldVisitAndVisit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 626 · prototype

```
bool IPlatformFile::FDirectoryVisitor::CallShouldVisitAndVisit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191031)

Комментарий исходника

```
Helper function for receivers of FDirectoryVisitor. Enforces the contract for whether Visit should be
called after calling ShouldVisitLeafPathName.
```

<a id="sym-1212938"></a>

## IPlatformFile::FDirectoryVisitor::IsThreadSafe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 629 · function

```
UE_FORCEINLINE_HINT bool IPlatformFile::FDirectoryVisitor::IsThreadSafe() const
```

AST · строки 629–632

```
631 Возвращает (DirectoryVisitorFlags & EDirectoryVisitorFlags::ThreadSafe) != EDirectoryVisitorFlags::None
```

<a id="sym-1212939"></a>

## IPlatformFile::FDirectoryStatVisitor::~FDirectoryStatVisitor

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 644 · prototype

```
IPlatformFile::FDirectoryStatVisitor::~FDirectoryStatVisitor()
```

Явное объявление · строки 644–644

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212940"></a>

## IPlatformFile::FDirectoryStatVisitor::ShouldVisitLeafPathname

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 651 · function

```
bool IPlatformFile::FDirectoryStatVisitor::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 651–654

```
653 Возвращает true
```

<a id="sym-1212941"></a>

## IPlatformFile::FDirectoryStatVisitor::Visit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 662 · prototype

```
bool IPlatformFile::FDirectoryStatVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212942"></a>

## IPlatformFile::FDirectoryStatVisitor::CallShouldVisitAndVisit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 668 · prototype

```
bool IPlatformFile::FDirectoryStatVisitor::CallShouldVisitAndVisit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191032)

Комментарий исходника

```
Helper function for receivers of FDirectoryStatVisitor. Enforces the contract for whether Visit should be
 called after calling ShouldVisitLeafPathName.
```

<a id="sym-1212943"></a>

## IPlatformFile::IterateDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 680 · prototype

```
bool IPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212944"></a>

## IPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 688 · prototype

```
bool IPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212945"></a>

## IPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 696 · prototype

```
bool IPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191066)

Комментарий исходника

```
Return whether FileJournal functionality is available on the current platform if VolumeName is nullptr or for
the given Volume if VolumeName is non-null. Optionally returns a user-displayable string for why it is not
available and a severity level for the reason. VolumeName may be a VolumeName as returned by
FileJournalGetVolumeName or any path to a file or directory on the Volume.
```

<a id="sym-1212946"></a>

## IPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 704 · prototype

```
uint64 IPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191067)

Комментарий исходника

```
Return the maximum size of the FileJournal for the specified VolumeName, if available, zero otherwise. Optionally returns
a user-displayable string for why the journal is not available and a severity level for the reason. VolumeName 
may be a VolumeName as returned by FileJournalGetVolumeName or any path to a file or directory on the Volume.
```

<a id="sym-1212947"></a>

## IPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 713 · prototype

```
EFileJournalResult IPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191068)

Комментарий исходника

```
Report the current end of the journal for the given volume, to be used as the StartingJournalEntry
in FileJournalGetModifiedDirectories. If !FileJournalIsAvaiable for the given volume, sets OutEntryHandle
to FileJournalEntryHandleInvalid. Returns EFileJournalResult::Success if successful, otherwise an error code
and optionally a user-displayable explanation for the error code.
```

<a id="sym-1212948"></a>

## IPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 735 · prototype

```
bool IPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191069)

Комментарий исходника

```
Iterate the given directory as with IterateDirectoryStat, but report a FFileJournalData for each 
file and directory, which notably includes the FFileJournalFileHandle for the file/directory.

The paths returned as the first argument of the visitor function are the combined paths produced
by combining the input directory with the relative path of the child file or directory.

If the FileJournal is unavailable on the current system the iteration will still succeed but the 
FFileJournalFileHandle for each child path will be set to FileJournalFileHandleInvalid.

If the FileJournal is available on the current system but not on the volume of the given directory,
it is arbitrary whether the FFileJournalFileHandle will be validly set; if not valid they will be
set to FileJournalFileHandleInvalid.

@return	false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212949"></a>

## IPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 742 · prototype

```
FFileJournalData IPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191071)

Комментарий исходника

```
Return the data for the given path as with GetStatData, but report a FFileJournalData instead, which
notably includes the FFileJournalFileHandle for the file/directory.
Check the FFileJournalData::bIsValid member before using the returned data
```

<a id="sym-1212950"></a>

## IPlatformFile::FileJournalReadModified

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 760 · prototype

```
EFileJournalResult IPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191072)

Комментарий исходника

```
Query the FileJournal to find a list of all directories on the given volume with files that have been added,
deleted, or modified in the specified time range. The beginning of the time range is specified by
JournalIdOfStartingEntry and StartingJournalEntry, which came from FileJournalGetLatestEntry or a previous
call to FileJournalReadModified. The end of the range is the latest modification on the volume. VolumeName can
be the return value from FileJournalGetVolumeName, or any path on the desired volume.

The caller must provide the mapping from FFileJournalFileHandle to DirectoryName; the FFileJournalFileHandle 
for each Directory can be found from FileJournalGetFileData or FileJournalIterateDirectory.

Modified directories are appended into OutModifiedDirectories, and the next FileJournal entry to scan is written
into OutNextJournalEntry.

Returns EFileJournalResult::Success if successful, otherwise an error code and optionally a user-displayable
explanation for the error code. In an error case, partial results may still be written into the output.
```

<a id="sym-1212951"></a>

## IPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 771 · prototype

```
FString IPlatformFile::FileJournalGetVolumeName(FStringView InPath)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191073)

Комментарий исходника

```
Return the VolumeSpecifier present in the given path. Returns empty string if path does not have a valid
volume specifier for use by the FileJournal (e.g. some platforms do not support \\paths for FileJournal).
@see FPathViews::SplitVolumeSpecifier for a more general function that can return specifiers not usable
by the FileJournal.
```

<a id="sym-1212952"></a>

## IPlatformFile::OpenAsyncRead

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 783 · prototype

```
FFileOpenAsyncResult IPlatformFile::OpenAsyncRead(const TCHAR * Filename,EOpenReadFlags Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191015)

Комментарий исходника

```
Open a file for async reading. This call does not hit the disk or block.

@param Flags		Allows specialization of the open operation, @see EReadFlags
@return	The return value will either contain the valid file handle or an error message. @see FFileOpenAsyncResult
```

<a id="sym-1212953"></a>

## IPlatformFile::OpenAsyncRead

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 791 · prototype

```
IAsyncReadFileHandle * IPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191016)

Комментарий исходника

```
Open a file for async reading. This call does not hit the disk or block.

@param Filename file to be opened
@param bAllowWrite (applies to certain platforms only) whether this file is allowed to be written to by other processes. This flag is needed to open files that are currently being written to as well.
@return Close the file by delete'ing the handle. A non-null return value does not mean the file exists, since that may not be determined yet.
```

<a id="sym-1212954"></a>

## IPlatformFile::SetAsyncMinimumPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 798 · function

```
void IPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags MinPriority)
```

AST · строки 798–800

```
799 Пустое тело функции.
```

<a id="sym-1212955"></a>

## IPlatformFile::OpenMappedEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 835 · prototype

```
FOpenMappedResult IPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191017)

Комментарий исходника

```
Open a file for async reading. This call does hit the disk; it is synchronous open.

@param Filename		File to be mapped. This doesn't actually map anything, just opens the file.
@param OpenOptions	Allows specifying map to be writable via AllowWrite or be ReadOnly by default.
@return Close the file by deleting the handle. A non-null return value does mean the file exists.
Null can be returned for many reasons even if the file exists. Perhaps this platform does not support mapped files, or this file is compressed in a pak file.
Generally you attempt to open mapped, and if that fails, then use other file operations instead.
The exact file open behavior may vary per-platform when using AllowWrite.
Prefer OpenMappedEx2 which has more consistent behavior across all supported platforms. 
OpenMappedEx is not currently deprecated so as not to change any platform specific behavior that may be implicitly relied upon.
```

<a id="sym-1212956"></a>

## IPlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 846 · prototype

```
FOpenMappedResult IPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191018)

Комментарий исходника

```
Open a file for async reading. This call does hit the disk; it is synchronous open.

@param Filename		File to be mapped. This doesn't actually map anything, just opens the file.
@param OpenOptions	Allows specifying map to be writable via OpenForWrite or be ReadOnly by default.
@return Close the file by deleting the handle. A non-null return value does mean the file exists.
Null can be returned for many reasons even if the file exists. Perhaps this platform does not support mapped files, or this file is compressed in a pak file.
Generally you attempt to open mapped, and if that fails, then use other file operations instead.
Prefer OpenMappedEx2 which has consistent behavior across all supported platforms.
```

<a id="sym-1212957"></a>

## IPlatformFile::GetTimeStampPair

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 848 · prototype

```
void IPlatformFile::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191029)

<a id="sym-1212958"></a>

## IPlatformFile::GetTimeStampLocal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 851 · prototype

```
FDateTime IPlatformFile::GetTimeStampLocal(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191030)

Комментарий исходника

```
Return the modification time of a file in the local time of the calling code (GetTimeStamp returns UTC). Returns FDateTime::MinValue() on failure *
```

<a id="sym-1212959"></a>

## IPlatformFile::IterateDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 859 · prototype

```
bool IPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191037)

Комментарий исходника

```
Call the visitor once for each file or directory in a single directory. This function does not explore subdirectories.
@param Directory		The directory to iterate the contents of.
@param Visitor		Visitor to call for each element of the directory (see FDirectoryVisitor::Visit for the signature)
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212960"></a>

## IPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 867 · prototype

```
bool IPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191038)

Комментарий исходника

```
Call the visitor once for each file or directory in a single directory. This function does not explore subdirectories.
@param Directory		The directory to iterate the contents of.
@param Visitor		Visitor to call for each element of the directory (see FDirectoryStatVisitor::Visit for the signature)
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212961"></a>

## IPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 875 · prototype

```
bool IPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191039)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories.
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212962"></a>

## IPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 883 · prototype

```
bool IPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191043)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories.
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212963"></a>

## IPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 891 · prototype

```
bool IPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,FDirectoryVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191046)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories (see FDirectoryVisitor::Visit for the signature).
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212964"></a>

## IPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 899 · prototype

```
bool IPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,FDirectoryStatVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191047)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories (see FDirectoryStatVisitor::Visit for the signature).
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1212965"></a>

## IPlatformFile::FindFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 908 · prototype

```
void IPlatformFile::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191050)

Комментарий исходника

```
Finds all the files within the given directory, with optional file extension filter
@param Directory			The directory to iterate the contents of
@param FileExtension		If FileExtension is NULL, or an empty string "" then all files are found.
							Otherwise FileExtension can be of the form .EXT or just EXT and only files with that extension will be returned.
@return FoundFiles		All the files that matched the optional FileExtension filter, or all files if none was specified.
```

<a id="sym-1212966"></a>

## IPlatformFile::FindFilesRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 917 · prototype

```
void IPlatformFile::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191051)

Комментарий исходника

```
Finds all the files within the directory tree, with optional file extension filter
@param Directory			The starting directory to iterate the contents. This function explores subdirectories
@param FileExtension		If FileExtension is NULL, or an empty string "" then all files are found.
							Otherwise FileExtension can be of the form .EXT or just EXT and only files with that extension will be returned.
@return FoundFiles		All the files that matched the optional FileExtension filter, or all files if none was specified.
```

<a id="sym-1212967"></a>

## IPlatformFile::DeleteDirectoryRecursively

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 924 · prototype

```
bool IPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191052)

Комментарий исходника

```
Delete all files and subdirectories in a directory, then delete the directory itself
@param Directory		The directory to delete.
@return				true if the directory was deleted or did not exist.
```

<a id="sym-1212968"></a>

## IPlatformFile::CreateDirectoryTree

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 927 · prototype

```
bool IPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191062)

Комментарий исходника

```
Create a directory, including any parent directories and return true if the directory was created or already existed. *
```

<a id="sym-1212969"></a>

## IPlatformFile::CopyFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 937 · prototype

```
bool IPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191055)

Комментарий исходника

```
Copy a file. This will fail if the destination file already exists.
@param To				File to copy to.
@param From				File to copy from.
@param ReadFlags			Source file read options.
@param WriteFlags		Destination file write options.
@return					true if the file was copied successfully.
```

<a id="sym-1212970"></a>

## IPlatformFile::CopyDirectoryTree

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 946 · prototype

```
bool IPlatformFile::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191056)

Комментарий исходника

```
Copy a file or a hierarchy of files (directory).
@param DestinationDirectory			Target path (either absolute or relative) to copy to - always a directory! (e.g. "/home/dest/").
@param Source						Source file (or directory) to copy (e.g. "/home/source/stuff").
@param bOverwriteAllExisting			Whether to overwrite everything that exists at target
@return								true if operation completed successfully.
```

<a id="sym-1212971"></a>

## IPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 955 · prototype

```
FString IPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191059)

Комментарий исходника

```
Converts passed in filename to use an absolute path (for reading).

@param	Filename	filename to convert to use an absolute path, safe to pass in already using absolute path

@return	filename using absolute path
```

<a id="sym-1212972"></a>

## IPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 964 · prototype

```
FString IPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191060)

Комментарий исходника

```
Converts passed in filename to use an absolute path (for writing)

@param	Filename	filename to convert to use an absolute path, safe to pass in already using absolute path

@return	filename using absolute path
```

<a id="sym-1212973"></a>

## IPlatformFile::IFileServerMessageHandler::~IFileServerMessageHandler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 972 · prototype

```
IPlatformFile::IFileServerMessageHandler::~IFileServerMessageHandler()
```

Явное объявление · строки 972–972

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1212974"></a>

## IPlatformFile::IFileServerMessageHandler::FillPayload

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 975 · prototype

```
void IPlatformFile::IFileServerMessageHandler::FillPayload(FArchive & Payload)
```

Явное объявление · строки 975–975

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212975"></a>

## IPlatformFile::IFileServerMessageHandler::ProcessResponse

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 978 · prototype

```
void IPlatformFile::IFileServerMessageHandler::ProcessResponse(FArchive & Response)
```

Явное объявление · строки 978–978

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212976"></a>

## IPlatformFile::SendMessageToServer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 989 · function

```
bool IPlatformFile::SendMessageToServer(const TCHAR * Message,IFileServerMessageHandler * Handler)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 989–993

```
992 Возвращает false
```

<a id="sym-1212977"></a>

## IPlatformFile::DoesCreatePublicFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1000 · function

```
bool IPlatformFile::DoesCreatePublicFiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1000–1003

```
1002 Возвращает false
```

<a id="sym-1212978"></a>

## IPlatformFile::SetCreatePublicFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1010 · function

```
void IPlatformFile::SetCreatePublicFiles(bool bCreatePublicFiles)
```

AST · строки 1010–1012

```
1011 Пустое тело функции.
```

<a id="sym-1212979"></a>

## IPlatformFile::GetAllowedBytesToWriteThrottledStorage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1024 · function

```
int64 IPlatformFile::GetAllowedBytesToWriteThrottledStorage(const TCHAR * DestinationPath=nullptr)
```

AST · строки 1024–1027

```
1026 Возвращает INT64_MAX
```

<a id="sym-1212980"></a>

## IWrappedFileHandle::SetLowerLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1033 · prototype

```
void IWrappedFileHandle::SetLowerLevel(IFileHandle * LowerLevelHandle)
```

Явное объявление · строки 1033–1033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212981"></a>

## IPhysicalPlatformFile::ShouldBeUsed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1043 · function

```
bool IPhysicalPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1043–1046

```
1045 Возвращает true
```

<a id="sym-1212982"></a>

## IPhysicalPlatformFile::Initialize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1047 · prototype

```
bool IPhysicalPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191074)

<a id="sym-1212983"></a>

## IPhysicalPlatformFile::GetLowerLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1048 · function

```
IPlatformFile * IPhysicalPlatformFile::GetLowerLevel()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1048–1051

```
1050 Возвращает nullptr
```

<a id="sym-1212984"></a>

## IPhysicalPlatformFile::SetLowerLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1052 · function

```
void IPhysicalPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1055

```
1054 Вызывает check(false)
```

<a id="sym-1212985"></a>

## IPhysicalPlatformFile::GetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1056 · function

```
const TCHAR * IPhysicalPlatformFile::GetName() const
```

Возвращает результат IPlatformFile::GetPhysicalTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1059

```
1058 Возвращает IPlatformFile::GetPhysicalTypeName()
```

<a id="sym-1212986"></a>

## IPakFile::PakGetPakFilename

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1067 · prototype

```
const FString & IPakFile::PakGetPakFilename() const
```

Явное объявление · строки 1067–1067

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212987"></a>

## IPakFile::PakContains

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1072 · prototype

```
bool IPakFile::PakContains(const FString & Filename) const
```

Явное объявление · строки 1072–1072

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212988"></a>

## IPakFile::PakGetPakchunkIndex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1073 · prototype

```
int32 IPakFile::PakGetPakchunkIndex() const
```

Явное объявление · строки 1073–1073

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212989"></a>

## IPakFile::PakVisitPrunedFilenames

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1078 · prototype

```
void IPakFile::PakVisitPrunedFilenames(IPlatformFile::FDirectoryVisitor & Visitor) const
```

Явное объявление · строки 1078–1078

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212990"></a>

## IPakFile::PakGetMountPoint

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1079 · prototype

```
const FString & IPakFile::PakGetMountPoint() const
```

Явное объявление · строки 1079–1079

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212991"></a>

## IPakFile::GetNumFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1081 · prototype

```
int32 IPakFile::GetNumFiles() const
```

Явное объявление · строки 1081–1081

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1212992"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1097 · prototype

```
ENUM_CLASS_FLAGS(FPakMountOptions::EMountFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212993"></a>

## GetTypeHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1099 · function

```
uint32 GetTypeHash(const FFileJournalFileHandle & A)
```

AST · строки 1099–1109

```
1101 Объявляет — constexpr uint32 Mult = 103;
1102 Объявляет — uint32 Hash = 0;
1103 Объявляет — const uint8* EndA = reinterpret_cast<const uint8*>(&A) + sizeof(FFileJournalFileHandle);
1104 Цикл — for (const uint8* PA = reinterpret_cast<const uint8*>(&A); PA < EndA; ++PA)
1106   Записывает в Hash значение Hash * Mult + *PA
1108 Возвращает Hash
```

<a id="sym-1212994"></a>

## FFileJournalFileHandle::operator ==

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1111 · function

```
bool FFileJournalFileHandle::operator ==(const FFileJournalFileHandle & Other) const
```

AST · строки 1111–1114

```
1113 Возвращает 0 == FPlatformMemory::Memcmp(this, &Other, sizeof(FFileJournalFileHandle))
```

<a id="sym-1212995"></a>

## FFileJournalFileHandle::operator !=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1116 · function

```
bool FFileJournalFileHandle::operator !=(const FFileJournalFileHandle & Other) const
```

AST · строки 1116–1119

```
1118 Возвращает 0 != FPlatformMemory::Memcmp(this, &Other, sizeof(FFileJournalFileHandle))
```

<a id="sym-1212996"></a>

## FFileJournalData::FFileJournalData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1121 · function

```
FFileJournalData::FFileJournalData()
```

AST · строки 1121–1127

```
1122 Инициализирует — : bIsValid(false) , bIsDirectory(false) , bIsReparsePoint(false) , bIsReadOnly(false)
1126 Пустое тело функции.
```

<a id="sym-1212997"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1129 · prototype

```
ENUM_CLASS_FLAGS(IPlatformFile::EOpenReadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212998"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1130 · prototype

```
ENUM_CLASS_FLAGS(IPlatformFile::EOpenWriteFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1212999"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformFile.h, строка 1131 · prototype

```
ENUM_CLASS_FLAGS(IPlatformFile::EOpenMappedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1213000"></a>

## IPlatformHostCommunication::Initialize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 38 · prototype

```
void IPlatformHostCommunication::Initialize()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

