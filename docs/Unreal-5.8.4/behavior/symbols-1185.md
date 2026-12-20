# Записи 1184001–1185000

[По модулям](README.md) · [Предыдущий том](symbols-1184.md) · [Следующий том](symbols-1186.md)

<a id="sym-1184001"></a>

## AutoRTFM::FHitSet::FIterator::SkipEmpty

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 221 · function

```
void AutoRTFM::FHitSet::FIterator::SkipEmpty()
```

AST · строки 221–228

```
223 Цикл с условием — while (EntriesRemaining > 0 && *Ptr == 0)
225   Операция — EntriesRemaining--
226   Операция — Ptr++
```

<a id="sym-1184002"></a>

## AutoRTFM::FHitSet::begin

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 234 · function

```
FIterator AutoRTFM::FHitSet::begin() const
```

AST · строки 234–237

```
236 Возвращает FIterator(Payload, Capacity())
```

<a id="sym-1184003"></a>

## AutoRTFM::FHitSet::end

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 238 · function

```
FIterator AutoRTFM::FHitSet::end() const
```

AST · строки 238–241

```
240 Возвращает FIterator(Payload + Capacity(), 0)
```

<a id="sym-1184004"></a>

## AutoRTFM::FHitSet::Capacity

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 249 · function

```
UE_AUTORTFM_FORCEINLINE uint64_t AutoRTFM::FHitSet::Capacity() const
```

AST · строки 249–253

```
251 Вызывает UE_AUTORTFM_ASSUME(SixtyFourMinusLogCapacity < 64)
252 Возвращает static_cast<uint64_t>(1) << (64 - SixtyFourMinusLogCapacity)
```

<a id="sym-1184005"></a>

## AutoRTFM::FHitSet::IncreaseCapacity

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 255 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FHitSet::IncreaseCapacity()
```

AST · строки 255–263

```
259 Обновляет SixtyFourMinusLogCapacity операцией -= с 1
262 Вызывает AUTORTFM_ASSERT(0 != SixtyFourMinusLogCapacity)
```

<a id="sym-1184006"></a>

## AutoRTFM::FHitSet::Resize

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 265 · function

```
bool AutoRTFM::FHitSet::Resize()
```

AST · строки 265–329

```
267 Объявляет — const uint64_t OldCapacity = Capacity();
269 Если (OldCapacity >= MaxCapacity)
271   Возвращает false
274 Объявляет — uintptr_t* const OldPayload = Payload;
275 Объявляет — const uint64_t OldCount = Count;
276 Объявляет — size_t OldPayloadSize = Capacity() * sizeof(uintptr_t);
278 Цикл с условием — while (true)
280   Объявляет — bool bNeedAnotherResize = false;
282   Записывает в Count значение 0
284   Вызывает IncreaseCapacity()
286   Объявляет — size_t const NewPayloadSize = Capacity() * sizeof(uintptr_t);
287   Записывает в Payload значение static_cast<uintptr_t*>(FAllocator::AllocateZeroed(NewPayloadSize, alignof(uintptr_t)))
288   Вызывает AUTORTFM_ASSERT(nullptr != Payload)
291   Цикл — for (size_t I = 0; I < OldCapacity; I++)
294     Если (0 == OldPayload[I])
296       Переходит к следующей итерации — continue;
299     Объявляет — const EInsertResult Result = InsertNoResize(OldPayload[I]);
301     Если (EInsertResult::NotInserted == Result)
303       Записывает в bNeedAnotherResize значение true
304       Выходит из ближайшего цикла или switch — break;
306     Иначе
308       Вызывает AUTORTFM_ASSERT(EInsertResult::Inserted == Result)
312   Если (bNeedAnotherResize)
314     Вызывает FAllocator::Free(Payload, NewPayloadSize)
315     Переходит к следующей итерации — continue;
318   Выходит из ближайшего цикла или switch — break;
321 Вызывает AUTORTFM_ASSERT(OldCount == Count)
323 Если (OldPayload != SmallPayload)
325   Вызывает FAllocator::Free(OldPayload, OldPayloadSize)
328 Возвращает true
```

<a id="sym-1184007"></a>

## AutoRTFM::FHitSet::FibonacciHash

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 331 · function

```
UE_AUTORTFM_FORCEINLINE uintptr_t AutoRTFM::FHitSet::FibonacciHash(const uintptr_t Hashee) const
```

AST · строки 331–335

```
333 Объявляет — constexpr uintptr_t Fibonacci = 0x9E3779B97F4A7C15;
334 Возвращает (Hashee * Fibonacci) >> SixtyFourMinusLogCapacity
```

<a id="sym-1184008"></a>

## AutoRTFM::FHitSet::TryInsertAtIndex

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 337 · function

```
UE_AUTORTFM_FORCEINLINE EInsertResult AutoRTFM::FHitSet::TryInsertAtIndex(const uintptr_t Raw,const uintptr_t I)
```

AST · строки 337–354

```
340 Если (0 == Payload[I])
342   Записывает в Payload[I] значение Raw
343   Операция — Count++
344   Возвращает EInsertResult::Inserted
348 Если (Raw == Payload[I])
350   Возвращает EInsertResult::Exists
353 Возвращает EInsertResult::NotInserted
```

<a id="sym-1184009"></a>

## AutoRTFM::FHitSet::InsertNoResize

Source/Runtime/AutoRTFM/Private/HitSet.h, строка 358 · function

```
UE_AUTORTFM_FORCEINLINE EInsertResult AutoRTFM::FHitSet::InsertNoResize(const uintptr_t Raw)
```

AST · строки 358–402

```
360 Вызывает AUTORTFM_ASSERT_DEBUG(Raw != 0)
362 Объявляет — const uintptr_t Hash = FibonacciHash(Raw);
367 Объявляет — const uintptr_t I = Hash;
369 Объявляет — const EInsertResult R = TryInsertAtIndex(Raw, I);
371 Если (EInsertResult::NotInserted != R)
373   Возвращает R
379 Объявляет — const uintptr_t Mask = Capacity() - 1;
383 Ветка препроцессора — #ifdef __clang__
384   Операция — #pragma clang loop unroll(disable)
386 Цикл — for (uint8_t D = 1; D < LinearProbeDepth; D++)
389   Объявляет — const uintptr_t I = (Hash + D) & Mask;
391   Объявляет — const EInsertResult R = TryInsertAtIndex(Raw, I);
393   Если (EInsertResult::NotInserted != R)
395     Возвращает R
401 Возвращает EInsertResult::NotInserted
```

<a id="sym-1184010"></a>

## AutoRTFM::FInterval::FInterval

Source/Runtime/AutoRTFM/Private/Interval.h, строка 17 · prototype

```
AutoRTFM::FInterval::FInterval()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184011"></a>

## AutoRTFM::FInterval::FInterval

Source/Runtime/AutoRTFM/Private/Interval.h, строка 20 · function

```
AutoRTFM::FInterval::FInterval(uintptr_t Start,uintptr_t End)
```

AST · строки 20–20

```
20 Инициализирует — : Start{Start}, End{End}
20 Пустое тело функции.
```

<a id="sym-1184012"></a>

## AutoRTFM::FInterval::FInterval

Source/Runtime/AutoRTFM/Private/Interval.h, строка 23 · function

```
AutoRTFM::FInterval::FInterval(const void * const Address,const size_t Size)
```

AST · строки 23–27

```
24 Инициализирует — : Start(reinterpret_cast<uintptr_t>(Address)) , End(reinterpret_cast<uintptr_t>(Address) + Size)
26 Пустое тело функции.
```

<a id="sym-1184013"></a>

## AutoRTFM::FInterval::Size

Source/Runtime/AutoRTFM/Private/Interval.h, строка 30 · function

```
size_t AutoRTFM::FInterval::Size() const
```

AST · строки 30–33

```
32 Возвращает End - Start
```

<a id="sym-1184014"></a>

## AutoRTFM::FInterval::operator <

Source/Runtime/AutoRTFM/Private/Interval.h, строка 36 · function

```
bool AutoRTFM::FInterval::operator <(const FInterval & Other) const
```

Результат определяет оператор < для левого операнда Start и правого операнда Other.Start.

AST · строки 36–39

```
38 Возвращает Start < Other.Start
```

<a id="sym-1184015"></a>

## AutoRTFM::TIntervalTree::TIntervalTree

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 33 · prototype

```
AutoRTFM::TIntervalTree::TIntervalTree()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184016"></a>

## AutoRTFM::TIntervalTree::TIntervalTree

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 35 · prototype

```
AutoRTFM::TIntervalTree::TIntervalTree(const TIntervalTree &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184017"></a>

## AutoRTFM::TIntervalTree::operator =

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 36 · prototype

```
TIntervalTree & AutoRTFM::TIntervalTree::operator =(const TIntervalTree &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184018"></a>

## AutoRTFM::TIntervalTree::Insert

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 42 · function

```
void AutoRTFM::TIntervalTree::Insert(const void * const Address,const size_t Size,DataType && Data)
```

AST · строки 42–45

```
44 Вызывает Insert(FInterval{Address, Size}, std::move(Data))
```

<a id="sym-1184019"></a>

## AutoRTFM::TIntervalTree::Insert

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 51 · function

```
void AutoRTFM::TIntervalTree::Insert(const void * const Address,const size_t Size,const DataType & Data)
```

Передаёт управление Insert с аргументами FInterval{Address, Size}, Data. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Insert(FInterval{Address, Size}, Data)
```

<a id="sym-1184020"></a>

## AutoRTFM::TIntervalTree::IsEmpty

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 57 · function

```
bool AutoRTFM::TIntervalTree::IsEmpty() const
```

Результат определяет оператор == для левого операнда InvalidNode и правого операнда Root.

AST · строки 57–60

```
59 Возвращает InvalidNode == Root
```

<a id="sym-1184021"></a>

## AutoRTFM::TIntervalTree::Reset

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 63 · function

```
void AutoRTFM::TIntervalTree::Reset()
```

AST · строки 63–67

```
65 Записывает в Root значение InvalidNode
66 Вызывает Nodes.Reset()
```

<a id="sym-1184022"></a>

## AutoRTFM::TIntervalTree::Merge

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 72 · function

```
void AutoRTFM::TIntervalTree::Merge(const TIntervalTree & Other)
```

AST · строки 72–103

```
74 Если (Other.IsEmpty())
76   Завершает вызов без значения
79 Объявляет — TStack<NodeIndex, 32, Allocator, EContainerValidation::Disabled> ToProcess;
81 Вызывает ToProcess.Push(Other.Root)
83 Тело цикла — do
85   Объявляет — const NodeIndex Current = ToProcess.Back();
86   Вызывает ToProcess.Pop()
88   Вызывает Insert(Other.Nodes.Interval(Current), Other.Nodes.Data(Current))
90   Объявляет — const NodeIndex Left = Other.Nodes.Left(Current);
91   Объявляет — const NodeIndex Right = Other.Nodes.Right(Current);
93   Если (InvalidNode != Left)
95     Вызывает ToProcess.Push(Left)
98   Если (InvalidNode != Right)
100     Вызывает ToProcess.Push(Right)
83 Условие продолжения — (!ToProcess.IsEmpty())
```

<a id="sym-1184023"></a>

## AutoRTFM::TIntervalTree::FIterator::FIterator

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 115 · prototype

```
AutoRTFM::TIntervalTree::FIterator::FIterator(const FIterator &)
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184024"></a>

## AutoRTFM::TIntervalTree::FIterator::operator =

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 116 · prototype

```
FIterator & AutoRTFM::TIntervalTree::FIterator::operator =(const FIterator &)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184025"></a>

## AutoRTFM::TIntervalTree::FIterator::operator *

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 118 · function

```
FIntervalAndData AutoRTFM::TIntervalTree::FIterator::operator *() const
```

AST · строки 118–121

```
120 Возвращает {.Interval = Tree->Nodes.Interval(Node), .Data = Tree->Nodes.Data(Node)}
```

<a id="sym-1184026"></a>

## AutoRTFM::TIntervalTree::FIterator::operator ++

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 123 · function

```
FIterator & AutoRTFM::TIntervalTree::FIterator::operator ++()
```

Границы Ctags · строки 123–127

```
125 Записывает в Node значение Tree->Next(Node)
126 Возвращает *this
```

<a id="sym-1184027"></a>

## AutoRTFM::TIntervalTree::FIterator::operator ==

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 129 · prototype

```
bool AutoRTFM::TIntervalTree::FIterator::operator ==(const FIterator & Other) const
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184028"></a>

## AutoRTFM::TIntervalTree::FIterator::FIterator

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 133 · function

```
AutoRTFM::TIntervalTree::FIterator::FIterator(TIntervalTree const * Tree,NodeIndex Node)
```

AST · строки 133–133

```
133 Инициализирует — : Tree{Tree}, Node{Node}
133 Пустое тело функции.
```

<a id="sym-1184029"></a>

## AutoRTFM::TIntervalTree::begin

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 139 · function

```
FIterator AutoRTFM::TIntervalTree::begin() const
```

AST · строки 139–142

```
141 Возвращает FIterator(this, Root == InvalidNode ? InvalidNode : LeftMostDescendant(Root))
```

<a id="sym-1184030"></a>

## AutoRTFM::TIntervalTree::end

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 145 · function

```
FIterator AutoRTFM::TIntervalTree::end() const
```

Возвращает результат FIterator с аргументами this, InvalidNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FIterator(this, InvalidNode)
```

<a id="sym-1184031"></a>

## AutoRTFM::TIntervalTree::FOverlapRange::begin

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 155 · function

```
FIterator AutoRTFM::TIntervalTree::FOverlapRange::begin() const
```

AST · строки 155–158

```
157 Возвращает Begin
```

<a id="sym-1184032"></a>

## AutoRTFM::TIntervalTree::FOverlapRange::end

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 159 · function

```
FIterator AutoRTFM::TIntervalTree::FOverlapRange::end() const
```

AST · строки 159–162

```
161 Возвращает End
```

<a id="sym-1184033"></a>

## AutoRTFM::TIntervalTree::Overlaps

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 168 · function

```
UE_AUTORTFM_FORCENOINLINE bool AutoRTFM::TIntervalTree::Overlaps(const void * const Address,const size_t Size) const
```

AST · строки 168–207

```
170 Если (InvalidNode == Root)
172   Возвращает false
175 Объявляет — const uintptr_t QueryStart = reinterpret_cast<uintptr_t>(Address);
176 Объявляет — const uintptr_t QueryEnd = QueryStart + Size;
178 Объявляет — const FInterval* const Intervals = Nodes.Ptrs.Interval;
179 Объявляет — const NodeIndex* const Lefts = Nodes.Ptrs.Left;
180 Объявляет — const NodeIndex* const Rights = Nodes.Ptrs.Right;
182 Объявляет — NodeIndex LowerBoundNode = InvalidNode;
183 Объявляет — NodeIndex PredecessorNode = InvalidNode;
185 Объявляет — NodeIndex Current = Root;
186 Цикл с условием — while (Current != InvalidNode)
188   Если (Intervals[Current].Start >= QueryStart)
190     Записывает в LowerBoundNode значение Current
191     Записывает в Current значение Lefts[Current]
193   Иначе
195     Записывает в PredecessorNode значение Current
196     Записывает в Current значение Rights[Current]
201 Если (AUTORTFM_UNLIKELY(PredecessorNode != InvalidNode && Intervals[PredecessorNode].End > QueryStart))
203   Возвращает true
206 Возвращает AUTORTFM_UNLIKELY(LowerBoundNode != InvalidNode && Intervals[LowerBoundNode].Start < QueryEnd)
```

<a id="sym-1184034"></a>

## AutoRTFM::TIntervalTree::Get

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 211 · function

```
UE_AUTORTFM_FORCENOINLINE FOverlapRange AutoRTFM::TIntervalTree::Get(const void * const Address,const size_t Size) const
```

AST · строки 211–257

```
213 Если (AUTORTFM_UNLIKELY(InvalidNode == Root))
215   Возвращает {end(), end()}
218 Объявляет — const uintptr_t QueryStart = reinterpret_cast<uintptr_t>(Address);
219 Объявляет — const uintptr_t QueryEnd = QueryStart + Size;
221 Объявляет — const FInterval* const Intervals = Nodes.Ptrs.Interval;
222 Объявляет — const NodeIndex* const Lefts = Nodes.Ptrs.Left;
223 Объявляет — const NodeIndex* const Rights = Nodes.Ptrs.Right;
225 Объявляет — NodeIndex LowerBoundNode = InvalidNode;
226 Объявляет — NodeIndex PredecessorNode = InvalidNode;
228 Объявляет — NodeIndex Current = Root;
229 Цикл с условием — while (Current != InvalidNode)
231   Если (Intervals[Current].Start >= QueryStart)
233     Записывает в LowerBoundNode значение Current
234     Записывает в Current значение Lefts[Current]
236   Иначе
238     Записывает в PredecessorNode значение Current
239     Записывает в Current значение Rights[Current]
244 Объявляет — NodeIndex BeginNode = LowerBoundNode;
245 Если (PredecessorNode != InvalidNode && Intervals[PredecessorNode].End > QueryStart)
247   Записывает в BeginNode значение PredecessorNode
250 Если (BeginNode == InvalidNode || Intervals[BeginNode].Start >= QueryEnd)
252   Возвращает {end(), end()}
255 Объявляет — const NodeIndex EndNode = LowerBound(QueryEnd);
256 Возвращает {FIterator(this, BeginNode), FIterator(this, EndNode)}
```

<a id="sym-1184035"></a>

## AutoRTFM::TIntervalTree::FNodes::FNodes

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 300 · prototype

```
AutoRTFM::TIntervalTree::FNodes::FNodes()
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184036"></a>

## AutoRTFM::TIntervalTree::FNodes::~FNodes

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 302 · function

```
AutoRTFM::TIntervalTree::FNodes::~FNodes()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает Reset()
```

<a id="sym-1184037"></a>

## AutoRTFM::TIntervalTree::FNodes::Reset

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 308 · function

```
void AutoRTFM::TIntervalTree::FNodes::Reset()
```

AST · строки 308–322

```
310 Цикл — for (size_t I = 0; I < Count; I++)
312   Вызывает Ptrs.Data[I].~DataType()
315 Записывает в Ptrs значение {}
316 Записывает в Count значение 0
317 Записывает в Capacity значение 0
319 Вызывает Allocator::Free(Memory, MemorySizeInBytes)
320 Записывает в Memory значение nullptr
321 Записывает в MemorySizeInBytes значение 0
```

<a id="sym-1184038"></a>

## AutoRTFM::TIntervalTree::FNodes::Push

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 326 · function

```
NodeIndex AutoRTFM::TIntervalTree::FNodes::Push(FNode Node)
```

AST · строки 326–341

```
328 Если (Count >= Capacity)
330   Вызывает Resize(std::max(Capacity * 2, InitialCapacity))
333 Записывает в Ptrs.Interval[Count] значение Node.Interval
334 Записывает в Ptrs.Left[Count] значение Node.Left
335 Записывает в Ptrs.Right[Count] значение Node.Right
336 Записывает в Ptrs.Parent[Count] значение Node.Parent
337 Вызывает SetColor(Count, Node.Color)
338 Операция — new (&Ptrs.Data[Count]) DataType(std::move(Node.Data))
340 Возвращает static_cast<NodeIndex>(Count++)
```

<a id="sym-1184039"></a>

## AutoRTFM::TIntervalTree::FNodes::Interval

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 343 · function

```
FInterval & AutoRTFM::TIntervalTree::FNodes::Interval(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Interval значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Interval.

Границы Ctags · строки 343–346

```
345 Возвращает Ptrs.Interval[Index]
```

<a id="sym-1184040"></a>

## AutoRTFM::TIntervalTree::FNodes::Interval

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 347 · function

```
const FInterval & AutoRTFM::TIntervalTree::FNodes::Interval(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Interval значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Interval.

Границы Ctags · строки 347–350

```
349 Возвращает Ptrs.Interval[Index]
```

<a id="sym-1184041"></a>

## AutoRTFM::TIntervalTree::FNodes::Left

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 351 · function

```
NodeIndex & AutoRTFM::TIntervalTree::FNodes::Left(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Left значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Left.

Границы Ctags · строки 351–354

```
353 Возвращает Ptrs.Left[Index]
```

<a id="sym-1184042"></a>

## AutoRTFM::TIntervalTree::FNodes::Left

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 355 · function

```
const NodeIndex & AutoRTFM::TIntervalTree::FNodes::Left(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Left значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Left.

Границы Ctags · строки 355–358

```
357 Возвращает Ptrs.Left[Index]
```

<a id="sym-1184043"></a>

## AutoRTFM::TIntervalTree::FNodes::Right

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 359 · function

```
NodeIndex & AutoRTFM::TIntervalTree::FNodes::Right(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Right значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Right.

Границы Ctags · строки 359–362

```
361 Возвращает Ptrs.Right[Index]
```

<a id="sym-1184044"></a>

## AutoRTFM::TIntervalTree::FNodes::Right

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 363 · function

```
const NodeIndex & AutoRTFM::TIntervalTree::FNodes::Right(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Right значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Right.

Границы Ctags · строки 363–366

```
365 Возвращает Ptrs.Right[Index]
```

<a id="sym-1184045"></a>

## AutoRTFM::TIntervalTree::FNodes::Parent

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 367 · function

```
NodeIndex & AutoRTFM::TIntervalTree::FNodes::Parent(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Parent значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Parent.

Границы Ctags · строки 367–370

```
369 Возвращает Ptrs.Parent[Index]
```

<a id="sym-1184046"></a>

## AutoRTFM::TIntervalTree::FNodes::Parent

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 371 · function

```
const NodeIndex & AutoRTFM::TIntervalTree::FNodes::Parent(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Parent значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Parent.

Границы Ctags · строки 371–374

```
373 Возвращает Ptrs.Parent[Index]
```

<a id="sym-1184047"></a>

## AutoRTFM::TIntervalTree::FNodes::Data

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 375 · function

```
DataType & AutoRTFM::TIntervalTree::FNodes::Data(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Data.

Границы Ctags · строки 375–378

```
377 Возвращает Ptrs.Data[Index]
```

<a id="sym-1184048"></a>

## AutoRTFM::TIntervalTree::FNodes::Data

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 379 · function

```
const DataType & AutoRTFM::TIntervalTree::FNodes::Data(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Data.

Границы Ctags · строки 379–382

```
381 Возвращает Ptrs.Data[Index]
```

<a id="sym-1184049"></a>

## AutoRTFM::TIntervalTree::FNodes::SetColor

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 384 · function

```
void AutoRTFM::TIntervalTree::FNodes::SetColor(NodeIndex Index,EColor Color)
```

AST · строки 384–396

```
386 Объявляет — ColorWord const Bit = static_cast<ColorWord>(1) << (Index & (NumColorWordBits - 1));
387 Объявляет — ColorWord& Word = Ptrs.Color[Index / NumColorWordBits];
388 Если (Color == EColor::Black)
390   Обновляет Word операцией |= с Bit
392 Иначе
394   Обновляет Word операцией &= с ~Bit
```

<a id="sym-1184050"></a>

## AutoRTFM::TIntervalTree::FNodes::Color

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 398 · function

```
EColor AutoRTFM::TIntervalTree::FNodes::Color(NodeIndex Index) const
```

AST · строки 398–403

```
400 Объявляет — ColorWord const Bit = static_cast<ColorWord>(1) << (Index & (NumColorWordBits - 1));
401 Объявляет — const ColorWord Word = Ptrs.Color[Index / NumColorWordBits];
402 Возвращает (Word & Bit) ? EColor::Black : EColor::Red
```

<a id="sym-1184051"></a>

## AutoRTFM::TIntervalTree::FNodes::FNodes

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 409 · prototype

```
AutoRTFM::TIntervalTree::FNodes::FNodes(const FNodes &)
```

Явное объявление · строки 409–409

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184052"></a>

## AutoRTFM::TIntervalTree::FNodes::operator =

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 410 · prototype

```
FNodes & AutoRTFM::TIntervalTree::FNodes::operator =(const FNodes &)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184053"></a>

## AutoRTFM::TIntervalTree::FNodes::Resize

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 412 · function

```
void AutoRTFM::TIntervalTree::FNodes::Resize(NodeIndex NewCapacity)
```

AST · строки 412–455

```
414 Объявляет — size_t TotalSize = 0;
415 Объявляет — size_t const IntervalOffset = SubAllocate<FInterval>(TotalSize, NewCapacity);
416 Объявляет — size_t const LeftOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
417 Объявляет — size_t const RightOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
418 Объявляет — size_t const ParentOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
419 Объявляет — size_t const ColorOffset = SubAllocate<ColorWord>(TotalSize, NumColorWords(NewCapacity));
420 Объявляет — size_t const DataOffset = SubAllocate<DataType>(TotalSize, NewCapacity);
421 Объявляет — auto* const NewMemory = reinterpret_cast<std::byte*>(Allocator::Allocate(TotalSize, alignof(FNode)));
422 Объявляет — auto* const NewInterval = std::launder(reinterpret_cast<FInterval*>(NewMemory + IntervalOffset));
423 Объявляет — auto* const NewLeft = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + LeftOffset));
424 Объявляет — auto* const NewRight = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + RightOffset));
425 Объявляет — auto* const NewParent = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + ParentOffset));
426 Объявляет — auto* const NewColor = std::launder(reinterpret_cast<ColorWord*>(NewMemory + ColorOffset));
427 Объявляет — auto* const NewData = std::launder(reinterpret_cast<DataType*>(NewMemory + DataOffset));
428 Если (size_t const NumToCopy = std::min(Count, NewCapacity))
430   Вызывает memcpy(NewInterval, Ptrs.Interval, sizeof(FInterval) * NumToCopy)
431   Вызывает memcpy(NewLeft, Ptrs.Left, sizeof(NodeIndex) * NumToCopy)
432   Вызывает memcpy(NewRight, Ptrs.Right, sizeof(NodeIndex) * NumToCopy)
433   Вызывает memcpy(NewParent, Ptrs.Parent, sizeof(NodeIndex) * NumToCopy)
434   Вызывает memcpy(NewColor, Ptrs.Color, sizeof(ColorWord) * NumColorWords(NumToCopy))
436   Цикл — for (size_t I = 0; I < NumToCopy; I++)
438     Операция — new (&NewData[I]) DataType(std::move(Ptrs.Data[I]))
439     Вызывает Ptrs.Data[I].~DataType()
443 Вызывает Allocator::Free(Memory, MemorySizeInBytes)
445 Записывает в Ptrs.Interval значение NewInterval
446 Записывает в Ptrs.Left значение NewLeft
447 Записывает в Ptrs.Right значение NewRight
448 Записывает в Ptrs.Parent значение NewParent
449 Записывает в Ptrs.Color значение NewColor
450 Записывает в Ptrs.Data значение NewData
452 Записывает в Capacity значение NewCapacity
453 Записывает в Memory значение NewMemory
454 Записывает в MemorySizeInBytes значение TotalSize
```

<a id="sym-1184054"></a>

## AutoRTFM::TIntervalTree::FNodes::SubAllocate

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 458 · function

```
size_t AutoRTFM::TIntervalTree::FNodes::SubAllocate(size_t & Offset,size_t Count)
```

AST · строки 458–463

```
460 Объявляет — size_t Base = AlignUp(Offset, alignof(T));
461 Записывает в Offset значение Base + sizeof(T) * Count
462 Возвращает Base
```

<a id="sym-1184055"></a>

## AutoRTFM::TIntervalTree::FNodes::NumColorWords

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 465 · function

```
size_t AutoRTFM::TIntervalTree::FNodes::NumColorWords(size_t Count)
```

AST · строки 465–468

```
467 Возвращает (Count + NumColorWordBits - 1) / NumColorWordBits
```

<a id="sym-1184056"></a>

## AutoRTFM::TIntervalTree::Next

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 475 · function

```
NodeIndex AutoRTFM::TIntervalTree::Next(NodeIndex Node) const
```

AST · строки 475–495

```
479 Если (NodeIndex Right = Nodes.Right(Node); Right != InvalidNode)
481   Возвращает LeftMostDescendant(Right)
485 Цикл — for (NodeIndex Parent = Nodes.Parent(Node); Parent != InvalidNode; Parent = Nodes.Parent(Node))
487   Если (Nodes.Left(Parent) == Node)
489     Возвращает Parent
491   Записывает в Node значение Parent
494 Возвращает InvalidNode
```

<a id="sym-1184057"></a>

## AutoRTFM::TIntervalTree::LeftMostDescendant

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 498 · function

```
NodeIndex AutoRTFM::TIntervalTree::LeftMostDescendant(NodeIndex Node) const
```

AST · строки 498–505

```
500 Цикл — for (NodeIndex Left = Nodes.Left(Node); Left != InvalidNode; Left = Nodes.Left(Node))
502   Записывает в Node значение Left
504 Возвращает Node
```

<a id="sym-1184058"></a>

## AutoRTFM::TIntervalTree::Predecessor

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 508 · function

```
NodeIndex AutoRTFM::TIntervalTree::Predecessor(uintptr_t SearchStart) const
```

AST · строки 508–525

```
510 Объявляет — NodeIndex Result = InvalidNode;
511 Объявляет — NodeIndex Current = Root;
512 Цикл с условием — while (Current != InvalidNode)
514   Если (Nodes.Interval(Current).Start < SearchStart)
516     Записывает в Result значение Current
517     Записывает в Current значение Nodes.Right(Current)
519   Иначе
521     Записывает в Current значение Nodes.Left(Current)
524 Возвращает Result
```

<a id="sym-1184059"></a>

## AutoRTFM::TIntervalTree::LowerBound

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 528 · function

```
NodeIndex AutoRTFM::TIntervalTree::LowerBound(uintptr_t SearchStart) const
```

AST · строки 528–545

```
530 Объявляет — NodeIndex Result = InvalidNode;
531 Объявляет — NodeIndex Current = Root;
532 Цикл с условием — while (Current != InvalidNode)
534   Если (Nodes.Interval(Current).Start >= SearchStart)
536     Записывает в Result значение Current
537     Записывает в Current значение Nodes.Left(Current)
539   Иначе
541     Записывает в Current значение Nodes.Right(Current)
544 Возвращает Result
```

<a id="sym-1184060"></a>

## AutoRTFM::TIntervalTree::RotateLeft

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 548 · function

```
void AutoRTFM::TIntervalTree::RotateLeft(NodeIndex X)
```

AST · строки 548–575

```
550 Объявляет — const NodeIndex Y = Nodes.Right(X);
551 Вызывает AUTORTFM_ASSERT(Y != InvalidNode)
553 Записывает в Nodes.Right(X) значение Nodes.Left(Y)
554 Если (Nodes.Left(Y) != InvalidNode)
556   Записывает в Nodes.Parent(Nodes.Left(Y)) значение X
559 Записывает в Nodes.Parent(Y) значение Nodes.Parent(X)
560 Если (Nodes.Parent(X) == InvalidNode)
562   Записывает в Root значение Y
564 Иначе
564   Если (X == Nodes.Left(Nodes.Parent(X)))
566     Записывает в Nodes.Left(Nodes.Parent(X)) значение Y
568   Иначе
570     Записывает в Nodes.Right(Nodes.Parent(X)) значение Y
573 Записывает в Nodes.Left(Y) значение X
574 Записывает в Nodes.Parent(X) значение Y
```

<a id="sym-1184061"></a>

## AutoRTFM::TIntervalTree::RotateRight

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 578 · function

```
void AutoRTFM::TIntervalTree::RotateRight(NodeIndex X)
```

AST · строки 578–605

```
580 Объявляет — const NodeIndex Y = Nodes.Left(X);
581 Вызывает AUTORTFM_ASSERT(Y != InvalidNode)
583 Записывает в Nodes.Left(X) значение Nodes.Right(Y)
584 Если (Nodes.Right(Y) != InvalidNode)
586   Записывает в Nodes.Parent(Nodes.Right(Y)) значение X
589 Записывает в Nodes.Parent(Y) значение Nodes.Parent(X)
590 Если (Nodes.Parent(X) == InvalidNode)
592   Записывает в Root значение Y
594 Иначе
594   Если (X == Nodes.Right(Nodes.Parent(X)))
596     Записывает в Nodes.Right(Nodes.Parent(X)) значение Y
598   Иначе
600     Записывает в Nodes.Left(Nodes.Parent(X)) значение Y
603 Записывает в Nodes.Right(Y) значение X
604 Записывает в Nodes.Parent(X) значение Y
```

<a id="sym-1184062"></a>

## AutoRTFM::TIntervalTree::Remove

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 609 · function

```
UE_AUTORTFM_FORCENOINLINE void AutoRTFM::TIntervalTree::Remove(NodeIndex Z)
```

AST · строки 609–754

```
615 Если (Nodes.Left(Z) != InvalidNode && Nodes.Right(Z) != InvalidNode)
617   Объявляет — const NodeIndex S = LeftMostDescendant(Nodes.Right(Z));
618   Записывает в Nodes.Interval(Z) значение Nodes.Interval(S)
619   Записывает в Nodes.Data(Z) значение std::move(Nodes.Data(S))
620   Записывает в Z значение S
624 Объявляет — const NodeIndex C = (Nodes.Left(Z) != InvalidNode) ? Nodes.Left(Z) : Nodes.Right(Z);
625 Объявляет — const NodeIndex P = Nodes.Parent(Z);
628 Если (C != InvalidNode)
630   Записывает в Nodes.Parent(C) значение P
632 Если (P == InvalidNode)
634   Записывает в Root значение C
636 Иначе
636   Если (Z == Nodes.Left(P))
638     Записывает в Nodes.Left(P) значение C
640   Иначе
642     Записывает в Nodes.Right(P) значение C
646 Если (Nodes.Color(Z) == EColor::Red)
649   Завершает вызов без значения
651 Если (C != InvalidNode && Nodes.Color(C) == EColor::Red)
654   Вызывает Nodes.SetColor(C, EColor::Black)
655   Завершает вызов без значения
660 Объявляет — NodeIndex X = C;
661 Объявляет — NodeIndex XParent = P;
663 Цикл с условием — while (XParent != InvalidNode && (X == InvalidNode || Nodes.Color(X) == EColor::Black))
665   Объявляет — const bool bXIsLeft = (Nodes.Left(XParent) == X);
666   Объявляет — NodeIndex W = bXIsLeft ? Nodes.Right(XParent) : Nodes.Left(XParent);
669   Если (W != InvalidNode && Nodes.Color(W) == EColor::Red)
671     Вызывает Nodes.SetColor(W, EColor::Black)
672     Вызывает Nodes.SetColor(XParent, EColor::Red)
673     Если (bXIsLeft)
675       Вызывает RotateLeft(XParent)
677     Иначе
679       Вызывает RotateRight(XParent)
681     Записывает в W значение bXIsLeft ? Nodes.Right(XParent) : Nodes.Left(XParent)
685   Объявляет — const NodeIndex WFar = (W != InvalidNode) ? (bXIsLeft ? Nodes.Right(W) : Nodes.Left(W)) : InvalidNode;
686   Объявляет — const NodeIndex WNear = (W != InvalidNode) ? (bXIsLeft ? Nodes.Left(W) : Nodes.Right(W)) : InvalidNode;
687   Объявляет — const bool bWFarBlack = (WFar == InvalidNode || Nodes.Color(WFar) == EColor::Black);
688   Объявляет — const bool bWNearBlack = (WNear == InvalidNode || Nodes.Color(WNear) == EColor::Black);
690   Если (bWFarBlack && bWNearBlack)
693     Если (W != InvalidNode)
695       Вызывает Nodes.SetColor(W, EColor::Red)
697     Если (Nodes.Color(XParent) == EColor::Red)
699       Вызывает Nodes.SetColor(XParent, EColor::Black)
700       Завершает вызов без значения
702     Записывает в X значение XParent
703     Записывает в XParent значение Nodes.Parent(XParent)
704     Переходит к следующей итерации — continue;
707   Если (bWFarBlack)
711     Если (WNear != InvalidNode)
713       Вызывает Nodes.SetColor(WNear, EColor::Black)
715     Если (W != InvalidNode)
717       Вызывает Nodes.SetColor(W, EColor::Red)
719     Если (bXIsLeft)
721       Вызывает RotateRight(W)
723     Иначе
725       Вызывает RotateLeft(W)
727     Записывает в W значение bXIsLeft ? Nodes.Right(XParent) : Nodes.Left(XParent)
731   Объявляет — const NodeIndex NewWFar = (W != InvalidNode) ? (bXIsLeft ? Nodes.Right(W) : Nodes.Left(W)) : InvalidNode;
732   Вызывает Nodes.SetColor(W, Nodes.Color(XParent))
733   Вызывает Nodes.SetColor(XParent, EColor::Black)
734   Если (NewWFar != InvalidNode)
736     Вызывает Nodes.SetColor(NewWFar, EColor::Black)
738   Если (bXIsLeft)
740     Вызывает RotateLeft(XParent)
742   Иначе
744     Вызывает RotateRight(XParent)
746   Завершает вызов без значения
750 Если (X != InvalidNode)
752   Вызывает Nodes.SetColor(X, EColor::Black)
```

<a id="sym-1184063"></a>

## AutoRTFM::TIntervalTree::Insert

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 763 · function

```
UE_AUTORTFM_FORCENOINLINE void AutoRTFM::TIntervalTree::Insert(FInterval NewInterval,DataType NewData)
```

AST · строки 763–895

```
765 Объявляет — uintptr_t MergedStart = NewInterval.Start;
766 Объявляет — uintptr_t MergedEnd = NewInterval.End;
770 Объявляет — bool bHasRemainder = false;
771 Объявляет — FInterval RemainderInterval{uintptr_t{0}, uintptr_t{0}};
772 Объявляет — alignas(DataType) std::byte RemainderDataBuf[sizeof(DataType)];
773 Объявляет — auto SetRemainder = [&](FInterval Interval, const DataType& Data) { AUTORTFM_ASSERT(!bHasRemainder); bHasRemainder = true; RemainderInterval = Interval; ::new (RemainderDataBuf) DataType(Data); };
782 Цикл — for (;;)
784   Объявляет — const NodeIndex Left = Predecessor(MergedStart);
785   Если (Left == InvalidNode)
787     Выходит из ближайшего цикла или switch — break;
790   Объявляет — const FInterval LeftInterval = Nodes.Interval(Left);
791   Если (LeftInterval.End < MergedStart)
793     Выходит из ближайшего цикла или switch — break;
796   Если (LeftInterval.End == MergedStart)
799     Если (Nodes.Data(Left) == NewData)
801       Записывает в MergedStart значение LeftInterval.Start
802       Вызывает Remove(Left)
803       Переходит к следующей итерации — continue;
805     Выходит из ближайшего цикла или switch — break;
809   Если (Nodes.Data(Left) == NewData)
811     Записывает в MergedStart значение LeftInterval.Start
812     Если (LeftInterval.End > MergedEnd)
814       Записывает в MergedEnd значение LeftInterval.End
816     Вызывает Remove(Left)
817     Переходит к следующей итерации — continue;
821   Если (LeftInterval.End > MergedEnd)
824     Вызывает SetRemainder(FInterval{MergedEnd, LeftInterval.End}, Nodes.Data(Left))
826   Записывает в Nodes.Interval(Left).End значение MergedStart
827   Выходит из ближайшего цикла или switch — break;
834 Цикл — for (;;)
836   Объявляет — const NodeIndex Right = LowerBound(MergedStart);
837   Если (Right == InvalidNode)
839     Выходит из ближайшего цикла или switch — break;
842   Объявляет — const FInterval RightInterval = Nodes.Interval(Right);
843   Если (RightInterval.Start > MergedEnd)
845     Выходит из ближайшего цикла или switch — break;
848   Если (RightInterval.Start == MergedEnd)
851     Если (Nodes.Data(Right) == NewData)
853       Записывает в MergedEnd значение RightInterval.End
854       Вызывает Remove(Right)
856     Выходит из ближайшего цикла или switch — break;
860   Если (Nodes.Data(Right) == NewData)
862     Если (RightInterval.End > MergedEnd)
864       Записывает в MergedEnd значение RightInterval.End
866     Вызывает Remove(Right)
867     Переходит к следующей итерации — continue;
871   Если (RightInterval.End <= MergedEnd)
874     Вызывает Remove(Right)
875     Переходит к следующей итерации — continue;
880   Вызывает SetRemainder(FInterval{MergedEnd, RightInterval.End}, Nodes.Data(Right))
881   Вызывает Remove(Right)
882   Выходит из ближайшего цикла или switch — break;
886 Вызывает SimpleInsert(FInterval{MergedStart, MergedEnd}, std::move(NewData))
889 Если (bHasRemainder)
891   Объявляет — auto* RemainderData = reinterpret_cast<DataType*>(RemainderDataBuf);
892   Вызывает SimpleInsert(RemainderInterval, std::move(*RemainderData))
893   Вызывает RemainderData->~DataType()
```

<a id="sym-1184064"></a>

## AutoRTFM::TIntervalTree::Insert::__anona4608dee0102

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 774 · function

```
AutoRTFM::TIntervalTree::Insert::__anona4608dee0102(FInterval Interval, const DataType& Data)
```

Лямбда AST · строки 774–779

```
773 Захват лямбды — [&]
775 Вызывает AUTORTFM_ASSERT(!bHasRemainder)
776 Записывает в bHasRemainder значение true
777 Записывает в RemainderInterval значение Interval
778 Операция — ::new (RemainderDataBuf) DataType(Data)
```

<a id="sym-1184065"></a>

## AutoRTFM::TIntervalTree::AddNode

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 897 · function

```
UE_AUTORTFM_FORCEINLINE NodeIndex AutoRTFM::TIntervalTree::AddNode(FInterval NewInterval,DataType && Data,NodeIndex Parent=InvalidNode)
```

AST · строки 897–905

```
899 Возвращает Nodes.Push({ .Interval = NewInterval, .Parent = Parent, .Color = (Parent == InvalidNode) ? EColor::Black : EColor::Red, .Data = std::move(Data), })
```

<a id="sym-1184066"></a>

## AutoRTFM::TIntervalTree::SimpleInsert

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 909 · function

```
UE_AUTORTFM_FORCENOINLINE void AutoRTFM::TIntervalTree::SimpleInsert(FInterval NewInterval,DataType Data)
```

AST · строки 909–1096

```
911 Если (AUTORTFM_UNLIKELY(InvalidNode == Root))
913   Записывает в Root значение AddNode(NewInterval, std::move(Data))
914   Завершает вызов без значения
917 Объявляет — NodeIndex Current = Root;
919 Цикл — for (;;)
921   Объявляет — const FInterval Interval = Nodes.Interval(Current);
924   Вызывает AUTORTFM_ASSERT(!((NewInterval.Start < Interval.End) && (Interval.Start < NewInterval.End)))
926   Если (NewInterval.Start < Interval.Start)
928     Если (InvalidNode == Nodes.Left(Current))
930       Объявляет — const NodeIndex Index = AddNode(NewInterval, std::move(Data), Current);
931       Записывает в Nodes.Left(Current) значение Index
932       Записывает в Current значение Index
933       Выходит из ближайшего цикла или switch — break;
936     Записывает в Current значение Nodes.Left(Current)
938   Иначе
940     Если (InvalidNode == Nodes.Right(Current))
942       Объявляет — const NodeIndex Index = AddNode(NewInterval, std::move(Data), Current);
943       Записывает в Nodes.Right(Current) значение Index
944       Записывает в Current значение Index
945       Выходит из ближайшего цикла или switch — break;
948     Записывает в Current значение Nodes.Right(Current)
951   Вызывает AUTORTFM_ASSERT(Root != Current)
954 Объявляет — auto IsBlack = [this](NodeIndex Index) { return (InvalidNode == Index) || (EColor::Black == Nodes.Color(Index)); };
959 Цикл — for (;;)
961   Объявляет — NodeIndex Parent = Nodes.Parent(Current);
963   Вызывает UE_AUTORTFM_ASSUME(Current != Parent)
966   Если (Parent == Root)
968     Вызывает Nodes.SetColor(Parent, EColor::Black)
969     Выходит из ближайшего цикла или switch — break;
971   Иначе
971     Если (IsBlack(Parent))
973       Выходит из ближайшего цикла или switch — break;
976   Объявляет — const NodeIndex GrandParent = Nodes.Parent(Parent);
978   Вызывает UE_AUTORTFM_ASSUME((Parent != GrandParent) && (Current != GrandParent))
980   Объявляет — const bool bParentIsLeft = Nodes.Left(GrandParent) == Parent;
983   Объявляет — const NodeIndex Uncle = bParentIsLeft ? Nodes.Right(GrandParent) : Nodes.Left(GrandParent);
985   Вызывает UE_AUTORTFM_ASSUME((GrandParent != Uncle) && (Parent != Uncle) && (Current != Uncle))
987   Если (!IsBlack(Uncle))
989     Вызывает AUTORTFM_ASSERT(IsBlack(GrandParent))
990     Вызывает Nodes.SetColor(Parent, EColor::Black)
991     Вызывает Nodes.SetColor(Uncle, EColor::Black)
993     Если (GrandParent == Root)
995       Выходит из ближайшего цикла или switch — break;
997     Иначе
999       Вызывает Nodes.SetColor(GrandParent, EColor::Red)
1002     Записывает в Current значение GrandParent
1003     Переходит к следующей итерации — continue;
1007   Объявляет — const bool bCurrentIsLeft = Nodes.Left(Parent) == Current;
1009   Если (bParentIsLeft)
1011     Если (!bCurrentIsLeft)
1013       Записывает в Nodes.Right(Parent) значение Nodes.Left(Current)
1015       Если (InvalidNode != Nodes.Right(Parent))
1017         Записывает в Nodes.Parent(Nodes.Right(Parent)) значение Parent
1020       Записывает в Nodes.Parent(Parent) значение Current
1021       Записывает в Nodes.Parent(Current) значение GrandParent
1022       Записывает в Nodes.Left(Current) значение Parent
1023       Записывает в Nodes.Left(GrandParent) значение Current
1024       Вызывает std::swap(Parent, Current)
1027     Записывает в Nodes.Parent(Parent) значение Nodes.Parent(GrandParent)
1028     Записывает в Nodes.Left(GrandParent) значение Nodes.Right(Parent)
1030     Если (InvalidNode != Nodes.Left(GrandParent))
1032       Записывает в Nodes.Parent(Nodes.Left(GrandParent)) значение GrandParent
1035     Записывает в Nodes.Right(Parent) значение GrandParent
1036     Записывает в Nodes.Parent(GrandParent) значение Parent
1038     Объявляет — const EColor bGrandParentColor = Nodes.Color(GrandParent);
1039     Вызывает Nodes.SetColor(GrandParent, Nodes.Color(Parent))
1040     Вызывает Nodes.SetColor(Parent, bGrandParentColor)
1042   Иначе
1044     Если (bCurrentIsLeft)
1046       Записывает в Nodes.Left(Parent) значение Nodes.Right(Current)
1048       Если (InvalidNode != Nodes.Left(Parent))
1050         Записывает в Nodes.Parent(Nodes.Left(Parent)) значение Parent
1053       Записывает в Nodes.Parent(Parent) значение Current
1054       Записывает в Nodes.Parent(Current) значение GrandParent
1055       Записывает в Nodes.Right(Current) значение Parent
1056       Записывает в Nodes.Right(GrandParent) значение Current
1057       Вызывает std::swap(Parent, Current)
1060     Записывает в Nodes.Parent(Parent) значение Nodes.Parent(GrandParent)
1061     Записывает в Nodes.Right(GrandParent) значение Nodes.Left(Parent)
1063     Если (InvalidNode != Nodes.Right(GrandParent))
1065       Записывает в Nodes.Parent(Nodes.Right(GrandParent)) значение GrandParent
1068     Записывает в Nodes.Left(Parent) значение GrandParent
1069     Записывает в Nodes.Parent(GrandParent) значение Parent
1071     Объявляет — const EColor bGrandParentColor = Nodes.Color(GrandParent);
1072     Вызывает Nodes.SetColor(GrandParent, Nodes.Color(Parent))
1073     Вызывает Nodes.SetColor(Parent, bGrandParentColor)
1076   Если (InvalidNode == Nodes.Parent(Parent))
1078     Записывает в Root значение Parent
1080   Иначе
1082     Объявляет — const NodeIndex GreatGrandParent = Nodes.Parent(Parent);
1084     Если (GrandParent == Nodes.Left(GreatGrandParent))
1086       Записывает в Nodes.Left(GreatGrandParent) значение Parent
1088     Иначе
1090       Записывает в Nodes.Right(GreatGrandParent) значение Parent
1094   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1184067"></a>

## AutoRTFM::TIntervalTree::SimpleInsert::__anona4608dee0202

Source/Runtime/AutoRTFM/Private/IntervalTree.h, строка 955 · function

```
AutoRTFM::TIntervalTree::SimpleInsert::__anona4608dee0202(NodeIndex Index)
```

Лямбда AST · строки 955–957

```
954 Захват лямбды — [this]
956 Возвращает (InvalidNode == Index) || (EColor::Black == Nodes.Color(Index))
```

<a id="sym-1184068"></a>

## AutoRTFM::TIntrusivePool::TIntrusivePool

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 22 · prototype

```
AutoRTFM::TIntrusivePool::TIntrusivePool()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184069"></a>

## AutoRTFM::TIntrusivePool::~TIntrusivePool

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 24 · function

```
AutoRTFM::TIntrusivePool::~TIntrusivePool()
```

AST · строки 24–32

```
26 Цикл с условием — while (FItem* const Item = FreeList)
28   Записывает в FreeList значение *Item->GetIntrusiveAddress()
30   Вызывает Item->~FItem()
```

<a id="sym-1184070"></a>

## AutoRTFM::TIntrusivePool::Take

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 38 · function

```
FItem * AutoRTFM::TIntrusivePool::Take(ArgumentTypes &&...Arguments)
```

AST · строки 38–63

```
40 Объявляет — FItem* Item = nullptr;
42 Если (FreeList)
45   Записывает в Item значение FreeList
46   Записывает в FreeList значение *(FreeList->GetIntrusiveAddress())
48   Вызывает Item->Resurrect(std::forward<ArgumentTypes>(Arguments)...)
50 Иначе
53   Объявляет — void* const Memory = Allocator.Allocate(EntrySize, EntryAlignment);
54   Операция — NumAllocated++
56   Записывает в Item значение new (Memory) FItem(std::forward<ArgumentTypes>(Arguments)...)
59 Вызывает AUTORTFM_ASSERT(NumInUse < NumAllocated)
60 Операция — NumInUse++
62 Возвращает Item
```

<a id="sym-1184071"></a>

## AutoRTFM::TIntrusivePool::Return

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 66 · function

```
void AutoRTFM::TIntrusivePool::Return(FItem * const Item)
```

AST · строки 66–77

```
69 Вызывает Item->Suppress()
72 Записывает в *Item->GetIntrusiveAddress() значение FreeList
73 Записывает в FreeList значение Item
75 Вызывает AUTORTFM_ASSERT(NumInUse > 0)
76 Операция — NumInUse--
```

<a id="sym-1184072"></a>

## AutoRTFM::TIntrusivePool::TIntrusivePool

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 92 · prototype

```
AutoRTFM::TIntrusivePool::TIntrusivePool(TIntrusivePool &&)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184073"></a>

## AutoRTFM::TIntrusivePool::TIntrusivePool

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 93 · prototype

```
AutoRTFM::TIntrusivePool::TIntrusivePool(const TIntrusivePool &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184074"></a>

## AutoRTFM::TIntrusivePool::operator =

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 94 · prototype

```
TIntrusivePool & AutoRTFM::TIntrusivePool::operator =(const TIntrusivePool &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184075"></a>

## AutoRTFM::TIntrusivePool::operator =

Source/Runtime/AutoRTFM/Private/IntrusivePool.h, строка 95 · prototype

```
TIntrusivePool & AutoRTFM::TIntrusivePool::operator =(TIntrusivePool &&)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184076"></a>

## AutoRTFM::UE_AUTORTFM_NOAUTORTFM

Source/Runtime/AutoRTFM/Private/LongJump.cpp, строка 14 · function

```
AutoRTFM::UE_AUTORTFM_NOAUTORTFM(naked)
```

Границы Ctags с фрагментами · строки 14–53

```
16 Фрагмент с неоднозначным синтаксисом — __asm
21 Операция — mov [rcx + 0], rsp mov [rcx + 8], rbx mov [rcx + 16], rbp mov [rcx + 24], rdi mov [rcx + 32], rsi mov [rcx + 40], r12 mov [rcx + 48], r13 mov [rcx + 56], r14 mov [rcx + 64], r15 movupd [rcx + 80], xmm6 movupd [rcx + 96], xmm7 movupd [rcx + 112], xmm8 movupd [rcx + 128], xmm9 movupd [rcx + 144], xmm10 movupd [rcx + 160], xmm11 movupd [rcx + 176], xmm12 movupd [rcx + 192], xmm13 movupd [rcx + 208], xmm14 movupd [rcx + 224], xmm15 // Save register control & status state stmxcsr [rcx + 240] fnstcw [rcx + 244]
46 Объявляет — mov r8, [rsp] mov [rcx + 248], r8 // Return 0 to indicate that this is a context-save mov rax, 0 ret
```

<a id="sym-1184077"></a>

## AutoRTFM::UE_AUTORTFM_NOAUTORTFM

Source/Runtime/AutoRTFM/Private/LongJump.cpp, строка 54 · function

```
AutoRTFM::UE_AUTORTFM_NOAUTORTFM(naked)
```

Границы Ctags с фрагментами · строки 54–94

```
56 Фрагмент с неоднозначным синтаксисом — __asm
61 Объявляет — mov rsp, [rcx + 0]
62 Объявляет — mov rbx, [rcx + 8]
63 Объявляет — mov rbp, [rcx + 16]
64 Объявляет — mov rdi, [rcx + 24]
65 Объявляет — mov rsi, [rcx + 32]
66 Объявляет — mov r12, [rcx + 40]
67 Объявляет — mov r13, [rcx + 48]
68 Объявляет — mov r14, [rcx + 56]
69 Объявляет — mov r15, [rcx + 64]
70 Объявляет — movupd xmm6, [rcx + 80]
71 Объявляет — movupd xmm7, [rcx + 96]
72 Объявляет — movupd xmm8, [rcx + 112]
73 Объявляет — movupd xmm9, [rcx + 128]
74 Объявляет — movupd xmm10, [rcx + 144]
75 Объявляет — movupd xmm11, [rcx + 160]
76 Объявляет — movupd xmm12, [rcx + 176]
77 Объявляет — movupd xmm13, [rcx + 192]
78 Объявляет — movupd xmm14, [rcx + 208]
79 Объявляет — movupd xmm15, [rcx + 224] // Restore register control & status state ldmxcsr [rcx + 240] fldcw [rcx + 244]
84 Объявляет — fnclex // Replace caller's return address with saved return address and return. mov r8, [rcx + 248] mov [rsp], r8 // Return 1 to indicate that this is a context-restore mov rax, 1 ret
```

<a id="sym-1184078"></a>

## AutoRTFM::FLongJump::FLongJump

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 27 · function

```
AutoRTFM::FLongJump::FLongJump()
```

AST · строки 27–30

```
29 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-1184079"></a>

## AutoRTFM::FLongJump::TryCatch

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 33 · prototype

```
void AutoRTFM::FLongJump::TryCatch(const TTryFunctor & TryFunctor,const TCatchFunctor & CatchFunctor)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184083)

<a id="sym-1184080"></a>

## AutoRTFM::FLongJump::Throw

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 35 · prototype

```
void AutoRTFM::FLongJump::Throw()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184084)

<a id="sym-1184081"></a>

## AutoRTFM::FLongJump::SaveContext

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 39 · prototype

```
bool AutoRTFM::FLongJump::SaveContext(void * Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184082"></a>

## AutoRTFM::FLongJump::RestoreContext

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 40 · prototype

```
void AutoRTFM::FLongJump::RestoreContext(void * Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1185.md#sym-1184084)

<a id="sym-1184083"></a>

## AutoRTFM::FLongJump::TryCatch

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 51 · function

```
void AutoRTFM::FLongJump::TryCatch(const TTryFunctor & TryFunctor,const TCatchFunctor & CatchFunctor)
```

AST с фрагментами · строки 51–72

```
53 Вызывает AUTORTFM_ASSERT(!bIsSet)
54 Ветка препроцессора — #if AUTORTFM_USE_SAVE_RESTORE_CONTEXT
55   Если (!SaveContext(Context))
55     Операция — 
56   Ветка препроцессора — #elif AUTORTFM_PLATFORM_WINDOWS
57     Если (!setjmp(JmpBuf))
59       Если (!_setjmp(JmpBuf))
62         Записывает в bIsSet значение true
63         Вызывает TryFunctor()
64         Записывает в bIsSet значение false
66       Иначе
68         Вызывает AUTORTFM_ASSERT(bIsSet)
69         Записывает в bIsSet значение false
70         Вызывает CatchFunctor()
```

<a id="sym-1184084"></a>

## AutoRTFM::FLongJump::Throw

Source/Runtime/AutoRTFM/Private/LongJump.h, строка 74 · function

```
void AutoRTFM::FLongJump::Throw()
```

AST · строки 74–84

```
76 Вызывает AUTORTFM_ASSERT(bIsSet)
77 Ветка препроцессора — #if AUTORTFM_USE_SAVE_RESTORE_CONTEXT
78   Вызывает RestoreContext(Context)
79   Ветка препроцессора — #elif AUTORTFM_PLATFORM_WINDOWS
80     Вызывает longjmp(JmpBuf, 1)
81     Ветка препроцессора — #else
82       Вызывает _longjmp(JmpBuf, 1)
```

<a id="sym-1184085"></a>

## AutoRTFM::MemcpyToNew

Source/Runtime/AutoRTFM/Private/Memcpy.cpp, строка 13 · function

```
void * AutoRTFM::MemcpyToNew(void * InDst,const void * InSrc,size_t Size,FContext * Context)
```

AST · строки 13–26

```
15 Вызывает AUTORTFM_VERBOSE("MemcpyToNew(%p, %p, %zu)", InDst, InSrc, Size)
20 Если (AUTORTFM_UNLIKELY(Size == 0))
22   Возвращает nullptr
25 Возвращает memcpy(InDst, InSrc, Size)
```

<a id="sym-1184086"></a>

## AutoRTFM::Memcpy

Source/Runtime/AutoRTFM/Private/Memcpy.cpp, строка 28 · function

```
void * AutoRTFM::Memcpy(void * InDst,const void * InSrc,size_t Size,FContext * Context)
```

AST · строки 28–42

```
30 Вызывает AUTORTFM_VERBOSE("Memcpy(%p, %p, %zu)", InDst, InSrc, Size)
35 Если (AUTORTFM_UNLIKELY(Size == 0))
37   Возвращает nullptr
40 Вызывает Context->RecordWrite(InDst, Size)
41 Возвращает memcpy(InDst, InSrc, Size)
```

<a id="sym-1184087"></a>

## AutoRTFM::Memmove

Source/Runtime/AutoRTFM/Private/Memcpy.cpp, строка 44 · function

```
void * AutoRTFM::Memmove(void * InDst,const void * InSrc,size_t Size,FContext * Context)
```

AST · строки 44–58

```
46 Вызывает AUTORTFM_VERBOSE("Memmove(%p, %p, %zu)", InDst, InSrc, Size)
51 Если (AUTORTFM_UNLIKELY(Size == 0))
53   Возвращает nullptr
56 Вызывает Context->RecordWrite(InDst, Size)
57 Возвращает memmove(InDst, InSrc, Size)
```

<a id="sym-1184088"></a>

## AutoRTFM::Memset

Source/Runtime/AutoRTFM/Private/Memcpy.cpp, строка 60 · function

```
void * AutoRTFM::Memset(void * InDst,int Value,size_t Size,FContext * Context)
```

AST · строки 60–74

```
62 Вызывает AUTORTFM_VERBOSE("Memset(%p, %d, %zu)", InDst, Value, Size)
67 Если (AUTORTFM_UNLIKELY(Size == 0))
69   Возвращает nullptr
72 Вызывает Context->RecordWrite(InDst, Size)
73 Возвращает memset(InDst, Value, Size)
```

<a id="sym-1184089"></a>

## AutoRTFM::MemcpyToNew

Source/Runtime/AutoRTFM/Private/Memcpy.h, строка 16 · prototype

```
AUTORTFM_INTERNAL void * AutoRTFM::MemcpyToNew(void * Dst,const void * Src,size_t Size,FContext * Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 454](symbols-1185.md#sym-1184309)

<a id="sym-1184090"></a>

## AutoRTFM::Memcpy

Source/Runtime/AutoRTFM/Private/Memcpy.h, строка 17 · prototype

```
AUTORTFM_INTERNAL void * AutoRTFM::Memcpy(void * Dst,const void * Src,size_t Size,FContext * Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1184.md#sym-1183837) · [строка 401](symbols-1185.md#sym-1184300)

<a id="sym-1184091"></a>

## AutoRTFM::Memmove

Source/Runtime/AutoRTFM/Private/Memcpy.h, строка 18 · prototype

```
AUTORTFM_INTERNAL void * AutoRTFM::Memmove(void * Dst,const void * Src,size_t Size,FContext * Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 204](symbols-1184.md#sym-1183838) · [строка 406](symbols-1185.md#sym-1184301)

<a id="sym-1184092"></a>

## AutoRTFM::Memset

Source/Runtime/AutoRTFM/Private/Memcpy.h, строка 19 · prototype

```
AUTORTFM_INTERNAL void * AutoRTFM::Memset(void * Dst,int Value,size_t Size,FContext * Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 210](symbols-1184.md#sym-1183839) · [строка 411](symbols-1185.md#sym-1184302)

<a id="sym-1184093"></a>

## AutoRTFM::FMemoryStats::FatalErrorBytesAllocatedUnderflow

Source/Runtime/AutoRTFM/Private/MemoryStats.cpp, строка 14 · function

```
void AutoRTFM::FMemoryStats::FatalErrorBytesAllocatedUnderflow()
```

Передаёт управление AUTORTFM_FATAL с аргументами "FMemoryStats::BytesAllocated has underflowed". Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает AUTORTFM_FATAL("FMemoryStats::BytesAllocated has underflowed")
```

<a id="sym-1184094"></a>

## AutoRTFM::FMemoryStats::UpdateBytesAllocated

Source/Runtime/AutoRTFM/Private/MemoryStats.h, строка 28 · function

```
void AutoRTFM::FMemoryStats::UpdateBytesAllocated(ptrdiff_t Delta)
```

AST · строки 28–38

```
30 Объявляет — [[maybe_unused]] size_t const NewBytesAllocated = (BytesAllocated += Delta);
32 Ветка препроцессора — #if AUTORTFM_CHECK_FOR_ALLOCATION_UNDERFLOW
33   Если (AUTORTFM_UNLIKELY(NewBytesAllocated & FMemoryStats::UnderflowMask))
35     Вызывает FatalErrorBytesAllocatedUnderflow()
```

<a id="sym-1184095"></a>

## AutoRTFM::FMemoryStats::GetTotalBytesAllocated

Source/Runtime/AutoRTFM/Private/MemoryStats.h, строка 41 · function

```
size_t AutoRTFM::FMemoryStats::GetTotalBytesAllocated()
```

AST · строки 41–44

```
43 Возвращает BytesAllocated
```

<a id="sym-1184096"></a>

## AutoRTFM::FMemoryStats::FatalErrorBytesAllocatedUnderflow

Source/Runtime/AutoRTFM/Private/MemoryStats.h, строка 48 · prototype

```
UE_AUTORTFM_API void AutoRTFM::FMemoryStats::FatalErrorBytesAllocatedUnderflow()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184093)

<a id="sym-1184097"></a>

## AutoRTFM::FMemoryTracker::FMemoryTracker

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 32 · prototype

```
AutoRTFM::FMemoryTracker::FMemoryTracker()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184098"></a>

## AutoRTFM::FMemoryTracker::FMemoryTracker

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 34 · prototype

```
AutoRTFM::FMemoryTracker::FMemoryTracker(const FMemoryTracker &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184099"></a>

## AutoRTFM::FMemoryTracker::operator =

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 35 · prototype

```
FMemoryTracker & AutoRTFM::FMemoryTracker::operator =(const FMemoryTracker &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184100"></a>

## AutoRTFM::FMemoryTracker::Insert

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 40 · function

```
bool AutoRTFM::FMemoryTracker::Insert(const void * const Address,const size_t Size)
```

Возвращает результат Insert с аргументами FInterval{Address, Size}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Insert(FInterval{Address, Size})
```

<a id="sym-1184101"></a>

## AutoRTFM::FMemoryTracker::Contains

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 46 · function

```
bool AutoRTFM::FMemoryTracker::Contains(const void * const Address,const size_t Size) const
```

Возвращает результат Query с аргументами Address, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Query(Address, Size)
```

<a id="sym-1184102"></a>

## AutoRTFM::FMemoryTracker::IsEmpty

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 52 · function

```
bool AutoRTFM::FMemoryTracker::IsEmpty() const
```

Результат определяет оператор == для левого операнда InvalidNode и правого операнда Root.

AST · строки 52–55

```
54 Возвращает InvalidNode == Root
```

<a id="sym-1184103"></a>

## AutoRTFM::FMemoryTracker::Reset

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 58 · function

```
void AutoRTFM::FMemoryTracker::Reset()
```

AST · строки 58–62

```
60 Записывает в Root значение InvalidNode
61 Вызывает Nodes.Reset()
```

<a id="sym-1184104"></a>

## AutoRTFM::FMemoryTracker::Merge

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 65 · function

```
void AutoRTFM::FMemoryTracker::Merge(const FMemoryTracker & Other)
```

AST · строки 65–96

```
67 Если (Other.IsEmpty())
69   Завершает вызов без значения
72 Объявляет — TStack<NodeIndex, 32, FAllocator, EContainerValidation::Disabled> ToProcess;
74 Вызывает ToProcess.Push(Other.Root)
76 Тело цикла — do
78   Объявляет — const NodeIndex Current = ToProcess.Back();
79   Вызывает ToProcess.Pop()
81   Вызывает Insert(Other.Nodes.Interval(Current))
83   Объявляет — const NodeIndex Left = Other.Nodes.Left(Current);
84   Объявляет — const NodeIndex Right = Other.Nodes.Right(Current);
86   Если (InvalidNode != Left)
88     Вызывает ToProcess.Push(Left)
91   Если (InvalidNode != Right)
93     Вызывает ToProcess.Push(Right)
76 Условие продолжения — (!ToProcess.IsEmpty())
```

<a id="sym-1184105"></a>

## AutoRTFM::FMemoryTracker::FIterator::FIterator

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 101 · prototype

```
AutoRTFM::FMemoryTracker::FIterator::FIterator(const FIterator &)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184106"></a>

## AutoRTFM::FMemoryTracker::FIterator::operator =

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 102 · prototype

```
FIterator & AutoRTFM::FMemoryTracker::FIterator::operator =(const FIterator &)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184107"></a>

## AutoRTFM::FMemoryTracker::FIterator::operator *

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 104 · function

```
FInterval AutoRTFM::FMemoryTracker::FIterator::operator *() const
```

Возвращает результат Tree->Nodes.Interval с аргументами Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Tree->Nodes.Interval(Node)
```

<a id="sym-1184108"></a>

## AutoRTFM::FMemoryTracker::FIterator::operator ++

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 109 · function

```
FIterator & AutoRTFM::FMemoryTracker::FIterator::operator ++()
```

Границы Ctags · строки 109–113

```
111 Записывает в Node значение Tree->Next(Node)
112 Возвращает *this
```

<a id="sym-1184109"></a>

## AutoRTFM::FMemoryTracker::FIterator::operator ==

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 115 · prototype

```
bool AutoRTFM::FMemoryTracker::FIterator::operator ==(const FIterator & Other) const
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184110"></a>

## AutoRTFM::FMemoryTracker::FIterator::operator !=

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 116 · prototype

```
bool AutoRTFM::FMemoryTracker::FIterator::operator !=(const FIterator & Other) const
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184111"></a>

## AutoRTFM::FMemoryTracker::FIterator::FIterator

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 120 · function

```
AutoRTFM::FMemoryTracker::FIterator::FIterator(FMemoryTracker const * Tree,NodeIndex Node)
```

AST · строки 120–120

```
120 Инициализирует — : Tree{Tree}, Node{Node}
120 Пустое тело функции.
```

<a id="sym-1184112"></a>

## AutoRTFM::FMemoryTracker::begin

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 126 · function

```
FIterator AutoRTFM::FMemoryTracker::begin() const
```

AST · строки 126–129

```
128 Возвращает FIterator(this, Root == InvalidNode ? InvalidNode : LeftMostDescendant(Root))
```

<a id="sym-1184113"></a>

## AutoRTFM::FMemoryTracker::end

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 132 · function

```
FIterator AutoRTFM::FMemoryTracker::end() const
```

Возвращает результат FIterator с аргументами this, InvalidNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FIterator(this, InvalidNode)
```

<a id="sym-1184114"></a>

## AutoRTFM::FMemoryTracker::FNodes::FNodes

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 176 · prototype

```
AutoRTFM::FMemoryTracker::FNodes::FNodes()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184115"></a>

## AutoRTFM::FMemoryTracker::FNodes::~FNodes

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 178 · function

```
AutoRTFM::FMemoryTracker::FNodes::~FNodes()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает Reset()
```

<a id="sym-1184116"></a>

## AutoRTFM::FMemoryTracker::FNodes::Reset

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 184 · function

```
void AutoRTFM::FMemoryTracker::FNodes::Reset()
```

AST · строки 184–193

```
186 Записывает в Ptrs значение {}
187 Записывает в Count значение 0
188 Записывает в Capacity значение 0
190 Вызывает FAllocator::Free(Memory, MemorySizeInBytes)
191 Записывает в Memory значение nullptr
192 Записывает в MemorySizeInBytes значение 0
```

<a id="sym-1184117"></a>

## AutoRTFM::FMemoryTracker::FNodes::Push

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 197 · function

```
NodeIndex AutoRTFM::FMemoryTracker::FNodes::Push(FNode Node)
```

AST · строки 197–211

```
199 Если (Count >= Capacity)
201   Вызывает Resize(std::max(Capacity * 2, InitialCapacity))
204 Записывает в Ptrs.Interval[Count] значение Node.Interval
205 Записывает в Ptrs.Left[Count] значение Node.Left
206 Записывает в Ptrs.Right[Count] значение Node.Right
207 Записывает в Ptrs.Parent[Count] значение Node.Parent
208 Вызывает SetColor(Count, Node.Color)
210 Возвращает static_cast<NodeIndex>(Count++)
```

<a id="sym-1184118"></a>

## AutoRTFM::FMemoryTracker::FNodes::Interval

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 213 · function

```
FInterval & AutoRTFM::FMemoryTracker::FNodes::Interval(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Interval значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Interval.

Границы Ctags · строки 213–216

```
215 Возвращает Ptrs.Interval[Index]
```

<a id="sym-1184119"></a>

## AutoRTFM::FMemoryTracker::FNodes::Interval

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 217 · function

```
const FInterval & AutoRTFM::FMemoryTracker::FNodes::Interval(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Interval значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Interval.

Границы Ctags · строки 217–220

```
219 Возвращает Ptrs.Interval[Index]
```

<a id="sym-1184120"></a>

## AutoRTFM::FMemoryTracker::FNodes::Left

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 221 · function

```
NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Left(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Left значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Left.

Границы Ctags · строки 221–224

```
223 Возвращает Ptrs.Left[Index]
```

<a id="sym-1184121"></a>

## AutoRTFM::FMemoryTracker::FNodes::Left

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 225 · function

```
const NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Left(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Left значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Left.

Границы Ctags · строки 225–228

```
227 Возвращает Ptrs.Left[Index]
```

<a id="sym-1184122"></a>

## AutoRTFM::FMemoryTracker::FNodes::Right

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 229 · function

```
NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Right(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Right значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Right.

Границы Ctags · строки 229–232

```
231 Возвращает Ptrs.Right[Index]
```

<a id="sym-1184123"></a>

## AutoRTFM::FMemoryTracker::FNodes::Right

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 233 · function

```
const NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Right(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Right значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Right.

Границы Ctags · строки 233–236

```
235 Возвращает Ptrs.Right[Index]
```

<a id="sym-1184124"></a>

## AutoRTFM::FMemoryTracker::FNodes::Parent

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 237 · function

```
NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Parent(NodeIndex Index)
```

Возвращает результат индексирования Ptrs.Parent значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Parent.

Границы Ctags · строки 237–240

```
239 Возвращает Ptrs.Parent[Index]
```

<a id="sym-1184125"></a>

## AutoRTFM::FMemoryTracker::FNodes::Parent

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 241 · function

```
const NodeIndex & AutoRTFM::FMemoryTracker::FNodes::Parent(NodeIndex Index) const
```

Возвращает результат индексирования Ptrs.Parent значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptrs.Parent.

Границы Ctags · строки 241–244

```
243 Возвращает Ptrs.Parent[Index]
```

<a id="sym-1184126"></a>

## AutoRTFM::FMemoryTracker::FNodes::SetColor

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 246 · function

```
void AutoRTFM::FMemoryTracker::FNodes::SetColor(NodeIndex Index,EColor Color)
```

AST · строки 246–258

```
248 Объявляет — ColorWord const Bit = static_cast<ColorWord>(1) << (Index & (NumColorWordBits - 1));
249 Объявляет — ColorWord& Word = Ptrs.Color[Index / NumColorWordBits];
250 Если (Color == EColor::Black)
252   Обновляет Word операцией |= с Bit
254 Иначе
256   Обновляет Word операцией &= с ~Bit
```

<a id="sym-1184127"></a>

## AutoRTFM::FMemoryTracker::FNodes::Color

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 260 · function

```
EColor AutoRTFM::FMemoryTracker::FNodes::Color(size_t Index) const
```

AST · строки 260–265

```
262 Объявляет — ColorWord const Bit = static_cast<ColorWord>(1) << (Index & (NumColorWordBits - 1));
263 Объявляет — ColorWord& Word = Ptrs.Color[Index / NumColorWordBits];
264 Возвращает (Word & Bit) ? EColor::Black : EColor::Red
```

<a id="sym-1184128"></a>

## AutoRTFM::FMemoryTracker::FNodes::FNodes

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 271 · prototype

```
AutoRTFM::FMemoryTracker::FNodes::FNodes(const FNodes &)
```

Явное объявление · строки 271–271

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184129"></a>

## AutoRTFM::FMemoryTracker::FNodes::operator =

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 272 · prototype

```
FNodes & AutoRTFM::FMemoryTracker::FNodes::operator =(const FNodes &)
```

Явное объявление · строки 272–272

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184130"></a>

## AutoRTFM::FMemoryTracker::FNodes::Resize

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 274 · function

```
void AutoRTFM::FMemoryTracker::FNodes::Resize(NodeIndex NewCapacity)
```

AST · строки 274–308

```
276 Объявляет — size_t TotalSize = 0;
277 Объявляет — size_t const IntervalOffset = SubAllocate<FInterval>(TotalSize, NewCapacity);
278 Объявляет — size_t const LeftOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
279 Объявляет — size_t const RightOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
280 Объявляет — size_t const ParentOffset = SubAllocate<NodeIndex>(TotalSize, NewCapacity);
281 Объявляет — size_t const ColorOffset = SubAllocate<ColorWord>(TotalSize, NumColorWords(NewCapacity));
282 Объявляет — auto* const NewMemory = reinterpret_cast<std::byte*>(FAllocator::Allocate(TotalSize, alignof(FNode)));
283 Объявляет — auto* const NewInterval = std::launder(reinterpret_cast<FInterval*>(NewMemory + IntervalOffset));
284 Объявляет — auto* const NewLeft = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + LeftOffset));
285 Объявляет — auto* const NewRight = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + RightOffset));
286 Объявляет — auto* const NewParent = std::launder(reinterpret_cast<NodeIndex*>(NewMemory + ParentOffset));
287 Объявляет — auto* const NewColor = std::launder(reinterpret_cast<ColorWord*>(NewMemory + ColorOffset));
288 Если (size_t const NumToCopy = std::min(Count, NewCapacity))
290   Вызывает memcpy(NewInterval, Ptrs.Interval, sizeof(FInterval) * NumToCopy)
291   Вызывает memcpy(NewLeft, Ptrs.Left, sizeof(NodeIndex) * NumToCopy)
292   Вызывает memcpy(NewRight, Ptrs.Right, sizeof(NodeIndex) * NumToCopy)
293   Вызывает memcpy(NewParent, Ptrs.Parent, sizeof(NodeIndex) * NumToCopy)
294   Вызывает memcpy(NewColor, Ptrs.Color, sizeof(ColorWord) * NumColorWords(NumToCopy))
297 Вызывает FAllocator::Free(Memory, MemorySizeInBytes)
299 Записывает в Ptrs.Interval значение NewInterval
300 Записывает в Ptrs.Left значение NewLeft
301 Записывает в Ptrs.Right значение NewRight
302 Записывает в Ptrs.Parent значение NewParent
303 Записывает в Ptrs.Color значение NewColor
305 Записывает в Capacity значение NewCapacity
306 Записывает в Memory значение NewMemory
307 Записывает в MemorySizeInBytes значение TotalSize
```

<a id="sym-1184131"></a>

## AutoRTFM::FMemoryTracker::FNodes::SubAllocate

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 311 · function

```
size_t AutoRTFM::FMemoryTracker::FNodes::SubAllocate(size_t & Offset,size_t Count)
```

AST · строки 311–316

```
313 Объявляет — size_t Base = AlignUp(Offset, alignof(T));
314 Записывает в Offset значение Base + sizeof(T) * Count
315 Возвращает Base
```

<a id="sym-1184132"></a>

## AutoRTFM::FMemoryTracker::FNodes::NumColorWords

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 318 · function

```
size_t AutoRTFM::FMemoryTracker::FNodes::NumColorWords(size_t Count)
```

AST · строки 318–321

```
320 Возвращает (Count + NumColorWordBits - 1) / NumColorWordBits
```

<a id="sym-1184133"></a>

## AutoRTFM::FMemoryTracker::Next

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 330 · function

```
NodeIndex AutoRTFM::FMemoryTracker::Next(NodeIndex Node) const
```

AST · строки 330–350

```
334 Если (NodeIndex Right = Nodes.Right(Node); Right != InvalidNode)
336   Возвращает LeftMostDescendant(Right)
340 Цикл — for (NodeIndex Parent = Nodes.Parent(Node); Parent != InvalidNode; Parent = Nodes.Parent(Node))
342   Если (Nodes.Left(Parent) == Node)
344     Возвращает Parent
346   Записывает в Node значение Parent
349 Возвращает InvalidNode
```

<a id="sym-1184134"></a>

## AutoRTFM::FMemoryTracker::LeftMostDescendant

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 353 · function

```
NodeIndex AutoRTFM::FMemoryTracker::LeftMostDescendant(NodeIndex Node) const
```

AST · строки 353–360

```
355 Цикл — for (NodeIndex Left = Nodes.Left(Node); Left != InvalidNode; Left = Nodes.Left(Node))
357   Записывает в Node значение Left
359 Возвращает Node
```

<a id="sym-1184135"></a>

## AutoRTFM::FMemoryTracker::AddNode

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 362 · function

```
UE_AUTORTFM_FORCEINLINE NodeIndex AutoRTFM::FMemoryTracker::AddNode(FInterval Interval,NodeIndex Parent=InvalidNode)
```

AST · строки 362–369

```
364 Возвращает Nodes.Push({ .Interval = Interval, .Parent = Parent, .Color = (Parent == InvalidNode) ? EColor::Black : EColor::Red, })
```

<a id="sym-1184136"></a>

## AutoRTFM::FMemoryTracker::Insert

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 371 · function

```
UE_AUTORTFM_FORCENOINLINE bool AutoRTFM::FMemoryTracker::Insert(FInterval NewInterval)
```

AST · строки 371–581

```
373 Если (AUTORTFM_UNLIKELY(InvalidNode == Root))
375   Вызывает AUTORTFM_ASSERT(Nodes.Count == 0)
376   Записывает в Root значение AddNode(NewInterval)
377   Возвращает true
380 Объявляет — NodeIndex Current = Root;
382 Цикл — for (;;)
384   Объявляет — const FInterval Interval = Nodes.Interval(Current);
386   Если (AUTORTFM_UNLIKELY((NewInterval.Start < Interval.End) && (Interval.Start < NewInterval.End)))
388     Возвращает false
391   Если (NewInterval.Start < Interval.Start)
393     Если (AUTORTFM_UNLIKELY(NewInterval.End == Interval.Start))
395       Вызывает AUTORTFM_ASSERT(NewInterval.Start < Interval.Start)
398       Записывает в Nodes.Interval(Current).Start значение NewInterval.Start
399       Возвращает true
401     Иначе
401       Если (InvalidNode == Nodes.Left(Current))
403         Объявляет — const NodeIndex Index = AddNode(NewInterval, Current);
404         Записывает в Nodes.Left(Current) значение Index
405         Записывает в Current значение Index
406         Выходит из ближайшего цикла или switch — break;
409     Записывает в Current значение Nodes.Left(Current)
411   Иначе
413     Если (AUTORTFM_UNLIKELY(NewInterval.Start == Interval.End))
415       Вызывает AUTORTFM_ASSERT(NewInterval.End > Interval.End)
418       Записывает в Nodes.Interval(Current).End значение NewInterval.End
419       Возвращает true
421     Иначе
421       Если (InvalidNode == Nodes.Right(Current))
423         Объявляет — const NodeIndex Index = AddNode(NewInterval, Current);
424         Записывает в Nodes.Right(Current) значение Index
425         Записывает в Current значение Index
426         Выходит из ближайшего цикла или switch — break;
429     Записывает в Current значение Nodes.Right(Current)
432   Вызывает AUTORTFM_ASSERT(Root != Current)
435 Объявляет — auto IsBlack = [this](NodeIndex Index) { return (InvalidNode == Index) || (EColor::Black == Nodes.Color(Index)); };
440 Цикл — for (;;)
442   Объявляет — NodeIndex Parent = Nodes.Parent(Current);
444   Вызывает UE_AUTORTFM_ASSUME(Current != Parent)
447   Если (Parent == Root)
449     Вызывает Nodes.SetColor(Parent, EColor::Black)
450     Выходит из ближайшего цикла или switch — break;
452   Иначе
452     Если (IsBlack(Parent))
454       Выходит из ближайшего цикла или switch — break;
457   Объявляет — const NodeIndex GrandParent = Nodes.Parent(Parent);
459   Вызывает UE_AUTORTFM_ASSUME((Parent != GrandParent) && (Current != GrandParent))
461   Объявляет — const bool bParentIsLeft = Nodes.Left(GrandParent) == Parent;
464   Объявляет — const NodeIndex Uncle = bParentIsLeft ? Nodes.Right(GrandParent) : Nodes.Left(GrandParent);
466   Вызывает UE_AUTORTFM_ASSUME((GrandParent != Uncle) && (Parent != Uncle) && (Current != Uncle))
468   Если (!IsBlack(Uncle))
470     Вызывает AUTORTFM_ASSERT(IsBlack(GrandParent))
471     Вызывает Nodes.SetColor(Parent, EColor::Black)
472     Вызывает Nodes.SetColor(Uncle, EColor::Black)
474     Если (GrandParent == Root)
476       Выходит из ближайшего цикла или switch — break;
478     Иначе
480       Вызывает Nodes.SetColor(GrandParent, EColor::Red)
483     Записывает в Current значение GrandParent
484     Переходит к следующей итерации — continue;
488   Объявляет — const bool bCurrentIsLeft = Nodes.Left(Parent) == Current;
490   Если (bParentIsLeft)
492     Если (!bCurrentIsLeft)
494       Записывает в Nodes.Right(Parent) значение Nodes.Left(Current)
496       Если (InvalidNode != Nodes.Right(Parent))
498         Записывает в Nodes.Parent(Nodes.Right(Parent)) значение Parent
501       Записывает в Nodes.Parent(Parent) значение Current
502       Записывает в Nodes.Parent(Current) значение GrandParent
503       Записывает в Nodes.Left(Current) значение Parent
504       Записывает в Nodes.Left(GrandParent) значение Current
505       Вызывает std::swap(Parent, Current)
508     Записывает в Nodes.Parent(Parent) значение Nodes.Parent(GrandParent)
509     Записывает в Nodes.Left(GrandParent) значение Nodes.Right(Parent)
511     Если (InvalidNode != Nodes.Left(GrandParent))
513       Записывает в Nodes.Parent(Nodes.Left(GrandParent)) значение GrandParent
516     Записывает в Nodes.Right(Parent) значение GrandParent
517     Записывает в Nodes.Parent(GrandParent) значение Parent
519     Объявляет — const EColor bGrandParentColor = Nodes.Color(GrandParent);
520     Вызывает Nodes.SetColor(GrandParent, Nodes.Color(Parent))
521     Вызывает Nodes.SetColor(Parent, bGrandParentColor)
523   Иначе
525     Если (bCurrentIsLeft)
527       Записывает в Nodes.Left(Parent) значение Nodes.Right(Current)
529       Если (InvalidNode != Nodes.Left(Parent))
531         Записывает в Nodes.Parent(Nodes.Left(Parent)) значение Parent
534       Записывает в Nodes.Parent(Parent) значение Current
535       Записывает в Nodes.Parent(Current) значение GrandParent
536       Записывает в Nodes.Right(Current) значение Parent
537       Записывает в Nodes.Right(GrandParent) значение Current
538       Вызывает std::swap(Parent, Current)
541     Записывает в Nodes.Parent(Parent) значение Nodes.Parent(GrandParent)
542     Записывает в Nodes.Right(GrandParent) значение Nodes.Left(Parent)
544     Если (InvalidNode != Nodes.Right(GrandParent))
546       Записывает в Nodes.Parent(Nodes.Right(GrandParent)) значение GrandParent
549     Записывает в Nodes.Left(Parent) значение GrandParent
550     Записывает в Nodes.Parent(GrandParent) значение Parent
552     Объявляет — const EColor bGrandParentColor = Nodes.Color(GrandParent);
553     Вызывает Nodes.SetColor(GrandParent, Nodes.Color(Parent))
554     Вызывает Nodes.SetColor(Parent, bGrandParentColor)
557   Если (InvalidNode == Nodes.Parent(Parent))
559     Записывает в Root значение Parent
561   Иначе
563     Объявляет — const NodeIndex GreatGrandParent = Nodes.Parent(Parent);
565     Если (GrandParent == Nodes.Left(GreatGrandParent))
567       Записывает в Nodes.Left(GreatGrandParent) значение Parent
569     Иначе
571       Записывает в Nodes.Right(GreatGrandParent) значение Parent
575   Выходит из ближайшего цикла или switch — break;
578 Вызывает AssertStructureIsOk()
580 Возвращает true
```

<a id="sym-1184137"></a>

## AutoRTFM::FMemoryTracker::Insert::__anond7b4b47e0102

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 436 · function

```
AutoRTFM::FMemoryTracker::Insert::__anond7b4b47e0102(NodeIndex Index)
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — [this]
437 Возвращает (InvalidNode == Index) || (EColor::Black == Nodes.Color(Index))
```

<a id="sym-1184138"></a>

## AutoRTFM::FMemoryTracker::Query

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 583 · function

```
UE_AUTORTFM_FORCENOINLINE bool AutoRTFM::FMemoryTracker::Query(const void * const Address,const size_t Size) const
```

AST · строки 583–611

```
585 Если (AUTORTFM_UNLIKELY(InvalidNode == Root))
587   Возвращает false
590 Объявляет — const FInterval QueryInterval{Address, Size};
592 Объявляет — NodeIndex Current = Root;
594 Тело цикла — do
596   Объявляет — const FInterval Interval = Nodes.Interval(Current);
601   Если ((QueryInterval.Start < Interval.End) && (Interval.Start < QueryInterval.End))
603     Возвращает true
606   Объявляет — const NodeIndex* Next = (QueryInterval.Start < Interval.End) ? Nodes.Ptrs.Left : Nodes.Ptrs.Right;
607   Записывает в Current значение Next[Current]
594 Условие продолжения — (InvalidNode != Current)
610 Возвращает false
```

<a id="sym-1184139"></a>

## AutoRTFM::FMemoryTracker::AssertStructureIsOk

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 613 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FMemoryTracker::AssertStructureIsOk() const
```

AST · строки 613–622

```
615 Если (bExtraDebugging)
617   Если (InvalidNode != Root)
619     Вызывает AssertNodeIsOk(Root)
```

<a id="sym-1184140"></a>

## AutoRTFM::FMemoryTracker::AssertNodeIsOk

Source/Runtime/AutoRTFM/Private/MemoryTracker.h, строка 624 · function

```
UE_AUTORTFM_FORCENOINLINE void AutoRTFM::FMemoryTracker::AssertNodeIsOk(NodeIndex Index) const
```

AST · строки 624–660

```
628 Если (bExtraDebugging)
630   Вызывает AUTORTFM_ASSERT(InvalidNode != Index)
631   Вызывает AUTORTFM_ASSERT(Index < Nodes.Count)
633   Объявляет — const NodeIndex Parent = Nodes.Parent(Index);
634   Объявляет — const NodeIndex Left = Nodes.Left(Index);
635   Объявляет — const NodeIndex Right = Nodes.Right(Index);
637   Если (InvalidNode == Parent)
639     Вызывает AUTORTFM_ASSERT(Root == Index)
641   Иначе
643     Вызывает AUTORTFM_ASSERT(Nodes.Color(Parent) == EColor::Black || Nodes.Color(Index) == EColor::Black)
644     Вызывает AUTORTFM_ASSERT((Nodes.Left(Parent) == Index) ^ (Nodes.Right(Parent) == Index))
647   Вызывает AUTORTFM_ASSERT(Left != Index)
648   Вызывает AUTORTFM_ASSERT(Right != Index)
650   Если (InvalidNode != Left)
652     Вызывает AssertNodeIsOk(Left)
655   Если (InvalidNode != Right)
657     Вызывает AssertNodeIsOk(Right)
```

<a id="sym-1184141"></a>

## AutoRTFM::ResetAutoRTFMMetrics

Source/Runtime/AutoRTFM/Private/Metrics.cpp, строка 17 · function

```
void AutoRTFM::ResetAutoRTFMMetrics()
```

AST · строки 17–20

```
19 Записывает в GAutoRTFMMetrics значение {}
```

<a id="sym-1184142"></a>

## AutoRTFM::GetAutoRTFMMetrics

Source/Runtime/AutoRTFM/Private/Metrics.cpp, строка 22 · function

```
FAutoRTFMMetrics AutoRTFM::GetAutoRTFMMetrics()
```

AST · строки 22–25

```
24 Возвращает GAutoRTFMMetrics
```

<a id="sym-1184143"></a>

## AutoRTFM::ConvertMetricsToCSV

Source/Runtime/AutoRTFM/Private/Metrics.cpp, строка 27 · function

```
bool AutoRTFM::ConvertMetricsToCSV(const FAutoRTFMMetrics & Metrics,char * Buffer,int BufferLength)
```

AST с фрагментами · строки 27–56

```
29 Объявляет — int Appended = snprintf(Buffer, BufferLength, "%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64, Metrics.NumTopLevelTransactionsCompleted, Metrics.NumTransactionsStarted, Metrics.NumTransactionsCommitted, Metrics.NumTransactionsAborted, Metrics.NumRequestedAborts, Metrics.NumRequestedCascadingAborts, Metrics.NumRequestedCascadingRetries, Metrics.NumTransactionalViolations, Metrics.OverallPeakMemoryUsage, Metrics.ActiveTransactionPeakMemoryUsage);
35 Если (UNLIKELY(Appended < 0 || Appended >= BufferLength))
37   Возвращает false
40 Обновляет Buffer операцией += с Appended
41 Обновляет BufferLength операцией -= с Appended
43 Перебор — for (uint32_t Entry : Metrics.MemoryUsageHistogram)
45   Записывает в Appended значение snprintf(Buffer, BufferLength, ",%" PRIu32, Entry)
46   Если (UNLIKELY(Appended < 0 || Appended >= BufferLength))
48     Возвращает false
51   Обновляет Buffer операцией += с Appended
52   Обновляет BufferLength операцией -= с Appended
55 Возвращает true
```

<a id="sym-1184144"></a>

## AutoRTFM::UpdatePeakMemoryUsageMetrics

Source/Runtime/AutoRTFM/Private/Metrics.cpp, строка 58 · function

```
void AutoRTFM::UpdatePeakMemoryUsageMetrics(size_t MemoryUsed)
```

AST · строки 58–62

```
60 Записывает в GAutoRTFMMetrics.OverallPeakMemoryUsage значение std::max(GAutoRTFMMetrics.OverallPeakMemoryUsage, MemoryUsed)
61 Записывает в GAutoRTFMMetrics.ActiveTransactionPeakMemoryUsage значение std::max(GAutoRTFMMetrics.ActiveTransactionPeakMemoryUsage, MemoryUsed)
```

<a id="sym-1184145"></a>

## AutoRTFM::UpdateMemoryUsageHistogram

Source/Runtime/AutoRTFM/Private/Metrics.cpp, строка 64 · function

```
void AutoRTFM::UpdateMemoryUsageHistogram()
```

AST · строки 64–74

```
67 Объявляет — size_t BucketIndex = AutoRTFM::Log2(GAutoRTFMMetrics.ActiveTransactionPeakMemoryUsage);
68 Объявляет — uint32_t& Bucket = GAutoRTFMMetrics.MemoryUsageHistogram[BucketIndex];
69 Обновляет Bucket операцией += с AUTORTFM_LIKELY(Bucket < UINT32_MAX)
72 Операция — GAutoRTFMMetrics.NumTopLevelTransactionsCompleted++
73 Записывает в GAutoRTFMMetrics.ActiveTransactionPeakMemoryUsage значение 0
```

<a id="sym-1184146"></a>

## AutoRTFM::ConvertMetricsToCSV

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 15 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ConvertMetricsToCSV(const FAutoRTFMMetrics & Metrics,char * Buffer,int BufferLength)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184143)

Комментарий исходника

```
Converts an AutoRTFM metrics struct into CSV-formatted text.
```

<a id="sym-1184147"></a>

## AutoRTFM::IncrementNumTransactionsStartedMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 18 · function

```
void AutoRTFM::IncrementNumTransactionsStartedMetric(size_t Amount=1)
```

AST · строки 18–22

```
20 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
21 Обновляет GAutoRTFMMetrics.NumTransactionsStarted операцией += с Amount
```

<a id="sym-1184148"></a>

## AutoRTFM::IncrementNumTransactionsCommittedMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 25 · function

```
void AutoRTFM::IncrementNumTransactionsCommittedMetric(size_t Amount=1)
```

AST · строки 25–29

```
27 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
28 Обновляет GAutoRTFMMetrics.NumTransactionsCommitted операцией += с Amount
```

<a id="sym-1184149"></a>

## AutoRTFM::IncrementNumTransactionsAbortedMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 32 · function

```
void AutoRTFM::IncrementNumTransactionsAbortedMetric(size_t Amount=1)
```

AST · строки 32–36

```
34 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
35 Обновляет GAutoRTFMMetrics.NumTransactionsAborted операцией += с Amount
```

<a id="sym-1184150"></a>

## AutoRTFM::IncrementNumRequestedAbortsMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 39 · function

```
void AutoRTFM::IncrementNumRequestedAbortsMetric(size_t Amount=1)
```

AST · строки 39–43

```
41 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
42 Обновляет GAutoRTFMMetrics.NumRequestedAborts операцией += с Amount
```

<a id="sym-1184151"></a>

## AutoRTFM::IncrementNumRequestedCascadingAbortsMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 46 · function

```
void AutoRTFM::IncrementNumRequestedCascadingAbortsMetric(size_t Amount=1)
```

AST · строки 46–50

```
48 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
49 Обновляет GAutoRTFMMetrics.NumRequestedCascadingAborts операцией += с Amount
```

<a id="sym-1184152"></a>

## AutoRTFM::IncrementNumRequestedCascadingRetriesMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 53 · function

```
void AutoRTFM::IncrementNumRequestedCascadingRetriesMetric(size_t Amount=1)
```

AST · строки 53–57

```
55 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
56 Обновляет GAutoRTFMMetrics.NumRequestedCascadingRetries операцией += с Amount
```

<a id="sym-1184153"></a>

## AutoRTFM::IncrementNumTransactionalViolationsMetric

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 60 · function

```
void AutoRTFM::IncrementNumTransactionalViolationsMetric(size_t Amount=1)
```

AST · строки 60–64

```
62 Объявляет — extern AutoRTFM::FAutoRTFMMetrics GAutoRTFMMetrics;
63 Обновляет GAutoRTFMMetrics.NumTransactionalViolations операцией += с Amount
```

<a id="sym-1184154"></a>

## AutoRTFM::UpdatePeakMemoryUsageMetrics

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 67 · prototype

```
void AutoRTFM::UpdatePeakMemoryUsageMetrics(size_t MemoryUsed=FMemoryStats::GetTotalBytesAllocated ())
```

[Разбор связанной реализации](symbols-1185.md#sym-1184144)

Комментарий исходника

```
Updates the peak memory usage metrics with the passed-in value, if it's higher than the current peak value.
```

<a id="sym-1184155"></a>

## AutoRTFM::UpdateMemoryUsageHistogram

Source/Runtime/AutoRTFM/Private/MetricsPriv.h, строка 70 · prototype

```
void AutoRTFM::UpdateMemoryUsageHistogram()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184145)

Комментарий исходника

```
Updates the memory histogram metric, and resets the current-transaction peak memory usage metric.
```

<a id="sym-1184156"></a>

## AutoRTFM::TPool::TPool

Source/Runtime/AutoRTFM/Private/Pool.h, строка 32 · prototype

```
AutoRTFM::TPool::TPool()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184157"></a>

## AutoRTFM::TPool::Take

Source/Runtime/AutoRTFM/Private/Pool.h, строка 36 · function

```
FItem * AutoRTFM::TPool::Take(ArgumentTypes &&...Arguments)
```

AST · строки 36–56

```
38 Объявляет — void* Memory = nullptr;
39 Если (FreeList)
42   Записывает в Memory значение FreeList
43   Записывает в FreeList значение FreeList->Next
45 Иначе
48   Записывает в Memory значение Allocator.Allocate(EntrySize, EntryAlignment)
49   Операция — NumAllocated++
52 Вызывает AUTORTFM_ASSERT(NumInUse < NumAllocated)
53 Операция — NumInUse++
55 Возвращает new (Memory) FItem(std::forward<ArgumentTypes>(Arguments)...)
```

<a id="sym-1184158"></a>

## AutoRTFM::TPool::Return

Source/Runtime/AutoRTFM/Private/Pool.h, строка 60 · function

```
void AutoRTFM::TPool::Return(FItem * Item)
```

AST · строки 60–72

```
63 Вызывает Item->~FItem()
66 Объявляет — TFreeEntry* FreeEntry = reinterpret_cast<TFreeEntry*>(Item);
67 Записывает в FreeEntry->Next значение FreeList
68 Записывает в FreeList значение FreeEntry
70 Вызывает AUTORTFM_ASSERT(NumInUse > 0)
71 Операция — NumInUse--
```

<a id="sym-1184159"></a>

## AutoRTFM::TPool::Reset

Source/Runtime/AutoRTFM/Private/Pool.h, строка 76 · function

```
void AutoRTFM::TPool::Reset(bool bIgnoreNonReturned=false)
```

AST · строки 76–83

```
78 Вызывает AUTORTFM_ASSERT(bIgnoreNonReturned || NumInUse == 0)
79 Вызывает Allocator.FreeAll()
80 Записывает в NumInUse значение 0
81 Записывает в NumAllocated значение 0
82 Записывает в FreeList значение nullptr
```

<a id="sym-1184160"></a>

## AutoRTFM::TPool::GetNumAllocated

Source/Runtime/AutoRTFM/Private/Pool.h, строка 86 · function

```
size_t AutoRTFM::TPool::GetNumAllocated() const
```

AST · строки 86–89

```
88 Возвращает NumAllocated
```

<a id="sym-1184161"></a>

## AutoRTFM::TPool::GetNumInUse

Source/Runtime/AutoRTFM/Private/Pool.h, строка 92 · function

```
size_t AutoRTFM::TPool::GetNumInUse() const
```

AST · строки 92–95

```
94 Возвращает NumInUse
```

<a id="sym-1184162"></a>

## AutoRTFM::TPool::TPool

Source/Runtime/AutoRTFM/Private/Pool.h, строка 109 · prototype

```
AutoRTFM::TPool::TPool(TPool &&)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184163"></a>

## AutoRTFM::TPool::TPool

Source/Runtime/AutoRTFM/Private/Pool.h, строка 110 · prototype

```
AutoRTFM::TPool::TPool(const TPool &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184164"></a>

## AutoRTFM::TPool::operator =

Source/Runtime/AutoRTFM/Private/Pool.h, строка 111 · prototype

```
TPool & AutoRTFM::TPool::operator =(const TPool &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184165"></a>

## AutoRTFM::TPool::operator =

Source/Runtime/AutoRTFM/Private/Pool.h, строка 112 · prototype

```
TPool & AutoRTFM::TPool::operator =(TPool &&)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184166"></a>

## AutoRTFM::ForTheRuntime::ReportAutoRTFMHazard

Source/Runtime/AutoRTFM/Private/ReportHazard.cpp, строка 8 · function

```
void AutoRTFM::ForTheRuntime::ReportAutoRTFMHazard(EHazardType HazardType)
```

Границы Ctags · строки 8–114

```
10 Объявляет — static constexpr const char Banner[] = R"(
             _         _        ____ _____ _____ __  __   _   _                        _
            / \  _   _| |_ ___ |  _ \_   _|  ___|  \/  | | | | | __ _ ______ _ _ __ __| |
  _____    / _ \| | | | __/ _ \| |_) || | | |_  | |\/| | | |_| |/ _` |_  / _` | '__/ _` |  _____
 |_____|  / ___ \ |_| | || (_) |  _ < | | |  _| | |  | | |  _  | (_| |/ / (_| | | | (_| | |_____|
         /_/   \_\__,_|\__\___/|_| \_\|_| |_|   |_|  |_| |_| |_|\__,_/___\__,_|_|  \__,_|

New to AutoRTFM? See Engine/Source/Runtime/AutoRTFM/Documentation/README.md for more info.
)";
20 Объявляет — const char* Message = "An unknown error occurred.";
22 Выбор ветви — switch (HazardType)
24   Ветка EHazardType::CriticalSection
25     Записывает в Message значение R"(
A critical section was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native
critical sections, but it does support transactionally-safe critical sections that can be used instead.

Use the call stack below to find the FCriticalSection accessed immediately before this error occurred, and
replace it with FTransactionallySafeCriticalSection. If FScopeLock is used, replace it with UE::TScopeLock.
)"
32     Выходит из ближайшего цикла или switch — break;
34   Ветка EHazardType::RWLock
35     Записывает в Message значение R"(
A read-write lock was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native
read-write locks, but it does support transactionally-safe read-write locks that can be used instead.

Use the call stack below to find the FRWLock accessed immediately before this error occurred, and
replace it with FTransactionallySafeRWLock. If FReadScopeLock, FWriteScopeLock or FRWScopeLock are
used, replace them with UE::TReadScopeLock, UE::TWriteScopeLock or UE::TRWScopeLock.
)"
43     Выходит из ближайшего цикла или switch — break;
45   Ветка EHazardType::Mutex
46     Записывает в Message значение R"(
A mutex was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native mutexes, but
it does support transactionally-safe mutexes that can be used instead.

Use the call stack below to find the FMutex accessed immediately before this error occurred, and
replace it with FTransactionallySafeMutex.
)"
53     Выходит из ближайшего цикла или switch — break;
55   Ветка EHazardType::RecursiveMutex
56     Записывает в Message значение R"(
A recursive mutex was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native
recursive mutexes, but it does support transactionally-safe recursive mutexes that can be used instead.

Use the call stack below to find the FRecursiveMutex accessed immediately before this error occurred,
and replace it with FTransactionallySafeRecursiveMutex.
)"
63     Выходит из ближайшего цикла или switch — break;
65   Ветка EHazardType::SharedMutex
66     Записывает в Message значение R"(
A shared mutex was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native
shared mutexes, but it does support transactionally-safe shared mutexes that can be used instead.

Use the call stack below to find the FSharedMutex accessed immediately before this error occurred,
and replace it with FTransactionallySafeSharedMutex.
)"
73     Выходит из ближайшего цикла или switch — break;
75   Ветка EHazardType::OpenFree
76     Записывает в Message значение R"(
Memory has been freed from the open while inside an AutoRTFM transaction. This memory was allocated
or written-to from the closed within the same transaction; freeing it makes rollback impossible.

Use the call stack below to find the location of the free call; the open block will be further up in
the stack. If possible, avoid going into the open at all; if it is unavoidable, ensure that memory
is never modified or freed from the open if it might also be written-to from the closed.
)"
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EHazardType::SpscQueue
87     Записывает в Message значение R"(
An SPSC queue was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native SPSC
queues, but it does support transactionally-safe SPSC queues that can be used instead.

Use the call stack below to find the TSpscQueue accessed immediately before this error occurred,
and replace it with TTransactionallySafeSpscQueue.
)"
94     Выходит из ближайшего цикла или switch — break;
96   Ветка EHazardType::MpscQueue
97     Записывает в Message значение R"(
An MPSC queue was accessed while inside an AutoRTFM transaction. AutoRTFM doesn't support native MPSC
queues, but it does support transactionally-safe MPSC queues that can be used instead.

Use the call stack below to find the TMpscQueue accessed immediately before this error occurred,
and replace it with TTransactionallySafeMpscQueue.
)"
104     Выходит из ближайшего цикла или switch — break;
106   Ветка default
107     Вызывает AUTORTFM_ENSURE_MSG(false, "Unrecognized hazard type %d", (int)HazardType)
108     Выходит из ближайшего цикла или switch — break;
111 Вызывает AUTORTFM_WARN("%s%s", Banner, Message)
112 Вызывает ::AutoRTFM::LogWithCallstack(autortfm_log_warn, "Call stack:")
113 Вызывает AUTORTFM_REPORT_ERROR("Failure was caused by an AutoRTFM hazard.")
```

<a id="sym-1184167"></a>

## AutoRTFM::Sanitizer::FOSAllocator::Allocate

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 24 · function

```
void * AutoRTFM::Sanitizer::FOSAllocator::Allocate(size_t Size,size_t Alignment)
```

AST · строки 24–30

```
26 Объявляет — void* Ptr = malloc(Size);
27 Вызывает AUTORTFM_ASSERT(Ptr)
28 Вызывает AUTORTFM_ASSERT((reinterpret_cast<uintptr_t>(Ptr) & (Alignment - 1)) == 0)
29 Возвращает Ptr
```

<a id="sym-1184168"></a>

## AutoRTFM::Sanitizer::FOSAllocator::Reallocate

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 32 · function

```
void * AutoRTFM::Sanitizer::FOSAllocator::Reallocate(void * Pointer,size_t Size,size_t Alignment,size_t PreviousSize)
```

AST · строки 32–38

```
34 Объявляет — void* Ptr = realloc(Pointer, Size);
35 Вызывает AUTORTFM_ASSERT(Ptr)
36 Вызывает AUTORTFM_ASSERT((reinterpret_cast<uintptr_t>(Ptr) & (Alignment - 1)) == 0)
37 Возвращает Ptr
```

<a id="sym-1184169"></a>

## AutoRTFM::Sanitizer::FOSAllocator::AllocateZeroed

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 40 · function

```
void * AutoRTFM::Sanitizer::FOSAllocator::AllocateZeroed(size_t Size,size_t Alignment)
```

AST · строки 40–46

```
42 Объявляет — void* Ptr = calloc(1, Size);
43 Вызывает AUTORTFM_ASSERT(Ptr)
44 Вызывает AUTORTFM_ASSERT((reinterpret_cast<uintptr_t>(Ptr) & (Alignment - 1)) == 0)
45 Возвращает Ptr
```

<a id="sym-1184170"></a>

## AutoRTFM::Sanitizer::FOSAllocator::Free

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 48 · function

```
void AutoRTFM::Sanitizer::FOSAllocator::Free(void * Ptr,size_t Size)
```

Передаёт управление free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает free(Ptr)
```

<a id="sym-1184171"></a>

## AutoRTFM::Sanitizer::FSanitizer::FConflictingWrite::Report

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 82 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::FConflictingWrite::Report() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184204)

Комментарий исходника

```
Report the conflicting write, aborting the application if severity is autortfm_log_fatal.
As logging the conflicting write may call back into autortfm_sanitizer_open_write(), this
must be called without the FSanitizer lock held.
```

<a id="sym-1184172"></a>

## AutoRTFM::Sanitizer::FSanitizer::Initialize

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 91 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::Initialize()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184192)

<a id="sym-1184173"></a>

## AutoRTFM::Sanitizer::FSanitizer::Shutdown

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 92 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::Shutdown()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184193)

<a id="sym-1184174"></a>

## AutoRTFM::Sanitizer::FSanitizer::DisableTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 94 · prototype

```
FDisableHandle AutoRTFM::Sanitizer::FSanitizer::DisableTransaction()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184194)

<a id="sym-1184175"></a>

## AutoRTFM::Sanitizer::FSanitizer::ReenableTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 95 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::ReenableTransaction(FDisableHandle)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184195)

<a id="sym-1184176"></a>

## AutoRTFM::Sanitizer::FSanitizer::NumberOfIssuesFound

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 97 · prototype

```
size_t AutoRTFM::Sanitizer::FSanitizer::NumberOfIssuesFound() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184196)

<a id="sym-1184177"></a>

## AutoRTFM::Sanitizer::FSanitizer::StartTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 99 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::StartTransaction(TransactionID ID,FStackRange StackRange)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184197)

<a id="sym-1184178"></a>

## AutoRTFM::Sanitizer::FSanitizer::CommitTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 100 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::CommitTransaction(TransactionID ID)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184198)

<a id="sym-1184179"></a>

## AutoRTFM::Sanitizer::FSanitizer::AbortTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 101 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::AbortTransaction(TransactionID ID)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184199)

<a id="sym-1184180"></a>

## AutoRTFM::Sanitizer::FSanitizer::OpenWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 103 · prototype

```
FConflictingWrite * AutoRTFM::Sanitizer::FSanitizer::OpenWrite(void * Ptr,size_t Size,void * ProgramCounter)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184200)

<a id="sym-1184181"></a>

## AutoRTFM::Sanitizer::FSanitizer::ClosedWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 104 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::ClosedWrite(TransactionID ID,void * Ptr,size_t Size,void * ProgramCounter)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184201)

<a id="sym-1184182"></a>

## AutoRTFM::Sanitizer::FSanitizer::PopTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 120 · prototype

```
void AutoRTFM::Sanitizer::FSanitizer::PopTransaction(TransactionID ID)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184202)

<a id="sym-1184183"></a>

## AutoRTFM::Sanitizer::FSanitizer::GetCallstackHandle

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 122 · prototype

```
FCallstackTree::FHandle AutoRTFM::Sanitizer::FSanitizer::GetCallstackHandle(void * ProgramCounter)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184203)

<a id="sym-1184184"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::FLock

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 137 · function

```
AutoRTFM::Sanitizer::FSanitizer::FLock::FLock()
```

AST · строки 137–146

```
139 Если (!bLockedOnThisThread)
141   Вызывает Mutex.lock()
142   Записывает в bLockedOnThisThread значение true
143   Записывает в Sanitizer значение FSanitizer::Instance
144   Записывает в bHoldsLock значение true
```

<a id="sym-1184185"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::~FLock

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 148 · function

```
AutoRTFM::Sanitizer::FSanitizer::FLock::~FLock()
```

AST · строки 148–156

```
150 Если (bHoldsLock)
152   Вызывает AUTORTFM_ASSERT_DEBUG(bLockedOnThisThread)
153   Записывает в bLockedOnThisThread значение false
154   Вызывает Mutex.unlock()
```

<a id="sym-1184186"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::operator bool

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 158 · function

```
AutoRTFM::Sanitizer::FSanitizer::FLock::operator bool() const
```

Границы Ctags · строки 158–161

```
160 Возвращает Sanitizer
```

<a id="sym-1184187"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::operator ->

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 163 · function

```
FSanitizer * AutoRTFM::Sanitizer::FSanitizer::FLock::operator ->() const
```

AST · строки 163–166

```
165 Возвращает Sanitizer
```

<a id="sym-1184188"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::FLock

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 169 · prototype

```
AutoRTFM::Sanitizer::FSanitizer::FLock::FLock(const FLock &)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184189"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::FLock

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 170 · prototype

```
AutoRTFM::Sanitizer::FSanitizer::FLock::FLock(FLock &&)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184190"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::operator =

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 171 · prototype

```
const FLock & AutoRTFM::Sanitizer::FSanitizer::FLock::operator =(const FLock &)
```

Явное объявление · строки 171–171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184191"></a>

## AutoRTFM::Sanitizer::FSanitizer::FLock::operator =

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 172 · prototype

```
FLock && AutoRTFM::Sanitizer::FSanitizer::FLock::operator =(FLock &&)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184192"></a>

## AutoRTFM::Sanitizer::FSanitizer::Initialize

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 184 · function

```
void AutoRTFM::Sanitizer::FSanitizer::Initialize()
```

AST · строки 184–187

```
186 Записывает в Instance значение New<FOSAllocator, FSanitizer>()
```

<a id="sym-1184193"></a>

## AutoRTFM::Sanitizer::FSanitizer::Shutdown

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 189 · function

```
void AutoRTFM::Sanitizer::FSanitizer::Shutdown()
```

AST · строки 189–193

```
191 Вызывает Delete<FOSAllocator>(Instance)
192 Записывает в Instance значение nullptr
```

<a id="sym-1184194"></a>

## AutoRTFM::Sanitizer::FSanitizer::DisableTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 195 · function

```
FDisableHandle AutoRTFM::Sanitizer::FSanitizer::DisableTransaction()
```

AST · строки 195–202

```
197 Если (CurrentTransaction)
199   Операция — CurrentTransaction->DisableCount++
201 Возвращает CurrentTransaction
```

<a id="sym-1184195"></a>

## AutoRTFM::Sanitizer::FSanitizer::ReenableTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 204 · function

```
void AutoRTFM::Sanitizer::FSanitizer::ReenableTransaction(FDisableHandle Handle)
```

AST · строки 204–215

```
206 Цикл — for (FTransaction* Transaction = CurrentTransaction; Transaction; Transaction = Transaction->Parent)
208   Если (Handle == Transaction)
210     Вызывает AUTORTFM_ASSERT(Transaction->DisableCount > 0)
211     Операция — Transaction->DisableCount--
212     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1184196"></a>

## AutoRTFM::Sanitizer::FSanitizer::NumberOfIssuesFound

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 217 · function

```
size_t AutoRTFM::Sanitizer::FSanitizer::NumberOfIssuesFound() const
```

AST · строки 217–220

```
219 Возвращает NumIssues
```

<a id="sym-1184197"></a>

## AutoRTFM::Sanitizer::FSanitizer::StartTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 222 · function

```
void AutoRTFM::Sanitizer::FSanitizer::StartTransaction(TransactionID ID,FStackRange StackRange)
```

AST · строки 222–227

```
224 Объявляет — size_t DisableCount = CurrentTransaction ? CurrentTransaction->DisableCount : 0;
225 Записывает в CurrentTransaction значение New<FOSAllocator, FTransaction>(ID, CurrentTransaction, StackRange, DisableCount)
226 Операция — NumTransactionsRunning++
```

<a id="sym-1184198"></a>

## AutoRTFM::Sanitizer::FSanitizer::CommitTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 229 · function

```
void AutoRTFM::Sanitizer::FSanitizer::CommitTransaction(TransactionID ID)
```

AST · строки 229–246

```
231 Объявляет — FTransaction* const Transaction = CurrentTransaction;
233 Если (FTransaction* const Parent = Transaction->Parent)
235   Перебор — for (TClosedWriteTree::FIntervalAndData Entry : Transaction->ClosedWrites)
237     Объявляет — const void* Address = reinterpret_cast<void*>(Entry.Interval.Start);
238     Если (!Parent->StackRange.Contains(Address))
240       Вызывает Parent->ClosedWrites.Insert(Address, Entry.Interval.Size(), Entry.Data)
245 Вызывает PopTransaction(ID)
```

<a id="sym-1184199"></a>

## AutoRTFM::Sanitizer::FSanitizer::AbortTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 248 · function

```
void AutoRTFM::Sanitizer::FSanitizer::AbortTransaction(TransactionID ID)
```

Передаёт управление PopTransaction с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает PopTransaction(ID)
```

<a id="sym-1184200"></a>

## AutoRTFM::Sanitizer::FSanitizer::OpenWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 253 · function

```
FSanitizer::FConflictingWrite * AutoRTFM::Sanitizer::FSanitizer::OpenWrite(void * Ptr,size_t Size,void * ProgramCounter)
```

AST · строки 253–316

```
255 Если (!CurrentTransaction || CurrentTransaction->DisableCount)
257   Возвращает nullptr
262 Объявляет — bool bHasOverlap = false;
263 Цикл — for (FTransaction* Transaction = CurrentTransaction; Transaction && !bHasOverlap; Transaction = Transaction->Parent)
265   Записывает в bHasOverlap значение Transaction->ClosedWrites.Overlaps(Ptr, Size)
268 Если (AUTORTFM_LIKELY(!bHasOverlap))
270   Возвращает nullptr
274 Объявляет — size_t NumClosedWrites = 0;
275 Объявляет — size_t TotalClosedWrites = 0;
276 Объявляет — FConflictingWrite::FClosedWriteEntry ClosedWrites[MaxReportedClosedWrites];
278 Цикл — for (FTransaction* Transaction = CurrentTransaction; Transaction; Transaction = Transaction->Parent)
280   Перебор — for (TClosedWriteTree::FIntervalAndData Entry : Transaction->ClosedWrites.Get(Ptr, Size))
282     Если (NumClosedWrites < MaxReportedClosedWrites)
284       Записывает в ClosedWrites[NumClosedWrites] значение {Entry.Interval, CallstackTree.Get(Entry.Data)}
285       Операция — NumClosedWrites++
287     Операция — TotalClosedWrites++
291 Объявляет — const autortfm_log_severity Severity = (Mode == Sanitizer::EMode::Error) ? autortfm_log_error : autortfm_log_warn;
292 Объявляет — FCallstackTree::FHandle const OpenHandle = GetCallstackHandle(ProgramCounter);
294 Если (Severity == autortfm_log_warn)
296   Если (!ReportedCallstacks.emplace(OpenHandle).second)
298     Возвращает nullptr
302 Операция — NumIssues++
304 Объявляет — FConflictingWrite* Result = New<FOSAllocator, FConflictingWrite>();
305 Записывает в Result->Severity значение Severity
306 Записывает в Result->Ptr значение Ptr
307 Записывает в Result->Size значение Size
308 Записывает в Result->OpenWriteCallstack значение CallstackTree.Get(OpenHandle)
309 Записывает в Result->NumClosedWrites значение NumClosedWrites
310 Записывает в Result->TotalClosedWrites значение TotalClosedWrites
311 Цикл — for (size_t I = 0; I < NumClosedWrites; I++)
313   Записывает в Result->ClosedWrites[I] значение ClosedWrites[I]
315 Возвращает Result
```

<a id="sym-1184201"></a>

## AutoRTFM::Sanitizer::FSanitizer::ClosedWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 318 · function

```
void AutoRTFM::Sanitizer::FSanitizer::ClosedWrite(TransactionID ID,void * Ptr,size_t Size,void * ProgramCounter)
```

AST · строки 318–326

```
320 Объявляет — FTransaction* const Transaction = CurrentTransaction;
321 Вызывает AUTORTFM_ASSERT(Transaction->ID == ID)
323 Объявляет — FCallstackTree::FHandle const CallstackHandle = bRecordClosedWriteCallstacks ? GetCallstackHandle(ProgramCounter) : FCallstackTree::InvalidHandle;
325 Вызывает Transaction->ClosedWrites.Insert(Ptr, Size, CallstackHandle)
```

<a id="sym-1184202"></a>

## AutoRTFM::Sanitizer::FSanitizer::PopTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 328 · function

```
void AutoRTFM::Sanitizer::FSanitizer::PopTransaction(TransactionID ID)
```

AST · строки 328–335

```
330 Вызывает AUTORTFM_ASSERT(ID == CurrentTransaction->ID)
331 Объявляет — FTransaction* const Parent = CurrentTransaction->Parent;
332 Вызывает Delete<FOSAllocator>(CurrentTransaction)
333 Записывает в CurrentTransaction значение Parent
334 Операция — --NumTransactionsRunning
```

<a id="sym-1184203"></a>

## AutoRTFM::Sanitizer::FSanitizer::GetCallstackHandle

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 337 · function

```
FSanitizer::FCallstackTree::FHandle AutoRTFM::Sanitizer::FSanitizer::GetCallstackHandle(void * ProgramCounter)
```

AST · строки 337–360

```
339 Объявляет — static constexpr size_t MaxCallstack = 128;
340 Объявляет — autortfm_callstack_frame Callstack[MaxCallstack];
341 Объявляет — size_t const NumCaptured = GExternAPI.CaptureCallstack(MaxCallstack, Callstack);
344 Объявляет — size_t FramesToSkip = 0;
345 Цикл — for (size_t I = 0, N = std::min(NumCaptured, static_cast<size_t>(8)); I < N; I++)
347   Если (reinterpret_cast<autortfm_callstack_frame>(ProgramCounter) == Callstack[I])
349     Обновляет FramesToSkip операцией += с I
350     Выходит из ближайшего цикла или switch — break;
354 Если (NumCaptured <= FramesToSkip)
356   Возвращает FCallstackTree::InvalidHandle
359 Возвращает CallstackTree.Add(NumCaptured - FramesToSkip, Callstack + FramesToSkip)
```

<a id="sym-1184204"></a>

## AutoRTFM::Sanitizer::FSanitizer::FConflictingWrite::Report

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 362 · function

```
void AutoRTFM::Sanitizer::FSanitizer::FConflictingWrite::Report() const
```

Границы Ctags · строки 362–440

```
364 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
365 Вызывает AUTORTFM_LOG_AT_SEVERITY( Severity, "********************************************************************************************")
367 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: 0x%zu bytes at %p was modified in the closed and now the open.", Size, Ptr)
368 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "This may lead to memory corruption if the transaction is aborted.")
369 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
371 Если (TotalClosedWrites == 0)
373   Если (!bRecordClosedWriteCallstacks)
375     Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: Transactional write callstack recording is not enabled.")
376     Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: Enable to see callstack of the last closed write.")
379 Иначе
379   Если (TotalClosedWrites == 1)
382     Объявляет — const FClosedWriteEntry& Entry = ClosedWrites[0];
383     Если (!Entry.Callstack.IsEmpty())
385       Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: The last transactional write to this address was at:")
386       Вызывает GExternAPI.LogCallstack(Severity, Entry.Callstack.Num(), &Entry.Callstack.Front())
387       Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
389     Иначе
389       Если (!bRecordClosedWriteCallstacks)
391         Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: Transactional write callstack recording is not enabled.")
392         Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: Enable to see callstack of the last closed write.")
395   Иначе
398     Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: %zu conflicting transactional write(s):", TotalClosedWrites)
399     Цикл — for (size_t I = 0; I < NumClosedWrites; I++)
401       Объявляет — const FClosedWriteEntry& Entry = ClosedWrites[I];
402       Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
403       Вызывает AUTORTFM_LOG_AT_SEVERITY( Severity, "  [%zu] 0x%zx bytes at %p:", I + 1, Entry.Interval.Size(), reinterpret_cast<void*>(Entry.Interval.Start))
405       Если (!Entry.Callstack.IsEmpty())
407         Вызывает GExternAPI.LogCallstack(Severity, Entry.Callstack.Num(), &Entry.Callstack.Front())
409       Иначе
409         Если (!bRecordClosedWriteCallstacks)
411           Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "  <callstack recording not enabled>")
414     Если (TotalClosedWrites > MaxReportedClosedWrites)
416       Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
417       Вызывает AUTORTFM_LOG_AT_SEVERITY( Severity, "  ... and %zu more conflicting write(s).", TotalClosedWrites - MaxReportedClosedWrites)
420     Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
423 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "AutoRTFMSan: The open write was at:")
424 Если (!OpenWriteCallstack.IsEmpty())
426   Вызывает GExternAPI.LogCallstack(Severity, OpenWriteCallstack.Num(), &OpenWriteCallstack.Front())
428 Иначе
430   Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "<no callstack>")
432 Вызывает AUTORTFM_LOG_AT_SEVERITY( Severity, "********************************************************************************************")
434 Вызывает AUTORTFM_LOG_AT_SEVERITY(Severity, "")
436 Если (Mode == Sanitizer::EMode::Error)
438   Вызывает AUTORTFM_FATAL("<AutoRTFMSan fatal error>")
```

<a id="sym-1184205"></a>

## AutoRTFM::Sanitizer::Initialize

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 445 · function

```
void AutoRTFM::Sanitizer::Initialize()
```

Передаёт управление FSanitizer::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает FSanitizer::Initialize()
```

<a id="sym-1184206"></a>

## AutoRTFM::Sanitizer::Shutdown

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 450 · function

```
void AutoRTFM::Sanitizer::Shutdown()
```

Передаёт управление FSanitizer::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает FSanitizer::Shutdown()
```

<a id="sym-1184207"></a>

## AutoRTFM::Sanitizer::NumberOfIssuesFound

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 455 · function

```
size_t AutoRTFM::Sanitizer::NumberOfIssuesFound()
```

AST · строки 455–459

```
457 Объявляет — FSanitizer::FLock Sanitizer;
458 Возвращает Sanitizer->NumberOfIssuesFound()
```

<a id="sym-1184208"></a>

## AutoRTFM::Sanitizer::StartTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 461 · function

```
void AutoRTFM::Sanitizer::StartTransaction(TransactionID ID,FStackRange StackRange)
```

AST · строки 461–465

```
463 Объявляет — FSanitizer::FLock Sanitizer;
464 Вызывает Sanitizer->StartTransaction(ID, StackRange)
```

<a id="sym-1184209"></a>

## AutoRTFM::Sanitizer::CommitTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 467 · function

```
void AutoRTFM::Sanitizer::CommitTransaction(TransactionID ID)
```

AST · строки 467–471

```
469 Объявляет — FSanitizer::FLock Sanitizer;
470 Вызывает Sanitizer->CommitTransaction(ID)
```

<a id="sym-1184210"></a>

## AutoRTFM::Sanitizer::AbortTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 473 · function

```
void AutoRTFM::Sanitizer::AbortTransaction(TransactionID ID)
```

AST · строки 473–477

```
475 Объявляет — FSanitizer::FLock Sanitizer;
476 Вызывает Sanitizer->AbortTransaction(ID)
```

<a id="sym-1184211"></a>

## AutoRTFM::Sanitizer::ClosedWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 479 · function

```
void AutoRTFM::Sanitizer::ClosedWrite(TransactionID ID,void * Ptr,size_t Size,void * ProgramCounter)
```

AST · строки 479–483

```
481 Объявляет — FSanitizer::FLock Sanitizer;
482 Вызывает Sanitizer->ClosedWrite(ID, Ptr, Size, ProgramCounter)
```

<a id="sym-1184212"></a>

## AutoRTFM::Sanitizer::autortfm_sanitizer_open_write

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 488 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_FORCENOINLINE UE_AUTORTFM_API void AutoRTFM::Sanitizer::autortfm_sanitizer_open_write(void * Ptr,size_t Size)
```

AST · строки 488–511

```
493 Если (AnyTransactionsInFlight() && FSanitizer::Mode != EMode::Disabled)
495   Объявляет — FSanitizer::FConflictingWrite* Err = nullptr;
497   Объявляет — FSanitizer::FLock Sanitizer;
498   Если (Sanitizer)
500     Записывает в Err значение Sanitizer->OpenWrite(Ptr, Size, __builtin_return_address(0))
504   Если (Err)
507     Вызывает Err->Report()
508     Вызывает Delete<FOSAllocator>(Err)
```

<a id="sym-1184213"></a>

## AutoRTFM::Sanitizer::GetMode

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 516 · function

```
EMode AutoRTFM::Sanitizer::GetMode()
```

AST · строки 516–519

```
518 Возвращает FSanitizer::Mode
```

<a id="sym-1184214"></a>

## AutoRTFM::Sanitizer::SetMode

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 521 · function

```
void AutoRTFM::Sanitizer::SetMode(EMode NewMode)
```

AST · строки 521–531

```
523 Если (FSanitizer::Mode != NewMode)
525   Записывает в FSanitizer::Mode значение NewMode
526   Если (GExternAPI.OnSanitizerModeChanged)
528     Вызывает GExternAPI.OnSanitizerModeChanged()
```

<a id="sym-1184215"></a>

## AutoRTFM::Sanitizer::RecordClosedWriteCallstacks

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 533 · function

```
bool AutoRTFM::Sanitizer::RecordClosedWriteCallstacks()
```

AST · строки 533–536

```
535 Возвращает FSanitizer::bRecordClosedWriteCallstacks
```

<a id="sym-1184216"></a>

## AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 538 · function

```
void AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks(bool bEnable)
```

AST · строки 538–548

```
540 Если (FSanitizer::bRecordClosedWriteCallstacks != bEnable)
542   Записывает в FSanitizer::bRecordClosedWriteCallstacks значение bEnable
543   Если (GExternAPI.OnSanitizerRecordClosedWriteCallstacksChanged)
545     Вызывает GExternAPI.OnSanitizerRecordClosedWriteCallstacksChanged()
```

<a id="sym-1184217"></a>

## AutoRTFM::Sanitizer::BeginDisable

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 550 · function

```
FDisableHandle AutoRTFM::Sanitizer::BeginDisable()
```

AST · строки 550–561

```
552 Если (AnyTransactionsInFlight() && FSanitizer::Mode != EMode::Disabled)
554   Объявляет — FSanitizer::FLock Sanitizer;
555   Если (Sanitizer)
557     Возвращает Sanitizer->DisableTransaction()
560 Возвращает nullptr
```

<a id="sym-1184218"></a>

## AutoRTFM::Sanitizer::EndDisable

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 563 · function

```
void AutoRTFM::Sanitizer::EndDisable(FDisableHandle Handle)
```

AST · строки 563–573

```
565 Если (Handle)
567   Объявляет — FSanitizer::FLock Sanitizer;
568   Если (Sanitizer)
570     Вызывает Sanitizer->ReenableTransaction(Handle)
```

<a id="sym-1184219"></a>

## AutoRTFM::Sanitizer::AnyTransactionsInFlight

Source/Runtime/AutoRTFM/Private/Sanitizer.cpp, строка 575 · function

```
bool AutoRTFM::Sanitizer::AnyTransactionsInFlight()
```

Результат определяет оператор > для левого операнда FSanitizer::NumTransactionsRunning и правого операнда 0.

AST · строки 575–578

```
577 Возвращает FSanitizer::NumTransactionsRunning > 0
```

<a id="sym-1184220"></a>

## AutoRTFM::Sanitizer::Initialize

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 16 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184221"></a>

## AutoRTFM::Sanitizer::Shutdown

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 17 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184222"></a>

## AutoRTFM::Sanitizer::NumberOfIssuesFound

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 19 · prototype

```
AUTORTFM_SANITIZER_INTERNAL size_t AutoRTFM::Sanitizer::NumberOfIssuesFound()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184223"></a>

## AutoRTFM::Sanitizer::StartTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 21 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::StartTransaction(TransactionID ID,FStackRange StackRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184224"></a>

## AutoRTFM::Sanitizer::CommitTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 22 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::CommitTransaction(TransactionID ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184225"></a>

## AutoRTFM::Sanitizer::AbortTransaction

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 23 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::AbortTransaction(TransactionID ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184226"></a>

## AutoRTFM::Sanitizer::ClosedWrite

Source/Runtime/AutoRTFM/Private/Sanitizer.h, строка 25 · prototype

```
AUTORTFM_SANITIZER_INTERNAL void AutoRTFM::Sanitizer::ClosedWrite(TransactionID ID,void * Ptr,size_t Size,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184227"></a>

## AutoRTFM::TScopedGuard::TScopedGuard

Source/Runtime/AutoRTFM/Private/ScopedGuard.h, строка 16 · function

```
AutoRTFM::TScopedGuard::TScopedGuard(T & Ref,const T & Value)
```

AST · строки 16–19

```
16 Инициализирует — : OldValue(Ref), Ref(Ref)
18 Записывает в Ref значение Value
```

<a id="sym-1184228"></a>

## AutoRTFM::TScopedGuard::~TScopedGuard

Source/Runtime/AutoRTFM/Private/ScopedGuard.h, строка 21 · function

```
AutoRTFM::TScopedGuard::~TScopedGuard()
```

Выполняет присваивание Ref из OldValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в Ref значение OldValue
```

<a id="sym-1184229"></a>

## AutoRTFM::TStack::TStack

Source/Runtime/AutoRTFM/Private/Stack.h, строка 41 · prototype

```
AutoRTFM::TStack::TStack()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184230"></a>

## AutoRTFM::TStack::TStack

Source/Runtime/AutoRTFM/Private/Stack.h, строка 44 · function

```
AutoRTFM::TStack::TStack(std::initializer_list<T> List)
```

AST · строки 44–51

```
46 Вызывает Reserve(List.size())
47 Перебор — for (const T& Item : List)
49   Вызывает Push(Item)
```

<a id="sym-1184231"></a>

## AutoRTFM::TStack::TStack

Source/Runtime/AutoRTFM/Private/Stack.h, строка 54 · function

```
AutoRTFM::TStack::TStack(const TStack & Other)
```

Передаёт управление CopyFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает CopyFrom(Other)
```

<a id="sym-1184232"></a>

## AutoRTFM::TStack::TStack

Source/Runtime/AutoRTFM/Private/Stack.h, строка 60 · function

```
AutoRTFM::TStack::TStack(TStack && Other)
```

AST · строки 60–63

```
62 Вызывает MoveFrom(std::move(Other))
```

<a id="sym-1184233"></a>

## AutoRTFM::TStack::~TStack

Source/Runtime/AutoRTFM/Private/Stack.h, строка 67 · function

```
AutoRTFM::TStack::~TStack()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Reset()
```

<a id="sym-1184234"></a>

## AutoRTFM::TStack::operator =

Source/Runtime/AutoRTFM/Private/Stack.h, строка 73 · function

```
TStack & AutoRTFM::TStack::operator =(const TStack & Other)
```

Границы Ctags · строки 73–81

```
75 Если (&Other != this)
77   Вызывает Clear()
78   Вызывает CopyFrom(Other)
80 Возвращает *this
```

<a id="sym-1184235"></a>

## AutoRTFM::TStack::operator =

Source/Runtime/AutoRTFM/Private/Stack.h, строка 84 · function

```
TStack & AutoRTFM::TStack::operator =(TStack && Other)
```

Границы Ctags · строки 84–92

```
86 Если (&Other != this)
88   Вызывает Reset()
89   Вызывает MoveFrom(std::move(Other))
91 Возвращает *this
```

<a id="sym-1184236"></a>

## AutoRTFM::TStack::Clear

Source/Runtime/AutoRTFM/Private/Stack.h, строка 95 · function

```
void AutoRTFM::TStack::Clear()
```

AST · строки 95–102

```
97 Перебор — for (T& Item : *this)
99   Вызывает Item.~T()
101 Записывает в Count значение 0
```

<a id="sym-1184237"></a>

## AutoRTFM::TStack::Reset

Source/Runtime/AutoRTFM/Private/Stack.h, строка 106 · function

```
void AutoRTFM::TStack::Reset()
```

AST · строки 106–115

```
108 Вызывает Clear()
109 Если (Data != InlineData())
111   Вызывает Free()
112   Записывает в Data значение reinterpret_cast<T*>(InlineDataBuffer)
114 Записывает в Capacity значение InlineCapacity
```

<a id="sym-1184238"></a>

## AutoRTFM::TStack::Push

Source/Runtime/AutoRTFM/Private/Stack.h, строка 118 · function

```
void AutoRTFM::TStack::Push(const T & Item)
```

AST · строки 118–127

```
120 Если (Count >= Capacity)
122   Вызывает Reserve(Capacity * 2)
125 Операция — new (Data + Count) T(Item)
126 Операция — ++Count
```

<a id="sym-1184239"></a>

## AutoRTFM::TStack::PushAll

Source/Runtime/AutoRTFM/Private/Stack.h, строка 131 · function

```
void AutoRTFM::TStack::PushAll(TStack && Other)
```

AST · строки 131–157

```
133 Объявляет — size_t NewCount = Count + Other.Count;
134 Если (NewCount >= Capacity)
136   Вызывает Reserve(std::max<size_t>(NewCount, Capacity * 2))
139 Если (std::is_trivial_v<T>)
141   Вызывает memcpy(Data + Count, Other.Data, Other.Count * sizeof(T))
143 Иначе
145   Цикл — for (size_t I = 0, N = Other.Count; I < N; I++)
147     Операция — new (Data + Count + I) T(std::move(Other.Data[I]))
148     Вызывает Other.Data[I].~T()
151 Записывает в Count значение NewCount
152 Если (Other.Data != Other.InlineData())
154   Вызывает Other.Free()
156 Вызывает Other.SetToInitialState()
```

<a id="sym-1184240"></a>

## AutoRTFM::TStack::Pop

Source/Runtime/AutoRTFM/Private/Stack.h, строка 160 · function

```
void AutoRTFM::TStack::Pop()
```

AST · строки 160–165

```
162 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Count > 0)
163 Операция — --Count
164 Вызывает Data[Count].~T()
```

<a id="sym-1184241"></a>

## AutoRTFM::TStack::Reserve

Source/Runtime/AutoRTFM/Private/Stack.h, строка 168 · function

```
void AutoRTFM::TStack::Reserve(size_t NewCapacity)
```

AST · строки 168–205

```
170 Если (NewCapacity <= Capacity)
172   Завершает вызов без значения
175 Если (std::is_trivial_v<T>)
177   Если (Data == InlineData())
179     Объявляет — T* NewData = reinterpret_cast<T*>(Allocator::Allocate(NewCapacity * sizeof(T), alignof(T)));
180     Вызывает memcpy(NewData, InlineDataBuffer, Count * sizeof(T))
181     Записывает в Data значение NewData
183   Иначе
185     Объявляет — size_t const PreviousSize = Capacity * sizeof(T);
186     Записывает в Data значение reinterpret_cast<T*>(Allocator::Reallocate(Data, NewCapacity * sizeof(T), alignof(T), PreviousSize))
189 Иначе
191   Объявляет — T* NewData = reinterpret_cast<T*>(Allocator::Allocate(NewCapacity * sizeof(T), alignof(T)));
192   Цикл — for (size_t I = 0, N = Count; I < N; I++)
194     Операция — new (NewData + I) T(std::move(Data[I]))
195     Вызывает Data[I].~T()
197   Если (Data != InlineData())
199     Вызывает Free()
201   Записывает в Data значение NewData
204 Записывает в Capacity значение NewCapacity
```

<a id="sym-1184242"></a>

## AutoRTFM::TStack::Num

Source/Runtime/AutoRTFM/Private/Stack.h, строка 207 · function

```
size_t AutoRTFM::TStack::Num() const
```

AST · строки 207–210

```
209 Возвращает Count
```

<a id="sym-1184243"></a>

## AutoRTFM::TStack::IsEmpty

Source/Runtime/AutoRTFM/Private/Stack.h, строка 212 · function

```
bool AutoRTFM::TStack::IsEmpty() const
```

Результат определяет оператор == для левого операнда Count и правого операнда 0.

AST · строки 212–215

```
214 Возвращает Count == 0
```

<a id="sym-1184244"></a>

## AutoRTFM::TStack::operator []

Source/Runtime/AutoRTFM/Private/Stack.h, строка 217 · function

```
T & AutoRTFM::TStack::operator [](size_t Index)
```

Границы Ctags · строки 217–221

```
219 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Index < Count)
220 Возвращает Data[Index]
```

<a id="sym-1184245"></a>

## AutoRTFM::TStack::operator []

Source/Runtime/AutoRTFM/Private/Stack.h, строка 223 · function

```
const T & AutoRTFM::TStack::operator [](size_t Index) const
```

Границы Ctags · строки 223–227

```
225 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Index < Count)
226 Возвращает Data[Index]
```

<a id="sym-1184246"></a>

## AutoRTFM::TStack::Front

Source/Runtime/AutoRTFM/Private/Stack.h, строка 229 · function

```
T & AutoRTFM::TStack::Front()
```

Границы Ctags · строки 229–233

```
231 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Count > 0)
232 Возвращает Data[0]
```

<a id="sym-1184247"></a>

## AutoRTFM::TStack::Front

Source/Runtime/AutoRTFM/Private/Stack.h, строка 235 · function

```
const T & AutoRTFM::TStack::Front() const
```

Границы Ctags · строки 235–239

```
237 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Count > 0)
238 Возвращает Data[0]
```

<a id="sym-1184248"></a>

## AutoRTFM::TStack::Back

Source/Runtime/AutoRTFM/Private/Stack.h, строка 241 · function

```
T & AutoRTFM::TStack::Back()
```

Границы Ctags · строки 241–245

```
243 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Count > 0)
244 Возвращает Data[Count - 1]
```

<a id="sym-1184249"></a>

## AutoRTFM::TStack::Back

Source/Runtime/AutoRTFM/Private/Stack.h, строка 247 · function

```
const T & AutoRTFM::TStack::Back() const
```

Границы Ctags · строки 247–251

```
249 Вызывает AUTORTFM_ASSERT(Validation == EContainerValidation::Disabled || Count > 0)
250 Возвращает Data[Count - 1]
```

<a id="sym-1184250"></a>

## AutoRTFM::TStack::begin

Source/Runtime/AutoRTFM/Private/Stack.h, строка 253 · function

```
T * AutoRTFM::TStack::begin()
```

AST · строки 253–256

```
255 Возвращает Data
```

<a id="sym-1184251"></a>

## AutoRTFM::TStack::begin

Source/Runtime/AutoRTFM/Private/Stack.h, строка 257 · function

```
const T * AutoRTFM::TStack::begin() const
```

AST · строки 257–260

```
259 Возвращает Data
```

<a id="sym-1184252"></a>

## AutoRTFM::TStack::end

Source/Runtime/AutoRTFM/Private/Stack.h, строка 261 · function

```
T * AutoRTFM::TStack::end()
```

AST · строки 261–264

```
263 Возвращает Data + Count
```

<a id="sym-1184253"></a>

## AutoRTFM::TStack::end

Source/Runtime/AutoRTFM/Private/Stack.h, строка 265 · function

```
const T * AutoRTFM::TStack::end() const
```

AST · строки 265–268

```
267 Возвращает Data + Count
```

<a id="sym-1184254"></a>

## AutoRTFM::TStack::operator ==

Source/Runtime/AutoRTFM/Private/Stack.h, строка 272 · function

```
bool AutoRTFM::TStack::operator ==(const TStack<OtherT,OtherInlineCapacity,OtherAllocator> & Other) const
```

AST · строки 272–286

```
274 Если (Num() != Other.Num())
276   Возвращает false
278 Цикл — for (size_t I = 0, N = Num(); I < N; I++)
280   Если (Data[I] != Other[I])
282     Возвращает false
285 Возвращает true
```

<a id="sym-1184255"></a>

## AutoRTFM::TStack::Free

Source/Runtime/AutoRTFM/Private/Stack.h, строка 291 · function

```
void AutoRTFM::TStack::Free()
```

AST · строки 291–296

```
293 Вызывает AUTORTFM_ASSERT(Data != InlineData())
294 Объявляет — size_t const Size = Capacity * sizeof(T);
295 Вызывает Allocator::Free(Data, Size)
```

<a id="sym-1184256"></a>

## AutoRTFM::TStack::CopyFrom

Source/Runtime/AutoRTFM/Private/Stack.h, строка 300 · function

```
void AutoRTFM::TStack::CopyFrom(const TStack & Other)
```

AST · строки 300–316

```
302 Вызывает AUTORTFM_ASSERT(IsEmpty())
303 Вызывает Reserve(Other.Count)
304 Если (std::is_trivial_v<T>)
306   Вызывает memcpy(Data, Other.Data, Other.Count * sizeof(T))
308 Иначе
310   Цикл — for (size_t I = 0, N = Other.Count; I < N; I++)
312     Операция — new (Data + I) T(Other.Data[I])
315 Записывает в Count значение Other.Count
```

<a id="sym-1184257"></a>

## AutoRTFM::TStack::MoveFrom

Source/Runtime/AutoRTFM/Private/Stack.h, строка 320 · function

```
void AutoRTFM::TStack::MoveFrom(TStack && Other)
```

AST · строки 320–346

```
322 Вызывает AUTORTFM_ASSERT(IsEmpty())
323 Если (Other.Data == Other.InlineData())
325   Если (std::is_trivial_v<T>)
327     Вызывает memcpy(Data, Other.Data, Other.Count * sizeof(T))
329   Иначе
331     Цикл — for (size_t I = 0, N = Other.Count; I < N; I++)
333       Операция — new (Data + I) T(std::move(Other.Data[I]))
334       Вызывает Other.Data[I].~T()
338 Иначе
341   Записывает в Data значение Other.Data
342   Записывает в Capacity значение Other.Capacity
344 Записывает в Count значение Other.Count
345 Вызывает Other.SetToInitialState()
```

<a id="sym-1184258"></a>

## AutoRTFM::TStack::SetToInitialState

Source/Runtime/AutoRTFM/Private/Stack.h, строка 350 · function

```
void AutoRTFM::TStack::SetToInitialState()
```

AST · строки 350–355

```
352 Записывает в Data значение InlineData()
353 Записывает в Capacity значение InlineCapacity
354 Записывает в Count значение 0
```

<a id="sym-1184259"></a>

## AutoRTFM::TStack::InlineData

Source/Runtime/AutoRTFM/Private/Stack.h, строка 357 · function

```
T * AutoRTFM::TStack::InlineData()
```

AST · строки 357–360

```
359 Возвращает reinterpret_cast<T*>(InlineDataBuffer)
```

<a id="sym-1184260"></a>

## AutoRTFM::TStack::InlineData

Source/Runtime/AutoRTFM/Private/Stack.h, строка 361 · function

```
const T * AutoRTFM::TStack::InlineData() const
```

AST · строки 361–364

```
363 Возвращает reinterpret_cast<const T*>(InlineDataBuffer)
```

<a id="sym-1184261"></a>

## AutoRTFM::FStackRange::Contains

Source/Runtime/AutoRTFM/Private/StackRange.h, строка 18 · function

```
bool AutoRTFM::FStackRange::Contains(const void * Address) const
```

AST · строки 18–21

```
20 Возвращает Address > Low && Address <= High
```

<a id="sym-1184262"></a>

## AutoRTFM::FStackRange::operator ==

Source/Runtime/AutoRTFM/Private/StackRange.h, строка 24 · function

```
bool AutoRTFM::FStackRange::operator ==(const FStackRange & Other) const
```

AST · строки 24–27

```
26 Возвращает Low == Other.Low && High == Other.High
```

<a id="sym-1184263"></a>

## AutoRTFM::FStackRange::operator !=

Source/Runtime/AutoRTFM/Private/StackRange.h, строка 29 · function

```
bool AutoRTFM::FStackRange::operator !=(const FStackRange & Other) const
```

AST · строки 29–32

```
31 Возвращает !(*this == Other)
```

<a id="sym-1184264"></a>

## AutoRTFM::__anon643274930111::FNullFile::Get

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 71 · function

```
FILE * AutoRTFM::__anon643274930111::FNullFile::Get()
```

AST · строки 71–75

```
73 Объявляет — static FNullFile Instance;
74 Возвращает Instance.File
```

<a id="sym-1184265"></a>

## AutoRTFM::__anon643274930111::FNullFile::FNullFile

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 78 · function

```
AutoRTFM::__anon643274930111::FNullFile::FNullFile()
```

AST · строки 78–78

```
78 Инициализирует — : File(fopen("/dev/null", "wb"))
78 Пустое тело функции.
```

<a id="sym-1184266"></a>

## AutoRTFM::__anon643274930111::FNullFile::~FNullFile

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 79 · function

```
AutoRTFM::__anon643274930111::FNullFile::~FNullFile()
```

Передаёт управление fclose с аргументами File. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает fclose(File)
```

<a id="sym-1184267"></a>

## AutoRTFM::__anon643274930111::RecordOpenWriteIfNotNull

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 87 · function

```
void AutoRTFM::__anon643274930111::RecordOpenWriteIfNotNull(T * Ptr)
```

AST · строки 87–93

```
89 Если (Ptr != nullptr)
91   Вызывает RecordOpenWrite(Ptr)
```

<a id="sym-1184268"></a>

## AutoRTFM::__anon643274930111::ThrowErrorFormatContainsPercentN

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 95 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anon643274930111::ThrowErrorFormatContainsPercentN()
```

AST · строки 95–100

```
97 Вызывает AUTORTFM_WARN("AutoRTFM does not support format strings containing '%%n'")
98 Объявляет — FContext* Context = FContext::Get();
99 Вызывает Context->AbortTransactionAndThrow(ETransactionStatus::AbortedByLanguage)
```

<a id="sym-1184269"></a>

## AutoRTFM::__anon643274930111::ThrowIfFormatContainsPercentN

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 103 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anon643274930111::ThrowIfFormatContainsPercentN(const char * Format)
```

AST · строки 103–119

```
105 Цикл — for (const char* P = Format; *P != '\0'; ++P)
107   Если (*P == '%')
109     Выбор ветви — switch (*++P)
111       Ветка 'n'
112         Вызывает ThrowErrorFormatContainsPercentN()
113         Выходит из ближайшего цикла или switch — break;
114       Ветка '\0'
115         Завершает вызов без значения
```

<a id="sym-1184270"></a>

## AutoRTFM::__anon643274930111::ThrowIfFormatContainsPercentN

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 122 · function

```
AUTORTFM_INTERNAL void AutoRTFM::__anon643274930111::ThrowIfFormatContainsPercentN(const wchar_t * Format)
```

AST · строки 122–138

```
124 Цикл — for (const wchar_t* P = Format; *P != L'\0'; ++P)
126   Если (*P == L'%')
128     Выбор ветви — switch (*++P)
130       Ветка L'n'
131         Вызывает ThrowErrorFormatContainsPercentN()
132         Выходит из ближайшего цикла или switch — break;
133       Ветка L'\0'
134         Завершает вызов без значения
```

<a id="sym-1184271"></a>

## AutoRTFM::RTFM__strtoi64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 144 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM__strtoi64(const char * String,char ** EndPtr,int Radix)
```

AST · строки 144–148

```
146 Вызывает RecordOpenWriteIfNotNull(EndPtr)
147 Возвращает _strtoi64(String, EndPtr, Radix)
```

<a id="sym-1184272"></a>

## AutoRTFM::RTFM__wcstoi64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 150 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM__wcstoi64(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 150–154

```
152 Вызывает RecordOpenWriteIfNotNull(EndPtr)
153 Возвращает _wcstoi64(String, EndPtr, Radix)
```

<a id="sym-1184273"></a>

## AutoRTFM::RTFM__wcstoui64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 156 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long long AutoRTFM::RTFM__wcstoui64(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 156–160

```
158 Вызывает RecordOpenWriteIfNotNull(EndPtr)
159 Возвращает _wcstoui64(String, EndPtr, Radix)
```

<a id="sym-1184274"></a>

## AutoRTFM::RTFM__wcstod_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 162 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API double AutoRTFM::RTFM__wcstod_l(const wchar_t * String,wchar_t ** EndPtr,_locale_t Locale)
```

AST · строки 162–166

```
164 Вызывает RecordOpenWriteIfNotNull(EndPtr)
165 Возвращает _wcstod_l(String, EndPtr, Locale)
```

<a id="sym-1184275"></a>

## AutoRTFM::RTFM__wcstof_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 168 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API float AutoRTFM::RTFM__wcstof_l(const wchar_t * String,wchar_t ** EndPtr,_locale_t Locale)
```

AST · строки 168–172

```
170 Вызывает RecordOpenWriteIfNotNull(EndPtr)
171 Возвращает _wcstof_l(String, EndPtr, Locale)
```

<a id="sym-1184276"></a>

## AutoRTFM::RTFM__wcstold_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 174 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long double AutoRTFM::RTFM__wcstold_l(const wchar_t * String,wchar_t ** EndPtr,_locale_t Locale)
```

AST · строки 174–178

```
176 Вызывает RecordOpenWriteIfNotNull(EndPtr)
177 Возвращает _wcstold_l(String, EndPtr, Locale)
```

<a id="sym-1184277"></a>

## AutoRTFM::RTFM__wcstol_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 180 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long AutoRTFM::RTFM__wcstol_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 180–185

```
183 Вызывает RecordOpenWriteIfNotNull(EndPtr)
184 Возвращает _wcstol_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184278"></a>

## AutoRTFM::RTFM__wcstoll_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 187 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM__wcstoll_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 187–192

```
190 Вызывает RecordOpenWriteIfNotNull(EndPtr)
191 Возвращает _wcstoll_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184279"></a>

## AutoRTFM::RTFM__wcstoul_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 194 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long AutoRTFM::RTFM__wcstoul_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 194–199

```
197 Вызывает RecordOpenWriteIfNotNull(EndPtr)
198 Возвращает _wcstoul_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184280"></a>

## AutoRTFM::RTFM__wcstoull_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 201 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long long AutoRTFM::RTFM__wcstoull_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 201–206

```
204 Вызывает RecordOpenWriteIfNotNull(EndPtr)
205 Возвращает _wcstoull_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184281"></a>

## AutoRTFM::RTFM__wcstoi64_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 208 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM__wcstoi64_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 208–213

```
211 Вызывает RecordOpenWriteIfNotNull(EndPtr)
212 Возвращает _wcstoi64_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184282"></a>

## AutoRTFM::RTFM__wcstoui64_l

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 215 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long long AutoRTFM::RTFM__wcstoui64_l(const wchar_t * String,wchar_t ** EndPtr,int Radix,_locale_t Locale)
```

AST · строки 215–220

```
218 Вызывает RecordOpenWriteIfNotNull(EndPtr)
219 Возвращает _wcstoui64_l(String, EndPtr, Radix, Locale)
```

<a id="sym-1184283"></a>

## AutoRTFM::RTFM___acrt_iob_func

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 222 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API FILE * AutoRTFM::RTFM___acrt_iob_func(unsigned Index)
```

AST · строки 222–237

```
224 Выбор ветви — switch (Index)
226   Ветка 1
227   Ветка 2
228     Возвращает __acrt_iob_func(Index)
229   Ветка default
231     Вызывает AUTORTFM_WARN("Attempt to get file descriptor %d (not 1 or 2) in __acrt_iob_func.", Index)
232     Объявляет — FContext* Context = FContext::Get();
233     Вызывает Context->AbortTransactionAndThrow(ETransactionStatus::AbortedByLanguage)
234     Возвращает NULL
```

<a id="sym-1184284"></a>

## AutoRTFM::RTFM___std_swap_ranges_trivially_swappable_noalias

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 239 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM___std_swap_ranges_trivially_swappable_noalias(void * FirstA,void * LastA,void * FirstB)
```

AST · строки 239–257

```
242 Если (AUTORTFM_LIKELY(LastA > FirstA))
244   Объявляет — std::byte* PtrA = reinterpret_cast<std::byte*>(FirstA);
245   Объявляет — std::byte* PtrB = reinterpret_cast<std::byte*>(FirstB);
246   Объявляет — size_t const Size = reinterpret_cast<std::byte*>(LastA) - PtrA;
247   Объявляет — FContext* Context = FContext::Get();
248   Вызывает Context->RecordWrite(PtrA, Size)
249   Вызывает Context->RecordWrite(PtrB, Size)
250   Цикл — for (size_t I = 0; I < Size; I++, PtrA++, PtrB++)
252     Объявляет — std::byte Tmp = *PtrA;
253     Записывает в *PtrA значение *PtrB
254     Записывает в *PtrB значение Tmp
```

<a id="sym-1184285"></a>

## AutoRTFM::RTFM___stdio_common_vfprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 260 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___stdio_common_vfprintf(unsigned __int64 Options,FILE * Stream,char const * Format,_locale_t Locale,va_list ArgList)
```

AST · строки 260–266

```
263 Вызывает ThrowIfFormatContainsPercentN(Format)
265 Возвращает __stdio_common_vfprintf(Options, Stream, Format, Locale, ArgList)
```

<a id="sym-1184286"></a>

## AutoRTFM::RTFM___stdio_common_vsprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 269 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___stdio_common_vsprintf(unsigned __int64 Options,char * Buffer,size_t BufferCount,char const * Format,_locale_t Locale,va_list ArgList)
```

AST · строки 269–290

```
272 Вызывает ThrowIfFormatContainsPercentN(Format)
274 Если (nullptr != Buffer && 0 != BufferCount)
276   Объявляет — va_list ArgList2;
277   Вызывает va_copy(ArgList2, ArgList)
278   Объявляет — int Count = __stdio_common_vsprintf(Options, nullptr, 0, Format, Locale, ArgList2);
279   Вызывает va_end(ArgList2)
281   Если (Count >= 0)
283     Объявляет — size_t NumBytes = std::min(BufferCount, static_cast<size_t>(1 + Count)) * sizeof(char);
284     Объявляет — FContext* Context = FContext::Get();
285     Вызывает Context->RecordWrite(Buffer, NumBytes)
289 Возвращает __stdio_common_vsprintf(Options, Buffer, BufferCount, Format, Locale, ArgList)
```

<a id="sym-1184287"></a>

## AutoRTFM::RTFM___stdio_common_vswprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 293 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___stdio_common_vswprintf(unsigned __int64 Options,wchar_t * Buffer,size_t BufferCount,wchar_t const * Format,_locale_t Locale,va_list ArgList)
```

AST · строки 293–314

```
296 Вызывает ThrowIfFormatContainsPercentN(Format)
298 Если (nullptr != Buffer && 0 != BufferCount)
300   Объявляет — va_list ArgList2;
301   Вызывает va_copy(ArgList2, ArgList)
302   Объявляет — int Count = __stdio_common_vswprintf(Options, nullptr, 0, Format, Locale, ArgList2);
303   Вызывает va_end(ArgList2)
305   Если (Count >= 0)
307     Объявляет — size_t NumBytes = std::min(BufferCount, static_cast<size_t>(1 + Count)) * sizeof(wchar_t);
308     Объявляет — FContext* Context = FContext::Get();
309     Вызывает Context->RecordWrite(Buffer, NumBytes)
313 Возвращает __stdio_common_vswprintf(Options, Buffer, BufferCount, Format, Locale, ArgList)
```

<a id="sym-1184288"></a>

## AutoRTFM::RTFM___stdio_common_vfwprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 317 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___stdio_common_vfwprintf(unsigned __int64 Options,FILE * Stream,wchar_t const * Format,_locale_t Locale,va_list ArgList)
```

AST · строки 317–323

```
320 Вызывает ThrowIfFormatContainsPercentN(Format)
322 Возвращает __stdio_common_vfwprintf(Options, Stream, Format, Locale, ArgList)
```

<a id="sym-1184289"></a>

## AutoRTFM::RTFM_TlsSetValue

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 325 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API BOOL AutoRTFM::RTFM_TlsSetValue(DWORD dwTlsIndex,LPVOID lpTlsValue)
```

AST · строки 325–332

```
327 Объявляет — LPVOID OriginalValue = TlsGetValue(dwTlsIndex);
329 Вызывает AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen([dwTlsIndex, OriginalValue] { TlsSetValue(dwTlsIndex, OriginalValue); })
331 Возвращает TlsSetValue(dwTlsIndex, lpTlsValue)
```

<a id="sym-1184290"></a>

## AutoRTFM::RTFM_TlsSetValue::__anon643274930202

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 329 · function

```
AutoRTFM::RTFM_TlsSetValue::__anon643274930202
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [dwTlsIndex, OriginalValue]
329 Вызывает TlsSetValue(dwTlsIndex, OriginalValue)
```

<a id="sym-1184291"></a>

## AutoRTFM::RTFM_FlsSetValue

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 334 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API BOOL AutoRTFM::RTFM_FlsSetValue(DWORD dwFlsIndex,LPVOID lpFlsValue)
```

AST · строки 334–341

```
336 Объявляет — LPVOID OriginalValue = FlsGetValue(dwFlsIndex);
338 Вызывает AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen([dwFlsIndex, OriginalValue] { FlsSetValue(dwFlsIndex, OriginalValue); })
340 Возвращает FlsSetValue(dwFlsIndex, lpFlsValue)
```

<a id="sym-1184292"></a>

## AutoRTFM::RTFM_FlsSetValue::__anon643274930302

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 338 · function

```
AutoRTFM::RTFM_FlsSetValue::__anon643274930302
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [dwFlsIndex, OriginalValue]
338 Вызывает FlsSetValue(dwFlsIndex, OriginalValue)
```

<a id="sym-1184293"></a>

## AutoRTFM::_ZNSt3__112__next_primeEm

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 346 · prototype

```
size_t AutoRTFM::_ZNSt3__112__next_primeEm(size_t N)
```

Комментарий исходника

```
vvvvvvvvvvvvvvvvvvvvvvvvvvvvv !AUTORTFM_PLATFORM_WINDOWS vvvvvvvvvvvvvvvvvvvvvvvvvvvvv
```

<a id="sym-1184294"></a>

## AutoRTFM::RTFM_stat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 352 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_stat(const char * Path,struct stat * StatBuf)
```

AST · строки 352–358

```
354 Объявляет — FContext* Context = FContext::Get();
355 Вызывает Context->RecordWrite(StatBuf, sizeof(*StatBuf))
357 Возвращает stat(Path, StatBuf)
```

<a id="sym-1184295"></a>

## AutoRTFM::RTFM_fstat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 360 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_fstat(int Fd,struct stat * StatBuf)
```

AST · строки 360–366

```
362 Объявляет — FContext* Context = FContext::Get();
363 Вызывает Context->RecordWrite(StatBuf, sizeof(*StatBuf))
365 Возвращает fstat(Fd, StatBuf)
```

<a id="sym-1184296"></a>

## AutoRTFM::RTFM___xstat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 368 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___xstat(int Ver,const char * Path,struct stat * StatBuf)
```

AST · строки 368–374

```
370 Объявляет — FContext* Context = FContext::Get();
371 Вызывает Context->RecordWrite(StatBuf, sizeof(*StatBuf))
373 Возвращает __xstat(Ver, Path, StatBuf)
```

<a id="sym-1184297"></a>

## AutoRTFM::RTFM___fxstat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 376 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM___fxstat(int Ver,int Fd,struct stat * StatBuf)
```

AST · строки 376–382

```
378 Объявляет — FContext* Context = FContext::Get();
379 Вызывает Context->RecordWrite(StatBuf, sizeof(*StatBuf))
381 Возвращает __fxstat(Ver, Fd, StatBuf)
```

<a id="sym-1184298"></a>

## AutoRTFM::RTFM_strtof32

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 384 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API float AutoRTFM::RTFM_strtof32(const char * String,char ** EndPtr)
```

AST · строки 384–388

```
386 Вызывает RecordOpenWriteIfNotNull(EndPtr)
387 Возвращает strtof32(String, EndPtr)
```

<a id="sym-1184299"></a>

## AutoRTFM::RTFM_strtof64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 390 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API double AutoRTFM::RTFM_strtof64(const char * String,char ** EndPtr)
```

AST · строки 390–394

```
392 Вызывает RecordOpenWriteIfNotNull(EndPtr)
393 Возвращает strtof64(String, EndPtr)
```

<a id="sym-1184300"></a>

## AutoRTFM::RTFM_memcpy

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 399 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_memcpy(void * Dst,const void * Src,size_t Size)
```

AST · строки 399–402

```
401 Возвращает Memcpy(Dst, Src, Size, FContext::Get())
```

<a id="sym-1184301"></a>

## AutoRTFM::RTFM_memmove

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 404 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_memmove(void * Dst,const void * Src,size_t Size)
```

AST · строки 404–407

```
406 Возвращает Memmove(Dst, Src, Size, FContext::Get())
```

<a id="sym-1184302"></a>

## AutoRTFM::RTFM_memset

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 409 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_memset(void * Dst,int Value,size_t Size)
```

AST · строки 409–412

```
411 Возвращает Memset(Dst, Value, Size, FContext::Get())
```

<a id="sym-1184303"></a>

## AutoRTFM::RTFM_malloc

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 414 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_malloc(size_t Size)
```

AST · строки 414–421

```
416 Объявляет — void* Result = malloc(Size);
417 Объявляет — FContext* Context = FContext::Get();
418 Вызывает Context->GetCurrentTransaction()->DeferUntilAbort([Result] { free(Result); })
419 Вызывает Context->DidAllocate(Result, Size)
420 Возвращает Result
```

<a id="sym-1184304"></a>

## AutoRTFM::RTFM_malloc::__anon643274930402

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 418 · function

```
AutoRTFM::RTFM_malloc::__anon643274930402
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — [Result]
418 Вызывает free(Result)
```

<a id="sym-1184305"></a>

## AutoRTFM::RTFM_calloc

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 423 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_calloc(size_t Count,size_t Size)
```

AST · строки 423–430

```
425 Объявляет — void* Result = calloc(Count, Size);
426 Объявляет — FContext* Context = FContext::Get();
427 Вызывает Context->GetCurrentTransaction()->DeferUntilAbort([Result] { free(Result); })
428 Вызывает Context->DidAllocate(Result, Count * Size)
429 Возвращает Result
```

<a id="sym-1184306"></a>

## AutoRTFM::RTFM_calloc::__anon643274930502

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 427 · function

```
AutoRTFM::RTFM_calloc::__anon643274930502
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — [Result]
427 Вызывает free(Result)
```

<a id="sym-1184307"></a>

## AutoRTFM::RTFM_free

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 432 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_free(void * Ptr)
```

AST · строки 432–439

```
434 Если (Ptr)
436   Объявляет — FContext* Context = FContext::Get();
437   Вызывает Context->GetCurrentTransaction()->DeferUntilCommit([Ptr] { free(Ptr); })
```

<a id="sym-1184308"></a>

## AutoRTFM::RTFM_free::__anon643274930602

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 437 · function

```
AutoRTFM::RTFM_free::__anon643274930602
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — [Ptr]
437 Вызывает free(Ptr)
```

<a id="sym-1184309"></a>

## AutoRTFM::RTFM_realloc

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 441 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_realloc(void * Ptr,size_t Size)
```

AST · строки 441–458

```
443 Объявляет — void* NewObject = RTFM_malloc(Size);
444 Если (Ptr)
446   Ветка препроцессора — #if defined(__APPLE__)
447     Объявляет — const size_t OldSize = malloc_size(Ptr);
448     Ветка препроцессора — #elif defined(_WIN32)
449       Объявляет — const size_t OldSize = _msize(Ptr);
450       Ветка препроцессора — #else
451         Объявляет — const size_t OldSize = malloc_usable_size(Ptr);
453   Объявляет — FContext* Context = FContext::Get();
454   Вызывает MemcpyToNew(NewObject, Ptr, std::min(OldSize, Size), Context)
455   Вызывает RTFM_free(Ptr)
457 Возвращает NewObject
```

<a id="sym-1184310"></a>

## AutoRTFM::RTFM_strcpy

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 460 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API char * AutoRTFM::RTFM_strcpy(char * const Dst,const char * const Src)
```

AST · строки 460–467

```
462 Объявляет — const size_t SrcLen = strlen(Src);
464 Объявляет — FContext* Context = FContext::Get();
465 Вызывает Context->RecordWrite(Dst, SrcLen + sizeof(char))
466 Возвращает strcpy(Dst, Src)
```

<a id="sym-1184311"></a>

## AutoRTFM::RTFM_strncpy

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 469 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API char * AutoRTFM::RTFM_strncpy(char * const Dst,const char * const Src,const size_t Num)
```

AST · строки 469–474

```
471 Объявляет — FContext* Context = FContext::Get();
472 Вызывает Context->RecordWrite(Dst, Num)
473 Возвращает strncpy(Dst, Src, Num)
```

<a id="sym-1184312"></a>

## AutoRTFM::RTFM_strcat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 476 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API char * AutoRTFM::RTFM_strcat(char * const Dst,const char * const Src)
```

AST · строки 476–484

```
478 Объявляет — const size_t DstLen = strlen(Dst);
479 Объявляет — const size_t SrcLen = strlen(Src);
481 Объявляет — FContext* Context = FContext::Get();
482 Вызывает Context->RecordWrite(Dst + DstLen, SrcLen + 1)
483 Возвращает strcat(Dst, Src)
```

<a id="sym-1184313"></a>

## AutoRTFM::RTFM_strncat

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 486 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API char * AutoRTFM::RTFM_strncat(char * const Dst,const char * const Src,const size_t Num)
```

AST · строки 486–493

```
488 Объявляет — const size_t DstLen = strlen(Dst);
490 Объявляет — FContext* Context = FContext::Get();
491 Вызывает Context->RecordWrite(Dst + DstLen, Num + 1)
492 Возвращает strncat(Dst, Src, Num)
```

<a id="sym-1184314"></a>

## AutoRTFM::RTFM_strtol

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 495 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long AutoRTFM::RTFM_strtol(const char * String,char ** EndPtr,int Radix)
```

AST · строки 495–499

```
497 Вызывает RecordOpenWriteIfNotNull(EndPtr)
498 Возвращает strtol(String, EndPtr, Radix)
```

<a id="sym-1184315"></a>

## AutoRTFM::RTFM_strtoll

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 501 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM_strtoll(const char * String,char ** EndPtr,int Radix)
```

AST · строки 501–505

```
503 Вызывает RecordOpenWriteIfNotNull(EndPtr)
504 Возвращает strtoll(String, EndPtr, Radix)
```

<a id="sym-1184316"></a>

## AutoRTFM::RTFM_strtoul

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 507 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long AutoRTFM::RTFM_strtoul(const char * String,char ** EndPtr,int Radix)
```

AST · строки 507–511

```
509 Вызывает RecordOpenWriteIfNotNull(EndPtr)
510 Возвращает strtoul(String, EndPtr, Radix)
```

<a id="sym-1184317"></a>

## AutoRTFM::RTFM_strtoull

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 513 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long long AutoRTFM::RTFM_strtoull(const char * String,char ** EndPtr,int Radix)
```

AST · строки 513–517

```
515 Вызывает RecordOpenWriteIfNotNull(EndPtr)
516 Возвращает strtoull(String, EndPtr, Radix)
```

<a id="sym-1184318"></a>

## AutoRTFM::RTFM_strtof

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 519 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API float AutoRTFM::RTFM_strtof(const char * String,char ** EndPtr)
```

AST · строки 519–523

```
521 Вызывает RecordOpenWriteIfNotNull(EndPtr)
522 Возвращает strtof(String, EndPtr)
```

<a id="sym-1184319"></a>

## AutoRTFM::RTFM_strtod

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 525 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API double AutoRTFM::RTFM_strtod(const char * String,char ** EndPtr)
```

AST · строки 525–529

```
527 Вызывает RecordOpenWriteIfNotNull(EndPtr)
528 Возвращает strtod(String, EndPtr)
```

<a id="sym-1184320"></a>

## AutoRTFM::RTFM_wcstod

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 531 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API double AutoRTFM::RTFM_wcstod(const wchar_t * String,wchar_t ** EndPtr)
```

AST · строки 531–535

```
533 Вызывает RecordOpenWriteIfNotNull(EndPtr)
534 Возвращает wcstod(String, EndPtr)
```

<a id="sym-1184321"></a>

## AutoRTFM::RTFM_wcstof

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 537 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API float AutoRTFM::RTFM_wcstof(const wchar_t * String,wchar_t ** EndPtr)
```

AST · строки 537–541

```
539 Вызывает RecordOpenWriteIfNotNull(EndPtr)
540 Возвращает wcstof(String, EndPtr)
```

<a id="sym-1184322"></a>

## AutoRTFM::RTFM_wcstold

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 543 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long double AutoRTFM::RTFM_wcstold(const wchar_t * String,wchar_t ** EndPtr)
```

AST · строки 543–547

```
545 Вызывает RecordOpenWriteIfNotNull(EndPtr)
546 Возвращает wcstold(String, EndPtr)
```

<a id="sym-1184323"></a>

## AutoRTFM::RTFM_wcstol

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 549 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long AutoRTFM::RTFM_wcstol(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 549–553

```
551 Вызывает RecordOpenWriteIfNotNull(EndPtr)
552 Возвращает wcstol(String, EndPtr, Radix)
```

<a id="sym-1184324"></a>

## AutoRTFM::RTFM_wcstoll

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 555 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API long long AutoRTFM::RTFM_wcstoll(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 555–559

```
557 Вызывает RecordOpenWriteIfNotNull(EndPtr)
558 Возвращает wcstoll(String, EndPtr, Radix)
```

<a id="sym-1184325"></a>

## AutoRTFM::RTFM_wcstoul

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 561 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long AutoRTFM::RTFM_wcstoul(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 561–565

```
563 Вызывает RecordOpenWriteIfNotNull(EndPtr)
564 Возвращает wcstoul(String, EndPtr, Radix)
```

<a id="sym-1184326"></a>

## AutoRTFM::RTFM_wcstoull

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 567 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API unsigned long long AutoRTFM::RTFM_wcstoull(const wchar_t * String,wchar_t ** EndPtr,int Radix)
```

AST · строки 567–572

```
570 Вызывает RecordOpenWriteIfNotNull(EndPtr)
571 Возвращает wcstoull(String, EndPtr, Radix)
```

<a id="sym-1184327"></a>

## AutoRTFM::RTFM__ToChars_i

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 574 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_i(char * First,char * Last,int Value,int Base)
```

Границы Ctags · строки 574–578

```
576 Вызывает RecordOpenWrite(First, Last - First)
577 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184328"></a>

## AutoRTFM::RTFM__ToChars_u

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 580 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_u(char * First,char * Last,unsigned int Value,int Base)
```

Границы Ctags · строки 580–585

```
583 Вызывает RecordOpenWrite(First, Last - First)
584 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184329"></a>

## AutoRTFM::RTFM__ToChars_i8

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 587 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_i8(char * First,char * Last,int8_t Value,int Base)
```

Границы Ctags · строки 587–591

```
589 Вызывает RecordOpenWrite(First, Last - First)
590 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184330"></a>

## AutoRTFM::RTFM__ToChars_u8

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 593 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_u8(char * First,char * Last,uint8_t Value,int Base)
```

Границы Ctags · строки 593–597

```
595 Вызывает RecordOpenWrite(First, Last - First)
596 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184331"></a>

## AutoRTFM::RTFM__ToChars_i16

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 599 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_i16(char * First,char * Last,int16_t Value,int Base)
```

Границы Ctags · строки 599–603

```
601 Вызывает RecordOpenWrite(First, Last - First)
602 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184332"></a>

## AutoRTFM::RTFM__ToChars_u16

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 605 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_u16(char * First,char * Last,uint16_t Value,int Base)
```

Границы Ctags · строки 605–610

```
608 Вызывает RecordOpenWrite(First, Last - First)
609 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184333"></a>

## AutoRTFM::RTFM__ToChars_i32

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 612 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_i32(char * First,char * Last,int32_t Value,int Base)
```

Границы Ctags · строки 612–616

```
614 Вызывает RecordOpenWrite(First, Last - First)
615 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184334"></a>

## AutoRTFM::RTFM__ToChars_u32

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 618 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_u32(char * First,char * Last,uint32_t Value,int Base)
```

Границы Ctags · строки 618–623

```
621 Вызывает RecordOpenWrite(First, Last - First)
622 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184335"></a>

## AutoRTFM::RTFM__ToChars_i64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 625 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_i64(char * First,char * Last,int64_t Value,int Base)
```

Границы Ctags · строки 625–629

```
627 Вызывает RecordOpenWrite(First, Last - First)
628 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184336"></a>

## AutoRTFM::RTFM__ToChars_u64

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 631 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_u64(char * First,char * Last,uint64_t Value,int Base)
```

Границы Ctags · строки 631–636

```
634 Вызывает RecordOpenWrite(First, Last - First)
635 Возвращает std::to_chars(First, Last, Value, Base)
```

<a id="sym-1184337"></a>

## AutoRTFM::RTFM__ToChars_f

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 638 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_f(char * First,char * Last,float Value)
```

Границы Ctags · строки 638–642

```
640 Вызывает RecordOpenWrite(First, Last - First)
641 Возвращает std::to_chars(First, Last, Value)
```

<a id="sym-1184338"></a>

## AutoRTFM::RTFM__ToChars_f_F

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 644 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_f_F(char * First,char * Last,float Value,std::chars_format Format)
```

Границы Ctags · строки 644–649

```
647 Вызывает RecordOpenWrite(First, Last - First)
648 Возвращает std::to_chars(First, Last, Value, Format)
```

<a id="sym-1184339"></a>

## AutoRTFM::RTFM__ToChars_f_FP

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 651 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_f_FP(char * First,char * Last,float Value,std::chars_format Format,int Precision)
```

Границы Ctags · строки 651–656

```
654 Вызывает RecordOpenWrite(First, Last - First)
655 Возвращает std::to_chars(First, Last, Value, Format, Precision)
```

<a id="sym-1184340"></a>

## AutoRTFM::RTFM__ToChars_d

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 658 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_d(char * First,char * Last,double Value)
```

Границы Ctags · строки 658–662

```
660 Вызывает RecordOpenWrite(First, Last - First)
661 Возвращает std::to_chars(First, Last, Value)
```

<a id="sym-1184341"></a>

## AutoRTFM::RTFM__ToChars_d_F

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 664 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_d_F(char * First,char * Last,double Value,std::chars_format Format)
```

Границы Ctags · строки 664–669

```
667 Вызывает RecordOpenWrite(First, Last - First)
668 Возвращает std::to_chars(First, Last, Value, Format)
```

<a id="sym-1184342"></a>

## AutoRTFM::RTFM__ToChars_d_FP

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 671 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_d_FP(char * First,char * Last,double Value,std::chars_format Format,int Precision)
```

Границы Ctags · строки 671–676

```
674 Вызывает RecordOpenWrite(First, Last - First)
675 Возвращает std::to_chars(First, Last, Value, Format, Precision)
```

<a id="sym-1184343"></a>

## AutoRTFM::RTFM__ToChars_ld

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 678 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_ld(char * First,char * Last,long double Value)
```

Границы Ctags · строки 678–682

```
680 Вызывает RecordOpenWrite(First, Last - First)
681 Возвращает std::to_chars(First, Last, Value)
```

<a id="sym-1184344"></a>

## AutoRTFM::RTFM__ToChars_ld_F

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 684 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_ld_F(char * First,char * Last,long double Value,std::chars_format Format)
```

Границы Ctags · строки 684–689

```
687 Вызывает RecordOpenWrite(First, Last - First)
688 Возвращает std::to_chars(First, Last, Value, Format)
```

<a id="sym-1184345"></a>

## AutoRTFM::RTFM__ToChars_ld_FP

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 691 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API std::to_chars_result AutoRTFM::RTFM__ToChars_ld_FP(char * First,char * Last,long double Value,std::chars_format Format,int Precision)
```

Границы Ctags · строки 691–696

```
694 Вызывает RecordOpenWrite(First, Last - First)
695 Возвращает std::to_chars(First, Last, Value, Format, Precision)
```

<a id="sym-1184346"></a>

## AutoRTFM::RTFM_vsnprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 699 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_vsnprintf(char * Str,size_t Size,const char * Format,va_list ArgList)
```

AST · строки 699–719

```
701 Вызывает ThrowIfFormatContainsPercentN(Format)
703 Если (nullptr != Str && 0 != Size)
705   Объявляет — va_list ArgList2;
706   Вызывает va_copy(ArgList2, ArgList)
707   Объявляет — int Count = vsnprintf(nullptr, 0, Format, ArgList2);
708   Вызывает va_end(ArgList2)
710   Если (Count >= 0)
712     Объявляет — size_t NumBytes = std::min(Size, static_cast<size_t>(1 + Count)) * sizeof(char);
713     Объявляет — FContext* Context = FContext::Get();
714     Вызывает Context->RecordWrite(Str, NumBytes)
718 Возвращает vsnprintf(Str, Size, Format, ArgList)
```

<a id="sym-1184347"></a>

## AutoRTFM::RTFM_vswprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 722 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_vswprintf(wchar_t * Str,size_t Size,const wchar_t * Format,va_list ArgList)
```

AST · строки 722–750

```
724 Вызывает ThrowIfFormatContainsPercentN(Format)
726 Если (nullptr != Str && 0 != Size)
728   Объявляет — va_list ArgList2;
729   Вызывает va_copy(ArgList2, ArgList)
731   Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
732     Объявляет — int Count = vswprintf(nullptr, 0, Format, ArgList2);
733     Ветка препроцессора — #else
735       Объявляет — int Count = vfwprintf(FNullFile::Get(), Format, ArgList2);
738   Вызывает va_end(ArgList2)
740   Объявляет — size_t NumChars = std::min(Size, static_cast<size_t>(1 + std::max(Count, 0)));
741   Объявляет — size_t NumBytes = NumChars * sizeof(wchar_t);
742   Если (NumBytes >= 0)
744     Объявляет — FContext* Context = FContext::Get();
745     Вызывает Context->RecordWrite(Str, NumBytes)
749 Возвращает vswprintf(Str, Size, Format, ArgList)
```

<a id="sym-1184348"></a>

## AutoRTFM::RTFM_swprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 753 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_swprintf(wchar_t * Buffer,size_t BufferCount,wchar_t const * Format,...)
```

AST · строки 753–762

```
755 Объявляет — va_list ArgList;
757 Вызывает va_start(ArgList, Format)
758 Объявляет — int Count = RTFM_vswprintf(Buffer, BufferCount, Format, ArgList);
759 Вызывает va_end(ArgList)
761 Возвращает Count
```

<a id="sym-1184349"></a>

## AutoRTFM::RTFM_snprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 765 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_snprintf(char * Str,size_t Size,const char * Format,...)
```

AST · строки 765–774

```
767 Объявляет — va_list ArgList;
769 Вызывает va_start(ArgList, Format)
770 Объявляет — int Count = RTFM_vsnprintf(Str, Size, Format, ArgList);
771 Вызывает va_end(ArgList)
773 Возвращает Count
```

<a id="sym-1184350"></a>

## AutoRTFM::RTFM_printf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 777 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_printf(const char * Format,...)
```

AST · строки 777–786

```
779 Вызывает ThrowIfFormatContainsPercentN(Format)
781 Объявляет — va_list ArgList;
782 Вызывает va_start(ArgList, Format)
783 Объявляет — int Result = vprintf(Format, ArgList);
784 Вызывает va_end(ArgList)
785 Возвращает Result
```

<a id="sym-1184351"></a>

## AutoRTFM::RTFM_wprintf

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 789 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_wprintf(const wchar_t * Format,...)
```

AST · строки 789–798

```
791 Вызывает ThrowIfFormatContainsPercentN(Format)
793 Объявляет — va_list ArgList;
794 Вызывает va_start(ArgList, Format)
795 Объявляет — int Result = vwprintf(Format, ArgList);
796 Вызывает va_end(ArgList)
797 Возвращает Result
```

<a id="sym-1184352"></a>

## AutoRTFM::RTFM_wcscpy

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 800 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API wchar_t * AutoRTFM::RTFM_wcscpy(wchar_t * Dst,const wchar_t * Src)
```

AST · строки 800–807

```
802 Объявляет — const size_t SrcLen = wcslen(Src);
804 Объявляет — FContext* Context = FContext::Get();
805 Вызывает Context->RecordWrite(Dst, (SrcLen + 1) * sizeof(wchar_t))
806 Возвращает wcscpy(Dst, Src)
```

<a id="sym-1184353"></a>

## AutoRTFM::RTFM_wcsncpy

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 809 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API wchar_t * AutoRTFM::RTFM_wcsncpy(wchar_t * Dst,const wchar_t * Src,size_t Count)
```

AST · строки 809–814

```
811 Объявляет — FContext* Context = FContext::Get();
812 Вызывает Context->RecordWrite(Dst, Count * sizeof(wchar_t))
813 Возвращает wcsncpy(Dst, Src, Count)
```

<a id="sym-1184354"></a>

## AutoRTFM::RTFM_atexit

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 816 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API int AutoRTFM::RTFM_atexit(void (* Callback)(void))
```

AST · строки 816–822

```
818 Объявляет — FContext* Context = FContext::Get();
819 Вызывает Context->GetCurrentTransaction()->DeferUntilCommit([Callback] { atexit(Callback); })
821 Возвращает 0
```

<a id="sym-1184355"></a>

## AutoRTFM::RTFM_atexit::__anon643274930702

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 819 · function

```
AutoRTFM::RTFM_atexit::__anon643274930702
```

Лямбда AST · строки 819–819

```
819 Захват лямбды — [Callback]
819 Вызывает atexit(Callback)
```

<a id="sym-1184356"></a>

## AutoRTFM::_CxxThrowException

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 825 · prototype

```
void __stdcall AutoRTFM::_CxxThrowException(void * pExceptionObject,struct _ThrowInfo * pThrowInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184357"></a>

## AutoRTFM::__cxa_throw

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 829 · prototype

```
void AutoRTFM::__cxa_throw(void * thrown_exception,struct std::type_info * tinfo,void (* dest)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1184358"></a>

## AutoRTFM::__cxa_allocate_exception

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 830 · prototype

```
void * AutoRTFM::__cxa_allocate_exception(size_t thrown_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184359"></a>

## AutoRTFM::__cxa_begin_catch

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 831 · prototype

```
void * AutoRTFM::__cxa_begin_catch(void * exceptionObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184360"></a>

## AutoRTFM::__cxa_end_catch

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 832 · prototype

```
void AutoRTFM::__cxa_end_catch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184361"></a>

## AutoRTFM::RTFM_ClosedNew

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 836 · function

```
UE_AUTORTFM_FORCEINLINE void * AutoRTFM::RTFM_ClosedNew(OpenNewFn * New,OpenDeleteFn * Delete,size_t Size,ArgTys...Args)
```

AST · строки 836–843

```
838 Объявляет — void* Result = New(Size, Args...);
839 Объявляет — FContext* Context = FContext::Get();
840 Вызывает Context->GetCurrentTransaction()->DeferUntilAbort([=] { Delete(Result, Args...); })
841 Вызывает Context->DidAllocate(Result, Size)
842 Возвращает Result
```

<a id="sym-1184362"></a>

## AutoRTFM::RTFM_ClosedNew::__anon643274930802

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 840 · function

```
AutoRTFM::RTFM_ClosedNew::__anon643274930802
```

Лямбда AST · строки 840–840

```
840 Захват лямбды — [=]
840 Вызывает Delete(Result, Args...)
```

<a id="sym-1184363"></a>

## AutoRTFM::RTFM_ClosedDelete

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 846 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::RTFM_ClosedDelete(OpenDeleteFn * Delete,void * Pointer,ArgTys...Args)
```

AST · строки 846–853

```
848 Если (Pointer)
850   Объявляет — FContext* Context = FContext::Get();
851   Вызывает Context->GetCurrentTransaction()->DeferUntilCommit([=] { Delete(Pointer, Args...); })
```

<a id="sym-1184364"></a>

## AutoRTFM::RTFM_ClosedDelete::__anon643274930902

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 851 · function

```
AutoRTFM::RTFM_ClosedDelete::__anon643274930902
```

Лямбда AST · строки 851–851

```
851 Захват лямбды — [=]
851 Вызывает Delete(Pointer, Args...)
```

<a id="sym-1184365"></a>

## AutoRTFM::RTFM_Znwm

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 857 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_Znwm(size_t Size)
```

AST с фрагментами · строки 857–862

```
859 Объявляет — void* (*New)(size_t) = &operator new;
860 Объявляет — void (*Delete)(void*) = &operator delete;
861 Возвращает RTFM_ClosedNew(New, Delete, Size)
```

<a id="sym-1184366"></a>

## AutoRTFM::RTFM_Znam

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 866 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_Znam(size_t Size)
```

AST с фрагментами · строки 866–871

```
868 Объявляет — void* (*New)(size_t) = &operator new[];
869 Объявляет — void (*Delete)(void*) = &operator delete[];
870 Возвращает RTFM_ClosedNew(New, Delete, Size)
```

<a id="sym-1184367"></a>

## AutoRTFM::RTFM_ZnwmRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 875 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnwmRKSt9nothrow_t(size_t Size,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 875–880

```
877 Объявляет — void* (*New)(size_t, std::nothrow_t const&) = &operator new;
878 Объявляет — void (*Delete)(void*, std::nothrow_t const&) = &operator delete;
879 Возвращает RTFM_ClosedNew(New, Delete, Size, NoThrow)
```

<a id="sym-1184368"></a>

## AutoRTFM::RTFM_ZnamRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 884 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnamRKSt9nothrow_t(size_t Size,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 884–889

```
886 Объявляет — void* (*New)(size_t, std::nothrow_t const& NoThrow) = &operator new[];
887 Объявляет — void (*Delete)(void*, std::nothrow_t const& NoThrow) = &operator delete[];
888 Возвращает RTFM_ClosedNew(New, Delete, Size, NoThrow)
```

<a id="sym-1184369"></a>

## AutoRTFM::RTFM_ZnwmSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 893 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnwmSt11align_val_t(size_t Size,std::align_val_t Align)
```

AST с фрагментами · строки 893–898

```
895 Объявляет — void* (*New)(size_t, std::align_val_t) = &operator new;
896 Объявляет — void (*Delete)(void*, std::align_val_t) = &operator delete;
897 Возвращает RTFM_ClosedNew(New, Delete, Size, Align)
```

<a id="sym-1184370"></a>

## AutoRTFM::RTFM_ZnamSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 902 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnamSt11align_val_t(size_t Size,std::align_val_t Align)
```

AST с фрагментами · строки 902–907

```
904 Объявляет — void* (*New)(size_t, std::align_val_t) = &operator new[];
905 Объявляет — void (*Delete)(void*, std::align_val_t) = &operator delete[];
906 Возвращает RTFM_ClosedNew(New, Delete, Size, Align)
```

<a id="sym-1184371"></a>

## AutoRTFM::RTFM_ZnwmSt11align_val_tRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 911 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnwmSt11align_val_tRKSt9nothrow_t(size_t Size,std::align_val_t Align,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 911–917

```
914 Объявляет — void* (*New)(size_t, std::align_val_t, std::nothrow_t const&) = &operator new;
915 Объявляет — void (*Delete)(void*, std::align_val_t, std::nothrow_t const&) = &operator delete;
916 Возвращает RTFM_ClosedNew(New, Delete, Size, Align, NoThrow)
```

<a id="sym-1184372"></a>

## AutoRTFM::RTFM_ZnamSt11align_val_tRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 921 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void * AutoRTFM::RTFM_ZnamSt11align_val_tRKSt9nothrow_t(size_t Size,std::align_val_t Align,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 921–927

```
924 Объявляет — void* (*New)(size_t, std::align_val_t, std::nothrow_t const&) = &operator new[];
925 Объявляет — void (*Delete)(void*, std::align_val_t, std::nothrow_t const&) = &operator delete[];
926 Возвращает RTFM_ClosedNew(New, Delete, Size, Align, NoThrow)
```

<a id="sym-1184373"></a>

## AutoRTFM::RTFM_ZdlPv

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 931 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPv(void * Pointer)
```

AST с фрагментами · строки 931–935

```
933 Объявляет — void (*Delete)(void*) = &operator delete;
934 Вызывает RTFM_ClosedDelete(Delete, Pointer)
```

<a id="sym-1184374"></a>

## AutoRTFM::RTFM_ZdaPv

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 939 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPv(void * Pointer)
```

AST с фрагментами · строки 939–943

```
941 Объявляет — void (*Delete)(void*) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer);
```

<a id="sym-1184375"></a>

## AutoRTFM::RTFM_ZdlPvRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 947 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPvRKSt9nothrow_t(void * Pointer,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 947–951

```
949 Объявляет — void (*Delete)(void*, std::nothrow_t const&) = &operator delete;
950 Вызывает RTFM_ClosedDelete(Delete, Pointer, NoThrow)
```

<a id="sym-1184376"></a>

## AutoRTFM::RTFM_ZdaPvRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 955 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPvRKSt9nothrow_t(void * Pointer,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 955–959

```
957 Объявляет — void (*Delete)(void*, std::nothrow_t const&) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer, NoThrow);
```

<a id="sym-1184377"></a>

## AutoRTFM::RTFM_ZdlPvm

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 963 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPvm(void * Pointer,size_t Size)
```

AST с фрагментами · строки 963–967

```
965 Объявляет — void (*Delete)(void*, size_t) = &operator delete;
966 Вызывает RTFM_ClosedDelete(Delete, Pointer, Size)
```

<a id="sym-1184378"></a>

## AutoRTFM::RTFM_ZdaPvm

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 971 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPvm(void * Pointer,size_t Size)
```

AST с фрагментами · строки 971–975

```
973 Объявляет — void (*Delete)(void*, size_t) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer, Size);
```

<a id="sym-1184379"></a>

## AutoRTFM::RTFM_ZdlPvSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 979 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPvSt11align_val_t(void * Pointer,std::align_val_t Align)
```

AST с фрагментами · строки 979–983

```
981 Объявляет — void (*Delete)(void*, std::align_val_t) = &operator delete;
982 Вызывает RTFM_ClosedDelete(Delete, Pointer, Align)
```

<a id="sym-1184380"></a>

## AutoRTFM::RTFM_ZdaPvSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 987 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPvSt11align_val_t(void * Pointer,std::align_val_t Align)
```

AST с фрагментами · строки 987–991

```
989 Объявляет — void (*Delete)(void*, std::align_val_t) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer, Align);
```

<a id="sym-1184381"></a>

## AutoRTFM::RTFM_ZdlPvSt11align_val_tRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 995 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPvSt11align_val_tRKSt9nothrow_t(void * Pointer,std::align_val_t Align,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 995–1000

```
998 Объявляет — void (*Delete)(void*, std::align_val_t, std::nothrow_t const&) = &operator delete;
999 Вызывает RTFM_ClosedDelete(Delete, Pointer, Align, NoThrow)
```

<a id="sym-1184382"></a>

## AutoRTFM::RTFM_ZdaPvSt11align_val_tRKSt9nothrow_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 1004 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPvSt11align_val_tRKSt9nothrow_t(void * Pointer,std::align_val_t Align,std::nothrow_t const & NoThrow)
```

AST с фрагментами · строки 1004–1009

```
1007 Объявляет — void (*Delete)(void*, std::align_val_t, std::nothrow_t const&) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer, Align, NoThrow);
```

<a id="sym-1184383"></a>

## AutoRTFM::RTFM_ZdlPvmSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 1013 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdlPvmSt11align_val_t(void * Pointer,unsigned long Size,std::align_val_t Align)
```

AST с фрагментами · строки 1013–1018

```
1016 Объявляет — void (*Delete)(void*, size_t, std::align_val_t) = &operator delete;
1017 Вызывает RTFM_ClosedDelete(Delete, Pointer, Size, Align)
```

<a id="sym-1184384"></a>

## AutoRTFM::RTFM_ZdaPvmSt11align_val_t

Source/Runtime/AutoRTFM/Private/StdLibSupport.cpp, строка 1022 · function

```
AUTORTFM_INTERNAL UE_AUTORTFM_API void AutoRTFM::RTFM_ZdaPvmSt11align_val_t(void * Pointer,unsigned long Size,std::align_val_t Align)
```

AST с фрагментами · строки 1022–1027

```
1025 Объявляет — void (*Delete)(void*, size_t, std::align_val_t) = &operator delete[]; RTFM_ClosedDelete(Delete, Pointer, Size, Align);
```

<a id="sym-1184385"></a>

## AutoRTFM::StlAllocator::StlAllocator

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 24 · prototype

```
AutoRTFM::StlAllocator::StlAllocator()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184386"></a>

## AutoRTFM::StlAllocator::StlAllocator

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 27 · function

```
AutoRTFM::StlAllocator::StlAllocator(const StlAllocator<U,A> &)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1184387"></a>

## AutoRTFM::StlAllocator::allocate

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 29 · function

```
T * AutoRTFM::StlAllocator::allocate(size_t Count)
```

AST · строки 29–32

```
31 Возвращает static_cast<T*>(Allocator::Allocate(Count * sizeof(T), alignof(T)))
```

<a id="sym-1184388"></a>

## AutoRTFM::StlAllocator::deallocate

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 34 · function

```
void AutoRTFM::StlAllocator::deallocate(T * Pointer,size_t Count)
```

AST · строки 34–37

```
36 Вызывает Allocator::Free(Pointer, Count * sizeof(T))
```

<a id="sym-1184389"></a>

## AutoRTFM::operator ==

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 41 · function

```
bool AutoRTFM::operator ==(const StlAllocator<T,A> &,const StlAllocator<U,A> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-1184390"></a>

## AutoRTFM::operator !=

Source/Runtime/AutoRTFM/Private/StlAllocator.h, строка 47 · function

```
bool AutoRTFM::operator !=(const StlAllocator<T,A> &,const StlAllocator<U,A> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1184391"></a>

## AutoRTFM::TTaskArray::FEntry::FEntry

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 39 · function

```
AutoRTFM::TTaskArray::FEntry::FEntry(const TaskType & Task)
```

AST · строки 39–39

```
39 Инициализирует — : Task{Task}
39 Пустое тело функции.
```

<a id="sym-1184392"></a>

## AutoRTFM::TTaskArray::FEntry::FEntry

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 41 · function

```
AutoRTFM::TTaskArray::FEntry::FEntry(TaskType && Task)
```

AST · строки 41–41

```
41 Инициализирует — : Task{std::move(Task)}
41 Пустое тело функции.
```

<a id="sym-1184393"></a>

## AutoRTFM::TTaskArray::FEntry::Unlink

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 45 · function

```
void AutoRTFM::TTaskArray::FEntry::Unlink(FEntry * & ListHead,FEntry * & ListTail)
```

AST · строки 45–65

```
47 Если (ListHead == this)
49   Записывает в ListHead значение Next
51 Если (ListTail == this)
53   Записывает в ListTail значение Prev
55 Если (Next)
57   Записывает в Next->Prev значение Prev
59 Если (Prev)
61   Записывает в Prev->Next значение Next
63 Записывает в Next значение nullptr
64 Записывает в Prev значение nullptr
```

<a id="sym-1184394"></a>

## AutoRTFM::TTaskArray::FEntry::Link

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 69 · function

```
void AutoRTFM::TTaskArray::FEntry::Link(FEntry * & ListHead,FEntry * & ListTail)
```

AST · строки 69–82

```
71 Вызывает AUTORTFM_ASSERT(Next == nullptr && Prev == nullptr)
72 Если (!ListHead)
74   Записывает в ListHead значение this
76 Записывает в Prev значение ListTail
77 Если (Prev)
79   Записывает в Prev->Next значение this
81 Записывает в ListTail значение this
```

<a id="sym-1184395"></a>

## AutoRTFM::TTaskArray::TTaskArray

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 92 · function

```
AutoRTFM::TTaskArray::TTaskArray(FEntryPool & TaskEntryPool)
```

AST · строки 92–92

```
92 Инициализирует — : EntryPool{TaskEntryPool}
92 Пустое тело функции.
```

<a id="sym-1184396"></a>

## AutoRTFM::TTaskArray::~TTaskArray

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 95 · function

```
AutoRTFM::TTaskArray::~TTaskArray()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Reset()
```

<a id="sym-1184397"></a>

## AutoRTFM::TTaskArray::Reset

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 101 · function

```
void AutoRTFM::TTaskArray::Reset()
```

AST · строки 101–111

```
103 Цикл с условием — while (FEntry* Entry = Head)
105   Записывает в Head значение Head->Next
106   Вызывает EntryPool.Return(Entry)
108 Записывает в Tail значение nullptr
109 Вызывает Keyed.Empty()
110 Записывает в Count значение 0
```

<a id="sym-1184398"></a>

## AutoRTFM::TTaskArray::Add

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 115 · function

```
void AutoRTFM::TTaskArray::Add(TaskParamType && Task)
```

AST · строки 115–120

```
117 Объявляет — FEntry* Entry = EntryPool.Take(std::forward<TaskParamType>(Task));
118 Вызывает Entry->Link(Head, Tail)
119 Операция — Count++
```

<a id="sym-1184399"></a>

## AutoRTFM::TTaskArray::AddKeyed

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 124 · function

```
void AutoRTFM::TTaskArray::AddKeyed(KeyType Key,TaskParamType && Task)
```

AST · строки 124–128

```
126 Вызывает Add(std::forward<TaskParamType>(Task))
127 Вызывает Keyed.FindOrAdd(Key).Push(Tail)
```

<a id="sym-1184400"></a>

## AutoRTFM::TTaskArray::AddAll

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 132 · function

```
void AutoRTFM::TTaskArray::AddAll(TTaskArray && OtherArray)
```

AST · строки 132–168

```
134 Если (Head)
138   Записывает в Tail->Next значение OtherArray.Head
139   Если (OtherArray.Head)
141     Записывает в OtherArray.Head->Prev значение Tail
142     Записывает в Tail значение OtherArray.Tail
145 Иначе
148   Записывает в Head значение OtherArray.Head
149   Записывает в Tail значение OtherArray.Tail
153 Перебор — for (auto& Iterator : OtherArray.Keyed)
155   Объявляет — KeyType Key = Iterator.Key;
156   Объявляет — TEntryStack& EntryStack = Iterator.Value;
157   Вызывает Keyed.FindOrAdd(Key).PushAll(std::move(EntryStack))
161 Обновляет Count операцией += с OtherArray.Count
164 Записывает в OtherArray.Head значение nullptr
165 Записывает в OtherArray.Tail значение nullptr
166 Вызывает OtherArray.Keyed.Reset()
167 Записывает в OtherArray.Count значение 0
```

<a id="sym-1184401"></a>

## AutoRTFM::TTaskArray::DeleteKey

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 173 · function

```
bool AutoRTFM::TTaskArray::DeleteKey(KeyType Key)
```

AST · строки 173–187

```
175 Если (TEntryStack* EntryStack = Keyed.Find(Key); EntryStack)
177   Вызывает Release(EntryStack->Back())
178   Вызывает EntryStack->Pop()
179   Если (EntryStack->IsEmpty())
181     Вызывает Keyed.Remove(Key)
183   Возвращает true
186 Возвращает false
```

<a id="sym-1184402"></a>

## AutoRTFM::TTaskArray::DeleteAllMatchingKeys

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 192 · function

```
bool AutoRTFM::TTaskArray::DeleteAllMatchingKeys(KeyType Key)
```

AST · строки 192–206

```
194 Если (TEntryStack* EntryStack = Keyed.Find(Key); EntryStack)
196   Цикл с условием — while (!EntryStack->IsEmpty())
198     Вызывает Release(EntryStack->Back())
199     Вызывает EntryStack->Pop()
201   Вызывает Keyed.Remove(Key)
202   Возвращает true
205 Возвращает false
```

<a id="sym-1184403"></a>

## AutoRTFM::TTaskArray::RemoveEachForward

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 212 · function

```
void AutoRTFM::TTaskArray::RemoveEachForward(CallbackType && Callback)
```

AST · строки 212–224

```
214 Цикл с условием — while (FEntry* Entry = Head)
216   Вызывает Callback(Entry->Task)
217   Записывает в Head значение Entry->Next
218   Вызывает EntryPool.Return(Entry)
220 Записывает в Head значение nullptr
221 Записывает в Tail значение nullptr
222 Вызывает Keyed.Empty()
223 Записывает в Count значение 0
```

<a id="sym-1184404"></a>

## AutoRTFM::TTaskArray::RemoveEachBackward

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 230 · function

```
void AutoRTFM::TTaskArray::RemoveEachBackward(CallbackType && Callback)
```

AST · строки 230–241

```
232 Цикл с условием — while (FEntry* Entry = Tail)
234   Вызывает Callback(Entry->Task)
235   Записывает в Tail значение Entry->Prev
236   Вызывает EntryPool.Return(Entry)
238 Записывает в Head значение nullptr
239 Вызывает Keyed.Empty()
240 Записывает в Count значение 0
```

<a id="sym-1184405"></a>

## AutoRTFM::TTaskArray::Num

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 244 · function

```
size_t AutoRTFM::TTaskArray::Num() const
```

AST · строки 244–247

```
246 Возвращает Count
```

<a id="sym-1184406"></a>

## AutoRTFM::TTaskArray::IsEmpty

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 250 · function

```
bool AutoRTFM::TTaskArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда Count и правого операнда 0.

AST · строки 250–253

```
252 Возвращает Count == 0
```

<a id="sym-1184407"></a>

## AutoRTFM::TTaskArray::Release

Source/Runtime/AutoRTFM/Private/TaskArray.h, строка 261 · function

```
void AutoRTFM::TTaskArray::Release(FEntry * Entry)
```

AST · строки 261–266

```
263 Вызывает Entry->Unlink(Head, Tail)
264 Вызывает EntryPool.Return(Entry)
265 Операция — Count--
```

<a id="sym-1184408"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::FState

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 29 · function

```
AutoRTFM::Testing::FTrackingAllocator::FState::FState(OnFailureFn OnFailure)
```

AST · строки 29–36

```
29 Инициализирует — : OnFailure{OnFailure}
31 Если (Instance)
33   Вызывает OnFailure("only one FTrackingAllocator instance can exist at any time")
35 Записывает в Instance значение this
```

<a id="sym-1184409"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::~FState

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 38 · function

```
AutoRTFM::Testing::FTrackingAllocator::FState::~FState()
```

Выполняет присваивание Instance из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в Instance значение nullptr
```

<a id="sym-1184410"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Install

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 43 · function

```
void AutoRTFM::Testing::FTrackingAllocator::FState::Install(autortfm_extern_api & API,bool bRecordAllocationStackTraces)
```

AST · строки 43–73

```
45 Записывает в UnderlyingAllocator.Allocate значение API.Allocate
46 Записывает в UnderlyingAllocator.Reallocate значение API.Reallocate
47 Записывает в UnderlyingAllocator.AllocateZeroed значение API.AllocateZeroed
48 Записывает в UnderlyingAllocator.Free значение API.Free
49 Записывает в Log значение API.Log
51 Если (bRecordAllocationStackTraces)
53   Записывает в LogCallstack значение API.LogCallstack
54   Записывает в CaptureCallstack значение API.CaptureCallstack
57 Записывает в API.Allocate значение [](size_t Size, size_t Alignment) -> void* { return Instance->Allocate(Size, Alignment, __builtin_return_address(0)); }
61 Записывает в API.Reallocate значение [](void* Pointer, size_t Size, size_t Alignment, size_t PreviousSize) -> void* { return Instance->Reallocate(Pointer, Size, Alignment, PreviousSize, __builtin_return_address(0)); }
65 Записывает в API.AllocateZeroed значение [](size_t Size, size_t Alignment) -> void* { return Instance->AllocateZeroed(Size, Alignment, __builtin_return_address(0)); }
69 Записывает в API.Free значение [](void* Pointer, size_t AllocationSize) { Instance->Free(Pointer, AllocationSize); }
```

<a id="sym-1184411"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50102

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 58 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50102(size_t Size, size_t Alignment)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает Instance->Allocate(Size, Alignment, __builtin_return_address(0))
```

<a id="sym-1184412"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50202

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 62 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50202(void* Pointer, size_t Size, size_t Alignment, size_t PreviousSize)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает Instance->Reallocate(Pointer, Size, Alignment, PreviousSize, __builtin_return_address(0))
```

<a id="sym-1184413"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50302

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 66 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50302(size_t Size, size_t Alignment)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает Instance->AllocateZeroed(Size, Alignment, __builtin_return_address(0))
```

<a id="sym-1184414"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50402

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 70 · function

```
AutoRTFM::Testing::FTrackingAllocator::FState::Install::__anon672bf6c50402(void* Pointer, size_t AllocationSize)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Вызывает Instance->Free(Pointer, AllocationSize)
```

<a id="sym-1184415"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Allocate

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 75 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::Allocate(size_t Size,size_t Alignment,void * ReturnAddress)
```

AST · строки 75–92

```
77 Объявляет — void* NewAllocation = UnderlyingAllocator.Allocate(Size, Alignment);
79 Если (bRecursionGuard)
81   Возвращает NewAllocation
83 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bRecursionGuard, true);
85 Если (auto It = Allocations.find(NewAllocation); It != Allocations.end())
87   Вызывает OnFailure("Allocate() returned pointer already in use")
88   Вызывает MaybePrintCallstack(NewAllocation, It->second.Size, It->second.Callstack)
90 Записывает в Allocations[NewAllocation] значение FAllocationInfo{.Size = Size, .Callstack = MaybeCaptureCallstack(ReturnAddress)}
91 Возвращает NewAllocation
```

<a id="sym-1184416"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Reallocate

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 94 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::Reallocate(void * Pointer,size_t Size,size_t Alignment,size_t PreviousSize,void * ReturnAddress)
```

AST · строки 94–129

```
96 Объявляет — void* NewAllocation = UnderlyingAllocator.Reallocate(Pointer, Size, Alignment, PreviousSize);
98 Если (bRecursionGuard)
100   Возвращает NewAllocation
102 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bRecursionGuard, true);
104 Если (Pointer)
106   Если (auto It = Allocations.find(Pointer); It != Allocations.end())
108     Если (It->second.Size != PreviousSize)
110       Вызывает OnFailure("Reallocate() called with size that does not match the previously allocated size")
111       Вызывает MaybePrintCallstack(Pointer, It->second.Size, It->second.Callstack)
113     Вызывает Allocations.erase(It)
115   Иначе
117     Вызывает OnFailure("Reallocate() called with pointer that was not previously allocated")
121 Если (auto It = Allocations.find(NewAllocation); It != Allocations.end())
123   Вызывает OnFailure("Reallocate() returned pointer already in use")
124   Вызывает MaybePrintCallstack(NewAllocation, It->second.Size, It->second.Callstack)
127 Записывает в Allocations[NewAllocation] значение FAllocationInfo{.Size = Size, .Callstack = MaybeCaptureCallstack(ReturnAddress)}
128 Возвращает NewAllocation
```

<a id="sym-1184417"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::AllocateZeroed

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 131 · function

```
void * AutoRTFM::Testing::FTrackingAllocator::FState::AllocateZeroed(size_t Size,size_t Alignment,void * ReturnAddress)
```

AST · строки 131–147

```
133 Объявляет — void* NewAllocation = UnderlyingAllocator.AllocateZeroed(Size, Alignment);
135 Если (bRecursionGuard)
137   Возвращает NewAllocation
139 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bRecursionGuard, true);
141 Если (Allocations.count(NewAllocation) != 0)
143   Вызывает OnFailure("AllocateZeroed() returned pointer already in use")
145 Записывает в Allocations[NewAllocation] значение FAllocationInfo{.Size = Size, .Callstack = MaybeCaptureCallstack(ReturnAddress)}
146 Возвращает NewAllocation
```

<a id="sym-1184418"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::Free

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 149 · function

```
void AutoRTFM::Testing::FTrackingAllocator::FState::Free(void * Pointer,size_t AllocationSize)
```

AST · строки 149–175

```
151 Вызывает UnderlyingAllocator.Free(Pointer, AllocationSize)
153 Если (bRecursionGuard)
155   Завершает вызов без значения
157 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bRecursionGuard, true);
159 Если (Pointer)
161   Объявляет — auto PreviousIt = Allocations.find(Pointer);
162   Если (PreviousIt == Allocations.end())
164     Вызывает OnFailure("Free() called with pointer that was not previously allocated")
165     Вызывает MaybePrintCallstack(Pointer, PreviousIt->second.Size, PreviousIt->second.Callstack)
166     Завершает вызов без значения
168   Если (PreviousIt->second.Size != AllocationSize)
170     Вызывает OnFailure("Free() called with size that does not match the previously allocated size")
171     Вызывает MaybePrintCallstack(Pointer, PreviousIt->second.Size, PreviousIt->second.Callstack)
173   Вызывает Allocations.erase(PreviousIt)
```

<a id="sym-1184419"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::TotalBytesAllocated

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 177 · function

```
size_t AutoRTFM::Testing::FTrackingAllocator::FState::TotalBytesAllocated() const
```

AST · строки 177–185

```
179 Объявляет — size_t Total = 0;
180 Перебор — for (auto It : Allocations)
182   Обновляет Total операцией += с It.second.Size
184 Возвращает Total
```

<a id="sym-1184420"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::PrintAllocationCallstacks

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 187 · function

```
void AutoRTFM::Testing::FTrackingAllocator::FState::PrintAllocationCallstacks(size_t MaxCount) const
```

AST · строки 187–199

```
189 Объявляет — size_t Count = 0;
190 Перебор — for (auto It : Allocations)
192   Если (Count >= MaxCount)
194     Завершает вызов без значения
196   Вызывает MaybePrintCallstack(It.first, It.second.Size, It.second.Callstack)
197   Операция — Count++
```

<a id="sym-1184421"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::MaybeCaptureCallstack

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 202 · function

```
std::vector<autortfm_callstack_frame> AutoRTFM::Testing::FTrackingAllocator::FState::MaybeCaptureCallstack(void * ReturnAddress)
```

AST · строки 202–224

```
204 Если (!CaptureCallstack)
206   Возвращает {}
209 Объявляет — static constexpr size_t MaxCallstack = 128;
210 Объявляет — autortfm_callstack_frame Callstack[MaxCallstack];
211 Объявляет — size_t const NumCaptured = CaptureCallstack(MaxCallstack, Callstack);
214 Объявляет — size_t FramesToSkip = 0;
215 Цикл — for (size_t I = 0, N = std::min(NumCaptured, static_cast<size_t>(8)); I < N; I++)
217   Если (reinterpret_cast<autortfm_callstack_frame>(ReturnAddress) == Callstack[I])
219     Обновляет FramesToSkip операцией += с I
220     Выходит из ближайшего цикла или switch — break;
223 Возвращает std::vector<autortfm_callstack_frame>(&Callstack[FramesToSkip], &Callstack[NumCaptured - FramesToSkip])
```

<a id="sym-1184422"></a>

## AutoRTFM::Testing::FTrackingAllocator::FState::MaybePrintCallstack

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 226 · function

```
void AutoRTFM::Testing::FTrackingAllocator::FState::MaybePrintCallstack(void * Address,size_t Size,std::vector<autortfm_callstack_frame> & Callstack) const
```

AST · строки 226–233

```
228 Если (LogCallstack && Log && !Callstack.empty())
230   Вызывает AUTORTFM_ERROR("AutoRTFM tracking allocator: Allocation %p of size %zu callstack:", Address, Size)
231   Вызывает LogCallstack(autortfm_log_error, Callstack.size(), Callstack.data())
```

<a id="sym-1184423"></a>

## AutoRTFM::Testing::FTrackingAllocator::FTrackingAllocator

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 261 · function

```
AutoRTFM::Testing::FTrackingAllocator::FTrackingAllocator(OnFailureFn OnFailure)
```

AST · строки 261–261

```
261 Инициализирует — : State{new FState{OnFailure}}
261 Пустое тело функции.
```

<a id="sym-1184424"></a>

## AutoRTFM::Testing::FTrackingAllocator::~FTrackingAllocator

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 263 · function

```
AutoRTFM::Testing::FTrackingAllocator::~FTrackingAllocator()
```

AST · строки 263–267

```
265 Операция — delete State
266 Записывает в State значение nullptr
```

<a id="sym-1184425"></a>

## AutoRTFM::Testing::FTrackingAllocator::Install

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 269 · function

```
void AutoRTFM::Testing::FTrackingAllocator::Install(autortfm_extern_api & API,bool bRecordAllocationStackTraces)
```

Передаёт управление State->Install с аргументами API, bRecordAllocationStackTraces. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает State->Install(API, bRecordAllocationStackTraces)
```

<a id="sym-1184426"></a>

## AutoRTFM::Testing::FTrackingAllocator::TotalBytesAllocated

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 274 · function

```
size_t AutoRTFM::Testing::FTrackingAllocator::TotalBytesAllocated() const
```

Возвращает результат State->TotalBytesAllocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает State->TotalBytesAllocated()
```

<a id="sym-1184427"></a>

## AutoRTFM::Testing::FTrackingAllocator::PrintAllocationCallstacks

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 279 · function

```
void AutoRTFM::Testing::FTrackingAllocator::PrintAllocationCallstacks(size_t MaxCount) const
```

Возвращает результат State->PrintAllocationCallstacks с аргументами MaxCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает State->PrintAllocationCallstacks(MaxCount)
```

<a id="sym-1184428"></a>

## AutoRTFM::Testing::CrashHandler

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 288 · function

```
AUTORTFM_DISABLE LONG WINAPI AutoRTFM::Testing::CrashHandler(_EXCEPTION_POINTERS * Info)
```

AST · строки 288–365

```
290 Объявляет — const char* Kind = "unknown";
291 Выбор ветви — switch (Info->ExceptionRecord->ExceptionCode)
293   Ветка EXCEPTION_ACCESS_VIOLATION
294     Записывает в Kind значение "access violation"
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EXCEPTION_ARRAY_BOUNDS_EXCEEDED
297     Записывает в Kind значение "array bounds exceeded"
298     Выходит из ближайшего цикла или switch — break;
299   Ветка EXCEPTION_DATATYPE_MISALIGNMENT
300     Записывает в Kind значение "datatype misalignment"
301     Выходит из ближайшего цикла или switch — break;
302   Ветка EXCEPTION_FLT_DENORMAL_OPERAND
303     Записывает в Kind значение "floating point denormal operand"
304     Выходит из ближайшего цикла или switch — break;
305   Ветка EXCEPTION_FLT_DIVIDE_BY_ZERO
306     Записывает в Kind значение "floating point divide by zero"
307     Выходит из ближайшего цикла или switch — break;
308   Ветка EXCEPTION_FLT_INEXACT_RESULT
309     Записывает в Kind значение "floating point inexact result"
310     Выходит из ближайшего цикла или switch — break;
311   Ветка EXCEPTION_FLT_INVALID_OPERATION
312     Записывает в Kind значение "floating point invalid operation"
313     Выходит из ближайшего цикла или switch — break;
314   Ветка EXCEPTION_FLT_OVERFLOW
315     Записывает в Kind значение "floating point overflow"
316     Выходит из ближайшего цикла или switch — break;
317   Ветка EXCEPTION_FLT_STACK_CHECK
318     Записывает в Kind значение "floating point stack check"
319     Выходит из ближайшего цикла или switch — break;
320   Ветка EXCEPTION_FLT_UNDERFLOW
321     Записывает в Kind значение "floating point underflow"
322     Выходит из ближайшего цикла или switch — break;
323   Ветка EXCEPTION_ILLEGAL_INSTRUCTION
324     Записывает в Kind значение "illegal instruction"
325     Выходит из ближайшего цикла или switch — break;
326   Ветка EXCEPTION_IN_PAGE_ERROR
327     Записывает в Kind значение "in page error"
328     Выходит из ближайшего цикла или switch — break;
329   Ветка EXCEPTION_INT_DIVIDE_BY_ZERO
330     Записывает в Kind значение "integer divide by zero"
331     Выходит из ближайшего цикла или switch — break;
332   Ветка EXCEPTION_INT_OVERFLOW
333     Записывает в Kind значение "integer overflow"
334     Выходит из ближайшего цикла или switch — break;
335   Ветка EXCEPTION_INVALID_DISPOSITION
336     Записывает в Kind значение "invalid disposition"
337     Выходит из ближайшего цикла или switch — break;
338   Ветка EXCEPTION_NONCONTINUABLE_EXCEPTION
339     Записывает в Kind значение "noncontinuable exception"
340     Выходит из ближайшего цикла или switch — break;
341   Ветка EXCEPTION_PRIV_INSTRUCTION
342     Записывает в Kind значение "private instruction"
343     Выходит из ближайшего цикла или switch — break;
344   Ветка EXCEPTION_STACK_OVERFLOW
345     Записывает в Kind значение "stack overflow"
346     Выходит из ближайшего цикла или switch — break;
347   Ветка 0x4000
348     Записывает в Kind значение "UE assertion failed"
349     Выходит из ближайшего цикла или switch — break;
350   Ветка 0x8000
351     Записывает в Kind значение "UE GPU crash"
352     Выходит из ближайшего цикла или switch — break;
353   Ветка 0xc000
354     Записывает в Kind значение "UE out of memory error"
355     Выходит из ближайшего цикла или switch — break;
356   Ветка default
357     Возвращает EXCEPTION_CONTINUE_SEARCH
359 Объявляет — void* ProgramCounter = nullptr;
360 Ветка препроцессора — #if AUTORTFM_ARCHITECTURE_X64
361   Записывает в ProgramCounter значение reinterpret_cast<void*>(Info->ContextRecord->Rip)
363 Вызывает GCrashHandlerCallback(FCrashInfo{.Kind = Kind, .ProgramCounter = ProgramCounter})
364 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1184429"></a>

## AutoRTFM::Testing::CrashHandler

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 369 · function

```
AUTORTFM_DISABLE void AutoRTFM::Testing::CrashHandler(int Signal,siginfo_t * Info,void * Context)
```

AST · строки 369–389

```
371 Объявляет — const char* Kind = strsignal(Signal);
372 Объявляет — void* ProgramCounter = __builtin_return_address(0);
373 Выбор ветви — switch (Signal)
375   Ветка SIGILL
376   Ветка SIGFPE
377   Ветка SIGSEGV
378   Ветка SIGBUS
380     Объявляет — static char KindWithAddress[512];
381     Вызывает snprintf(KindWithAddress, sizeof(KindWithAddress), "%s (address: %p)", Kind, Info->si_addr)
382     Записывает в Kind значение KindWithAddress
383     Выходит из ближайшего цикла или switch — break;
386 Вызывает GCrashHandlerCallback(FCrashInfo{.Kind = Kind, .ProgramCounter = ProgramCounter})
387 Вызывает signal(SIGABRT, SIG_DFL)
388 Вызывает abort()
```

<a id="sym-1184430"></a>

## AutoRTFM::Testing::OnCrash

Source/Runtime/AutoRTFM/Private/TestUtils.cpp, строка 392 · function

```
void AutoRTFM::Testing::OnCrash(TTask<void (const FCrashInfo &)> Callback)
```

AST · строки 392–413

```
394 Записывает в GCrashHandlerCallback значение Callback
396 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
397   Вызывает AddVectoredExceptionHandler(/* call last */ 0, &CrashHandler)
400 Ветка препроцессора — #if AUTORTFM_PLATFORM_LINUX
401   Объявляет — struct sigaction Action = {};
402   Вызывает sigemptyset(&Action.sa_mask)
403   Записывает в Action.sa_flags значение SA_SIGINFO
404   Записывает в Action.sa_sigaction значение &CrashHandler
405   Вызывает sigaction(SIGILL, &Action, NULL)
406   Вызывает sigaction(SIGFPE, &Action, NULL)
407   Вызывает sigaction(SIGBUS, &Action, NULL)
408   Вызывает sigaction(SIGSEGV, &Action, NULL)
409   Вызывает sigaction(SIGSYS, &Action, NULL)
410   Вызывает sigaction(SIGABRT, &Action, NULL)
411   Вызывает sigaction(SIGTRAP, &Action, NULL)
```

<a id="sym-1184431"></a>

## AutoRTFM::FThreadID::GetCurrent

Source/Runtime/AutoRTFM/Private/ThreadID.cpp, строка 16 · function

```
FThreadID AutoRTFM::FThreadID::GetCurrent()
```

AST · строки 16–27

```
22 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
23   Возвращает FThreadID{GetCurrentThreadId()}
24   Ветка препроцессора — #else
25     Возвращает FThreadID{std::this_thread::get_id()}
```

<a id="sym-1184432"></a>

## AutoRTFM::FThreadID::GetCurrent

Source/Runtime/AutoRTFM/Private/ThreadID.h, строка 28 · prototype

```
UE_AUTORTFM_API FThreadID AutoRTFM::FThreadID::GetCurrent()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184431)

Комментарий исходника

```
Returns the currently executing thread's unique identifier.
```

<a id="sym-1184433"></a>

## AutoRTFM::FThreadID::operator ==

Source/Runtime/AutoRTFM/Private/ThreadID.h, строка 31 · function

```
bool AutoRTFM::FThreadID::operator ==(const FThreadID & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 31–34

```
33 Возвращает Value == Other.Value
```

<a id="sym-1184434"></a>

## AutoRTFM::FThreadID::operator !=

Source/Runtime/AutoRTFM/Private/ThreadID.h, строка 37 · function

```
bool AutoRTFM::FThreadID::operator !=(const FThreadID & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 37–40

```
39 Возвращает Value != Other.Value
```

<a id="sym-1184435"></a>

## AutoRTFM::ToString

Source/Runtime/AutoRTFM/Private/ToString.h, строка 12 · function

```
const char * AutoRTFM::ToString(EContextStatus Status)
```

AST · строки 12–33

```
14 Выбор ветви — switch (Status)
16   Ветка EContextStatus::Idle
17     Возвращает "Idle"
18   Ветка EContextStatus::OnTrack
19     Возвращает "OnTrack"
20   Ветка EContextStatus::Unwinding
21     Возвращает "Unwinding"
22   Ветка EContextStatus::Committing
23     Возвращает "Committing"
24   Ветка EContextStatus::Aborting
25     Возвращает "Aborting"
26   Ветка EContextStatus::Retrying
27     Возвращает "Retrying"
28   Ветка EContextStatus::Completing
29     Возвращает "Completing"
30   Ветка EContextStatus::InStaticLocalInitializer
31     Возвращает "InStaticLocalInitializer"
```

<a id="sym-1184436"></a>

## AutoRTFM::ToString

Source/Runtime/AutoRTFM/Private/ToString.h, строка 35 · function

```
const char * AutoRTFM::ToString(ETransactionStatus Status)
```

AST · строки 35–52

```
37 Выбор ветви — switch (Status)
39   Ветка ETransactionStatus::Executing
40     Возвращает "Executing"
41   Ветка ETransactionStatus::Committed
42     Возвращает "Committed"
43   Ветка ETransactionStatus::AbortedByRequest
44     Возвращает "AbortedByRequest"
45   Ветка ETransactionStatus::AbortedByLanguage
46     Возвращает "AbortedByLanguage"
47   Ветка ETransactionStatus::AbortedByCascadingAbort
48     Возвращает "AbortedByCascadingAbort"
49   Ветка ETransactionStatus::AbortedByCascadingRetry
50     Возвращает "AbortedByCascadingRetry"
```

<a id="sym-1184437"></a>

## AutoRTFM::ToString

Source/Runtime/AutoRTFM/Private/ToString.h, строка 54 · function

```
const char * AutoRTFM::ToString(ETransactionResult Result)
```

AST · строки 54–77

```
56 Выбор ветви — switch (Result)
58   Ветка ETransactionResult::Committed
59     Возвращает "Committed"
60   Ветка ETransactionResult::AbortedByRequest
61     Возвращает "AbortedByRequest"
62   Ветка ETransactionResult::AbortedByLanguage
63     Возвращает "AbortedByLanguage"
64   Ветка ETransactionResult::RejectedTransactDuringUnwind
65     Возвращает "RejectedTransactDuringUnwind"
66   Ветка ETransactionResult::RejectedTransactDuringCommit
67     Возвращает "RejectedTransactDuringCommit"
68   Ветка ETransactionResult::RejectedTransactDuringAbort
69     Возвращает "RejectedTransactDuringAbort"
70   Ветка ETransactionResult::RejectedTransactDuringRetry
71     Возвращает "RejectedTransactDuringRetry"
72   Ветка ETransactionResult::RejectedTransactDuringCompletion
73     Возвращает "RejectedTransactDuringCompletion"
74   Ветка ETransactionResult::AbortedByCascadingAbort
75     Возвращает "AbortedByCascadingAbort"
```

<a id="sym-1184438"></a>

## AutoRTFM::FTransaction::Resurrect

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 21 · function

```
void AutoRTFM::FTransaction::Resurrect(FContext * const InContext)
```

AST с фрагментами · строки 21–31

```
23 Объявляет — static TransactionID NextID = 1;
25 Вызывает AUTORTFM_ASSERT(!IsActive())
26 Вызывает AUTORTFM_ASSERT(IsFresh())
27 Записывает в Context значение InContext
28 Записывает в Parent значение nullptr
29 Записывает в bIsInAllocateFn значение false
30 Записывает в ID значение NextID++
```

<a id="sym-1184439"></a>

## AutoRTFM::FTransaction::Suppress

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 33 · function

```
void AutoRTFM::FTransaction::Suppress()
```

AST с фрагментами · строки 33–55

```
35 Объявляет — AUTORTFM_ASSERT(IsActive()) Context = nullptr;
37 Вызывает CommitTasks.Reset()
38 Вызывает PreAbortTasks.Reset()
39 Вызывает AbortTasks.Reset()
41 Вызывает HitSet.Reset()
42 Вызывает NewMemoryTracker.Reset()
43 Вызывает WriteLog.Reset()
45 Вызывает DeferredPopOnCommitHandlers.Reset()
46 Вызывает DeferredPopOnAbortHandlers.Reset()
47 Вызывает DeferredPopAllOnCommitHandlers.Reset()
48 Вызывает DeferredPopAllOnAbortHandlers.Reset()
50 Записывает в ID значение 0
52 Записывает в bIsInAllocateFn значение false
54 Вызывает AUTORTFM_ASSERT(IsFresh())
```

<a id="sym-1184440"></a>

## AutoRTFM::FTransaction::GetIntrusiveAddress

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 57 · function

```
FTransaction ** AutoRTFM::FTransaction::GetIntrusiveAddress()
```

Применяет унарный оператор & к Parent и возвращает результат.

AST · строки 57–60

```
59 Возвращает &Parent
```

<a id="sym-1184441"></a>

## AutoRTFM::FTransaction::FTransaction

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 62 · function

```
AutoRTFM::FTransaction::FTransaction(FContext * InContext)
```

AST · строки 62–68

```
63 Инициализирует — : CommitTasks(InContext->GetTaskPool()) , PreAbortTasks(InContext->GetTaskPool()) , AbortTasks(InContext->GetTaskPool())
67 Вызывает Resurrect(InContext)
```

<a id="sym-1184442"></a>

## AutoRTFM::FTransaction::Initialize

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 70 · function

```
void AutoRTFM::FTransaction::Initialize(FTransaction * InParent,FStackRange InStackRange)
```

AST · строки 70–75

```
72 Записывает в Parent значение InParent
73 Записывает в StackRange значение InStackRange
74 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::StartTransaction(ID, StackRange))
```

<a id="sym-1184443"></a>

## AutoRTFM::FTransaction::IsFresh

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 77 · function

```
bool AutoRTFM::FTransaction::IsFresh() const
```

AST · строки 77–82

```
79 Возвращает HitSet.IsEmpty() && NewMemoryTracker.IsEmpty() && WriteLog.IsEmpty() && CommitTasks.IsEmpty() && PreAbortTasks.IsEmpty() && AbortTasks.IsEmpty() && DeferredPopOnCommitHandlers.IsEmpty() && DeferredPopOnAbortHandlers.IsEmpty() && DeferredPopAllOnCommitHandlers.IsEmpty() && DeferredPopAllOnAbortHandlers.IsEmpty()
```

<a id="sym-1184444"></a>

## AutoRTFM::FTransaction::Abort

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 84 · function

```
void AutoRTFM::FTransaction::Abort()
```

AST · строки 84–110

```
86 Вызывает AUTORTFM_ASSERT(IsActive())
87 Вызывает AUTORTFM_ASSERT(Context->GetStatus() == EContextStatus::Aborting)
89 Вызывает UpdatePeakMemoryUsageMetrics()
90 Если (!Parent)
92   Вызывает UpdateMemoryUsageHistogram()
98 Вызывает CommitTasks.Reset()
101 Вызывает PreAbortTasks.RemoveEachBackward([&](TTask<void()>& Task) { Task(); })
104 Вызывает Undo()
106 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::AbortTransaction(ID))
109 Вызывает AbortTasks.RemoveEachBackward([&](TTask<void()>& Task) { Task(); })
```

<a id="sym-1184445"></a>

## AutoRTFM::FTransaction::Abort::__anonbb98ec7a0102

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 101 · function

```
AutoRTFM::FTransaction::Abort::__anonbb98ec7a0102(TTask<void()>& Task)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [&]
101 Вызывает Task()
```

<a id="sym-1184446"></a>

## AutoRTFM::FTransaction::Abort::__anonbb98ec7a0202

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 109 · function

```
AutoRTFM::FTransaction::Abort::__anonbb98ec7a0202(TTask<void()>& Task)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [&]
109 Вызывает Task()
```

<a id="sym-1184447"></a>

## AutoRTFM::FTransaction::Commit

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 112 · function

```
void AutoRTFM::FTransaction::Commit()
```

AST · строки 112–127

```
114 Вызывает AUTORTFM_ASSERT(IsActive())
115 Вызывает AUTORTFM_ASSERT(Context->GetStatus() == EContextStatus::Committing)
116 Вызывает AUTORTFM_ASSERT(Context->GetCurrentTransaction() == this)
117 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::CommitTransaction(ID))
119 Если (Parent)
121   Вызывает CommitNested()
123 Иначе
125   Вызывает CommitOuterNest()
```

<a id="sym-1184448"></a>

## AutoRTFM::FTransaction::Undo

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 129 · function

```
void AutoRTFM::FTransaction::Undo()
```

AST · строки 129–154

```
131 Вызывает AUTORTFM_ASSERT(IsActive())
132 Вызывает AUTORTFM_VERBOSE("Undoing a transaction...")
135 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
137 Цикл — for (auto Iter = WriteLog.rbegin(); Iter != WriteLog.rend(); ++Iter)
139   Объявляет — FWriteLogEntry Entry = *Iter;
141   Вызывает AUTORTFM_ENSURE(!IsOnStack(Entry.LogicalAddress))
143   Если ((Entry.Flags & EWriteFlags::CustomRollback) == EWriteFlags::CustomRollback)
145     Вызывает GExternAPI.RollbackWrite(Entry.LogicalAddress, Entry.Data, Entry.Size, static_cast<autortfm_write_flags>(Entry.Flags))
147   Иначе
149     Вызывает memcpy(Entry.LogicalAddress, Entry.Data, Entry.Size)
153 Вызывает AUTORTFM_VERBOSE("Undone a transaction!")
```

<a id="sym-1184449"></a>

## AutoRTFM::FTransaction::CommitNested

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 156 · function

```
void AutoRTFM::FTransaction::CommitNested()
```

AST · строки 156–245

```
158 Вызывает AUTORTFM_ASSERT(IsActive())
159 Вызывает AUTORTFM_ASSERT(Parent)
163 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
168 Перебор — for (FWriteLogEntry Write : WriteLog)
170   Если (Parent->IsOnStack(Write.LogicalAddress))
172     Переходит к следующей итерации — continue;
175   Если (Write.Size <= FHitSet::MaxSize)
177     Объявляет — FHitSetEntry HitSetEntry{};
178     Записывает в HitSetEntry.Address значение reinterpret_cast<uintptr_t>(Write.LogicalAddress)
179     Записывает в HitSetEntry.Size значение static_cast<uint16_t>(Write.Size)
180     Записывает в HitSetEntry.Flags значение static_cast<uintptr_t>(Write.Flags)
182     Если (Parent->HitSet.FindOrTryInsert(HitSetEntry))
184       Переходит к следующей итерации — continue;
188   Вызывает Parent->WriteLog.Push(Write)
193 Перебор — for (FHitSetEntry Entry : HitSet)
195   Если (!Parent->IsOnStack(reinterpret_cast<void*>(Entry.Address)))
197     Вызывает Parent->HitSet.FindOrTryInsert(Entry)
204 Вызывает UpdatePeakMemoryUsageMetrics()
209 Перебор — for (const void* Key : DeferredPopOnCommitHandlers)
211   Вызывает Parent->PopDeferUntilCommitHandler(Key)
213 Вызывает DeferredPopOnCommitHandlers.Reset()
218 Перебор — for (const void* Key : DeferredPopOnAbortHandlers)
220   Вызывает Parent->PopDeferUntilAbortHandler(Key)
222 Вызывает DeferredPopOnAbortHandlers.Reset()
226 Перебор — for (const void* Key : DeferredPopAllOnCommitHandlers)
228   Вызывает Parent->PopAllDeferUntilCommitHandlers(Key)
230 Вызывает DeferredPopAllOnCommitHandlers.Reset()
234 Перебор — for (const void* Key : DeferredPopAllOnAbortHandlers)
236   Вызывает Parent->PopAllDeferUntilAbortHandlers(Key)
238 Вызывает DeferredPopAllOnAbortHandlers.Reset()
240 Вызывает Parent->CommitTasks.AddAll(std::move(CommitTasks))
241 Вызывает Parent->PreAbortTasks.AddAll(std::move(PreAbortTasks))
242 Вызывает Parent->AbortTasks.AddAll(std::move(AbortTasks))
244 Вызывает Parent->NewMemoryTracker.Merge(NewMemoryTracker)
```

<a id="sym-1184450"></a>

## AutoRTFM::FTransaction::CommitOuterNest

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 247 · function

```
void AutoRTFM::FTransaction::CommitOuterNest()
```

AST · строки 247–259

```
249 Вызывает AUTORTFM_ASSERT(IsActive())
250 Вызывает AUTORTFM_ASSERT(!Parent)
252 Вызывает UpdatePeakMemoryUsageMetrics()
253 Вызывает UpdateMemoryUsageHistogram()
255 Вызывает PreAbortTasks.Reset()
256 Вызывает AbortTasks.Reset()
258 Вызывает CommitTasks.RemoveEachForward([](TTask<void()>& Task) { Task(); })
```

<a id="sym-1184451"></a>

## AutoRTFM::FTransaction::CommitOuterNest::__anonbb98ec7a0302

Source/Runtime/AutoRTFM/Private/Transaction.cpp, строка 258 · function

```
AutoRTFM::FTransaction::CommitOuterNest::__anonbb98ec7a0302(TTask<void()>& Task)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Вызывает Task()
```

<a id="sym-1184452"></a>

## AutoRTFM::FTransaction::Resurrect

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 24 · prototype

```
void AutoRTFM::FTransaction::Resurrect(FContext * const InContext)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184438)

<a id="sym-1184453"></a>

## AutoRTFM::FTransaction::Suppress

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 25 · prototype

```
void AutoRTFM::FTransaction::Suppress()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184439)

<a id="sym-1184454"></a>

## AutoRTFM::FTransaction::GetIntrusiveAddress

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 26 · prototype

```
FTransaction ** AutoRTFM::FTransaction::GetIntrusiveAddress()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184440)

<a id="sym-1184455"></a>

## AutoRTFM::FTransaction::FTransaction

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 29 · prototype

```
AutoRTFM::FTransaction::FTransaction(FContext * const Context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1184456"></a>

## AutoRTFM::FTransaction::Initialize

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 32 · prototype

```
void AutoRTFM::FTransaction::Initialize(FTransaction * InParent,FStackRange InStackRange)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184442)

<a id="sym-1184457"></a>

## AutoRTFM::FTransaction::GetParent

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 34 · function

```
FTransaction * AutoRTFM::FTransaction::GetParent() const
```

AST · строки 34–37

```
36 Возвращает Parent
```

<a id="sym-1184458"></a>

## AutoRTFM::FTransaction::DeferUntilCommit

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 39 · prototype

```
void AutoRTFM::FTransaction::DeferUntilCommit(TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184459"></a>

## AutoRTFM::FTransaction::DeferUntilPreAbort

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 40 · prototype

```
void AutoRTFM::FTransaction::DeferUntilPreAbort(TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184460"></a>

## AutoRTFM::FTransaction::DeferUntilAbort

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 41 · prototype

```
void AutoRTFM::FTransaction::DeferUntilAbort(TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184461"></a>

## AutoRTFM::FTransaction::DeferUntilRetry

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 42 · prototype

```
void AutoRTFM::FTransaction::DeferUntilRetry(TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184462"></a>

## AutoRTFM::FTransaction::PushDeferUntilCommitHandler

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 43 · prototype

```
void AutoRTFM::FTransaction::PushDeferUntilCommitHandler(const void * Key,TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184463"></a>

## AutoRTFM::FTransaction::PopDeferUntilCommitHandler

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 44 · prototype

```
void AutoRTFM::FTransaction::PopDeferUntilCommitHandler(const void * Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184464"></a>

## AutoRTFM::FTransaction::PopAllDeferUntilCommitHandlers

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 45 · prototype

```
void AutoRTFM::FTransaction::PopAllDeferUntilCommitHandlers(const void * Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184465"></a>

## AutoRTFM::FTransaction::PushDeferUntilAbortHandler

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 46 · prototype

```
void AutoRTFM::FTransaction::PushDeferUntilAbortHandler(const void * Key,TTask<void ()> &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184466"></a>

## AutoRTFM::FTransaction::PopDeferUntilAbortHandler

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 47 · prototype

```
void AutoRTFM::FTransaction::PopDeferUntilAbortHandler(const void * Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184467"></a>

## AutoRTFM::FTransaction::PopAllDeferUntilAbortHandlers

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 48 · prototype

```
void AutoRTFM::FTransaction::PopAllDeferUntilAbortHandlers(const void * Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184468"></a>

## AutoRTFM::FTransaction::Abort

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 50 · prototype

```
void AutoRTFM::FTransaction::Abort()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184444)

<a id="sym-1184469"></a>

## AutoRTFM::FTransaction::Commit

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 51 · prototype

```
void AutoRTFM::FTransaction::Commit()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184447)

<a id="sym-1184470"></a>

## AutoRTFM::FTransaction::RecordWrite

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 54 · prototype

```
void AutoRTFM::FTransaction::RecordWrite(void * LogicalAddress,size_t Size,EWriteFlags Flags=EWriteFlags::Default)
```

Комментарий исходника

```
Record that a write is about to occur at the given LogicalAddress of Size bytes.
```

<a id="sym-1184471"></a>

## AutoRTFM::FTransaction::RecordWrite

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 56 · prototype

```
void AutoRTFM::FTransaction::RecordWrite(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184472"></a>

## AutoRTFM::FTransaction::RecordWriteInsertedSlow

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 58 · prototype

```
void AutoRTFM::FTransaction::RecordWriteInsertedSlow(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184473"></a>

## AutoRTFM::FTransaction::RecordWriteNotInsertedSlow

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 60 · prototype

```
void AutoRTFM::FTransaction::RecordWriteNotInsertedSlow(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184474"></a>

## AutoRTFM::FTransaction::DidAllocate

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 62 · prototype

```
void AutoRTFM::FTransaction::DidAllocate(void * LogicalAddress,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184475"></a>

## AutoRTFM::FTransaction::DidFree

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 63 · prototype

```
void AutoRTFM::FTransaction::DidFree(void * LogicalAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184476"></a>

## AutoRTFM::FTransaction::IsFresh

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 66 · prototype

```
bool AutoRTFM::FTransaction::IsFresh() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184443)

Комментарий исходника

```
Returns true if the transaction is in its initial state.
```

<a id="sym-1184477"></a>

## AutoRTFM::FTransaction::IsActive

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 69 · function

```
bool AutoRTFM::FTransaction::IsActive() const
```

Результат определяет оператор != для левого операнда Context и правого операнда nullptr.

AST · строки 69–72

```
71 Возвращает Context != nullptr
```

<a id="sym-1184478"></a>

## AutoRTFM::FTransaction::Identifier

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 74 · function

```
TransactionID AutoRTFM::FTransaction::Identifier() const
```

AST · строки 74–77

```
76 Возвращает ID
```

<a id="sym-1184479"></a>

## AutoRTFM::FTransaction::GetStackRange

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 80 · function

```
FStackRange AutoRTFM::FTransaction::GetStackRange() const
```

AST · строки 80–83

```
82 Возвращает StackRange
```

<a id="sym-1184480"></a>

## AutoRTFM::FTransaction::IsOnStack

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 86 · prototype

```
bool AutoRTFM::FTransaction::IsOnStack(const void * LogicalAddress) const
```

Комментарий исходника

```
Returns true if the LogicalAddress is within the stack of the transaction.
```

<a id="sym-1184481"></a>

## AutoRTFM::FTransaction::Undo

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 91 · prototype

```
void AutoRTFM::FTransaction::Undo()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184448)

<a id="sym-1184482"></a>

## AutoRTFM::FTransaction::CommitNested

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 93 · prototype

```
void AutoRTFM::FTransaction::CommitNested()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184449)

<a id="sym-1184483"></a>

## AutoRTFM::FTransaction::CommitOuterNest

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 94 · prototype

```
void AutoRTFM::FTransaction::CommitOuterNest()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184450)

<a id="sym-1184484"></a>

## AutoRTFM::FTransaction::ShouldRecordWrite

Source/Runtime/AutoRTFM/Private/Transaction.h, строка 96 · prototype

```
bool AutoRTFM::FTransaction::ShouldRecordWrite(void * LogicalAddress) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1184485"></a>

## AutoRTFM::FTransaction::IsOnStack

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 37 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FTransaction::IsOnStack(const void * LogicalAddress) const
```

AST · строки 37–55

```
39 Если (StackRange.Contains(LogicalAddress))
41   Возвращает true
44 Ветка препроцессора — #if AUTORTFM_CHECK_ASAN_FAKE_STACKS
45   Если (void* FakeStack = __asan_get_current_fake_stack())
47     Объявляет — void* Beg = nullptr;
48     Объявляет — void* End = nullptr;
49     Объявляет — void* RealAddress = __asan_addr_is_in_fake_stack(FakeStack, const_cast<void*>(LogicalAddress), &Beg, &End);
50     Возвращает RealAddress && StackRange.Contains(RealAddress)
54 Возвращает false
```

<a id="sym-1184486"></a>

## AutoRTFM::FTransaction::ShouldRecordWrite

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 57 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FTransaction::ShouldRecordWrite(void * LogicalAddress) const
```

AST · строки 57–64

```
63 Возвращает !IsOnStack(LogicalAddress)
```

<a id="sym-1184487"></a>

## AutoRTFM::FTransaction::RecordWrite

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 66 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::RecordWrite(void * LogicalAddress,size_t Size,EWriteFlags Flags)
```

AST · строки 66–126

```
69 Если (AUTORTFM_UNLIKELY(0 == Size))
71   Завершает вызов без значения
74 Если (!ShouldRecordWrite(LogicalAddress))
76   Завершает вызов без значения
79 Если (Size <= FHitSet::MaxSize)
81   Объявляет — FHitSetEntry HitSetEntry{};
82   Записывает в HitSetEntry.Address значение reinterpret_cast<uintptr_t>(LogicalAddress)
83   Записывает в HitSetEntry.Size значение static_cast<uint16_t>(Size)
84   Записывает в HitSetEntry.Flags значение static_cast<uintptr_t>(Flags)
86   Если (HitSet.FindOrTryInsert(HitSetEntry))
88     Завершает вызов без значения
92 Если (NewMemoryTracker.Contains(LogicalAddress, Size))
94   Завершает вызов без значения
97 Объявляет — FWriteLogEntry Entry{.LogicalAddress = static_cast<std::byte*>(LogicalAddress), .Data = static_cast<std::byte*>(LogicalAddress), .Size = Size, .Flags = Flags};
102 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bIsInAllocateFn, true);
104 Выбор ветви — switch (Entry.Size)
106   Ветка 8
107     Операция — WriteLog.PushSmall<8>(Entry.LogicalAddress, Entry.Data, Entry.Flags)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка 4
110     Операция — WriteLog.PushSmall<4>(Entry.LogicalAddress, Entry.Data, Entry.Flags)
111     Выходит из ближайшего цикла или switch — break;
112   Ветка 2
113     Операция — WriteLog.PushSmall<2>(Entry.LogicalAddress, Entry.Data, Entry.Flags)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает WriteLog.Push(Entry)
117     Выходит из ближайшего цикла или switch — break;
120 Ветка препроцессора — #if AUTORTFM_SANITIZER
121   Если ((Flags & EWriteFlags::NoSanitize) != EWriteFlags::NoSanitize)
123     Вызывает Sanitizer::ClosedWrite(ID, LogicalAddress, Size, __builtin_return_address(0))
```

<a id="sym-1184488"></a>

## AutoRTFM::FTransaction::RecordWrite

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 129 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::RecordWrite(void * LogicalAddress)
```

AST с фрагментами · строки 129–150

```
131 Операция — static_assert(SIZE <= 8);
132 Если (!ShouldRecordWrite(LogicalAddress))
134   Завершает вызов без значения
137 Объявляет — FHitSetEntry Entry{};
138 Записывает в Entry.Address значение reinterpret_cast<uintptr_t>(LogicalAddress)
139 Записывает в Entry.Size значение static_cast<uint16_t>(SIZE)
141 Выбор ветви — switch (HitSet.FindOrTryInsertNoResize(Entry))
143   Ветка FHitSet::EInsertResult::Exists
144     Завершает вызов без значения
145   Ветка FHitSet::EInsertResult::Inserted
146     Объявляет — AUTORTFM_MUST_TAIL return FTransaction::RecordWriteInsertedSlow<SIZE>(LogicalAddress);
147   Ветка FHitSet::EInsertResult::NotInserted
148     Объявляет — AUTORTFM_MUST_TAIL return FTransaction::RecordWriteNotInsertedSlow<SIZE>(LogicalAddress);
```

<a id="sym-1184489"></a>

## AutoRTFM::FTransaction::RecordWriteNotInsertedSlow

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 153 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCENOINLINE void AutoRTFM::FTransaction::RecordWriteNotInsertedSlow(void * LogicalAddress)
```

AST · строки 153–165

```
155 Объявляет — FHitSetEntry Entry{};
156 Записывает в Entry.Address значение reinterpret_cast<uintptr_t>(LogicalAddress)
157 Записывает в Entry.Size значение static_cast<uint16_t>(SIZE)
159 Если (HitSet.FindOrTryInsert(Entry))
161   Завершает вызов без значения
164 Возвращает RecordWriteInsertedSlow<SIZE>(LogicalAddress)
```

<a id="sym-1184490"></a>

## AutoRTFM::FTransaction::RecordWriteInsertedSlow

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 168 · function

```
AUTORTFM_NO_ASAN UE_AUTORTFM_FORCENOINLINE void AutoRTFM::FTransaction::RecordWriteInsertedSlow(void * LogicalAddress)
```

AST · строки 168–180

```
170 Если (NewMemoryTracker.Contains(LogicalAddress, SIZE))
172   Завершает вызов без значения
175 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bIsInAllocateFn, true);
177 Вызывает WriteLog.PushSmall<SIZE>(static_cast<std::byte*>(LogicalAddress), static_cast<std::byte*>(LogicalAddress))
179 Вызывает AUTORTFM_SANITIZER_ONLY(Sanitizer::ClosedWrite(ID, LogicalAddress, SIZE, __builtin_return_address(0)))
```

<a id="sym-1184491"></a>

## AutoRTFM::FTransaction::DidAllocate

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 182 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::DidAllocate(void * LogicalAddress,const size_t Size)
```

AST · строки 182–192

```
184 Если (0 == Size || bIsInAllocateFn)
186   Завершает вызов без значения
189 Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bIsInAllocateFn, true);
190 Объявляет — const bool DidInsert = NewMemoryTracker.Insert(LogicalAddress, Size);
191 Вызывает AUTORTFM_ASSERT(DidInsert)
```

<a id="sym-1184492"></a>

## AutoRTFM::FTransaction::DidFree

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 194 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::DidFree(void * LogicalAddress)
```

AST · строки 194–209

```
196 Вызывает AUTORTFM_ASSERT(bTrackAllocationLocations)
200 Если (!bIsInAllocateFn)
202   Если (NewMemoryTracker.Contains(LogicalAddress, 1))
204     Объявляет — AutoRTFM::TScopedGuard<bool> RecursionGuard(bIsInAllocateFn, true);
205     Вызывает ForTheRuntime::ReportAutoRTFMHazard(ForTheRuntime::EHazardType::OpenFree)
206     Вызывает AUTORTFM_REPORT_ERROR("Transactional memory was freed from the open.")
```

<a id="sym-1184493"></a>

## AutoRTFM::FTransaction::DeferUntilCommit

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 211 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::DeferUntilCommit(TTask<void ()> && Callback)
```

AST · строки 211–218

```
216 Объявляет — TTask<void()> Copy(Callback);
217 Вызывает CommitTasks.Add(std::move(Copy))
```

<a id="sym-1184494"></a>

## AutoRTFM::FTransaction::DeferUntilPreAbort

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 220 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::DeferUntilPreAbort(TTask<void ()> && Callback)
```

AST · строки 220–227

```
225 Объявляет — TTask<void()> Copy(Callback);
226 Вызывает PreAbortTasks.Add(std::move(Copy))
```

<a id="sym-1184495"></a>

## AutoRTFM::FTransaction::DeferUntilAbort

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 229 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::DeferUntilAbort(TTask<void ()> && Callback)
```

AST · строки 229–236

```
234 Объявляет — TTask<void()> Copy(Callback);
235 Вызывает AbortTasks.Add(std::move(Copy))
```

<a id="sym-1184496"></a>

## AutoRTFM::FTransaction::PushDeferUntilCommitHandler

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 238 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PushDeferUntilCommitHandler(const void * Key,TTask<void ()> && Callback)
```

AST · строки 238–245

```
243 Объявляет — TTask<void()> Copy(Callback);
244 Вызывает CommitTasks.AddKeyed(Key, std::move(Copy))
```

<a id="sym-1184497"></a>

## AutoRTFM::FTransaction::PopDeferUntilCommitHandler

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 247 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PopDeferUntilCommitHandler(const void * Key)
```

AST · строки 247–255

```
249 Если (AUTORTFM_LIKELY(CommitTasks.DeleteKey(Key)))
251   Завершает вызов без значения
254 Вызывает DeferredPopOnCommitHandlers.Push(Key)
```

<a id="sym-1184498"></a>

## AutoRTFM::FTransaction::PopAllDeferUntilCommitHandlers

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 257 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PopAllDeferUntilCommitHandlers(const void * Key)
```

AST · строки 257–263

```
259 Вызывает CommitTasks.DeleteAllMatchingKeys(Key)
262 Вызывает DeferredPopAllOnCommitHandlers.Push(Key)
```

<a id="sym-1184499"></a>

## AutoRTFM::FTransaction::PushDeferUntilAbortHandler

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 265 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PushDeferUntilAbortHandler(const void * Key,TTask<void ()> && Callback)
```

AST · строки 265–272

```
270 Объявляет — TTask<void()> Copy(Callback);
271 Вызывает AbortTasks.AddKeyed(Key, std::move(Copy))
```

<a id="sym-1184500"></a>

## AutoRTFM::FTransaction::PopDeferUntilAbortHandler

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 274 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PopDeferUntilAbortHandler(const void * Key)
```

AST · строки 274–282

```
276 Если (AUTORTFM_LIKELY(AbortTasks.DeleteKey(Key)))
278   Завершает вызов без значения
281 Вызывает DeferredPopOnAbortHandlers.Push(Key)
```

<a id="sym-1184501"></a>

## AutoRTFM::FTransaction::PopAllDeferUntilAbortHandlers

Source/Runtime/AutoRTFM/Private/TransactionInlines.h, строка 284 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FTransaction::PopAllDeferUntilAbortHandlers(const void * Key)
```

AST · строки 284–290

```
286 Вызывает AbortTasks.DeleteAllMatchingKeys(Key)
289 Вызывает DeferredPopAllOnAbortHandlers.Push(Key)
```

<a id="sym-1184502"></a>

## AutoRTFM::DoAssert

Source/Runtime/AutoRTFM/Private/Utils.cpp, строка 22 · function

```
void AutoRTFM::DoAssert(void (* Logger)())
```

AST · строки 22–26

```
24 Вызывает Logger()
25 Вызывает __builtin_unreachable()
```

<a id="sym-1184503"></a>

## AutoRTFM::DoExpect

Source/Runtime/AutoRTFM/Private/Utils.cpp, строка 28 · function

```
void AutoRTFM::DoExpect(void (* Logger)())
```

Передаёт управление Logger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Logger()
```

<a id="sym-1184504"></a>

## AutoRTFM::GetFunctionDescription

Source/Runtime/AutoRTFM/Private/Utils.cpp, строка 33 · function

```
std::string AutoRTFM::GetFunctionDescription(void * FunctionPtr)
```

AST · строки 33–60

```
35 Ветка препроцессора — #if AUTORTFM_PLATFORM_WINDOWS
38   Вызывает SymInitialize(GetCurrentProcess(), nullptr, true)
40   Объявляет — DWORD64 Displacement = 0;
41   Объявляет — DWORD64 Address = reinterpret_cast<DWORD64>(FunctionPtr);
42   Объявляет — char Buffer[sizeof(SYMBOL_INFO) + MAX_SYM_NAME * sizeof(TCHAR)];
43   Объявляет — PSYMBOL_INFO Symbol = reinterpret_cast<PSYMBOL_INFO>(Buffer);
44   Записывает в Symbol->SizeOfStruct значение sizeof(SYMBOL_INFO)
45   Записывает в Symbol->MaxNameLen значение MAX_SYM_NAME
46   Если (SymFromAddr(GetCurrentProcess(), Address, &Displacement, Symbol))
48     Возвращает Symbol->Name
50   Иначе
52     Возвращает "<error getting description>"
54   Ветка препроцессора — #else // AUTORTFM_PLATFORM_WINDOWS -> so !AUTORTFM_PLATFORM_WINDOWS
55     Объявляет — char** const symbols = backtrace_symbols(&FunctionPtr, 1);
56     Объявляет — std::string Name(*symbols);
57     Вызывает free(symbols)
58     Возвращает Name
```

<a id="sym-1184505"></a>

## AutoRTFM::ReportError

Source/Runtime/AutoRTFM/Private/Utils.cpp, строка 62 · function

```
UE_AUTORTFM_API UE_AUTORTFM_FORCENOINLINE void AutoRTFM::ReportError(const char * File,int Line,void * ProgramCounter,const char * Format,...)
```

AST · строки 62–115

```
64 Если (ProgramCounter == nullptr)
66   Записывает в ProgramCounter значение __builtin_return_address(0)
69 Объявляет — const ForTheRuntime::EAutoRTFMInternalAbortActionState InternalAbortAction = ForTheRuntime::GetInternalAbortAction();
71 Выбор ветви — switch (InternalAbortAction)
73   Ветка ForTheRuntime::EAutoRTFMInternalAbortActionState::Crash
74     Если (Format)
76       Объявляет — va_list Args;
77       Вызывает va_start(Args, Format)
78       Вызывает ::AutoRTFM::LogV(File, Line, ProgramCounter, autortfm_log_fatal, Format, Args)
79       Вызывает va_end(Args)
81     Иначе
83       Вызывает ::AutoRTFM::Log(File, Line, ProgramCounter, autortfm_log_fatal, "Transaction failing because of internal issue")
86     Вызывает __builtin_trap()
88   Ветка ForTheRuntime::EAutoRTFMInternalAbortActionState::Abort
89     Если (ForTheRuntime::GetEnsureOnInternalAbort())
91       Если (Format == nullptr)
93         Записывает в Format значение "Transaction failing because of internal issue"
95       Объявляет — va_list Args;
96       Вызывает va_start(Args, Format)
97       Объявляет — [[maybe_unused]] static bool bCalled = [&] { ::AutoRTFM::EnsureFailureV(File, Line, ProgramCounter, "!GetEnsureOnInternalAbort()", Format, Args); return true; }();
102       Вызывает va_end(Args)
104     Если (FContext* const Context = FContext::Get())
106       Вызывает Context->AbortTransactionAndThrow(ETransactionStatus::AbortedByLanguage)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка default
111     Вызывает ::AutoRTFM::EnsureFailure( File, Line, ProgramCounter, "Unexpected InternalAbortAction", "InternalAbortAction = %d", int(InternalAbortAction))
113     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1184506"></a>

## AutoRTFM::ReportError::__anon0c5a28850102

Source/Runtime/AutoRTFM/Private/Utils.cpp, строка 98 · function

```
AutoRTFM::ReportError::__anon0c5a28850102
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&]
99 Вызывает ::AutoRTFM::EnsureFailureV(File, Line, ProgramCounter, "!GetEnsureOnInternalAbort()", Format, Args)
100 Возвращает true
```

<a id="sym-1184507"></a>

## AutoRTFM::ReportError

Source/Runtime/AutoRTFM/Private/Utils.h, строка 36 · prototype

```
AUTORTFM_DISABLE UE_AUTORTFM_API void AutoRTFM::ReportError(const char * File,int Line,void * ProgramCounter,const char * Format,...)
```

Комментарий исходника

```
Reports an internal AutoRTFM issue. The behavior of this function will vary
based on ForTheRuntime::GetInternalAbortAction() and
ForTheRuntime::GetEnsureOnInternalAbort().
If ProgramCounter is null, then the return address of the call will be used.
```

<a id="sym-1184508"></a>

## AutoRTFM::InternalUnreachable

Source/Runtime/AutoRTFM/Private/Utils.h, строка 39 · prototype

```
void AutoRTFM::InternalUnreachable()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184530)

<a id="sym-1184509"></a>

## AutoRTFM::GetFunctionDescription

Source/Runtime/AutoRTFM/Private/Utils.h, строка 41 · prototype

```
std::string AutoRTFM::GetFunctionDescription(void * FunctionPtr)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184504)

<a id="sym-1184510"></a>

## AutoRTFM::GetFunctionDescription

Source/Runtime/AutoRTFM/Private/Utils.h, строка 44 · function

```
std::string AutoRTFM::GetFunctionDescription(TReturnType (* FunctionPtr)(TParameterTypes...))
```

AST · строки 44–47

```
46 Возвращает GetFunctionDescription(reinterpret_cast<void*>(FunctionPtr))
```

<a id="sym-1184511"></a>

## AutoRTFM::DoAssert

Source/Runtime/AutoRTFM/Private/Utils.h, строка 53 · prototype

```
UE_AUTORTFM_API UE_AUTORTFM_FORCENOINLINE void AutoRTFM::DoAssert(void (* Logger)())
```

Комментарий исходника

```
We use a special calling convention for this call to minimize
the cost of calling this function (which is super unlikely to
be called because it is the asserting true codepath, EG. only
fatal process destroying explosions happen here).
```

<a id="sym-1184512"></a>

## AutoRTFM::DoExpect

Source/Runtime/AutoRTFM/Private/Utils.h, строка 59 · prototype

```
UE_AUTORTFM_FORCENOINLINE void AutoRTFM::DoExpect(void (* Logger)())
```

Комментарий исходника

```
We use a special calling convention for this call to minimize
the cost of calling this function (which is super unlikely to
be called because it is the expecting true codepath, EG. only
things we don't expect to happen get here).
```

<a id="sym-1184513"></a>

## AutoRTFM::LogV

Source/Runtime/AutoRTFM/Private/Utils.h, строка 62 · function

```
void AutoRTFM::LogV(const char * File,int Line,void * ProgramCounter,autortfm_log_severity Severity,const char * Format,va_list Args)
```

AST · строки 62–70

```
64 Если (ProgramCounter == nullptr)
66   Записывает в ProgramCounter значение __builtin_return_address(0)
69 Вызывает GExternAPI.Log(File, Line, ProgramCounter, Severity, Format, Args)
```

<a id="sym-1184514"></a>

## AutoRTFM::Log

Source/Runtime/AutoRTFM/Private/Utils.h, строка 73 · function

```
void AutoRTFM::Log(const char * File,int Line,void * ProgramCounter,autortfm_log_severity Severity,const char * Format,...)
```

AST · строки 73–85

```
76 Если (ProgramCounter == nullptr)
78   Записывает в ProgramCounter значение __builtin_return_address(0)
81 Объявляет — va_list Args;
82 Вызывает va_start(Args, Format)
83 Вызывает GExternAPI.Log(File, Line, ProgramCounter, Severity, Format, Args)
84 Вызывает va_end(Args)
```

<a id="sym-1184515"></a>

## AutoRTFM::LogWithCallstackV

Source/Runtime/AutoRTFM/Private/Utils.h, строка 88 · function

```
void AutoRTFM::LogWithCallstackV(autortfm_log_severity Severity,const char * Format,va_list Args)
```

AST · строки 88–91

```
90 Вызывает GExternAPI.LogWithCallstack(__builtin_return_address(0), Severity, Format, Args)
```

<a id="sym-1184516"></a>

## AutoRTFM::LogWithCallstack

Source/Runtime/AutoRTFM/Private/Utils.h, строка 94 · function

```
void AutoRTFM::LogWithCallstack(autortfm_log_severity Severity,const char * Format,...)
```

AST · строки 94–100

```
96 Объявляет — va_list Args;
97 Вызывает va_start(Args, Format)
98 Вызывает GExternAPI.LogWithCallstack(__builtin_return_address(0), Severity, Format, Args)
99 Вызывает va_end(Args)
```

<a id="sym-1184517"></a>

## AutoRTFM::EnsureFailureV

Source/Runtime/AutoRTFM/Private/Utils.h, строка 104 · function

```
void AutoRTFM::EnsureFailureV(const char * File,int Line,void * ProgramCounter,const char * Condition,const char * Format,va_list Args)
```

AST · строки 104–112

```
106 Если (ProgramCounter == nullptr)
108   Записывает в ProgramCounter значение __builtin_return_address(0)
111 Вызывает GExternAPI.EnsureFailure(File, Line, ProgramCounter, Condition, Format, Args)
```

<a id="sym-1184518"></a>

## AutoRTFM::EnsureFailure

Source/Runtime/AutoRTFM/Private/Utils.h, строка 116 · function

```
void AutoRTFM::EnsureFailure(const char * File,int Line,void * ProgramCounter,const char * Condition,const char * Format,...)
```

AST · строки 116–128

```
119 Если (ProgramCounter == nullptr)
121   Записывает в ProgramCounter значение __builtin_return_address(0)
124 Объявляет — va_list Args;
125 Вызывает va_start(Args, Format)
126 Вызывает GExternAPI.EnsureFailure(File, Line, ProgramCounter, Condition, Format, Args)
127 Вызывает va_end(Args)
```

<a id="sym-1184519"></a>

## AutoRTFM::AlignDown

Source/Runtime/AutoRTFM/Private/Utils.h, строка 133 · function

```
T AutoRTFM::AlignDown(T Value,T Alignment)
```

AST · строки 133–137

```
135 Операция — static_assert(std::is_integral_v<T>);
136 Возвращает Value & ~(Alignment - 1)
```

<a id="sym-1184520"></a>

## AutoRTFM::AlignUp

Source/Runtime/AutoRTFM/Private/Utils.h, строка 142 · function

```
T AutoRTFM::AlignUp(T Value,T Alignment)
```

AST · строки 142–146

```
144 Операция — static_assert(std::is_integral_v<T>);
145 Возвращает (Value + Alignment - 1) & ~(Alignment - 1)
```

<a id="sym-1184521"></a>

## AutoRTFM::RoundDown

Source/Runtime/AutoRTFM/Private/Utils.h, строка 151 · function

```
T AutoRTFM::RoundDown(T Value,T Multiple)
```

AST · строки 151–155

```
153 Операция — static_assert(std::is_integral_v<T>);
154 Возвращает (Value / Multiple) * Multiple
```

<a id="sym-1184522"></a>

## AutoRTFM::RoundUp

Source/Runtime/AutoRTFM/Private/Utils.h, строка 160 · function

```
T AutoRTFM::RoundUp(T Value,T Multiple)
```

AST · строки 160–164

```
162 Операция — static_assert(std::is_integral_v<T>);
163 Возвращает RoundDown(Value + Multiple - 1, Multiple)
```

<a id="sym-1184523"></a>

## AutoRTFM::Log2

Source/Runtime/AutoRTFM/Private/Utils.h, строка 169 · function

```
requires (std::is_integral_v<T> && std::is_unsigned_v<T>)T AutoRTFM::Log2(T Value)
```

AST · строки 169–173

```
171 Объявляет — constexpr size_t NumBits = sizeof(Value) * 8;
172 Возвращает Value > 0 ? NumBits - __builtin_clzg(Value) - 1 : 0
```

<a id="sym-1184524"></a>

## AutoRTFM::TScopedAssignment::TScopedAssignment

Source/Runtime/AutoRTFM/Private/Utils.h, строка 181 · function

```
AutoRTFM::TScopedAssignment::TScopedAssignment(T & Variable,T NewValue)
```

AST · строки 181–184

```
181 Инициализирует — : Variable(Variable), OldValue(Variable)
183 Записывает в Variable значение NewValue
```

<a id="sym-1184525"></a>

## AutoRTFM::TScopedAssignment::~TScopedAssignment

Source/Runtime/AutoRTFM/Private/Utils.h, строка 186 · function

```
AutoRTFM::TScopedAssignment::~TScopedAssignment()
```

Выполняет присваивание Variable из OldValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в Variable значение OldValue
```

<a id="sym-1184526"></a>

## AutoRTFM::TScopedAssignment::TScopedAssignment

Source/Runtime/AutoRTFM/Private/Utils.h, строка 192 · prototype

```
AutoRTFM::TScopedAssignment::TScopedAssignment(const TScopedAssignment &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184527"></a>

## AutoRTFM::TScopedAssignment::TScopedAssignment

Source/Runtime/AutoRTFM/Private/Utils.h, строка 193 · prototype

```
AutoRTFM::TScopedAssignment::TScopedAssignment(TScopedAssignment &&)
```

Явное объявление · строки 193–193

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184528"></a>

## AutoRTFM::TScopedAssignment::operator =

Source/Runtime/AutoRTFM/Private/Utils.h, строка 194 · prototype

```
TScopedAssignment & AutoRTFM::TScopedAssignment::operator =(const TScopedAssignment &)
```

Явное объявление · строки 194–194

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184529"></a>

## AutoRTFM::TScopedAssignment::operator =

Source/Runtime/AutoRTFM/Private/Utils.h, строка 195 · prototype

```
TScopedAssignment & AutoRTFM::TScopedAssignment::operator =(TScopedAssignment &&)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184530"></a>

## AutoRTFM::InternalUnreachable

Source/Runtime/AutoRTFM/Private/Utils.h, строка 399 · function

```
void AutoRTFM::InternalUnreachable()
```

AST · строки 399–403

```
401 Вызывает AUTORTFM_FATAL("Unreachable encountered!")
402 Вызывает __builtin_unreachable()
```

<a id="sym-1184531"></a>

## AutoRTFM::FWriteLogEntry::Advance

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 37 · function

```
FWriteLogEntry AutoRTFM::FWriteLogEntry::Advance(size_t NumBytes) const
```

AST · строки 37–45

```
39 Возвращает { .LogicalAddress = LogicalAddress + NumBytes, .Data = Data + NumBytes, .Size = Size - NumBytes, .Flags = Flags, }
```

<a id="sym-1184532"></a>

## AutoRTFM::FWriteLog::FRecordLayout::Pack

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 85 · function

```
uint64_t AutoRTFM::FWriteLog::FRecordLayout::Pack(std::byte * Address,EWriteFlags Flags,size_t Size)
```

AST · строки 85–94

```
87 Объявляет — const size_t SizeM1 = Size - 1;
88 Вызывает AUTORTFM_ASSERT_DEBUG((static_cast<size_t>(reinterpret_cast<uintptr_t>(Address)) & ~AddressMask) == 0)
89 Вызывает AUTORTFM_ASSERT_DEBUG((static_cast<size_t>(Flags) & ~FlagsMask) == 0)
90 Вызывает AUTORTFM_ASSERT_DEBUG((SizeM1 & ~SizeMask) == 0)
92 Возвращает reinterpret_cast<uint64_t>(Address) | (static_cast<uint64_t>(Flags) << FlagsShift) | (static_cast<uint64_t>(SizeM1) << SizeShift)
```

<a id="sym-1184533"></a>

## AutoRTFM::FWriteLog::FRecordLayout::ReplaceSize

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 96 · function

```
uint64_t AutoRTFM::FWriteLog::FRecordLayout::ReplaceSize(uint64_t Packed,size_t NewSize)
```

AST · строки 96–102

```
98 Объявляет — const size_t NewSizeM1 = NewSize - 1;
99 Вызывает AUTORTFM_ASSERT_DEBUG((NewSizeM1 & ~SizeMask) == 0)
100 Объявляет — constexpr uint64_t Mask = ~(SizeMask << SizeShift);
101 Возвращает (Packed & Mask) | (NewSizeM1 << SizeShift)
```

<a id="sym-1184534"></a>

## AutoRTFM::FWriteLog::FRecordLayout::UnpackAddress

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 104 · function

```
std::byte * AutoRTFM::FWriteLog::FRecordLayout::UnpackAddress(uint64_t Packed)
```

AST · строки 104–107

```
106 Возвращает reinterpret_cast<std::byte*>((Packed >> AddressShift) & AddressMask)
```

<a id="sym-1184535"></a>

## AutoRTFM::FWriteLog::FRecordLayout::UnpackFlags

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 109 · function

```
EWriteFlags AutoRTFM::FWriteLog::FRecordLayout::UnpackFlags(uint64_t Packed)
```

AST · строки 109–112

```
111 Возвращает static_cast<EWriteFlags>((Packed >> NumAddressBits) & FlagsMask)
```

<a id="sym-1184536"></a>

## AutoRTFM::FWriteLog::FRecordLayout::UnpackSize

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 114 · function

```
size_t AutoRTFM::FWriteLog::FRecordLayout::UnpackSize(uint64_t Packed)
```

AST · строки 114–118

```
116 Объявляет — const size_t SizeM1 = reinterpret_cast<size_t>((Packed >> SizeShift) & SizeMask);
117 Возвращает SizeM1 + 1
```

<a id="sym-1184537"></a>

## AutoRTFM::FWriteLog::FRecord::UsesCustomRollback

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 138 · function

```
bool AutoRTFM::FWriteLog::FRecord::UsesCustomRollback() const
```

AST · строки 138–141

```
140 Возвращает (FRegularRecordLayout::UnpackFlags(Bits) & EWriteFlags::CustomRollback) == EWriteFlags::CustomRollback
```

<a id="sym-1184538"></a>

## AutoRTFM::FWriteLog::FRecord::Set

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 145 · function

```
void AutoRTFM::FWriteLog::FRecord::Set(std::byte * Address,EWriteFlags Flags,size_t Size)
```

AST · строки 145–149

```
147 Вызывает AUTORTFM_ASSERT_DEBUG(Size > 0)
148 Записывает в Bits значение Layout::Pack(Address, Flags, Size)
```

<a id="sym-1184539"></a>

## AutoRTFM::FWriteLog::FRecord::SetSize

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 153 · function

```
void AutoRTFM::FWriteLog::FRecord::SetSize(size_t NewSize)
```

AST · строки 153–157

```
155 Вызывает AUTORTFM_ASSERT_DEBUG(NewSize > 0)
156 Записывает в Bits значение Layout::ReplaceSize(Bits, NewSize)
```

<a id="sym-1184540"></a>

## AutoRTFM::FWriteLog::FRecord::Address

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 160 · function

```
std::byte * AutoRTFM::FWriteLog::FRecord::Address() const
```

AST · строки 160–164

```
162 Возвращает UsesCustomRollback() ? FCustomRollbackRecordLayout::UnpackAddress(Bits) : FRegularRecordLayout::UnpackAddress(Bits)
```

<a id="sym-1184541"></a>

## AutoRTFM::FWriteLog::FRecord::Flags

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 167 · function

```
EWriteFlags AutoRTFM::FWriteLog::FRecord::Flags() const
```

AST · строки 167–170

```
169 Возвращает UsesCustomRollback() ? FCustomRollbackRecordLayout::UnpackFlags(Bits) : FRegularRecordLayout::UnpackFlags(Bits)
```

<a id="sym-1184542"></a>

## AutoRTFM::FWriteLog::FRecord::Size

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 173 · function

```
size_t AutoRTFM::FWriteLog::FRecord::Size() const
```

AST · строки 173–176

```
175 Возвращает UsesCustomRollback() ? FCustomRollbackRecordLayout::UnpackSize(Bits) : FRegularRecordLayout::UnpackSize(Bits)
```

<a id="sym-1184543"></a>

## AutoRTFM::FWriteLog::FRecord::Size

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 180 · function

```
size_t AutoRTFM::FWriteLog::FRecord::Size() const
```

Возвращает результат Layout::UnpackSize с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Layout::UnpackSize(Bits)
```

<a id="sym-1184544"></a>

## AutoRTFM::FWriteLog::FBlock::FBlock

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 208 · function

```
AutoRTFM::FWriteLog::FBlock::FBlock(size_t TotalSize)
```

AST · строки 208–217

```
210 Вызывает AUTORTFM_ENSURE((TotalSize & (alignof(FRecord) - 1)) == 0)
211 Объявляет — std::byte* End = reinterpret_cast<std::byte*>(this) + TotalSize;
212 Записывает в DataEnd значение DataStart()
215 Записывает в LastRecord значение reinterpret_cast<FRecord*>(End)
216 Записывает в FirstRecord значение LastRecord - 1
```

<a id="sym-1184545"></a>

## AutoRTFM::FWriteLog::FBlock::Allocate

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 222 · function

```
FBlock * AutoRTFM::FWriteLog::FBlock::Allocate(size_t TotalSize)
```

AST с фрагментами · строки 222–229

```
224 Вызывает AUTORTFM_ASSERT(TotalSize > (sizeof(FBlock) + sizeof(FRecord)))
225 Объявляет — void* Memory = FAllocator::Allocate(TotalSize, alignof(FBlock));
227 Вызывает CA_SUPPRESS(6386)
228 Возвращает new (Memory) FBlock(TotalSize)
```

<a id="sym-1184546"></a>

## AutoRTFM::FWriteLog::FBlock::Free

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 233 · function

```
void AutoRTFM::FWriteLog::FBlock::Free()
```

AST · строки 233–238

```
235 Объявляет — std::byte* const End = reinterpret_cast<std::byte*>(FirstRecord + 1);
236 Объявляет — size_t AllocationSize = static_cast<size_t>(End - reinterpret_cast<std::byte*>(this));
237 Вызывает FAllocator::Free(this, AllocationSize)
```

<a id="sym-1184547"></a>

## AutoRTFM::FWriteLog::FBlock::DataStart

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 241 · function

```
std::byte * AutoRTFM::FWriteLog::FBlock::DataStart()
```

AST · строки 241–244

```
243 Возвращает reinterpret_cast<std::byte*>(this) + sizeof(FBlock)
```

<a id="sym-1184548"></a>

## AutoRTFM::FWriteLog::FBlock::LastData

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 247 · function

```
std::byte * AutoRTFM::FWriteLog::FBlock::LastData()
```

AST · строки 247–250

```
249 Возвращает DataEnd - LastRecord->Size()
```

<a id="sym-1184549"></a>

## AutoRTFM::FWriteLog::FBlock::IsEmpty

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 253 · function

```
bool AutoRTFM::FWriteLog::FBlock::IsEmpty() const
```

Результат определяет оператор > для левого операнда LastRecord и правого операнда FirstRecord.

AST · строки 253–256

```
255 Возвращает LastRecord > FirstRecord
```

<a id="sym-1184550"></a>

## AutoRTFM::FWriteLog::FBlock::SpaceRemaining

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 260 · function

```
UE_AUTORTFM_FORCEINLINE size_t AutoRTFM::FWriteLog::FBlock::SpaceRemaining() const
```

AST · строки 260–263

```
262 Возвращает reinterpret_cast<std::byte*>(LastRecord) - DataEnd
```

<a id="sym-1184551"></a>

## AutoRTFM::FWriteLog::FBlock::AppendWithNewRecord

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 281 · function

```
UE_AUTORTFM_FORCEINLINE size_t AutoRTFM::FWriteLog::FBlock::AppendWithNewRecord(std::byte * LogicalAddress,std::byte * DataIn,size_t NumBytes,EWriteFlags Flags)
```

AST · строки 281–308

```
284 Если (AppendMode == Partial)
286   Объявляет — const size_t Space = SpaceRemaining();
287   Если (NumBytes == 0 || Space <= sizeof(FRecord))
289     Возвращает 0
291   Записывает в NumBytes значение std::min(std::min(NumBytes, Space - sizeof(FRecord)), Layout::MaxSize)
293 Иначе
295   Операция — static_assert(AppendMode == Whole);
296   Вызывает AUTORTFM_ASSERT_DEBUG(NumBytes > 0)
299 Вызывает AUTORTFM_ASSERT_DEBUG(SpaceRemaining() >= sizeof(FRecord) + NumBytes)
301 Операция — LastRecord--
302 Вызывает LastRecord->Set<Layout>(LogicalAddress, Flags, NumBytes)
303 Вызывает memcpy(DataEnd, DataIn, NumBytes)
304 Обновляет DataEnd операцией += с NumBytes
305 Вызывает AUTORTFM_ASSERT_DEBUG(DataEnd <= reinterpret_cast<std::byte*>(LastRecord))
307 Возвращает NumBytes
```

<a id="sym-1184552"></a>

## AutoRTFM::FWriteLog::FBlock::AppendToLastRecord

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 328 · function

```
UE_AUTORTFM_FORCEINLINE size_t AutoRTFM::FWriteLog::FBlock::AppendToLastRecord(std::byte * LogicalAddress,std::byte * DataIn,size_t NumBytes,EWriteFlags Flags)
```

AST · строки 328–363

```
331 Если (IsEmpty())
333   Возвращает 0
336 Объявляет — const size_t LastRecordSize = LastRecord->Size();
337 Если (LogicalAddress != LastRecord->Address() + LastRecordSize || LastRecord->Flags() != Flags)
339   Возвращает 0
342 Объявляет — const size_t RepresentableSizeRemaining = Layout::MaxSize - LastRecordSize;
343 Объявляет — const size_t Available = std::min(RepresentableSizeRemaining, SpaceRemaining());
345 Если (AppendMode == Whole)
347   Если (NumBytes > Available)
349     Возвращает 0
352 Иначе
354   Операция — static_assert(AppendMode == Partial);
355   Записывает в NumBytes значение std::min(NumBytes, Available)
358 Вызывает LastRecord->SetSize<Layout>(LastRecordSize + NumBytes)
359 Вызывает memcpy(DataEnd, DataIn, NumBytes)
360 Обновляет DataEnd операцией += с NumBytes
361 Вызывает AUTORTFM_ASSERT_DEBUG(DataEnd <= reinterpret_cast<std::byte*>(LastRecord))
362 Возвращает NumBytes
```

<a id="sym-1184553"></a>

## AutoRTFM::FWriteLog::FBlock::~FBlock

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 377 · prototype

```
AutoRTFM::FWriteLog::FBlock::~FBlock()
```

Явное объявление · строки 377–377

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184554"></a>

## AutoRTFM::FWriteLog::FWriteLog

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 382 · function

```
AutoRTFM::FWriteLog::FWriteLog()
```

AST · строки 382–385

```
384 Операция — new (HeadBlockMemory) FBlock(HeadBlockSize)
```

<a id="sym-1184555"></a>

## AutoRTFM::FWriteLog::~FWriteLog

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 388 · function

```
AutoRTFM::FWriteLog::~FWriteLog()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает Reset()
```

<a id="sym-1184556"></a>

## AutoRTFM::FWriteLog::Push

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 395 · function

```
void AutoRTFM::FWriteLog::Push(FWriteLogEntry Entry)
```

AST · строки 395–405

```
397 Если ((Entry.Flags & EWriteFlags::CustomRollback) == EWriteFlags::CustomRollback)
399   Вызывает Push<FCustomRollbackRecordLayout>(Entry)
401 Иначе
403   Вызывает Push<FRegularRecordLayout>(Entry)
```

<a id="sym-1184557"></a>

## AutoRTFM::FWriteLog::PushSmall

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 410 · function

```
void AutoRTFM::FWriteLog::PushSmall(std::byte * LogicalAddress,std::byte * Data,EWriteFlags Flags=EWriteFlags::Default)
```

AST · строки 410–420

```
412 Если ((Flags & EWriteFlags::CustomRollback) == EWriteFlags::CustomRollback)
414   Вызывает PushSmall<Size, FCustomRollbackRecordLayout>(LogicalAddress, Data, Flags)
416 Иначе
418   Вызывает PushSmall<Size, FRegularRecordLayout>(LogicalAddress, Data, Flags)
```

<a id="sym-1184558"></a>

## AutoRTFM::FWriteLog::TIterator::TIterator

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 426 · prototype

```
AutoRTFM::FWriteLog::TIterator::TIterator()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184559"></a>

## AutoRTFM::FWriteLog::TIterator::TIterator

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 428 · function

```
AutoRTFM::FWriteLog::TIterator::TIterator(FBlock * StartBlock)
```

AST · строки 428–441

```
428 Инициализирует — : Block(StartBlock)
430 Если (UNLIKELY(Block->IsEmpty()))
432   Если (UNLIKELY(!AdvanceBlock()))
435     Завершает вызов без значения
439 Записывает в Data значение IS_FORWARD ? Block->DataStart() : Block->LastData()
440 Записывает в Record значение IS_FORWARD ? Block->FirstRecord : Block->LastRecord
```

<a id="sym-1184560"></a>

## AutoRTFM::FWriteLog::TIterator::operator *

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 444 · function

```
FWriteLogEntry AutoRTFM::FWriteLog::TIterator::operator *() const
```

AST · строки 444–452

```
446 Возвращает FWriteLogEntry{ .LogicalAddress = reinterpret_cast<std::byte*>(Record->Address()), .Data = Data, .Size = Record->Size(), .Flags = Record->Flags(), }
```

<a id="sym-1184561"></a>

## AutoRTFM::FWriteLog::TIterator::operator ++

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 455 · function

```
void AutoRTFM::FWriteLog::TIterator::operator ++()
```

AST · строки 455–489

```
457 Если (IS_FORWARD)
459   Если (Record == Block->LastRecord)
461     Если (LIKELY(AdvanceBlock()))
463       Записывает в Data значение Block->DataStart()
464       Записывает в Record значение Block->FirstRecord
467   Иначе
469     Обновляет Data операцией += с Record->Size()
470     Операция — Record--
473 Иначе
475   Если (Record == Block->FirstRecord)
477     Если (LIKELY(AdvanceBlock()))
479       Записывает в Data значение Block->LastData()
480       Записывает в Record значение Block->LastRecord
483   Иначе
485     Операция — Record++
486     Обновляет Data операцией -= с Record->Size()
```

<a id="sym-1184562"></a>

## AutoRTFM::FWriteLog::TIterator::operator !=

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 492 · function

```
bool AutoRTFM::FWriteLog::TIterator::operator !=(const TIterator & Other) const
```

AST · строки 492–495

```
494 Возвращает (Other.Block != Block) || (Other.Record != Record)
```

<a id="sym-1184563"></a>

## AutoRTFM::FWriteLog::TIterator::Reset

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 499 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FWriteLog::TIterator::Reset()
```

AST · строки 499–504

```
501 Записывает в Block значение nullptr
502 Записывает в Data значение nullptr
503 Записывает в Record значение nullptr
```

<a id="sym-1184564"></a>

## AutoRTFM::FWriteLog::TIterator::AdvanceBlock

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 509 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FWriteLog::TIterator::AdvanceBlock()
```

AST · строки 509–523

```
511 Тело цикла — do
513   Записывает в Block значение IS_FORWARD ? Block->NextBlock : Block->PrevBlock
511 Условие продолжения — (Block && Block->IsEmpty())
516 Если (!Block)
518   Вызывает Reset()
519   Возвращает false
522 Возвращает true
```

<a id="sym-1184565"></a>

## AutoRTFM::FWriteLog::begin

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 533 · function

```
Iterator AutoRTFM::FWriteLog::begin() const
```

AST · строки 533–536

```
535 Возвращает (NumEntries > 0) ? Iterator(HeadBlock) : Iterator{}
```

<a id="sym-1184566"></a>

## AutoRTFM::FWriteLog::rbegin

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 537 · function

```
ReverseIterator AutoRTFM::FWriteLog::rbegin() const
```

AST · строки 537–540

```
539 Возвращает (NumEntries > 0) ? ReverseIterator(TailBlock) : ReverseIterator{}
```

<a id="sym-1184567"></a>

## AutoRTFM::FWriteLog::end

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 541 · function

```
Iterator AutoRTFM::FWriteLog::end() const
```

AST · строки 541–544

```
543 Возвращает Iterator{}
```

<a id="sym-1184568"></a>

## AutoRTFM::FWriteLog::rend

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 545 · function

```
ReverseIterator AutoRTFM::FWriteLog::rend() const
```

AST · строки 545–548

```
547 Возвращает ReverseIterator{}
```

<a id="sym-1184569"></a>

## AutoRTFM::FWriteLog::Reset

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 551 · function

```
void AutoRTFM::FWriteLog::Reset()
```

AST · строки 551–567

```
554 Объявляет — FBlock* Block = HeadBlock->NextBlock;
555 Цикл с условием — while (nullptr != Block)
557   Объявляет — FBlock* const Next = Block->NextBlock;
558   Вызывает Block->Free()
559   Записывает в Block значение Next
561 Операция — new (HeadBlockMemory) FBlock(HeadBlockSize)
562 Записывает в HeadBlock значение reinterpret_cast<FBlock*>(HeadBlockMemory)
563 Записывает в TailBlock значение reinterpret_cast<FBlock*>(HeadBlockMemory)
564 Записывает в NumEntries значение 0
565 Записывает в TotalSizeBytes значение 0
566 Записывает в NextBlockSize значение FBlock::DefaultSize
```

<a id="sym-1184570"></a>

## AutoRTFM::FWriteLog::IsEmpty

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 570 · function

```
UE_AUTORTFM_FORCEINLINE bool AutoRTFM::FWriteLog::IsEmpty() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда NumEntries.

AST · строки 570–573

```
572 Возвращает 0 == NumEntries
```

<a id="sym-1184571"></a>

## AutoRTFM::FWriteLog::Num

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 576 · function

```
UE_AUTORTFM_FORCEINLINE size_t AutoRTFM::FWriteLog::Num() const
```

AST · строки 576–579

```
578 Возвращает NumEntries
```

<a id="sym-1184572"></a>

## AutoRTFM::FWriteLog::TotalSize

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 582 · function

```
UE_AUTORTFM_FORCEINLINE size_t AutoRTFM::FWriteLog::TotalSize() const
```

AST · строки 582–585

```
584 Возвращает TotalSizeBytes
```

<a id="sym-1184573"></a>

## AutoRTFM::FWriteLog::Push

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 589 · function

```
void AutoRTFM::FWriteLog::Push(FWriteLogEntry Entry)
```

AST · строки 589–645

```
591 Обновляет TotalSizeBytes операцией += с Entry.Size
594 Если (const size_t Appended = TailBlock->AppendToLastRecord<Partial, Layout>(Entry.LogicalAddress, Entry.Data, Entry.Size, Entry.Flags))
597   Записывает в Entry значение Entry.Advance(Appended)
602 Цикл с условием — while (const size_t Appended = TailBlock->AppendWithNewRecord<Partial, Layout>(Entry.LogicalAddress, Entry.Data, Entry.Size, Entry.Flags))
605   Операция — NumEntries++
606   Записывает в Entry значение Entry.Advance(Appended)
609 Если (AUTORTFM_LIKELY(Entry.Size == 0))
611   Завершает вызов без значения
618 Объявляет — const size_t RecordMaxSize = Layout::MaxSize;
620 Объявляет — const size_t NumRecords = (Entry.Size + RecordMaxSize - 1) / RecordMaxSize;
622 Объявляет — const size_t RequiredSize = sizeof(FBlock) + // FBlock header NumRecords * sizeof(FRecord) + // Bytes needed for the records Entry.Size;
629 Вызывает AllocateNewBlock(std::max(RequiredSize, NextBlockSize))
632 Цикл — for (size_t I = 1; I < NumRecords; I++)
634   Вызывает TailBlock->AppendWithNewRecord<Whole, Layout>(Entry.LogicalAddress, Entry.Data, RecordMaxSize, Entry.Flags)
635   Операция — NumEntries++
636   Записывает в Entry значение Entry.Advance(RecordMaxSize)
640 Если (Entry.Size)
642   Вызывает TailBlock->AppendWithNewRecord<Whole, Layout>(Entry.LogicalAddress, Entry.Data, Entry.Size, Entry.Flags)
643   Операция — NumEntries++
```

<a id="sym-1184574"></a>

## AutoRTFM::FWriteLog::PushSmall

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 648 · function

```
void AutoRTFM::FWriteLog::PushSmall(std::byte * LogicalAddress,std::byte * Data,EWriteFlags Flags)
```

AST · строки 648–666

```
650 Операция — static_assert(Size <= Layout::MaxSize);
652 Обновляет TotalSizeBytes операцией += с Size
654 Если (TailBlock->AppendToLastRecord<Whole, Layout>(LogicalAddress, Data, Size, Flags))
656   Завершает вызов без значения
659 Если (TailBlock->SpaceRemaining() < sizeof(FRecord) + Size)
661   Вызывает AllocateNewBlock(NextBlockSize)
664 Вызывает TailBlock->AppendWithNewRecord<Whole, Layout>(LogicalAddress, Data, Size, Flags)
665 Операция — NumEntries++
```

<a id="sym-1184575"></a>

## AutoRTFM::FWriteLog::AllocateNewBlock

Source/Runtime/AutoRTFM/Private/WriteLog.h, строка 668 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::FWriteLog::AllocateNewBlock(size_t Size)
```

AST · строки 668–677

```
670 Объявляет — FBlock* NewBlock = FBlock::Allocate(AlignUp(Size, sizeof(FRecord)));
671 Записывает в NewBlock->PrevBlock значение TailBlock
672 Записывает в TailBlock->NextBlock значение NewBlock
673 Записывает в TailBlock значение NewBlock
676 Записывает в NextBlockSize значение std::min<size_t>((NextBlockSize * 3 / 2), MaxBlockSize)
```

<a id="sym-1184576"></a>

## AutoRTFM::operator |

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 46 · function

```
EWriteFlags AutoRTFM::operator |(EWriteFlags LHS,EWriteFlags RHS)
```

AST · строки 46–49

```
48 Возвращает static_cast<EWriteFlags>(static_cast<int>(LHS) | static_cast<int>(RHS))
```

<a id="sym-1184577"></a>

## AutoRTFM::operator &

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 51 · function

```
EWriteFlags AutoRTFM::operator &(EWriteFlags LHS,EWriteFlags RHS)
```

AST · строки 51–54

```
53 Возвращает static_cast<EWriteFlags>(static_cast<int>(LHS) & static_cast<int>(RHS))
```

<a id="sym-1184578"></a>

## AutoRTFM::HasAborted

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 112 · function

```
bool AutoRTFM::HasAborted(ETransactionResult State)
```

AST · строки 112–131

```
115 Выбор ветви — switch (State)
117   Ветка ETransactionResult::Committed
118     Возвращает false
120   Ветка ETransactionResult::AbortedByRequest
121   Ветка ETransactionResult::AbortedByLanguage
122   Ветка ETransactionResult::AbortedByCascadingAbort
123   Ветка ETransactionResult::RejectedTransactDuringUnwind
124   Ветка ETransactionResult::RejectedTransactDuringCommit
125   Ветка ETransactionResult::RejectedTransactDuringAbort
126   Ветка ETransactionResult::RejectedTransactDuringRetry
127   Ветка ETransactionResult::RejectedTransactDuringCompletion
128     Выходит из ближайшего цикла или switch — break;
130 Возвращает true
```

<a id="sym-1184579"></a>

## AutoRTFM::HasAborted

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 157 · function

```
bool AutoRTFM::HasAborted(ETransactionStatus State)
```

AST · строки 157–173

```
160 Выбор ветви — switch (State)
162   Ветка ETransactionStatus::Executing
163   Ветка ETransactionStatus::Committed
164     Возвращает false
166   Ветка ETransactionStatus::AbortedByRequest
167   Ветка ETransactionStatus::AbortedByLanguage
168   Ветка ETransactionStatus::AbortedByCascadingAbort
169   Ветка ETransactionStatus::AbortedByCascadingRetry
170     Выходит из ближайшего цикла или switch — break;
172 Возвращает true
```

<a id="sym-1184580"></a>

## AutoRTFM::IsCascading

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 176 · function

```
bool AutoRTFM::IsCascading(ETransactionStatus Status)
```

AST · строки 176–192

```
179 Выбор ветви — switch (Status)
181   Ветка ETransactionStatus::AbortedByCascadingAbort
182   Ветка ETransactionStatus::AbortedByCascadingRetry
183     Возвращает true
185   Ветка ETransactionStatus::Executing
186   Ветка ETransactionStatus::Committed
187   Ветка ETransactionStatus::AbortedByRequest
188   Ветка ETransactionStatus::AbortedByLanguage
189     Выходит из ближайшего цикла или switch — break;
191 Возвращает false
```

<a id="sym-1184581"></a>

## AutoRTFM::Sanitizer::GetMode

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 252 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API EMode AutoRTFM::Sanitizer::GetMode()
```

Комментарий исходника

```
Returns the global AutoRTFM sanitizer mode currently in use.
```

<a id="sym-1184582"></a>

## AutoRTFM::Sanitizer::SetMode

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 255 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API void AutoRTFM::Sanitizer::SetMode(EMode Mode)
```

Комментарий исходника

```
Sets the global AutoRTFM sanitizer mode.
```

<a id="sym-1184583"></a>

## AutoRTFM::Sanitizer::RecordClosedWriteCallstacks

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 258 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API bool AutoRTFM::Sanitizer::RecordClosedWriteCallstacks()
```

Комментарий исходника

```
Returns true if the AutoRTFM sanitizer records the callstack of closed writes.
```

<a id="sym-1184584"></a>

## AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 261 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API void AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks(bool bEnable)
```

Комментарий исходника

```
Sets whether the AutoRTFM sanitizer records the callstack of closed writes.
```

<a id="sym-1184585"></a>

## AutoRTFM::Sanitizer::BeginDisable

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 272 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API FDisableHandle AutoRTFM::Sanitizer::BeginDisable()
```

Комментарий исходника

```
Temporarily disables the AutoRTFM sanitizer for the current transaction
and any child transactions.
Must be paired with a call to EndDisable().
Calls to BeginDisable() are internally counted and may be nested within
other BeginDisable() / EndDisable() calls.
This call is a no-op when called outside of a transaction.
```

<a id="sym-1184586"></a>

## AutoRTFM::Sanitizer::EndDisable

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 277 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API void AutoRTFM::Sanitizer::EndDisable(FDisableHandle)
```

Комментарий исходника

```
Ends temporarily disabling the AutoRTFM sanitizer.
DisableHandle must be a handle returned by BeginDisable().
See BeginDisable().
```

<a id="sym-1184587"></a>

## AutoRTFM::Sanitizer::AnyTransactionsInFlight

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 282 · prototype

```
AUTORTFM_SANITIZER_INTERNAL UE_AUTORTFM_API bool AutoRTFM::Sanitizer::AnyTransactionsInFlight()
```

Комментарий исходника

```
Returns true if there are any AutoRTFM transactions in flight.
Can be safely called from any thread, although the result will be
non-deterministic without synchronization between threads.
```

<a id="sym-1184588"></a>

## AutoRTFM::Sanitizer::FDisableScope::FDisableScope

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 289 · function

```
UE_AUTORTFM_FORCEINLINE AutoRTFM::Sanitizer::FDisableScope::FDisableScope()
```

Границы Ctags · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1184589"></a>

## AutoRTFM::Sanitizer::FDisableScope::~FDisableScope

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 290 · function

```
UE_AUTORTFM_FORCEINLINE AutoRTFM::Sanitizer::FDisableScope::~FDisableScope()
```

Передаёт управление EndDisable с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает EndDisable(Handle)
```

<a id="sym-1184590"></a>

## AutoRTFM::Sanitizer::FDisableScope::FDisableScope

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 296 · prototype

```
AutoRTFM::Sanitizer::FDisableScope::FDisableScope(const FDisableScope &)
```

Явное объявление · строки 296–296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184591"></a>

## AutoRTFM::Sanitizer::FDisableScope::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 297 · prototype

```
FDisableScope & AutoRTFM::Sanitizer::FDisableScope::operator =(const FDisableScope &)
```

Явное объявление · строки 297–297

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184592"></a>

## AutoRTFM::ForTheRuntime::OnCommitInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 316 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::OnCommitInternal(TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183751)

<a id="sym-1184593"></a>

## AutoRTFM::ForTheRuntime::OnPreAbortInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 317 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::OnPreAbortInternal(TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183752)

<a id="sym-1184594"></a>

## AutoRTFM::ForTheRuntime::OnAbortInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 318 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::OnAbortInternal(TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183753)

<a id="sym-1184595"></a>

## AutoRTFM::ForTheRuntime::OnCompleteInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 319 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::OnCompleteInternal(TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183754)

<a id="sym-1184596"></a>

## AutoRTFM::ForTheRuntime::OnRetryInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 320 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::OnRetryInternal(TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183755)

<a id="sym-1184597"></a>

## AutoRTFM::ForTheRuntime::PushOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 321 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PushOnCommitHandlerInternal(const void * Key,TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183756)

<a id="sym-1184598"></a>

## AutoRTFM::ForTheRuntime::PopOnCommitHandlerInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 322 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PopOnCommitHandlerInternal(const void * Key)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183757)

<a id="sym-1184599"></a>

## AutoRTFM::ForTheRuntime::PopAllOnCommitHandlersInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 323 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PopAllOnCommitHandlersInternal(const void * Key)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183758)

<a id="sym-1184600"></a>

## AutoRTFM::ForTheRuntime::PushOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 324 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PushOnAbortHandlerInternal(const void * Key,TTask<void ()> && Work)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183759)

<a id="sym-1184601"></a>

## AutoRTFM::ForTheRuntime::PopOnAbortHandlerInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 325 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PopOnAbortHandlerInternal(const void * Key)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183760)

<a id="sym-1184602"></a>

## AutoRTFM::ForTheRuntime::PopAllOnAbortHandlersInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 326 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::PopAllOnAbortHandlersInternal(const void * Key)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183761)

<a id="sym-1184603"></a>

## AutoRTFM::ForTheRuntime::RegisterOnCommitFromTheOpen

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 327 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RegisterOnCommitFromTheOpen(TTask<void ()> && Work)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184604"></a>

## AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 328 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RegisterOnAbortFromTheOpen(TTask<void ()> && Work)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 329](symbols-1185.md#sym-1184289) · [строка 338](symbols-1185.md#sym-1184291)

<a id="sym-1184605"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 329 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedLoad(uint32_t AddressSpace,void * DestPointer,uint64_t Size,uint64_t SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183764)

<a id="sym-1184606"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad8

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 331 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedLoad8(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183765)

<a id="sym-1184607"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad4

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 332 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedLoad4(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183766)

<a id="sym-1184608"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad2

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 333 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedLoad2(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183767)

<a id="sym-1184609"></a>

## AutoRTFM::ForTheRuntime::RedirectedLoad1

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 334 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedLoad1(uint32_t AddressSpace,void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183768)

<a id="sym-1184610"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 335 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedStore(uint32_t AddressSpace,uint64_t DestAddress,uint64_t Size,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183769)

<a id="sym-1184611"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore8

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 336 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedStore8(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183770)

<a id="sym-1184612"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore4

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 337 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedStore4(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183771)

<a id="sym-1184613"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore2

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 338 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedStore2(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183772)

<a id="sym-1184614"></a>

## AutoRTFM::ForTheRuntime::RedirectedStore1

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 339 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::RedirectedStore1(uint32_t AddressSpace,uint64_t DestAddress,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183773)

<a id="sym-1184615"></a>

## AutoRTFM::AutoRTFMFunctorInvoker

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 344 · function

```
void AutoRTFM::AutoRTFMFunctorInvoker(void * Arg)
```

AST · строки 344–347

```
346 Вызывает (*static_cast<const FunctorType*>(Arg))()
```

<a id="sym-1184616"></a>

## AutoRTFM::AutoRTFMLookupInstrumentedFunctorInvoker

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 351 · function

```
void (*)(void *) AutoRTFM::AutoRTFMLookupInstrumentedFunctorInvoker(const FunctorType & Functor)
```

AST · строки 351–360

```
357 Объявляет — void (*Result)(void*) = reinterpret_cast<void (*)(void*)>(autortfm_lookup_function( reinterpret_cast<void*>(&AutoRTFMFunctorInvoker<FunctorType>), "AutoRTFMLookupInstrumentedFunctorInvoker"));
359 Возвращает Result
```

<a id="sym-1184617"></a>

## AutoRTFM::AutoRTFMLookupInstrumentedFunctorInvoker

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 363 · function

```
void (*)(void *) AutoRTFM::AutoRTFMLookupInstrumentedFunctorInvoker(const FunctorType & Functor)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 363–366

```
365 Возвращает nullptr
```

<a id="sym-1184618"></a>

## AutoRTFM::Initialize

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 374 · prototype

```
UE_AUTORTFM_API void AutoRTFM::Initialize(const FExternAPI & ExternAPI)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183774)

<a id="sym-1184619"></a>

## AutoRTFM::Initialize

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 376 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::Initialize(const FExternAPI & ExternAPI)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами ExternAPI. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает UE_AUTORTFM_UNUSED(ExternAPI)
```

<a id="sym-1184620"></a>

## AutoRTFM::Shutdown

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 385 · prototype

```
UE_AUTORTFM_API void AutoRTFM::Shutdown()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183775)

<a id="sym-1184621"></a>

## AutoRTFM::Shutdown

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 387 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::Shutdown()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1184622"></a>

## AutoRTFM::IsClosed

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 394 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsClosed()
```

Возвращает результат autortfm_is_closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает autortfm_is_closed()
```

<a id="sym-1184623"></a>

## AutoRTFM::ContextStatus

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 402 · function

```
UE_AUTORTFM_CRITICAL_INLINE EContextStatus AutoRTFM::ContextStatus()
```

AST · строки 402–405

```
404 Возвращает static_cast<EContextStatus>(autortfm_get_context_status())
```

<a id="sym-1184624"></a>

## AutoRTFM::IsTransactional

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 410 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsTransactional()
```

Возвращает результат autortfm_is_context_status с аргументами autortfm_status_on_track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает autortfm_is_context_status(autortfm_status_on_track)
```

<a id="sym-1184625"></a>

## AutoRTFM::IsIdle

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 417 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsIdle()
```

Возвращает результат autortfm_is_context_status с аргументами autortfm_status_idle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает autortfm_is_context_status(autortfm_status_idle)
```

<a id="sym-1184626"></a>

## AutoRTFM::IsCommitting

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 424 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsCommitting()
```

Возвращает результат autortfm_is_context_status с аргументами autortfm_status_committing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает autortfm_is_context_status(autortfm_status_committing)
```

<a id="sym-1184627"></a>

## AutoRTFM::IsAborting

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 431 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsAborting()
```

Возвращает результат autortfm_is_context_status с аргументами autortfm_status_aborting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает autortfm_is_context_status(autortfm_status_aborting)
```

<a id="sym-1184628"></a>

## AutoRTFM::IsRetrying

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 438 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsRetrying()
```

Возвращает результат autortfm_is_context_status с аргументами autortfm_status_retrying. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает autortfm_is_context_status(autortfm_status_retrying)
```

<a id="sym-1184629"></a>

## AutoRTFM::IsCommittingOrAborting

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 446 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS bool AutoRTFM::IsCommittingOrAborting()
```

AST · строки 446–462

```
448 Выбор ветви — switch (ContextStatus())
450   Ветка AutoRTFM::EContextStatus::Idle
451   Ветка AutoRTFM::EContextStatus::OnTrack
452     Возвращает false
453   Ветка AutoRTFM::EContextStatus::Committing
454   Ветка AutoRTFM::EContextStatus::Aborting
455   Ветка AutoRTFM::EContextStatus::Completing
456   Ветка AutoRTFM::EContextStatus::Retrying
457   Ветка AutoRTFM::EContextStatus::InStaticLocalInitializer
458   Ветка AutoRTFM::EContextStatus::Unwinding
459     Выходит из ближайшего цикла или switch — break;
461 Возвращает true
```

<a id="sym-1184630"></a>

## AutoRTFM::IsOnCurrentTransactionStack

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 467 · function

```
UE_AUTORTFM_CRITICAL_INLINE bool AutoRTFM::IsOnCurrentTransactionStack(void * Ptr)
```

Возвращает результат autortfm_is_on_current_transaction_stack с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает autortfm_is_on_current_transaction_stack(Ptr)
```

<a id="sym-1184631"></a>

## AutoRTFM::CurrentTransactionID

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 473 · function

```
UE_AUTORTFM_CRITICAL_INLINE TransactionID AutoRTFM::CurrentTransactionID()
```

Возвращает результат autortfm_current_transaction_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает autortfm_current_transaction_id()
```

<a id="sym-1184632"></a>

## AutoRTFM::Transact

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 487 · function

```
UE_AUTORTFM_CRITICAL_INLINE ETransactionResult AutoRTFM::Transact(AUTORTFM_IMPLICIT_ENABLE const FunctorType & Functor)
```

AST · строки 487–498

```
489 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
490   Объявляет — static constexpr autortfm_mode FunctorAutoRTFMMode = CallMode<FunctorType>;
491   Операция — static_assert(FunctorAutoRTFMMode == autortfm_mode_enable, "AutoRTFM mode of functor passed to AutoRTFM::Transact() is not autortfm_mode_enable");
494 Объявляет — ETransactionResult Result = static_cast<ETransactionResult>(autortfm_transact(&AutoRTFMFunctorInvoker<FunctorType>, AutoRTFMLookupInstrumentedFunctorInvoker<FunctorType>(Functor), const_cast<void*>(static_cast<const void*>(&Functor))));
497 Возвращает Result
```

<a id="sym-1184633"></a>

## AutoRTFM::TransactThenOpen

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 505 · function

```
UE_AUTORTFM_CRITICAL_INLINE ETransactionResult AutoRTFM::TransactThenOpen(const FunctorType & Functor)
```

AST · строки 505–511

```
507 Объявляет — ETransactionResult Result = static_cast<ETransactionResult>( autortfm_transact_then_open(&AutoRTFMFunctorInvoker<FunctorType>, const_cast<void*>(static_cast<const void*>(&Functor))));
510 Возвращает Result
```

<a id="sym-1184634"></a>

## AutoRTFM::AbortTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 519 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::AbortTransaction()
```

Передаёт управление autortfm_abort_transaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает autortfm_abort_transaction()
```

<a id="sym-1184635"></a>

## AutoRTFM::CascadingAbortTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 532 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::CascadingAbortTransaction()
```

Передаёт управление autortfm_cascading_abort_transaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает autortfm_cascading_abort_transaction()
```

<a id="sym-1184636"></a>

## AutoRTFM::CascadingRetryTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 547 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::CascadingRetryTransaction()
```

Передаёт управление autortfm_cascading_retry_transaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает autortfm_cascading_retry_transaction()
```

<a id="sym-1184637"></a>

## AutoRTFM::StartTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 556 · function

```
AUTORTFM_DISABLE UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::StartTransaction()
```

Передаёт управление autortfm_start_transaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает autortfm_start_transaction()
```

<a id="sym-1184638"></a>

## AutoRTFM::CommitTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 565 · function

```
AUTORTFM_DISABLE UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::CommitTransaction()
```

Передаёт управление autortfm_commit_transaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает autortfm_commit_transaction()
```

<a id="sym-1184639"></a>

## AutoRTFM::Open

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 585 · function

```
UE_AUTORTFM_CRITICAL_INLINE ReturnType AutoRTFM::Open(const FunctorType & Functor)
```

AST с фрагментами · строки 585–701

```
587 Ветка препроцессора — #if UE_AUTORTFM
588   Если (!autortfm_is_closed())
590     Возвращает Functor()
595   Операция — #define AUTORTFM_INTERNAL_CALL_IN_OPEN(Arg, Function) \ do \ { \ if constexpr (Flags == EOpenFlags::NoSanitize) \ { \ autortfm_open_no_sanitize(Function, Arg); \ } \ else \ { \ autortfm_open(Function, Arg); \ } \ } while (false)
608   Если (std::is_same_v<void, ReturnType>)
610     Объявляет — auto Call = [] AUTORTFM_DISABLE(void* ArgPtr) { auto& Functor = *reinterpret_cast<FunctorType*>(ArgPtr);
613     Объявляет — UE_AUTORTFM_CALLSITE_FORCEINLINE Functor();
614   Операция — ;
615   Вызывает AUTORTFM_INTERNAL_CALL_IN_OPEN(const_cast<void*>(reinterpret_cast<const void*>(&Functor)), Call)
```

<a id="sym-1184640"></a>

## AutoRTFM::Close

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 713 · function

```
UE_AUTORTFM_CRITICAL_INLINE ETransactionStatus AutoRTFM::Close(AUTORTFM_IMPLICIT_ENABLE const FunctorType & Functor)
```

AST · строки 713–722

```
715 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
716   Объявляет — static constexpr autortfm_mode FunctorAutoRTFMMode = CallMode<FunctorType>;
717   Операция — static_assert(FunctorAutoRTFMMode == autortfm_mode_enable, "AutoRTFM mode of functor passed to AutoRTFM::Close() is not autortfm_mode_enable");
720 Возвращает static_cast<ETransactionStatus>(autortfm_close(&AutoRTFMFunctorInvoker<FunctorType>, AutoRTFMLookupInstrumentedFunctorInvoker<FunctorType>(Functor), const_cast<void*>(static_cast<const void*>(&Functor))))
```

<a id="sym-1184641"></a>

## AutoRTFM::CloseIfTransactional

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 728 · function

```
UE_AUTORTFM_CRITICAL_INLINE ETransactionStatus AutoRTFM::CloseIfTransactional(AUTORTFM_IMPLICIT_ENABLE FunctorType && Functor)
```

AST · строки 728–744

```
730 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
731   Если (IsTransactional())
733     Возвращает Close(std::forward<FunctorType>(Functor))
735   Иначе
737     Вызывает Functor()
738     Возвращает ETransactionStatus::Executing
740   Ветка препроцессора — #else
741     Вызывает Functor()
742     Возвращает ETransactionStatus::Executing
```

<a id="sym-1184642"></a>

## AutoRTFM::OnCommit

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 753 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnCommit(AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 753–763

```
755 Если (autortfm_is_closed())
757   Вызывает ForTheRuntime::OnCommitInternal(std::forward<FunctorType>(Work))
759 Иначе
761   Объявляет — UE_AUTORTFM_CALLSITE_FORCEINLINE Work();
```

<a id="sym-1184643"></a>

## AutoRTFM::OnCommit

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 766 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnCommit(FunctorType && Work)
```

Передаёт управление Work без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 766–769

```
768 Вызывает Work()
```

<a id="sym-1184644"></a>

## AutoRTFM::OnPreAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 777 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnPreAbort(AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 777–783

```
779 Если (autortfm_is_closed())
781   Вызывает ForTheRuntime::OnPreAbortInternal(std::forward<FunctorType>(Work))
```

<a id="sym-1184645"></a>

## AutoRTFM::OnPreAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 786 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnPreAbort(FunctorType &&)
```

AST · строки 786–788

```
787 Пустое тело функции.
```

<a id="sym-1184646"></a>

## AutoRTFM::OnAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 796 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnAbort(AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 796–802

```
798 Если (autortfm_is_closed())
800   Вызывает ForTheRuntime::OnAbortInternal(std::forward<FunctorType>(Work))
```

<a id="sym-1184647"></a>

## AutoRTFM::OnAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 805 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnAbort(FunctorType &&)
```

AST · строки 805–807

```
806 Пустое тело функции.
```

<a id="sym-1184648"></a>

## AutoRTFM::OnComplete

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 817 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnComplete(AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 817–823

```
819 Если (autortfm_is_closed())
821   Вызывает ForTheRuntime::OnCompleteInternal(std::forward<FunctorType>(Work))
```

<a id="sym-1184649"></a>

## AutoRTFM::OnComplete

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 826 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnComplete(FunctorType &&)
```

AST · строки 826–828

```
827 Пустое тело функции.
```

<a id="sym-1184650"></a>

## AutoRTFM::OnRetry

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 837 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnRetry(AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 837–843

```
839 Если (autortfm_is_closed())
841   Вызывает ForTheRuntime::OnRetryInternal(std::forward<FunctorType>(Work))
```

<a id="sym-1184651"></a>

## AutoRTFM::OnRetry

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 846 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::OnRetry(FunctorType &&)
```

AST · строки 846–848

```
847 Пустое тело функции.
```

<a id="sym-1184652"></a>

## AutoRTFM::PushOnCommitHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 857 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PushOnCommitHandler(const void * Key,AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 857–863

```
859 Если (autortfm_is_closed())
861   Вызывает ForTheRuntime::PushOnCommitHandlerInternal(Key, std::forward<FunctorType>(Work))
```

<a id="sym-1184653"></a>

## AutoRTFM::PushOnCommitHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 870 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PushOnCommitHandler(const void *,AUTORTFM_IMPLICIT_DISABLE FunctorType &&)
```

AST · строки 870–872

```
871 Пустое тело функции.
```

<a id="sym-1184654"></a>

## AutoRTFM::PopOnCommitHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 877 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopOnCommitHandler(const void * Key)
```

AST · строки 877–883

```
879 Если (autortfm_is_closed())
881   Вызывает ForTheRuntime::PopOnCommitHandlerInternal(Key)
```

<a id="sym-1184655"></a>

## AutoRTFM::PopOnCommitHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 886 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopOnCommitHandler(const void *)
```

AST · строки 886–886

```
886 Пустое тело функции.
```

<a id="sym-1184656"></a>

## AutoRTFM::PopAllOnCommitHandlers

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 891 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopAllOnCommitHandlers(const void * Key)
```

AST · строки 891–897

```
893 Если (autortfm_is_closed())
895   Вызывает ForTheRuntime::PopAllOnCommitHandlersInternal(Key)
```

<a id="sym-1184657"></a>

## AutoRTFM::PopAllOnCommitHandlers

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 900 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopAllOnCommitHandlers(const void *)
```

AST · строки 900–900

```
900 Пустое тело функции.
```

<a id="sym-1184658"></a>

## AutoRTFM::PushOnAbortHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 909 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PushOnAbortHandler(const void * Key,AUTORTFM_IMPLICIT_DISABLE FunctorType && Work)
```

AST · строки 909–915

```
911 Если (autortfm_is_closed())
913   Вызывает ForTheRuntime::PushOnAbortHandlerInternal(Key, std::forward<FunctorType>(Work))
```

<a id="sym-1184659"></a>

## AutoRTFM::PushOnAbortHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 922 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PushOnAbortHandler(const void * Key,FunctorType &&)
```

AST · строки 922–924

```
923 Пустое тело функции.
```

<a id="sym-1184660"></a>

## AutoRTFM::PopOnAbortHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 929 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopOnAbortHandler(const void * Key)
```

AST · строки 929–935

```
931 Если (autortfm_is_closed())
933   Вызывает ForTheRuntime::PopOnAbortHandlerInternal(Key)
```

<a id="sym-1184661"></a>

## AutoRTFM::PopOnAbortHandler

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 938 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopOnAbortHandler(const void * Key)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 938–941

```
940 Вызывает UE_AUTORTFM_UNUSED(Key)
```

<a id="sym-1184662"></a>

## AutoRTFM::PopAllOnAbortHandlers

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 946 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopAllOnAbortHandlers(const void * Key)
```

AST · строки 946–952

```
948 Если (autortfm_is_closed())
950   Вызывает ForTheRuntime::PopAllOnAbortHandlersInternal(Key)
```

<a id="sym-1184663"></a>

## AutoRTFM::PopAllOnAbortHandlers

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 955 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::PopAllOnAbortHandlers(const void * Key)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 955–958

```
957 Вызывает UE_AUTORTFM_UNUSED(Key)
```

<a id="sym-1184664"></a>

## AutoRTFM::RegisterHeapRedirectCallbacks

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 977 · prototype

```
UE_AUTORTFM_API void AutoRTFM::RegisterHeapRedirectCallbacks(FHeapRedirectCallbacks Callbacks)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183776)

<a id="sym-1184665"></a>

## AutoRTFM::RegisterHeapRedirectCallbacks

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 979 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::RegisterHeapRedirectCallbacks(FHeapRedirectCallbacks)
```

AST · строки 979–979

```
979 Пустое тело функции.
```

<a id="sym-1184666"></a>

## AutoRTFM::DidAllocate

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 988 · function

```
UE_AUTORTFM_CRITICAL_INLINE void * AutoRTFM::DidAllocate(void * Ptr,size_t Size)
```

Возвращает результат autortfm_did_allocate с аргументами Ptr, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает autortfm_did_allocate(Ptr, Size)
```

<a id="sym-1184667"></a>

## AutoRTFM::DidFree

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 994 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::DidFree(void * Ptr)
```

Передаёт управление autortfm_did_free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 994–997

```
996 Вызывает autortfm_did_free(Ptr)
```

<a id="sym-1184668"></a>

## AutoRTFM::RecordOpenWrite

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1004 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::RecordOpenWrite(void * Ptr,size_t Size,EWriteFlags Flags=EWriteFlags::Default)
```

AST · строки 1004–1007

```
1006 Вызывает autortfm_record_open_write_with_flags(Ptr, Size, static_cast<autortfm_write_flags>(Flags | EWriteFlags::NoSanitize))
```

<a id="sym-1184669"></a>

## AutoRTFM::RecordOpenWrite

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1015 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::RecordOpenWrite(Type * Ptr,EWriteFlags Flags=EWriteFlags::Default)
```

AST · строки 1015–1018

```
1017 Вызывает autortfm_record_open_write_with_flags(Ptr, sizeof(Type), static_cast<autortfm_write_flags>(Flags | EWriteFlags::NoSanitize))
```

<a id="sym-1184670"></a>

## AutoRTFM::Assign

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1024 · function

```
AUTORTFM_OPEN_NO_SANITIZE void AutoRTFM::Assign(RefType & Ref,ValueType && NewValue,EWriteFlags Flags=EWriteFlags::Default)
```

AST · строки 1024–1031

```
1026 Вызывает autortfm_record_open_write_with_flags(&Ref, sizeof(Ref), static_cast<autortfm_write_flags>(Flags))
1028 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
1029 Записывает в Ref значение std::forward<ValueType>(NewValue)
```

<a id="sym-1184671"></a>

## AutoRTFM::Assign

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1034 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::Assign(RefType & Ref,ValueType && NewValue,EWriteFlags Flags=EWriteFlags::Default)
```

AST · строки 1034–1038

```
1036 Вызывает UE_AUTORTFM_UNUSED(Flags)
1037 Записывает в Ref значение std::forward<ValueType>(NewValue)
```

<a id="sym-1184672"></a>

## AutoRTFM::TScopedAssign::TScopedAssign

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1046 · function

```
AutoRTFM::TScopedAssign::TScopedAssign(DataType & Variable,DataType NewValue)
```

AST · строки 1046–1049

```
1046 Инициализирует — : Variable{Variable}, OldValue{Variable}
1048 Вызывает Assign(Variable, NewValue)
```

<a id="sym-1184673"></a>

## AutoRTFM::TScopedAssign::~TScopedAssign

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1050 · function

```
AutoRTFM::TScopedAssign::~TScopedAssign()
```

Передаёт управление Assign с аргументами Variable, OldValue. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1053

```
1052 Вызывает Assign(Variable, OldValue)
```

<a id="sym-1184674"></a>

## AutoRTFM::TScopedAssign::TScopedAssign

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1056 · prototype

```
AutoRTFM::TScopedAssign::TScopedAssign(DataType & Variable)
```

Явное объявление · строки 1056–1056

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1184675"></a>

## AutoRTFM::TScopedAssign::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1057 · prototype

```
const TScopedAssign & AutoRTFM::TScopedAssign::operator =(DataType & Variable)
```

Явное объявление · строки 1057–1057

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1184676"></a>

## AutoRTFM::Unreachable

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1065 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS void AutoRTFM::Unreachable(const char * Message=nullptr)
```

Передаёт управление autortfm_unreachable с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает autortfm_unreachable(Message)
```

<a id="sym-1184677"></a>

## AutoRTFM::Unreachable

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1070 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::Unreachable(const char * Message=nullptr)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1073

```
1072 Вызывает UE_AUTORTFM_UNUSED(Message)
```

<a id="sym-1184678"></a>

## AutoRTFM::UnreachableIfTransactional

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1077 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS void AutoRTFM::UnreachableIfTransactional(const char * Message=nullptr)
```

AST · строки 1077–1083

```
1079 Если (AutoRTFM::IsTransactional())
1081   Вызывает AutoRTFM::Unreachable(Message)
```

<a id="sym-1184679"></a>

## AutoRTFM::UnreachableIfClosed

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1086 · function

```
UE_AUTORTFM_CRITICAL_INLINE_ALWAYS void AutoRTFM::UnreachableIfClosed(const char * Message=nullptr)
```

AST · строки 1086–1092

```
1088 Если (AutoRTFM::IsClosed())
1090   Вызывает AutoRTFM::Unreachable(Message)
```

<a id="sym-1184680"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1167 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(EAutoRTFMEnabledState State)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183677)

Комментарий исходника

```
Set whether the AutoRTFM runtime is enabled or disabled. Returns true when the state was changed
successfully.
```

<a id="sym-1184681"></a>

## AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabledInternal

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1169 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabledInternal()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183680)

<a id="sym-1184682"></a>

## AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1172 · function

```
UE_AUTORTFM_CRITICAL_INLINE bool AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled()
```

AST · строки 1172–1181

```
1175 Если (AutoRTFM::IsClosed())
1177   Возвращает true
1180 Возвращает IsAutoRTFMRuntimeEnabledInternal()
```

<a id="sym-1184683"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMEnabledProbability

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1186 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::SetAutoRTFMEnabledProbability(float Chance)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183681)

Комментарий исходника

```
Set the percentage [0..100] chance that a call to `CoinTossDisable` will end up disabling AutoRTFM.
100% means never disable via coin-toss, 0% means always disable. So passing `0.1` means disable
all but 1/1000's calls via `CoinTossDisable`.
```

<a id="sym-1184684"></a>

## AutoRTFM::ForTheRuntime::GetAutoRTFMEnabledProbability

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1189 · prototype

```
UE_AUTORTFM_API float AutoRTFM::ForTheRuntime::GetAutoRTFMEnabledProbability()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183682)

Комментарий исходника

```
Get the enabled probability set via `SetAutoRTFMEnabledProbability`.
```

<a id="sym-1184685"></a>

## AutoRTFM::ForTheRuntime::CoinTossDisable

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1193 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::CoinTossDisable()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183683)

Комментарий исходника

```
Call to randomly disable AutoRTFM with a probability set with `SetAutoRTFMEnabledProbability`.
Returns true if AutoRTFM was disabled by this call.
```

<a id="sym-1184686"></a>

## AutoRTFM::ForTheRuntime::SetInternalAbortAction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1195 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::SetInternalAbortAction(EAutoRTFMInternalAbortActionState State)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183684)

<a id="sym-1184687"></a>

## AutoRTFM::ForTheRuntime::GetInternalAbortAction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1197 · prototype

```
UE_AUTORTFM_API EAutoRTFMInternalAbortActionState AutoRTFM::ForTheRuntime::GetInternalAbortAction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183685)

<a id="sym-1184688"></a>

## AutoRTFM::ForTheRuntime::GetEnsureOnInternalAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1199 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::GetEnsureOnInternalAbort()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183686)

<a id="sym-1184689"></a>

## AutoRTFM::ForTheRuntime::SetEnsureOnInternalAbort

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1200 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::SetEnsureOnInternalAbort(bool bEnabled)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183687)

<a id="sym-1184690"></a>

## AutoRTFM::ForTheRuntime::GetAutoRTFMHazardLogSeverity

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1202 · prototype

```
UE_AUTORTFM_API autortfm_log_severity AutoRTFM::ForTheRuntime::GetAutoRTFMHazardLogSeverity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184691"></a>

## AutoRTFM::ForTheRuntime::SetAutoRTFMHazardLogSeverity

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1203 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::SetAutoRTFMHazardLogSeverity(autortfm_log_severity Severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184692"></a>

## AutoRTFM::ForTheRuntime::SetEnsureOnAbortByLanguage

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1206 · function

```
void AutoRTFM::ForTheRuntime::SetEnsureOnAbortByLanguage(bool bEnabled)
```

Передаёт управление SetEnsureOnInternalAbort с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1206–1209

```
1208 Вызывает SetEnsureOnInternalAbort(bEnabled)
```

<a id="sym-1184693"></a>

## AutoRTFM::ForTheRuntime::IsEnsureOnAbortByLanguageEnabled

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1212 · function

```
bool AutoRTFM::ForTheRuntime::IsEnsureOnAbortByLanguageEnabled()
```

Возвращает результат GetEnsureOnInternalAbort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1215

```
1214 Возвращает GetEnsureOnInternalAbort()
```

<a id="sym-1184694"></a>

## AutoRTFM::ForTheRuntime::IsAutoRTFMAssertOnError

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1218 · function

```
bool AutoRTFM::ForTheRuntime::IsAutoRTFMAssertOnError()
```

AST · строки 1218–1221

```
1220 Возвращает EAutoRTFMInternalAbortActionState::Crash == GetInternalAbortAction()
```

<a id="sym-1184695"></a>

## AutoRTFM::ForTheRuntime::SetRetryTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1224 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::SetRetryTransaction(EAutoRTFMRetryTransactionState State)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183688)

Комментарий исходника

```
Set whether we should retry transactions.
```

<a id="sym-1184696"></a>

## AutoRTFM::ForTheRuntime::GetRetryTransaction

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1227 · prototype

```
UE_AUTORTFM_API EAutoRTFMRetryTransactionState AutoRTFM::ForTheRuntime::GetRetryTransaction()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183689)

Комментарий исходника

```
Returns whether we should retry transactions.
```

<a id="sym-1184697"></a>

## AutoRTFM::ForTheRuntime::ShouldRetryNonNestedTransactions

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1230 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::ShouldRetryNonNestedTransactions()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183690)

Комментарий исходника

```
Returns true if we should retry non-nested transactions.
```

<a id="sym-1184698"></a>

## AutoRTFM::ForTheRuntime::ShouldRetryNestedTransactionsToo

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1233 · prototype

```
UE_AUTORTFM_API bool AutoRTFM::ForTheRuntime::ShouldRetryNestedTransactionsToo()
```

[Разбор связанной реализации](symbols-1184.md#sym-1183691)

Комментарий исходника

```
Returns true if we should also retry nested transactions.
```

<a id="sym-1184699"></a>

## AutoRTFM::ForTheRuntime::RecordOpenRead

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1236 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::ForTheRuntime::RecordOpenRead(void const *,size_t)
```

AST · строки 1236–1236

```
1236 Пустое тело функции.
```

<a id="sym-1184700"></a>

## AutoRTFM::ForTheRuntime::RecordOpenRead

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1240 · function

```
UE_AUTORTFM_CRITICAL_INLINE void AutoRTFM::ForTheRuntime::RecordOpenRead(Type *)
```

AST · строки 1240–1242

```
1241 Пустое тело функции.
```

<a id="sym-1184701"></a>

## AutoRTFM::Private::FOpenHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1256 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FOpenHelper::operator +(FunctorType && F)
```

AST · строки 1256–1259

```
1258 Вызывает AutoRTFM::Open(std::forward<FunctorType>(F))
```

<a id="sym-1184702"></a>

## AutoRTFM::Private::FOpenNoSanitizeHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1264 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FOpenNoSanitizeHelper::operator +(FunctorType && F)
```

AST · строки 1264–1267

```
1266 Вызывает AutoRTFM::Open<EOpenFlags::NoSanitize>(std::forward<FunctorType>(F))
```

<a id="sym-1184703"></a>

## AutoRTFM::Private::FCloseHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1272 · function

```
EContextStatus AutoRTFM::Private::FCloseHelper::operator +(FunctorType F)
```

AST · строки 1272–1275

```
1274 Возвращает AutoRTFM::Close(std::move(F))
```

<a id="sym-1184704"></a>

## AutoRTFM::Private::FOnPreAbortHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1280 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FOnPreAbortHelper::operator +(FunctorType && F)
```

AST · строки 1280–1283

```
1282 Вызывает AutoRTFM::OnPreAbort(std::forward<FunctorType>(F))
```

<a id="sym-1184705"></a>

## AutoRTFM::Private::FOnAbortHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1288 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FOnAbortHelper::operator +(FunctorType && F)
```

AST · строки 1288–1291

```
1290 Вызывает AutoRTFM::OnAbort(std::forward<FunctorType>(F))
```

<a id="sym-1184706"></a>

## AutoRTFM::Private::FOnCommitHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1296 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FOnCommitHelper::operator +(FunctorType && F)
```

AST · строки 1296–1299

```
1298 Вызывает AutoRTFM::OnCommit(std::forward<FunctorType>(F))
```

<a id="sym-1184707"></a>

## AutoRTFM::Private::FTransactHelper::operator +

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1304 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Private::FTransactHelper::operator +(FunctorType && F)
```

AST · строки 1304–1307

```
1306 Вызывает AutoRTFM::Transact(std::forward<FunctorType>(F))
```

<a id="sym-1184708"></a>

## AutoRTFM::Private::__anonea23a26f0111::FThreadLocalHelper::Get

Source/Runtime/AutoRTFM/Public/AutoRTFM.h, строка 1314 · function

```
UE_AUTORTFM_ALWAYS_OPEN Type & AutoRTFM::Private::__anonea23a26f0111::FThreadLocalHelper::Get()
```

Границы Ctags · строки 1314–1318

```
1316 Объявляет — thread_local Type Data;
1317 Возвращает Data
```

<a id="sym-1184709"></a>

## autortfm_initialize

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 187 · prototype

```
UE_AUTORTFM_API void autortfm_initialize(const autortfm_extern_api * ExternAPI)
```

Комментарий исходника

```
Initialize the AutoRTFM library.
Must only be called once for the lifetime of the application.
Parameters:
ExternAPI - Function pointers used by AutoRTFM for heap allocations, etc.
Must be non-null.
```

<a id="sym-1184710"></a>

## autortfm_initialize

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 189 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_initialize(const autortfm_extern_api * ExternAPI)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами ExternAPI. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 189–192

```
191 Вызывает UE_AUTORTFM_UNUSED(ExternAPI)
```

<a id="sym-1184711"></a>

## autortfm_shutdown

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 198 · prototype

```
UE_AUTORTFM_API void autortfm_shutdown()
```

Комментарий исходника

```
Shutdown the AutoRTFM library.
Must only be called once for the lifetime of the application, after autortfm_initialize().
```

<a id="sym-1184712"></a>

## autortfm_shutdown

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 200 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_shutdown()
```

Границы Ctags · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1184713"></a>

## autortfm_is_closed

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 206 · prototype

```
UE_AUTORTFM_API bool autortfm_is_closed(void)
```

Комментарий исходника

```
Note: There is no implementation of this function.
The AutoRTFM compiler will replace all calls to this function with a constant boolean value.
```

<a id="sym-1184714"></a>

## autortfm_is_closed

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 208 · function

```
UE_AUTORTFM_CRITICAL_INLINE bool autortfm_is_closed(void)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 208–211

```
210 Возвращает false
```

<a id="sym-1184715"></a>

## autortfm_debug_dump_ir

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 219 · prototype

```
UE_AUTORTFM_API void autortfm_debug_dump_ir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184716"></a>

## autortfm_debug_dump_ir

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 221 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_debug_dump_ir(void)
```

Границы Ctags · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1184717"></a>

## autortfm_get_context_status

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 229 · prototype

```
UE_AUTORTFM_API autortfm_context_status autortfm_get_context_status(void)
```

Комментарий исходника

```
Returns the current AutoRTFM context status.
This function is handled specially in the compiler and will be constant
folded as autortfm_status_on_track in closed code, or preserved as a
function call in open code.
```

<a id="sym-1184718"></a>

## autortfm_get_context_status

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 231 · function

```
UE_AUTORTFM_CRITICAL_INLINE autortfm_context_status autortfm_get_context_status(void)
```

AST · строки 231–234

```
233 Возвращает autortfm_status_idle
```

<a id="sym-1184719"></a>

## autortfm_is_context_status

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 243 · prototype

```
UE_AUTORTFM_API bool autortfm_is_context_status(autortfm_context_status Status)
```

Комментарий исходника

```
Returns true if the AutoRTFM context status is equal to Status.
This is equivallent to (autortfm_get_context_status() == Status) and exists
as a constant-folding optimization for non-optimized builds.
This function is handled specially in the compiler and will be constant
folded if possible.
```

<a id="sym-1184720"></a>

## autortfm_is_context_status

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 245 · function

```
UE_AUTORTFM_CRITICAL_INLINE bool autortfm_is_context_status(autortfm_context_status Status)
```

Результат определяет оператор == для левого операнда Status и правого операнда autortfm_status_idle.

Границы Ctags · строки 245–248

```
247 Возвращает Status == autortfm_status_idle
```

<a id="sym-1184721"></a>

## autortfm_transact

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 252 · prototype

```
UE_AUTORTFM_API autortfm_transaction_status autortfm_transact(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184722"></a>

## autortfm_transact

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 255 · function

```
UE_AUTORTFM_CRITICAL_INLINE autortfm_transaction_status autortfm_transact(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 255–261

```
258 Вызывает UE_AUTORTFM_UNUSED(InstrumentedWork)
259 Вызывает UninstrumentedWork(Arg)
260 Возвращает autortfm_transaction_committed
```

<a id="sym-1184723"></a>

## autortfm_transact_then_open

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 265 · prototype

```
UE_AUTORTFM_API autortfm_transaction_status autortfm_transact_then_open(void (* UninstrumentedWork)(void *),void * Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184724"></a>

## autortfm_transact_then_open

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 268 · function

```
UE_AUTORTFM_CRITICAL_INLINE autortfm_transaction_status autortfm_transact_then_open(void (* UninstrumentedWork)(void *),void * Arg)
```

AST · строки 268–273

```
271 Вызывает UninstrumentedWork(Arg)
272 Возвращает autortfm_transaction_committed
```

<a id="sym-1184725"></a>

## autortfm_abort_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 277 · prototype

```
UE_AUTORTFM_API UE_AUTORTFM_FORCENOINLINE void autortfm_abort_transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184726"></a>

## autortfm_abort_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 279 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_abort_transaction()
```

Границы Ctags · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1184727"></a>

## autortfm_cascading_abort_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 283 · prototype

```
UE_AUTORTFM_API UE_AUTORTFM_FORCENOINLINE void autortfm_cascading_abort_transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184728"></a>

## autortfm_cascading_abort_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 285 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_cascading_abort_transaction()
```

Границы Ctags · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1184729"></a>

## autortfm_cascading_retry_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 289 · prototype

```
UE_AUTORTFM_API UE_AUTORTFM_FORCENOINLINE void autortfm_cascading_retry_transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184730"></a>

## autortfm_cascading_retry_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 291 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_cascading_retry_transaction()
```

Границы Ctags · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1184731"></a>

## autortfm_start_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 295 · prototype

```
AUTORTFM_DISABLE UE_AUTORTFM_API void autortfm_start_transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184732"></a>

## autortfm_start_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 297 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_start_transaction()
```

Границы Ctags · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1184733"></a>

## autortfm_commit_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 301 · prototype

```
AUTORTFM_DISABLE UE_AUTORTFM_API void autortfm_commit_transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184734"></a>

## autortfm_commit_transaction

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 303 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_commit_transaction()
```

Границы Ctags · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1184735"></a>

## autortfm_current_transaction_id

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 307 · prototype

```
AUTORTFM_OPEN UE_AUTORTFM_API autortfm_transaction_id autortfm_current_transaction_id()
```

Реализация для этой записи пока не установлена.

<a id="sym-1184736"></a>

## autortfm_current_transaction_id

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 309 · function

```
UE_AUTORTFM_CRITICAL_INLINE autortfm_transaction_id autortfm_current_transaction_id()
```

AST · строки 309–312

```
311 Возвращает 0
```

<a id="sym-1184737"></a>

## autortfm_open

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 316 · prototype

```
UE_AUTORTFM_FORCENOINLINE UE_AUTORTFM_API void autortfm_open(void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184738"></a>

## autortfm_open

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 318 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_open(void (* work)(void * arg),void * arg)
```

Передаёт управление work с аргументами arg. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает work(arg)
```

<a id="sym-1184739"></a>

## autortfm_open_no_sanitize

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 325 · prototype

```
UE_AUTORTFM_FORCENOINLINE UE_AUTORTFM_API void autortfm_open_no_sanitize(void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184740"></a>

## autortfm_open_no_sanitize

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 327 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_open_no_sanitize(void (* work)(void * arg),void * arg)
```

Передаёт управление work с аргументами arg. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает work(arg)
```

<a id="sym-1184741"></a>

## autortfm_close

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 334 · prototype

```
UE_AUTORTFM_API autortfm_transaction_status autortfm_close(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184742"></a>

## autortfm_close

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 338 · function

```
AUTORTFM_DISABLE_UNREACHABLE_CODE_WARNINGS UE_AUTORTFM_CRITICAL_INLINE autortfm_transaction_status autortfm_close(void (* UninstrumentedWork)(void *),void (* InstrumentedWork)(void *),void * Arg)
```

AST · строки 338–348

```
341 Вызывает UE_AUTORTFM_UNUSED(UninstrumentedWork)
342 Вызывает UE_AUTORTFM_UNUSED(InstrumentedWork)
343 Вызывает UE_AUTORTFM_UNUSED(Arg)
344 Ветка препроцессора — #if defined(__clang__)
345   Вызывает __builtin_trap()
347 Возвращает autortfm_transaction_aborted_by_request
```

<a id="sym-1184743"></a>

## autortfm_record_open_write

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 353 · prototype

```
AUTORTFM_RESTORE_UNREACHABLE_CODE_WARNINGS UE_AUTORTFM_API void autortfm_record_open_write(void * Ptr,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184744"></a>

## autortfm_record_open_write_with_flags

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 363 · prototype

```
UE_AUTORTFM_API void autortfm_record_open_write_with_flags(void * Ptr,size_t Size,autortfm_write_flags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184745"></a>

## autortfm_record_open_write_with_flags

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 365 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_record_open_write_with_flags(void * Ptr,size_t Size,autortfm_write_flags Flags)
```

Границы Ctags · строки 365–371

```
368 Вызывает UE_AUTORTFM_UNUSED(Ptr)
369 Вызывает UE_AUTORTFM_UNUSED(Size)
370 Вызывает UE_AUTORTFM_UNUSED(Flags)
```

<a id="sym-1184746"></a>

## autortfm_register_open_to_closed_functions

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 397 · prototype

```
UE_AUTORTFM_API void autortfm_register_open_to_closed_functions(struct autortfm_open_to_closed_table * Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184747"></a>

## autortfm_unregister_open_to_closed_functions

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 398 · prototype

```
UE_AUTORTFM_API void autortfm_unregister_open_to_closed_functions(struct autortfm_open_to_closed_table * Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184748"></a>

## autortfm_register_open_to_closed_functions

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 400 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_register_open_to_closed_functions(autortfm_open_to_closed_table * Table)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Table. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 400–403

```
402 Вызывает UE_AUTORTFM_UNUSED(Table)
```

<a id="sym-1184749"></a>

## autortfm_unregister_open_to_closed_functions

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 404 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_unregister_open_to_closed_functions(autortfm_open_to_closed_table * Table)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Table. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 404–407

```
406 Вызывает UE_AUTORTFM_UNUSED(Table)
```

<a id="sym-1184750"></a>

## autortfm_is_on_current_transaction_stack

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 411 · prototype

```
UE_AUTORTFM_API bool autortfm_is_on_current_transaction_stack(void * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184751"></a>

## autortfm_is_on_current_transaction_stack

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 413 · function

```
UE_AUTORTFM_CRITICAL_INLINE bool autortfm_is_on_current_transaction_stack(void * Ptr)
```

Границы Ctags · строки 413–417

```
415 Вызывает UE_AUTORTFM_UNUSED(Ptr)
416 Возвращает false
```

<a id="sym-1184752"></a>

## autortfm_on_commit

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 421 · prototype

```
UE_AUTORTFM_API void autortfm_on_commit(void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184753"></a>

## autortfm_on_commit

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 423 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_on_commit(void (* work)(void * arg),void * arg)
```

Передаёт управление work с аргументами arg. Сам вызов записан как отдельная инструкция.

AST · строки 423–426

```
425 Вызывает work(arg)
```

<a id="sym-1184754"></a>

## autortfm_on_pre_abort

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 430 · prototype

```
UE_AUTORTFM_API void autortfm_on_pre_abort(void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184755"></a>

## autortfm_on_pre_abort

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 432 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_on_pre_abort(void (* work)(void * arg),void * arg)
```

Границы Ctags · строки 432–436

```
434 Вызывает UE_AUTORTFM_UNUSED(work)
435 Вызывает UE_AUTORTFM_UNUSED(arg)
```

<a id="sym-1184756"></a>

## autortfm_on_abort

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 440 · prototype

```
UE_AUTORTFM_API void autortfm_on_abort(void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184757"></a>

## autortfm_on_abort

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 442 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_on_abort(void (* work)(void * arg),void * arg)
```

Границы Ctags · строки 442–446

```
444 Вызывает UE_AUTORTFM_UNUSED(work)
445 Вызывает UE_AUTORTFM_UNUSED(arg)
```

<a id="sym-1184758"></a>

## autortfm_push_on_abort_handler

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 450 · prototype

```
UE_AUTORTFM_API void autortfm_push_on_abort_handler(const void * key,void (* work)(void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184759"></a>

## autortfm_pop_on_abort_handler

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 451 · prototype

```
UE_AUTORTFM_API void autortfm_pop_on_abort_handler(const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184760"></a>

## autortfm_push_on_abort_handler

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 453 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_push_on_abort_handler(const void * key,void (* work)(void * arg),void * arg)
```

Границы Ctags · строки 453–459

```
456 Вызывает UE_AUTORTFM_UNUSED(key)
457 Вызывает UE_AUTORTFM_UNUSED(work)
458 Вызывает UE_AUTORTFM_UNUSED(arg)
```

<a id="sym-1184761"></a>

## autortfm_pop_on_abort_handler

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 461 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_pop_on_abort_handler(const void * key)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами key. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 461–464

```
463 Вызывает UE_AUTORTFM_UNUSED(key)
```

<a id="sym-1184762"></a>

## autortfm_did_allocate

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 468 · prototype

```
UE_AUTORTFM_API void * autortfm_did_allocate(void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184763"></a>

## autortfm_did_allocate

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 470 · function

```
UE_AUTORTFM_CRITICAL_INLINE void * autortfm_did_allocate(void * ptr,size_t size)
```

AST · строки 470–474

```
472 Вызывает UE_AUTORTFM_UNUSED(size)
473 Возвращает ptr
```

<a id="sym-1184764"></a>

## autortfm_did_free

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 478 · prototype

```
UE_AUTORTFM_API void autortfm_did_free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184765"></a>

## autortfm_did_free

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 480 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_did_free(void * ptr)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами ptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 480–483

```
482 Вызывает UE_AUTORTFM_UNUSED(ptr)
```

<a id="sym-1184766"></a>

## autortfm_check_abi

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 493 · prototype

```
UE_AUTORTFM_API void autortfm_check_abi(void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1184767"></a>

## autortfm_check_abi

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 495 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_check_abi(void * ptr,size_t size)
```

Границы Ctags · строки 495–499

```
497 Вызывает UE_AUTORTFM_UNUSED(ptr)
498 Вызывает UE_AUTORTFM_UNUSED(size)
```

<a id="sym-1184768"></a>

## autortfm_unreachable

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 506 · prototype

```
AUTORTFM_OPEN UE_AUTORTFM_API void autortfm_unreachable(const char * Message)
```

Комментарий исходника

```
Called when execution unexpectedly reaches a code path that was considered unreachable.
Either aborts execution of the program or aborts the current transaction, depending on the
current 'InternalAbortAction' state.
```

<a id="sym-1184769"></a>

## autortfm_unreachable

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 508 · function

```
UE_AUTORTFM_CRITICAL_INLINE void autortfm_unreachable(const char * Message)
```

Передаёт управление UE_AUTORTFM_UNUSED с аргументами Message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 508–511

```
510 Вызывает UE_AUTORTFM_UNUSED(Message)
```

<a id="sym-1184770"></a>

## autortfm_lookup_function

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 516 · prototype

```
UE_AUTORTFM_FORCENOINLINE UE_AUTORTFM_API void * autortfm_lookup_function(void * OriginalFunction,const char * Where)
```

Комментарий исходника

```
Given an open function pointer, returns the equivalent closed function pointer.
```

<a id="sym-1184771"></a>

## autortfm_lookup_function

Source/Runtime/AutoRTFM/Public/AutoRTFM/CAPI.h, строка 519 · function

```
UE_AUTORTFM_CRITICAL_INLINE void * autortfm_lookup_function(void * OriginalFunction,const char * Where)
```

AST · строки 519–524

```
521 Вызывает UE_AUTORTFM_UNUSED(OriginalFunction)
522 Вызывает UE_AUTORTFM_UNUSED(Where)
523 Возвращает nullptr
```

<a id="sym-1184772"></a>

## autortfm_mode_to_string

Source/Runtime/AutoRTFM/Public/AutoRTFM/Constants.h, строка 100 · function

```
const char * autortfm_mode_to_string(autortfm_mode Mode)
```

AST · строки 100–121

```
102 Выбор ветви — switch (Mode)
104   Ветка autortfm_mode_enable
105     Возвращает "autortfm_mode_enable"
106   Ветка autortfm_mode_disable
107     Возвращает "autortfm_mode_disable"
108   Ветка autortfm_mode_disable_no_sanitize
109     Возвращает "autortfm_mode_disable_no_sanitize"
110   Ветка autortfm_mode_infer
111     Возвращает "autortfm_mode_infer"
112   Ветка autortfm_mode_open
113     Возвращает "autortfm_mode_open"
114   Ветка autortfm_mode_open_no_sanitize
115     Возвращает "autortfm_mode_open_no_sanitize"
116   Ветка autortfm_mode_internal
117     Возвращает "autortfm_mode_internal"
118   Ветка autortfm_mode_no_autortfm
119     Возвращает "autortfm_mode_no_autortfm"
```

<a id="sym-1184773"></a>

## AutoRTFM::IsDisabled

Source/Runtime/AutoRTFM/Public/AutoRTFM/Constants.h, строка 133 · function

```
bool AutoRTFM::IsDisabled(autortfm_mode Mode)
```

AST · строки 133–136

```
135 Возвращает Mode == autortfm_mode_disable || Mode == autortfm_mode_disable_no_sanitize || Mode == autortfm_mode_no_autortfm
```

<a id="sym-1184774"></a>

## AutoRTFM::IsOpen

Source/Runtime/AutoRTFM/Public/AutoRTFM/Constants.h, строка 139 · function

```
bool AutoRTFM::IsOpen(autortfm_mode Mode)
```

AST · строки 139–142

```
141 Возвращает Mode == autortfm_mode_open || Mode == autortfm_mode_open_no_sanitize
```

<a id="sym-1184775"></a>

## AutoRTFM::IsNoSanitize

Source/Runtime/AutoRTFM/Public/AutoRTFM/Constants.h, строка 145 · function

```
bool AutoRTFM::IsNoSanitize(autortfm_mode Mode)
```

AST · строки 145–148

```
147 Возвращает Mode == autortfm_mode_open_no_sanitize || Mode == autortfm_mode_disable_no_sanitize
```

<a id="sym-1184776"></a>

## AutoRTFM::ResetAutoRTFMMetrics

Source/Runtime/AutoRTFM/Public/AutoRTFM/Metrics.h, строка 51 · prototype

```
UE_AUTORTFM_API void AutoRTFM::ResetAutoRTFMMetrics()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184141)

Комментарий исходника

```
Reset the internal metrics tracking back to zero.
```

<a id="sym-1184777"></a>

## AutoRTFM::GetAutoRTFMMetrics

Source/Runtime/AutoRTFM/Public/AutoRTFM/Metrics.h, строка 54 · prototype

```
UE_AUTORTFM_API FAutoRTFMMetrics AutoRTFM::GetAutoRTFMMetrics()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184142)

Комментарий исходника

```
Get a snapshot of the current internal metrics.
```

<a id="sym-1184778"></a>

## AutoRTFM::TOpenWrapper::TOpenWrapper

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 32 · prototype

```
AutoRTFM::TOpenWrapper::TOpenWrapper(const TOpenWrapper &)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184779"></a>

## AutoRTFM::TOpenWrapper::TOpenWrapper

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 33 · prototype

```
AutoRTFM::TOpenWrapper::TOpenWrapper(TOpenWrapper &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184780"></a>

## AutoRTFM::TOpenWrapper::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 34 · prototype

```
TOpenWrapper & AutoRTFM::TOpenWrapper::operator =(const TOpenWrapper &)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184781"></a>

## AutoRTFM::TOpenWrapper::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 35 · prototype

```
TOpenWrapper & AutoRTFM::TOpenWrapper::operator =(TOpenWrapper &&)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1184782"></a>

## AutoRTFM::TOpenWrapper::TOpenWrapper

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 36 · function

```
AutoRTFM::TOpenWrapper::TOpenWrapper(const ObjectType & Value)
```

AST · строки 36–36

```
36 Инициализирует — : Object{Value}
36 Пустое тело функции.
```

<a id="sym-1184783"></a>

## AutoRTFM::TOpenWrapper::TOpenWrapper

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 37 · function

```
AutoRTFM::TOpenWrapper::TOpenWrapper(ObjectType && Value)
```

AST · строки 37–37

```
37 Инициализирует — : Object{std::move(Value)}
37 Пустое тело функции.
```

<a id="sym-1184784"></a>

## AutoRTFM::TOpenWrapper::~TOpenWrapper

Source/Runtime/AutoRTFM/Public/AutoRTFM/OpenWrapper.h, строка 38 · prototype

```
AutoRTFM::TOpenWrapper::~TOpenWrapper()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184785"></a>

## AutoRTFM::ForTheRuntime::ReportAutoRTFMHazard

Source/Runtime/AutoRTFM/Public/AutoRTFM/ReportHazard.h, строка 29 · prototype

```
AUTORTFM_OPEN UE_AUTORTFM_API void AutoRTFM::ForTheRuntime::ReportAutoRTFMHazard(EHazardType HazardType)
```

Комментарий исходника

```
Prints an AutoRTFM Hazard banner, with descriptive text based on the hazard type, and a callstack.
Concludes with AutoRTFM::ReportError, which will terminate the process under normal circumstances.
```

<a id="sym-1184786"></a>

## AutoRTFM::TTask::TTraits::FunctionFrom

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 76 · function

```
T * AutoRTFM::TTask::TTraits::FunctionFrom(FPayload & Payload)
```

AST · строки 76–79

```
78 Возвращает bCanUseInline ? reinterpret_cast<T*>(Payload.Inline) : reinterpret_cast<T*>(Payload.External)
```

<a id="sym-1184787"></a>

## AutoRTFM::TTask::TTraits::FunctionFrom

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 82 · function

```
const T * AutoRTFM::TTask::TTraits::FunctionFrom(const FPayload & Payload)
```

AST · строки 82–85

```
84 Возвращает bCanUseInline ? reinterpret_cast<const T*>(Payload.Inline) : reinterpret_cast<const T*>(Payload.External)
```

<a id="sym-1184788"></a>

## AutoRTFM::TTask::TTraits::Call

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 88 · function

```
AUTORTFM_DISABLE ReturnType AutoRTFM::TTask::TTraits::Call(FPayload & Payload,ParameterTypes...Arguments)
```

AST · строки 88–91

```
90 Возвращает (*FunctionFrom(Payload))(std::forward<ParameterTypes>(Arguments)...)
```

<a id="sym-1184789"></a>

## AutoRTFM::TTask::TTraits::Copy

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 94 · function

```
void AutoRTFM::TTask::TTraits::Copy(FPayload & Dst,const FPayload & Src)
```

AST · строки 94–111

```
96 Если (bCopyDisabled)
98   Если (autortfm_is_closed())
100     Вызывает autortfm_unreachable("TTask functor has an AutoRTFM-disabled copy constructor which was called from the closed")
103 Если (bCanUseInline)
105   Операция — new (Dst.Inline) T(*FunctionFrom(Src))
107 Иначе
109   Записывает в Dst.External значение new T(*FunctionFrom(Src))
```

<a id="sym-1184790"></a>

## AutoRTFM::TTask::TTraits::Move

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 114 · function

```
void AutoRTFM::TTask::TTraits::Move(FPayload & Dst,FPayload & Src)
```

AST · строки 114–131

```
116 Если (bMoveDisabled)
118   Если (autortfm_is_closed())
120     Вызывает autortfm_unreachable("TTask functor has an AutoRTFM-disabled move constructor which was called from the closed")
123 Если (bCanUseInline)
125   Операция — new (Dst.Inline) T(std::move(*FunctionFrom(Src)))
127 Иначе
129   Записывает в Dst.External значение Src.External
```

<a id="sym-1184791"></a>

## AutoRTFM::TTask::TTraits::Destruct

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 134 · function

```
void AutoRTFM::TTask::TTraits::Destruct(FPayload & Payload)
```

AST · строки 134–151

```
136 Если (bDestructorDisabled)
138   Если (autortfm_is_closed())
140     Вызывает autortfm_unreachable("TTask functor has an AutoRTFM-disabled destructor which was called from the closed")
143 Если (bCanUseInline)
145   Вызывает FunctionFrom(Payload)->~T()
147 Иначе
149   Операция — delete FunctionFrom(Payload)
```

<a id="sym-1184792"></a>

## AutoRTFM::TTask::TTask

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 160 · prototype

```
AutoRTFM::TTask::TTask()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184793"></a>

## AutoRTFM::TTask::~TTask

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 163 · function

```
AutoRTFM::TTask::~TTask()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Reset()
```

<a id="sym-1184794"></a>

## AutoRTFM::TTask::TTask

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 169 · function

```
AutoRTFM::TTask::TTask(const TTask & Other)
```

AST · строки 169–176

```
171 Если (Other.IsSet())
173   Записывает в PayloadMethods значение Other.PayloadMethods
174   Вызывает PayloadMethods->Copy(Payload, Other.Payload)
```

<a id="sym-1184795"></a>

## AutoRTFM::TTask::TTask

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 179 · function

```
AutoRTFM::TTask::TTask(TTask && Other)
```

AST · строки 179–187

```
181 Если (Other.IsSet())
183   Записывает в PayloadMethods значение Other.PayloadMethods
184   Вызывает PayloadMethods->Move(Payload, Other.Payload)
185   Записывает в Other.PayloadMethods значение nullptr
```

<a id="sym-1184796"></a>

## AutoRTFM::TTask::TTask

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 195 · function

```
AutoRTFM::TTask::TTask(FunctorType && Functor)
```

AST · строки 195–210

```
197 Операция — using Decayed = std::decay_t<FunctorType>;
198 Операция — using Traits = TTraits<Decayed>;
199 Операция — static_assert(std::is_same_v<std::invoke_result_t<Decayed, ParameterTypes...>, ReturnType>, "Functor return type does not match TTask return type");
201 Записывает в PayloadMethods значение &Traits::PayloadMethods
202 Если (Traits::bCanUseInline)
204   Операция — new (Payload.Inline) Decayed(std::forward<FunctorType>(Functor))
206 Иначе
208   Записывает в Payload.External значение new Decayed(std::forward<FunctorType>(Functor))
```

<a id="sym-1184797"></a>

## AutoRTFM::TTask::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 213 · function

```
TTask & AutoRTFM::TTask::operator =(const TTask & Other)
```

Границы Ctags · строки 213–225

```
215 Если (&Other != this)
217   Вызывает Reset()
218   Если (Other.IsSet())
220     Записывает в PayloadMethods значение Other.PayloadMethods
221     Вызывает PayloadMethods->Copy(Payload, Other.Payload)
224 Возвращает *this
```

<a id="sym-1184798"></a>

## AutoRTFM::TTask::operator =

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 228 · function

```
TTask & AutoRTFM::TTask::operator =(TTask && Other)
```

Границы Ctags · строки 228–241

```
230 Если (&Other != this)
232   Вызывает Reset()
233   Если (Other.IsSet())
235     Записывает в PayloadMethods значение Other.PayloadMethods
236     Вызывает PayloadMethods->Move(Payload, Other.Payload)
237     Записывает в Other.PayloadMethods значение nullptr
240 Возвращает *this
```

<a id="sym-1184799"></a>

## AutoRTFM::TTask::operator ()

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 245 · function

```
AUTORTFM_DISABLE ReturnType AutoRTFM::TTask::operator ()(ArgumentTypes &&...Arguments) const
```

AST · строки 245–248

```
247 Возвращает PayloadMethods->Call(Payload, std::forward<ArgumentTypes>(Arguments)...)
```

<a id="sym-1184800"></a>

## AutoRTFM::TTask::Reset

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 251 · function

```
void AutoRTFM::TTask::Reset()
```

AST · строки 251–258

```
253 Если (PayloadMethods)
255   Вызывает PayloadMethods->Destruct(Payload)
256   Записывает в PayloadMethods значение nullptr
```

<a id="sym-1184801"></a>

## AutoRTFM::TTask::IsSet

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 261 · function

```
bool AutoRTFM::TTask::IsSet() const
```

Результат определяет оператор != для левого операнда PayloadMethods и правого операнда nullptr.

AST · строки 261–264

```
263 Возвращает PayloadMethods != nullptr
```

<a id="sym-1184802"></a>

## AutoRTFM::TTask::FunctionAddress

Source/Runtime/AutoRTFM/Public/AutoRTFM/Task.h, строка 267 · function

```
void * AutoRTFM::TTask::FunctionAddress() const
```

AST · строки 267–270

```
269 Возвращает reinterpret_cast<void*>(PayloadMethods->Call)
```

<a id="sym-1184803"></a>

## AutoRTFM::Testing::AssertionFailure

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 18 · prototype

```
void AutoRTFM::Testing::AssertionFailure(const char * Expression,const char * File,int Line)
```

Комментарий исходника

```
Implemented by the test framework, and called when AUTORTFM_TESTING_ASSERT() fails.
```

<a id="sym-1184804"></a>

## AutoRTFM::Testing::Commit

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 33 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Testing::Commit(AUTORTFM_IMPLICIT_ENABLE const TFunctor & Functor)
```

AST · строки 33–37

```
35 Объявляет — const ETransactionResult Result = Transact(Functor);
36 Вызывает AUTORTFM_TESTING_ASSERT(ETransactionResult::Committed == Result)
```

<a id="sym-1184805"></a>

## AutoRTFM::Testing::Abort

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 42 · function

```
UE_AUTORTFM_FORCEINLINE void AutoRTFM::Testing::Abort(AUTORTFM_IMPLICIT_ENABLE const TFunctor & Functor)
```

AST · строки 42–46

```
44 Объявляет — const ETransactionResult Result = Transact(Functor);
45 Вызывает AUTORTFM_TESTING_ASSERT(HasAborted(Result))
```

<a id="sym-1184806"></a>

## AutoRTFM::Testing::ForceSetAutoRTFMRuntime

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 49 · prototype

```
UE_AUTORTFM_API ForTheRuntime::EAutoRTFMEnabledState AutoRTFM::Testing::ForceSetAutoRTFMRuntime(ForTheRuntime::EAutoRTFMEnabledState State)
```

[Разбор связанной реализации](symbols-1184.md#sym-1183675)

Комментарий исходника

```
Force set the AutoRTFM runtime state. Used in testing. Returns the old value.
```

<a id="sym-1184807"></a>

## AutoRTFM::Testing::FEnabledStateResetterScoped::FEnabledStateResetterScoped

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 53 · function

```
AutoRTFM::Testing::FEnabledStateResetterScoped::FEnabledStateResetterScoped(ForTheRuntime::EAutoRTFMEnabledState State)
```

AST · строки 53–53

```
53 Инициализирует — : Original(ForceSetAutoRTFMRuntime(State))
53 Пустое тело функции.
```

<a id="sym-1184808"></a>

## AutoRTFM::Testing::FEnabledStateResetterScoped::~FEnabledStateResetterScoped

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 54 · function

```
AutoRTFM::Testing::FEnabledStateResetterScoped::~FEnabledStateResetterScoped()
```

Передаёт управление ForceSetAutoRTFMRuntime с аргументами Original. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ForceSetAutoRTFMRuntime(Original)
```

<a id="sym-1184809"></a>

## AutoRTFM::Testing::FTrackingAllocator::FTrackingAllocator

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 74 · prototype

```
UE_AUTORTFM_API AutoRTFM::Testing::FTrackingAllocator::FTrackingAllocator(OnFailureFn OnFailure)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184423)

Комментарий исходника

```
Constructor.
OnFailure is a callback function called to report an allocation error.
Only a single FTrackingAllocator can be alive at any given time.
```

<a id="sym-1184810"></a>

## AutoRTFM::Testing::FTrackingAllocator::~FTrackingAllocator

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 78 · prototype

```
UE_AUTORTFM_API AutoRTFM::Testing::FTrackingAllocator::~FTrackingAllocator()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184424)

Комментарий исходника

```
Destructor.
Must only be called after AutoRTFM has been shutdown.
```

<a id="sym-1184811"></a>

## AutoRTFM::Testing::FTrackingAllocator::Install

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 85 · prototype

```
UE_AUTORTFM_API void AutoRTFM::Testing::FTrackingAllocator::Install(autortfm_extern_api & API,bool bRecordAllocationStackTraces=false)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184425)

Комментарий исходника

```
Replaces the allocator external API functions of API to install the
tracking allocator.
If bRecordAllocationStackTraces is true, then the stacktrace of each
heap allocation will be recorded, so that allocation failures and leaks
can be easily identified.
```

<a id="sym-1184812"></a>

## AutoRTFM::Testing::FTrackingAllocator::TotalBytesAllocated

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 88 · prototype

```
UE_AUTORTFM_API size_t AutoRTFM::Testing::FTrackingAllocator::TotalBytesAllocated() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184426)

Комментарий исходника

```
Returns the total number of bytes allocated by AutoRTFM.
```

<a id="sym-1184813"></a>

## AutoRTFM::Testing::FTrackingAllocator::PrintAllocationCallstacks

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 92 · prototype

```
UE_AUTORTFM_API void AutoRTFM::Testing::FTrackingAllocator::PrintAllocationCallstacks(size_t MaxCount=5) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184427)

Комментарий исходника

```
Prints callstack of active allocations.
Requires FTrackingAllocator to be constructed with bRecordAllocationStackTraces enabled.
```

<a id="sym-1184814"></a>

## AutoRTFM::Testing::OnCrash

Source/Runtime/AutoRTFM/Public/AutoRTFM/Testing.h, строка 115 · prototype

```
AUTORTFM_DISABLE UE_AUTORTFM_API void AutoRTFM::Testing::OnCrash(TTask<void (const FCrashInfo &)> Callback)
```

Комментарий исходника

```
Sets up a exception / signal handler to call Callback on uncaught exception / fault.
Can only be called once for the lifetime of the process.
```

<a id="sym-1184815"></a>

## FAutomationMessagesModule::StartupModule

Source/Runtime/AutomationMessages/Private/AutomationMessagesModule.cpp, строка 17 · function

```
void FAutomationMessagesModule::StartupModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1184816"></a>

## FAutomationMessagesModule::ShutdownModule

Source/Runtime/AutomationMessages/Private/AutomationMessagesModule.cpp, строка 18 · function

```
void FAutomationMessagesModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1184817"></a>

## FAutomationMessagesModule::SupportsDynamicReloading

Source/Runtime/AutomationMessages/Private/AutomationMessagesModule.cpp, строка 20 · function

```
bool FAutomationMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1184818"></a>

## IMPLEMENT_MODULE

Source/Runtime/AutomationMessages/Private/AutomationMessagesModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FAutomationMessagesModule,AutomationMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1184819"></a>

## FAutomationWorkerMessageBase::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 17 · function

```
FAutomationWorkerMessageBase::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 17–22

```
22 Пустое тело функции.
```

<a id="sym-1184820"></a>

## FAutomationWorkerFindWorkers::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 34 · prototype

```
FAutomationWorkerFindWorkers::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184821"></a>

## FAutomationWorkerFindWorkers::FAutomationWorkerFindWorkers

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 53 · function

```
FAutomationWorkerFindWorkers::FAutomationWorkerFindWorkers()
```

AST · строки 53–53

```
53 Инициализирует — : Changelist(0)
53 Пустое тело функции.
```

<a id="sym-1184822"></a>

## FAutomationWorkerFindWorkers::FAutomationWorkerFindWorkers

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 56 · function

```
FAutomationWorkerFindWorkers::FAutomationWorkerFindWorkers(int32 InChangelist,const FString & InGameName,const FString & InProcessName,const FGuid & InSessionId)
```

AST · строки 56–61

```
57 Инициализирует — : Changelist(InChangelist) , GameName(InGameName) , ProcessName(InProcessName) , SessionId(InSessionId)
61 Пустое тело функции.
```

<a id="sym-1184823"></a>

## FAutomationWorkerFindWorkersResponse::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 71 · prototype

```
FAutomationWorkerFindWorkersResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184824"></a>

## FAutomationWorkerFindWorkersResponse::FAutomationWorkerFindWorkersResponse

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 118 · function

```
FAutomationWorkerFindWorkersResponse::FAutomationWorkerFindWorkersResponse()
```

AST · строки 118–118

```
118 Инициализирует — : RAMInGB(0)
118 Пустое тело функции.
```

<a id="sym-1184825"></a>

## FAutomationWorkerRequestTests::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 183 · prototype

```
FAutomationWorkerRequestTests::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184826"></a>

## FAutomationWorkerRequestTests::FAutomationWorkerRequestTests

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 194 · prototype

```
FAutomationWorkerRequestTests::FAutomationWorkerRequestTests()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184827"></a>

## FAutomationWorkerRequestTests::FAutomationWorkerRequestTests

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 197 · function

```
FAutomationWorkerRequestTests::FAutomationWorkerRequestTests(bool InDeveloperDirectoryIncluded,EAutomationTestFlags InRequestedTestFlags)
```

AST · строки 197–201

```
198 Инициализирует — : DeveloperDirectoryIncluded(InDeveloperDirectoryIncluded) , RequestedTestFlags((uint32)InRequestedTestFlags)
200 Пустое тело функции.
```

<a id="sym-1184828"></a>

## FAutomationWorkerSingleTestReply::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 211 · prototype

```
FAutomationWorkerSingleTestReply::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184829"></a>

## FAutomationWorkerSingleTestReply::FAutomationWorkerSingleTestReply

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 247 · prototype

```
FAutomationWorkerSingleTestReply::FAutomationWorkerSingleTestReply()
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1184830"></a>

## FAutomationWorkerSingleTestReply::FAutomationWorkerSingleTestReply

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 250 · function

```
FAutomationWorkerSingleTestReply::FAutomationWorkerSingleTestReply(const FAutomationTestInfo & InTestInfo)
```

AST · строки 250–263

```
252 Записывает в DisplayName значение InTestInfo.GetDisplayName()
253 Записывает в FullTestPath значение InTestInfo.GetFullTestPath()
254 Записывает в TestName значение InTestInfo.GetTestName()
255 Записывает в TestParameter значение InTestInfo.GetTestParameter()
256 Записывает в SourceFile значение InTestInfo.GetSourceFile()
257 Записывает в SourceFileLine значение InTestInfo.GetSourceFileLine()
258 Записывает в AssetPath значение InTestInfo.GetAssetPath()
259 Записывает в OpenCommand значение InTestInfo.GetOpenCommand()
260 Записывает в TestFlags значение (uint32)InTestInfo.GetTestFlags()
261 Записывает в NumParticipantsRequired значение InTestInfo.GetNumParticipantsRequired()
262 Записывает в TestTags значение InTestInfo.GetTestTags()
```

<a id="sym-1184831"></a>

## FAutomationWorkerSingleTestReply::GetTestInfo

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 265 · function

```
FAutomationTestInfo FAutomationWorkerSingleTestReply::GetTestInfo() const
```

AST · строки 265–279

```
267 Возвращает FAutomationTestInfo( DisplayName, FullTestPath, TestName, (EAutomationTestFlags)TestFlags, NumParticipantsRequired, TestParameter, SourceFile, SourceFileLine, AssetPath, OpenCommand, TestTags)
```

<a id="sym-1184832"></a>

## FAutomationWorkerRequestTestsReplyComplete::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 289 · prototype

```
FAutomationWorkerRequestTestsReplyComplete::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184833"></a>

## FAutomationWorkerRunTests::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 302 · prototype

```
FAutomationWorkerRunTests::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184834"></a>

## FAutomationWorkerRunTests::FAutomationWorkerRunTests

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 333 · function

```
FAutomationWorkerRunTests::FAutomationWorkerRunTests()
```

AST · строки 333–333

```
333 Инициализирует — :ExecutionCount(0), RoleIndex(0), bSendAnalytics(false), bPruneLogsOnSuccess(false)
333 Пустое тело функции.
```

<a id="sym-1184835"></a>

## FAutomationWorkerRunTests::FAutomationWorkerRunTests

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 336 · function

```
FAutomationWorkerRunTests::FAutomationWorkerRunTests(uint32 InExecutionCount,int32 InRoleIndex,FString InTestName,FString InBeautifiedTestName,FString InFullTestPath,bool InSendAnalytics,bool InPruneLogsOnSuccess)
```

AST · строки 336–344

```
337 Инициализирует — : ExecutionCount(InExecutionCount) , RoleIndex(InRoleIndex) , TestName(InTestName) , BeautifiedTestName(InBeautifiedTestName) , FullTestPath(InFullTestPath) , bSendAnalytics(InSendAnalytics) , bPruneLogsOnSuccess(InPruneLogsOnSuccess)
344 Пустое тело функции.
```

<a id="sym-1184836"></a>

## FAutomationWorkerRunTestsReply::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 354 · prototype

```
FAutomationWorkerRunTestsReply::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184837"></a>

## FAutomationWorkerRequestNextNetworkCommand::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 390 · prototype

```
FAutomationWorkerRequestNextNetworkCommand::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184838"></a>

## FAutomationWorkerRequestNextNetworkCommand::FAutomationWorkerRequestNextNetworkCommand

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 397 · function

```
FAutomationWorkerRequestNextNetworkCommand::FAutomationWorkerRequestNextNetworkCommand()
```

AST · строки 397–397

```
397 Инициализирует — : ExecutionCount(0)
397 Пустое тело функции.
```

<a id="sym-1184839"></a>

## FAutomationWorkerRequestNextNetworkCommand::FAutomationWorkerRequestNextNetworkCommand

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 400 · function

```
FAutomationWorkerRequestNextNetworkCommand::FAutomationWorkerRequestNextNetworkCommand(uint32 InExecutionCount)
```

AST · строки 400–402

```
401 Инициализирует — : ExecutionCount(InExecutionCount)
402 Пустое тело функции.
```

<a id="sym-1184840"></a>

## FAutomationScreenshotMetadata::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 418 · prototype

```
FAutomationScreenshotMetadata::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184841"></a>

## FAutomationScreenshotMetadata::FAutomationScreenshotMetadata

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 523 · function

```
FAutomationScreenshotMetadata::FAutomationScreenshotMetadata()
```

AST · строки 523–551

```
524 Инициализирует — : Width(0) , Height(0) , bIsStereo(false) , bIsSubstrate(false) , ResolutionQuality(0.0f) , ViewDistanceQuality(0) , AntiAliasingQuality(0) , ShadowQuality(0) , GlobalIlluminationQuality(0) , ReflectionQuality(0) , PostProcessQuality(0) , TextureQuality(0) , EffectsQuality(0) , FoliageQuality(0) , ShadingQuality(0) , bHasComparisonRules(0) , ToleranceRed(0) , ToleranceGreen(0) , ToleranceBlue(0) , ToleranceAlpha(0) , ToleranceMinBrightness(0) , ToleranceMaxBrightness(0) , MaximumLocalError(0.0f) , MaximumGlobalError(0.0f) , bIgnoreAntiAliasing(false) , bIgnoreColors(false)
550 Пустое тело функции.
```

<a id="sym-1184842"></a>

## FAutomationScreenshotMetadata::FAutomationScreenshotMetadata

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 553 · function

```
FAutomationScreenshotMetadata::FAutomationScreenshotMetadata(const FAutomationScreenshotData & Data)
```

AST · строки 553–616

```
555 Операция — static_assert((sizeof(FAutomationScreenshotMetadata) + sizeof(FString)) == sizeof(FAutomationScreenshotData), "These objects must match in size, to ensure we're copying all the members, except for FAutomationScreenshotData.Path, which we don't copy over.");
558 Записывает в ScreenShotName значение Data.ScreenShotName
559 Записывает в VariantName значение Data.VariantName
560 Записывает в Context значение Data.Context
561 Записывает в TestName значение Data.TestName
562 Записывает в Notes значение Data.Notes
565 Записывает в Id значение Data.Id
566 Записывает в Commit значение Data.Commit
569 Записывает в Width значение Data.Width
570 Записывает в Height значение Data.Height
573 Записывает в Rhi значение Data.Rhi
574 Записывает в Platform значение Data.Platform
575 Записывает в FeatureLevel значение Data.FeatureLevel
576 Записывает в bIsStereo значение Data.bIsStereo
577 Записывает в bIsSubstrate значение Data.bIsSubstrate
580 Записывает в Vendor значение Data.Vendor
581 Записывает в AdapterName значение Data.AdapterName
582 Записывает в AdapterInternalDriverVersion значение Data.AdapterInternalDriverVersion
583 Записывает в AdapterUserDriverVersion значение Data.AdapterUserDriverVersion
584 Записывает в UniqueDeviceId значение Data.UniqueDeviceId
587 Записывает в ResolutionQuality значение Data.ResolutionQuality
588 Записывает в ViewDistanceQuality значение Data.ViewDistanceQuality
589 Записывает в AntiAliasingQuality значение Data.AntiAliasingQuality
590 Записывает в ShadowQuality значение Data.ShadowQuality
591 Записывает в GlobalIlluminationQuality значение Data.GlobalIlluminationQuality
592 Записывает в ReflectionQuality значение Data.ReflectionQuality
593 Записывает в PostProcessQuality значение Data.PostProcessQuality
594 Записывает в TextureQuality значение Data.TextureQuality
595 Записывает в EffectsQuality значение Data.EffectsQuality
596 Записывает в FoliageQuality значение Data.FoliageQuality
597 Записывает в ShadingQuality значение Data.ShadingQuality
603 Записывает в bHasComparisonRules значение Data.bHasComparisonRules
604 Записывает в ToleranceRed значение Data.ToleranceRed
605 Записывает в ToleranceGreen значение Data.ToleranceGreen
606 Записывает в ToleranceBlue значение Data.ToleranceBlue
607 Записывает в ToleranceAlpha значение Data.ToleranceAlpha
608 Записывает в ToleranceMinBrightness значение Data.ToleranceMinBrightness
609 Записывает в ToleranceMaxBrightness значение Data.ToleranceMaxBrightness
611 Записывает в MaximumLocalError значение Data.MaximumLocalError
612 Записывает в MaximumGlobalError значение Data.MaximumGlobalError
614 Записывает в bIgnoreAntiAliasing значение Data.bIgnoreAntiAliasing
615 Записывает в bIgnoreColors значение Data.bIgnoreColors
```

<a id="sym-1184843"></a>

## FAutomationScreenshotMetadata::Compare

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 618 · function

```
int32 FAutomationScreenshotMetadata::Compare(const FAutomationScreenshotMetadata & OtherMetadata) const
```

AST · строки 618–727

```
620 Объявляет — int32 Score = 0;
622 Если ( Width != OtherMetadata.Width || Height != OtherMetadata.Height || bIsStereo != OtherMetadata.bIsStereo )
624   Возвращает 0
626 Иначе
628   Обновляет Score операцией += с 1000
631 Если (bIsSubstrate == OtherMetadata.bIsSubstrate)
633   Обновляет Score операцией += с 100
636 Если (Vendor == OtherMetadata.Vendor)
638   Обновляет Score операцией += с 100
641 Если (FeatureLevel == OtherMetadata.FeatureLevel)
643   Обновляет Score операцией += с 100
646 Если (UniqueDeviceId == OtherMetadata.UniqueDeviceId)
648   Обновляет Score операцией += с 100
651 Если (Rhi == OtherMetadata.Rhi)
653   Обновляет Score операцией += с 100
656 Если (Platform == OtherMetadata.Platform)
658   Обновляет Score операцией += с 10
661 Если (AdapterName == OtherMetadata.AdapterName)
663   Обновляет Score операцией += с 10
666 Если (AdapterInternalDriverVersion == OtherMetadata.AdapterInternalDriverVersion)
668   Обновляет Score операцией += с 10
671 Если (AdapterUserDriverVersion == OtherMetadata.AdapterUserDriverVersion)
673   Обновляет Score операцией += с 10
676 Если (ResolutionQuality == OtherMetadata.ResolutionQuality)
678   Обновляет Score операцией += с 10
681 Если (ViewDistanceQuality == OtherMetadata.ViewDistanceQuality)
683   Обновляет Score операцией += с 10
686 Если (AntiAliasingQuality == OtherMetadata.AntiAliasingQuality)
688   Обновляет Score операцией += с 10
691 Если (ShadowQuality == OtherMetadata.ShadowQuality)
693   Обновляет Score операцией += с 10
696 Если (GlobalIlluminationQuality == OtherMetadata.GlobalIlluminationQuality)
698   Обновляет Score операцией += с 10
701 Если (ReflectionQuality == OtherMetadata.ReflectionQuality)
703   Обновляет Score операцией += с 10
706 Если (PostProcessQuality == OtherMetadata.PostProcessQuality)
708   Обновляет Score операцией += с 10
711 Если (TextureQuality == OtherMetadata.TextureQuality)
713   Обновляет Score операцией += с 10
716 Если (EffectsQuality == OtherMetadata.EffectsQuality)
718   Обновляет Score операцией += с 10
721 Если (FoliageQuality == OtherMetadata.FoliageQuality)
723   Обновляет Score операцией += с 10
726 Возвращает Score
```

<a id="sym-1184844"></a>

## FAutomationWorkerScreenImage::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 736 · prototype

```
FAutomationWorkerScreenImage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184845"></a>

## FAutomationWorkerImageComparisonResults::FAutomationWorkerImageComparisonResults

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 766 · function

```
FAutomationWorkerImageComparisonResults::FAutomationWorkerImageComparisonResults(FGuid InInstanceId=FGuid{})
```

AST · строки 766–773

```
767 Инициализирует — : FAutomationWorkerMessageBase{InInstanceId} , bNew(false) , bSimilar(false) , MaxLocalDifference(0.0) , GlobalDifference(0.0)
772 Пустое тело функции.
```

<a id="sym-1184846"></a>

## FAutomationWorkerImageComparisonResults::FAutomationWorkerImageComparisonResults

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 775 · function

```
FAutomationWorkerImageComparisonResults::FAutomationWorkerImageComparisonResults(FGuid InInstanceId,FGuid InUniqueId,const FString & InScreenshotPath,bool InIsNew,bool InAreSimilar,double InMaxLocalDifference,double InGlobalDifference,const FString & InErrorMessage,const FString & InIncomingFilePath,const FString & InReportComparisonFilePath,const FString & InReportApprovedFilePath,const FString & InReportIncomingFilePath)
```

AST · строки 775–802

```
789 Инициализирует — : FAutomationWorkerMessageBase{ InInstanceId } , UniqueId(InUniqueId) , ScreenshotPath(InScreenshotPath) , bNew(InIsNew) , bSimilar(InAreSimilar) , MaxLocalDifference(InMaxLocalDifference) , GlobalDifference(InGlobalDifference) , ErrorMessage(InErrorMessage) , IncomingFilePath(InIncomingFilePath) , ReportComparisonFilePath(InReportComparisonFilePath) , ReportApprovedFilePath(InReportApprovedFilePath) , ReportIncomingFilePath(InReportIncomingFilePath)
801 Пустое тело функции.
```

<a id="sym-1184847"></a>

## FAutomationWorkerTestDataRequest::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 850 · prototype

```
FAutomationWorkerTestDataRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184848"></a>

## FAutomationWorkerTestDataResponse::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 879 · prototype

```
FAutomationWorkerTestDataResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184849"></a>

## FAutomationWorkerPerformanceDataRequest::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 895 · prototype

```
FAutomationWorkerPerformanceDataRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184850"></a>

## FAutomationWorkerPerformanceDataResponse::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 920 · prototype

```
FAutomationWorkerPerformanceDataResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184851"></a>

## FAutomationWorkerTelemetryItem::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 937 · prototype

```
FAutomationWorkerTelemetryItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184852"></a>

## FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 951 · function

```
FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem()
```

AST · строки 951–951

```
951 Инициализирует — : Measurement(0.0)
951 Пустое тело функции.
```

<a id="sym-1184853"></a>

## FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 953 · function

```
FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem(FString & InDataPoint,double InMeasurement,FString & InContext)
```

AST · строки 953–958

```
954 Инициализирует — : DataPoint(InDataPoint) , Measurement(InMeasurement) , Context(InContext)
957 Пустое тело функции.
```

<a id="sym-1184854"></a>

## FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 960 · function

```
FAutomationWorkerTelemetryItem::FAutomationWorkerTelemetryItem(const FAutomationTelemetryData & InItem)
```

AST · строки 960–965

```
961 Инициализирует — : DataPoint(InItem.DataPoint) , Measurement(InItem.Measurement) , Context(InItem.Context)
964 Пустое тело функции.
```

<a id="sym-1184855"></a>

## FAutomationWorkerTelemetryData::GENERATED_USTRUCT_BODY

Source/Runtime/AutomationMessages/Public/AutomationWorkerMessages.h, строка 974 · prototype

```
FAutomationWorkerTelemetryData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1184856"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationTestExcludelist,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1184857"></a>

## __anon0812ac0a0111::SortExcludelist

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 24 · function

```
void __anon0812ac0a0111::SortExcludelist(TMap<FString,FAutomationTestExcludelistEntry> & List)
```

AST · строки 24–32

```
28 Вызывает List.KeySort([](const FString& A, const FString& B) { return A < B; })
```

<a id="sym-1184858"></a>

## __anon0812ac0a0111::SortExcludelist::__anon0812ac0a0202

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 29 · function

```
__anon0812ac0a0111::SortExcludelist::__anon0812ac0a0202(const FString& A, const FString& B)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Возвращает A < B
```

<a id="sym-1184859"></a>

## __anon0812ac0a0111::SortExcludelist

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 34 · function

```
void __anon0812ac0a0111::SortExcludelist(TArray<FAutomationTestExcludelistEntry> & List)
```

AST · строки 34–42

```
38 Вызывает List.Sort([](const FAutomationTestExcludelistEntry& A, const FAutomationTestExcludelistEntry& B) { return A.FullTestName < B.FullTestName; })
```

<a id="sym-1184860"></a>

## __anon0812ac0a0111::SortExcludelist::__anon0812ac0a0302

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 39 · function

```
__anon0812ac0a0111::SortExcludelist::__anon0812ac0a0302(const FAutomationTestExcludelistEntry& A, const FAutomationTestExcludelistEntry& B)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает A.FullTestName < B.FullTestName
```

<a id="sym-1184861"></a>

## FAutomationTestExcludeOptions::UpdateReason

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 49 · function

```
void FAutomationTestExcludeOptions::UpdateReason(const FString & BeautifiedReason,const FString & TaskTrackerTicketId)
```

AST · строки 49–82

```
51 Если (TaskTrackerTicketId.IsEmpty())
53   Записывает в Reason значение FName(BeautifiedReason)
55 Иначе
57   Объявляет — static const UAutomationTestExcludelist* Excludelist = UAutomationTestExcludelist::Get();
58   Вызывает check(nullptr != Excludelist)
60   Объявляет — FString FullTicketString = Excludelist->GetTaskTrackerTicketTag() + TEXT(" ") + TaskTrackerTicketId;
62   Если (BeautifiedReason.IsEmpty())
64     Записывает в Reason значение FName(FullTicketString)
66   Иначе
68     Объявляет — const bool LastSymbolIsSpaceOrPunct = ( TChar<FString::ElementType>::IsWhitespace(BeautifiedReason[BeautifiedReason.Len() - 1]) || TChar<FString::ElementType>::IsPunct(BeautifiedReason[BeautifiedReason.Len() - 1]) );
74     Если (!LastSymbolIsSpaceOrPunct)
76       Записывает в FullTicketString значение TEXT(" ") + FullTicketString
79     Записывает в Reason значение FName(BeautifiedReason + FullTicketString)
```

<a id="sym-1184862"></a>

## FAutomationTestExcludelistEntry::Finalize

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 85 · function

```
void FAutomationTestExcludelistEntry::Finalize()
```

AST · строки 85–110

```
87 Если (!IsEmpty())
89   Завершает вызов без значения
92 Объявляет — FString TestStr = Test.ToString().TrimStartAndEnd();
94 Объявляет — bool IsFunctionalTest = TestStr.StartsWith(FunctionalTestsPreFix);
97 Объявляет — FString MapStr = Map.ToString().TrimStartAndEnd();
98 Если (MapStr.StartsWith(TEXT("/")) && !IsFunctionalTest)
100   Записывает в TestStr значение FunctionalTestsPreFix + MapStr + TEXT(".") + TestStr
101   Записывает в IsFunctionalTest значение true
104 Если (IsFunctionalTest)
106   Записывает в TestStr значение TestStr.Replace(TEXT("./Game/"), TEXT(".")).Replace(TEXT("/"), TEXT("."))
109 Записывает в FullTestName значение TestStr.ToLower()
```

<a id="sym-1184863"></a>

## FAutomationTestExcludelistEntry::GetStringForHash

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 112 · function

```
FString FAutomationTestExcludelistEntry::GetStringForHash() const
```

AST · строки 112–115

```
114 Возвращает FullTestName + Reason.ToString() + SetToString(RHIs) + (Warn? TEXT("1") : TEXT("0"))
```

<a id="sym-1184864"></a>

## UAutomationTestExcludelist::Get

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 117 · function

```
UAutomationTestExcludelist * UAutomationTestExcludelist::Get()
```

AST · строки 117–126

```
119 Объявляет — UAutomationTestExcludelist* Obj = GetMutableDefault<UAutomationTestExcludelist>();
120 Если (!Obj->DefaultConfig)
122   Вызывает Obj->Initialize()
125 Возвращает Obj
```

<a id="sym-1184865"></a>

## UAutomationTestExcludelist::Initialize

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 128 · function

```
void UAutomationTestExcludelist::Initialize()
```

AST · строки 128–140

```
130 Записывает в DefaultConfig значение GetMutableDefault<UAutomationTestExcludelistConfig>()
131 Вызывает check(nullptr != DefaultConfig)
133 Если (PlatformConfigs.IsEmpty())
135   Вызывает LoadPlatformConfigs()
136   Вызывает PopulateEntries()
139 Вызывает DefaultConfig->LoadTaskTrackerProperties()
```

<a id="sym-1184866"></a>

## UAutomationTestExcludelist::LoadPlatformConfigs

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 142 · function

```
void UAutomationTestExcludelist::LoadPlatformConfigs()
```

AST · строки 142–150

```
144 Вызывает PlatformConfigs.Empty()
146 Перебор — for (auto* PlatformSettings : AutomationTestPlatform::GetAllPlatformsSettings(UAutomationTestExcludelistConfig::StaticClass()))
148   Вызывает PlatformConfigs.Emplace(PlatformSettings->GetPlatformName(), CastChecked<UAutomationTestExcludelistConfig>(PlatformSettings))
```

<a id="sym-1184867"></a>

## UAutomationTestExcludelist::PopulateEntries

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 152 · function

```
void UAutomationTestExcludelist::PopulateEntries()
```

AST · строки 152–187

```
154 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
155 Вызывает Entries.Empty()
158 Перебор — for (const FAutomationTestExcludelistEntry& Entry : DefaultConfig->GetEntries())
160   Вызывает Entries.Emplace(Entry.FullTestName, Entry)
163 Перебор — for (auto& Config : PlatformConfigs)
165   Перебор — for (const FAutomationTestExcludelistEntry& PlatformEntry : Config.Value->GetEntries())
167     Если (FAutomationTestExcludelistEntry* Entry = Entries.Find(PlatformEntry.FullTestName))
169       Если (Entry->Platforms.IsEmpty())
171         Переходит к следующей итерации — continue;
174       Вызывает Entry->Platforms.Add(Config.Key)
175       Вызывает Entry->RHIs.Append(PlatformEntry.RHIs)
177     Иначе
179       Вызывает Entries.Emplace( PlatformEntry.FullTestName, PlatformEntry ).Platforms.Add(Config.Key)
186 Вызывает SortExcludelist(Entries)
```

<a id="sym-1184868"></a>

## UAutomationTestExcludelist::AddToExcludeTest

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 189 · function

```
void UAutomationTestExcludelist::AddToExcludeTest(const FString & TestName,const FAutomationTestExcludelistEntry & ExcludelistEntry)
```

AST · строки 189–200

```
191 Объявляет — auto NewEntry = FAutomationTestExcludelistEntry(ExcludelistEntry);
192 Записывает в NewEntry.Test значение *(TestName.TrimStartAndEnd())
193 Если (!NewEntry.Map.IsNone())
195   Записывает в NewEntry.Map значение TEXT("")
197 Вызывает NewEntry.Finalize()
198 Вызывает Entries.Emplace(NewEntry.FullTestName, NewEntry)
199 Вызывает SortExcludelist(Entries)
```

<a id="sym-1184869"></a>

## UAutomationTestExcludelist::RemoveFromExcludeTest

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 202 · function

```
void UAutomationTestExcludelist::RemoveFromExcludeTest(const FString & TestName)
```

AST · строки 202–209

```
204 Если (TestName.IsEmpty())
205   Завершает вызов без значения
207 Вызывает Entries.Remove(TestName.TrimStartAndEnd().ToLower())
208 Вызывает SortExcludelist(Entries)
```

<a id="sym-1184870"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 211 · function

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName) const
```

AST · строки 211–216

```
213 Объявляет — static const FName None;
214 Объявляет — static const TSet<FName> EmptySet;
215 Возвращает IsTestExcluded(TestName, None, EmptySet, nullptr, nullptr)
```

<a id="sym-1184871"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 218 · function

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName,const TSet<FName> & RHI,FName * OutReason,bool * OutWarn) const
```

AST · строки 218–221

```
220 Возвращает IsTestExcluded(TestName, FPlatformProperties::IniPlatformName(), RHI, OutReason, OutWarn)
```

<a id="sym-1184872"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 223 · function

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName,const FName & Platform,const TSet<FName> & RHI,FName * OutReason,bool * OutWarn) const
```

AST · строки 223–241

```
225 Если (const auto Entry = GetExcludeTestEntry(TestName, Platform, RHI))
227   Если (OutReason != nullptr)
229     Записывает в *OutReason значение Entry->Reason
232   Если (OutWarn != nullptr)
234     Записывает в *OutWarn значение Entry->Warn
237   Возвращает true
240 Возвращает false
```

<a id="sym-1184873"></a>

## UAutomationTestExcludelist::GetConfigFilename

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 243 · function

```
FString UAutomationTestExcludelist::GetConfigFilename() const
```

Возвращает результат DefaultConfig->GetConfigFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает DefaultConfig->GetConfigFilename()
```

<a id="sym-1184874"></a>

## UAutomationTestExcludelist::GetConfigFilenameForEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 248 · function

```
FString UAutomationTestExcludelist::GetConfigFilenameForEntry(const FAutomationTestExcludelistEntry & Entry) const
```

AST · строки 248–251

```
250 Возвращает GetConfigFilenameForEntry(Entry, FPlatformProperties::IniPlatformName())
```

<a id="sym-1184875"></a>

## UAutomationTestExcludelist::GetConfigFilenameForEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 253 · function

```
FString UAutomationTestExcludelist::GetConfigFilenameForEntry(const FAutomationTestExcludelistEntry & Entry,const FName & PlatformName) const
```

AST · строки 253–274

```
255 Если (Entry.Platforms.IsEmpty())
257   Возвращает DefaultConfig->GetConfigFilename()
261 Если (const TObjectPtr<UAutomationTestExcludelistConfig>* ConfigPtr = PlatformConfigs.Find(PlatformName))
263   Возвращает (*ConfigPtr)->GetConfigFilename()
267 Объявляет — FName FirstItem = *Entry.Platforms.FindArbitraryElement();
268 Если (const TObjectPtr<UAutomationTestExcludelistConfig>* ConfigPtr = PlatformConfigs.Find(FirstItem))
270   Возвращает (*ConfigPtr)->GetConfigFilename()
273 Возвращает TEXT("")
```

<a id="sym-1184876"></a>

## UAutomationTestExcludelist::GetTaskTrackerURLBase

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 276 · function

```
FString UAutomationTestExcludelist::GetTaskTrackerURLBase() const
```

Возвращает результат DefaultConfig->GetTaskTrackerURLBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает DefaultConfig->GetTaskTrackerURLBase()
```

<a id="sym-1184877"></a>

## UAutomationTestExcludelist::GetConfigTaskTrackerHashtag

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 281 · function

```
FString UAutomationTestExcludelist::GetConfigTaskTrackerHashtag() const
```

Возвращает результат DefaultConfig->GetTaskTrackerURLHashtag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает DefaultConfig->GetTaskTrackerURLHashtag()
```

<a id="sym-1184878"></a>

## UAutomationTestExcludelist::GetBeautifiedTaskTrackerTicketTagSuffix

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 286 · function

```
FString UAutomationTestExcludelist::GetBeautifiedTaskTrackerTicketTagSuffix() const
```

AST · строки 286–299

```
288 Объявляет — static const FString DefaultTaskTrackerTagSuffix = "unknown";
290 Объявляет — FString TaskTrackerTicketTagSuffix = DefaultConfig->GetTaskTrackerURLHashtag();
291 Вызывает TaskTrackerTicketTagSuffix.TrimStartAndEndInline()
293 Если (TaskTrackerTicketTagSuffix.IsEmpty())
295   Записывает в TaskTrackerTicketTagSuffix значение DefaultTaskTrackerTagSuffix
298 Возвращает TaskTrackerTicketTagSuffix
```

<a id="sym-1184879"></a>

## UAutomationTestExcludelist::GetTaskTrackerName

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 301 · function

```
FString UAutomationTestExcludelist::GetTaskTrackerName() const
```

AST · строки 301–309

```
303 Объявляет — FString TaskTrackerName = GetBeautifiedTaskTrackerTicketTagSuffix();
306 Записывает в TaskTrackerName[0] значение TChar<FString::ElementType>::ToUpper(TaskTrackerName[0])
308 Возвращает TaskTrackerName
```

<a id="sym-1184880"></a>

## UAutomationTestExcludelist::GetTaskTrackerTicketTag

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 311 · function

```
FString UAutomationTestExcludelist::GetTaskTrackerTicketTag() const
```

AST · строки 311–314

```
313 Возвращает (TEXT("#") + GetBeautifiedTaskTrackerTicketTagSuffix())
```

<a id="sym-1184881"></a>

## UAutomationTestExcludelist::SaveToConfigs

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 316 · function

```
void UAutomationTestExcludelist::SaveToConfigs()
```

AST · строки 316–362

```
319 Вызывает DefaultConfig->Reset()
320 Перебор — for (auto& Config : PlatformConfigs)
322   Вызывает Config.Value->Reset()
326 Перебор — for (auto& EntryPair : Entries)
328   Если (EntryPair.Value.Platforms.IsEmpty())
330     Вызывает DefaultConfig->AddEntry(EntryPair.Value)
332   Иначе
334     Объявляет — FAutomationTestExcludelistEntry PlatformEntry = EntryPair.Value;
335     Перебор — for (const FName& PlatformName : EntryPair.Value.Platforms)
337       Если (!EntryPair.Value.RHIs.IsEmpty())
340         Записывает в PlatformEntry.RHIs значение EntryPair.Value.RHIs.Intersect(FAutomationTestExcludeOptions::GetPlatformRHIOptionNamesFromSettings(PlatformName))
342       Если (TObjectPtr<UAutomationTestExcludelistConfig>* ConfigPtr = PlatformConfigs.Find(PlatformName))
344         Вызывает (*ConfigPtr)->AddEntry(PlatformEntry)
346       Иначе
348         Объявляет — UAutomationTestExcludelistConfig* Config = CastChecked<UAutomationTestExcludelistConfig>(UAutomationTestPlatformSettings::Create(UAutomationTestExcludelistConfig::StaticClass(), PlatformName.ToString()));
349         Вызывает Config->AddEntry(PlatformEntry)
350         Вызывает PlatformConfigs.Emplace(PlatformName, Config)
357 Вызывает DefaultConfig->SaveConfig()
358 Перебор — for (auto& Config : PlatformConfigs)
360   Вызывает Config.Value->SaveConfig()
```

<a id="sym-1184882"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 364 · function

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName) const
```

AST · строки 364–369

```
366 Объявляет — static const FName None;
367 Объявляет — static const TSet<FName> EmptySet;
368 Возвращает GetExcludeTestEntry(TestName, None, EmptySet)
```

<a id="sym-1184883"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 371 · function

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName,const TSet<FName> & RHI) const
```

AST · строки 371–374

```
373 Возвращает GetExcludeTestEntry(TestName, FPlatformProperties::IniPlatformName(), RHI)
```

<a id="sym-1184884"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 376 · function

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName,const FName & Platform,const TSet<FName> & RHI) const
```

AST · строки 376–415

```
378 Если (TestName.IsEmpty())
379   Возвращает nullptr
381 Объявляет — const FString NameToCompare = TestName.TrimStartAndEnd().ToLower();
383 Объявляет — const FAutomationTestExcludelistEntry* OutEntry = nullptr;
385 Перебор — for (auto& EntryPair : Entries)
387   Если (NameToCompare.StartsWith(EntryPair.Key))
389     Если (NameToCompare.Len() == EntryPair.Key.Len() || NameToCompare.Mid(EntryPair.Key.Len(), 1) == TEXT("."))
391       Если (!Platform.IsNone() && !EntryPair.Value.Platforms.IsEmpty() && !EntryPair.Value.Platforms.Contains(Platform))
393         Переходит к следующей итерации — continue;
396       Если (EntryPair.Value.RHIs.IsEmpty())
398         Возвращает &EntryPair.Value
400       Если (RHI.IsEmpty())
402         Записывает в OutEntry значение &EntryPair.Value
403         Переходит к следующей итерации — continue;
405       Объявляет — const int8 IntersectNum = RHI.Intersect(EntryPair.Value.RHIs).Num();
406       Если (IntersectNum > 0 && IntersectNum == EntryPair.Value.NumRHIType())
408         Возвращает &EntryPair.Value
414 Возвращает OutEntry
```

<a id="sym-1184885"></a>

## UAutomationTestExcludelistConfig::InitializeSettingsDefault

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 417 · function

```
void UAutomationTestExcludelistConfig::InitializeSettingsDefault()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает Reset()
```

<a id="sym-1184886"></a>

## UAutomationTestExcludelistConfig::Reset

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 422 · function

```
void UAutomationTestExcludelistConfig::Reset()
```

AST · строки 422–426

```
424 Вызывает ExcludeTest.Empty()
425 Записывает в EntriesHash значение FSHAHash()
```

<a id="sym-1184887"></a>

## UAutomationTestExcludelistConfig::AddEntry

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 428 · function

```
void UAutomationTestExcludelistConfig::AddEntry(const FAutomationTestExcludelistEntry & Entry)
```

AST · строки 428–432

```
430 Вызывает ExcludeTest.Add(Entry)
431 Вызывает UpdateHash(Entry)
```

<a id="sym-1184888"></a>

## UAutomationTestExcludelistConfig::UpdateHash

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 434 · function

```
void UAutomationTestExcludelistConfig::UpdateHash(const FAutomationTestExcludelistEntry & Entry)
```

AST · строки 434–442

```
436 Вызывает check(!Entry.IsEmpty())
437 Объявляет — FSHA1 SHA;
438 Вызывает SHA.Update((const uint8*)&EntriesHash, sizeof(EntriesHash))
439 Объявляет — FString EntryString = Entry.GetStringForHash();
440 Вызывает SHA.UpdateWithString(*EntryString, EntryString.Len())
441 Записывает в EntriesHash значение SHA.Finalize()
```

<a id="sym-1184889"></a>

## UAutomationTestExcludelistConfig::GetEntries

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 444 · function

```
const TArray<FAutomationTestExcludelistEntry> & UAutomationTestExcludelistConfig::GetEntries() const
```

Границы Ctags · строки 444–447

```
446 Возвращает ExcludeTest
```

<a id="sym-1184890"></a>

## UAutomationTestExcludelistConfig::PostInitProperties

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 449 · function

```
void UAutomationTestExcludelistConfig::PostInitProperties()
```

AST · строки 449–465

```
451 Вызывает Super::PostInitProperties()
453 Перебор — for (auto& Entry : ExcludeTest)
455   Вызывает Entry.Finalize()
457 Вызывает SortExcludelist(ExcludeTest)
459 Перебор — for (auto& Entry : ExcludeTest)
461   Вызывает UpdateHash(Entry)
464 Записывает в SavedEntriesHash значение EntriesHash
```

<a id="sym-1184891"></a>

## CheckOutOrAddFile

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 468 · function

```
bool CheckOutOrAddFile(const FString & InFileToCheckOut)
```

AST · строки 468–549

```
470 Объявляет — bool bSuccessfullyCheckedOutOrAddedFile = false;
471 Если (ISourceControlModule::Get().IsEnabled())
473   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
474   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(InFileToCheckOut, EStateCacheUsage::Use);
476   Объявляет — TArray<FString> FilesToBeCheckedOut;
477   Вызывает FilesToBeCheckedOut.Add(InFileToCheckOut)
479   Если (SourceControlState.IsValid())
481     Если (SourceControlState->IsSourceControlled())
483       Если (SourceControlState->IsDeleted())
485         Вызывает UE_LOGF(LogAutomationTestExcludelist, Error, "The configuration file is marked for deletion.")
487       Иначе
487         Если (SourceControlState->CanCheckout() || SourceControlState->IsCheckedOutOther() || FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*InFileToCheckOut))
489           Объявляет — ECommandResult::Type CommandResult = SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToBeCheckedOut);
490           Если (CommandResult == ECommandResult::Failed)
492             Вызывает UE_LOGF(LogAutomationTestExcludelist, Error, "Failed to check out the configuration file.")
494           Иначе
494             Если (CommandResult == ECommandResult::Cancelled)
496               Вызывает UE_LOGF(LogAutomationTestExcludelist, Warning, "Checkout was cancelled.")
498             Иначе
500               Записывает в bSuccessfullyCheckedOutOrAddedFile значение true
503         Иначе
503           Если (SourceControlState->CanAdd() || SourceControlState->IsUnknown())
505             Объявляет — ECommandResult::Type CommandResult = SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToBeCheckedOut);
506             Если (CommandResult == ECommandResult::Failed)
508               Вызывает UE_LOGF(LogAutomationTestExcludelist, Error, "Failed to mark for add the configuration file.")
510             Иначе
510               Если (CommandResult == ECommandResult::Cancelled)
512                 Вызывает UE_LOGF(LogAutomationTestExcludelist, Warning, "Mark for add was cancelled.")
514               Иначе
516                 Записывает в bSuccessfullyCheckedOutOrAddedFile значение true
519           Иначе
519             Если (SourceControlState->IsAdded())
521               Записывает в bSuccessfullyCheckedOutOrAddedFile значение true
524     Иначе
524       Если (!SourceControlState->IsUnknown())
526         Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*InFileToCheckOut))
528           Возвращает true
531         Объявляет — ECommandResult::Type CommandResult = SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToBeCheckedOut);
533         Если (CommandResult == ECommandResult::Failed)
535           Вызывает UE_LOGF(LogAutomationTestExcludelist, Error, "Failed to check out the configuration file.")
537         Иначе
537           Если (CommandResult == ECommandResult::Cancelled)
539             Вызывает UE_LOGF(LogAutomationTestExcludelist, Warning, "Checkout was cancelled..")
541           Иначе
543             Записывает в bSuccessfullyCheckedOutOrAddedFile значение true
548 Возвращает bSuccessfullyCheckedOutOrAddedFile
```

<a id="sym-1184892"></a>

## MakeWritable

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 551 · function

```
bool MakeWritable(const FString & InFileToMakeWritable)
```

AST · строки 551–559

```
553 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*InFileToMakeWritable))
555   Возвращает true
558 Возвращает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*InFileToMakeWritable, false)
```

<a id="sym-1184893"></a>

## UAutomationTestExcludelistConfig::SaveConfig

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 562 · function

```
void UAutomationTestExcludelistConfig::SaveConfig()
```

AST с фрагментами · строки 562–602

```
565 Если (SavedEntriesHash == EntriesHash)
567   Завершает вызов без значения
570 Ветка препроцессора — #if WITH_EDITOR
571   Объявляет — FString ConfigFilename = GetConfigFilename();
572   Объявляет — bool bIsFileExists = FPlatformFileManager::Get().GetPlatformFile().FileExists(*ConfigFilename);
573   Объявляет — bool bIsWritable = bIsFileExists && !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*ConfigFilename);
574   Если (bIsFileExists && !bIsWritable)
576     Записывает в bIsWritable значение CheckOutOrAddFile(ConfigFilename)
577     Если (!bIsWritable)
579       Вызывает UE_LOGF(LogAutomationTestExcludelist, Warning, "Config file '%ls' is readonly and could not be checked out. File will be marked writable.", *ConfigFilename)
580       Записывает в bIsWritable значение MakeWritable(ConfigFilename)
584   Если (bIsFileExists && !bIsWritable)
586     Вызывает UE_LOGF(LogAutomationTestExcludelist, Error, "Failed to make the configuration file '%ls' writable.", *ConfigFilename)
588   Фрагмент с неоднозначным синтаксисом — else
591 Если (UObject::TryUpdateDefaultConfigFile())
593   Записывает в SavedEntriesHash значение EntriesHash
594   Ветка препроцессора — #if WITH_EDITOR
595     Если (!bIsFileExists)
597       Вызывает CheckOutOrAddFile(ConfigFilename)
```

<a id="sym-1184894"></a>

## UAutomationTestExcludelistConfig::LoadTaskTrackerProperties

Source/Runtime/AutomationTest/Private/AutomationTestExcludelist.cpp, строка 604 · function

```
void UAutomationTestExcludelistConfig::LoadTaskTrackerProperties()
```

AST · строки 604–608

```
606 Вызывает GConfig->GetString(*GetSectionName(), *TicketTrackerURLHashtagPropertyName, TaskTrackerURLHashtag, GEngineIni)
607 Вызывает GConfig->GetString(*GetSectionName(), *TicketTrackerURLBasePropertyName, TaskTrackerURLBase, GEngineIni)
```

<a id="sym-1184895"></a>

## FAutomationTestModule::StartupModule

Source/Runtime/AutomationTest/Private/AutomationTestModule.cpp, строка 20 · function

```
void FAutomationTestModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1184896"></a>

## FAutomationTestModule::ShutdownModule

Source/Runtime/AutomationTest/Private/AutomationTestModule.cpp, строка 21 · function

```
void FAutomationTestModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1184897"></a>

## FAutomationTestModule::SupportsDynamicReloading

Source/Runtime/AutomationTest/Private/AutomationTestModule.cpp, строка 23 · function

```
bool FAutomationTestModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1184898"></a>

## IMPLEMENT_MODULE

Source/Runtime/AutomationTest/Private/AutomationTestModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FAutomationTestModule,AutomationTest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1184899"></a>

## AutomationTestPlatform::GetAllAvailablePlatformNames

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 16 · function

```
const TSet<FName> & AutomationTestPlatform::GetAllAvailablePlatformNames()
```

Границы Ctags · строки 16–46

```
18 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
19 Объявляет — static TSet<FName> NameSet;
20 Если (NameSet.IsEmpty())
22   Ветка препроцессора — #if WITH_EDITOR
23     Объявляет — FName TargetPlatformName;
24     Объявляет — const TMap<FName, FDataDrivenPlatformInfo>& PlatformInfos{ FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos() };
25     Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& PlatformInfosMapItem : PlatformInfos)
27       Записывает в TargetPlatformName значение PlatformInfosMapItem.Key
28       Если (TargetPlatformName.IsNone() || FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI(TargetPlatformName))
30         Переходит к следующей итерации — continue;
32       Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = PlatformInfosMapItem.Value;
33       Если (PlatformInfo.bIsFakePlatform || (!PlatformInfo.bEnabledForUse))
35         Переходит к следующей итерации — continue;
37       Вызывает NameSet.Add(TargetPlatformName)
39     Вызывает NameSet.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
40     Ветка препроцессора — #else
41       Вызывает NameSet.Add(FPlatformProperties::IniPlatformName())
45 Возвращает NameSet
```

<a id="sym-1184900"></a>

## AutomationTestPlatform::GetAllAvailablePlatformNames::__anon2c7634690102

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 39 · function

```
AutomationTestPlatform::GetAllAvailablePlatformNames::__anon2c7634690102(const FName& A, const FName& B)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1184901"></a>

## AutomationTestPlatform::GetAllPlatformsSettings

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 48 · function

```
TArray<UAutomationTestPlatformSettings * > & AutomationTestPlatform::GetAllPlatformsSettings(TSubclassOf<UAutomationTestPlatformSettings> SettingsClass)
```

Границы Ctags · строки 48–72

```
50 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
51 Объявляет — static TMap<FString, TArray<UAutomationTestPlatformSettings*>> Settings;
52 Объявляет — const FString SettingsName = SettingsClass->GetName();
54 Если (!Settings.Contains(SettingsName))
56   Объявляет — const TSet<FName> Platforms = GetAllAvailablePlatformNames();
57   Объявляет — TArray<UAutomationTestPlatformSettings*> PlatformCollection;
59   Перебор — for (const FName& PlatformName : Platforms)
61     Объявляет — UAutomationTestPlatformSettings* Config = UAutomationTestPlatformSettings::Create(SettingsClass, PlatformName.ToString());
62     Вызывает check(Config != nullptr)
63     Вызывает Config->LoadConfig()
64     Вызывает Config->AddToRoot()
65     Вызывает PlatformCollection.Add(Config)
68   Вызывает Settings.Emplace(SettingsName, PlatformCollection)
71 Возвращает *Settings.Find(SettingsName)
```

<a id="sym-1184902"></a>

## UAutomationTestPlatformSettings::Create

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 75 · function

```
UAutomationTestPlatformSettings * UAutomationTestPlatformSettings::Create(TSubclassOf<UAutomationTestPlatformSettings> SettingsClass,const FString InPlatformName)
```

AST · строки 75–82

```
77 Объявляет — const FString PlatformConfigsName = SettingsClass->GetName() + TEXT("_") + InPlatformName;
78 Объявляет — UAutomationTestPlatformSettings* Config = NewObject<UAutomationTestPlatformSettings>(GetTransientPackage(), SettingsClass, FName(*PlatformConfigsName));
79 Записывает в Config->PlatformName значение InPlatformName
80 Вызывает Config->InitializeSettingsDefault()
81 Возвращает Config
```

<a id="sym-1184903"></a>

## UAutomationTestPlatformSettings::OverrideConfigSection

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 84 · function

```
void UAutomationTestPlatformSettings::OverrideConfigSection(FString & SectionName)
```

AST · строки 84–92

```
86 Записывает в SectionName значение GetSectionName()
87 Если (!PlatformName.IsEmpty())
89   Обновляет SectionName операцией += с TEXT(":")
90   Обновляет SectionName операцией += с PlatformName
```

<a id="sym-1184904"></a>

## UAutomationTestPlatformSettings::GetConfigOverridePlatform

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 94 · function

```
const TCHAR * UAutomationTestPlatformSettings::GetConfigOverridePlatform() const
```

AST · строки 94–97

```
96 Возвращает PlatformName.IsEmpty() ? nullptr : *PlatformName
```

<a id="sym-1184905"></a>

## UAutomationTestPlatformSettings::GetConfigFilename

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 99 · function

```
FString UAutomationTestPlatformSettings::GetConfigFilename() const
```

Возвращает результат UObject::GetDefaultConfigFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает UObject::GetDefaultConfigFilename()
```

<a id="sym-1184906"></a>

## UAutomationTestPlatformSettings::GetPlatformName

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 104 · function

```
const FString & UAutomationTestPlatformSettings::GetPlatformName() const
```

Границы Ctags · строки 104–107

```
106 Возвращает PlatformName
```

<a id="sym-1184907"></a>

## UAutomationTestPlatformSettings::LoadConfig

Source/Runtime/AutomationTest/Private/AutomationTestPlatform.cpp, строка 109 · function

```
void UAutomationTestPlatformSettings::LoadConfig()
```

AST · строки 109–113

```
111 Вызывает UObject::LoadConfig(GetClass())
112 Вызывает PostInitProperties()
```

<a id="sym-1184908"></a>

## AutomationStateToString

Source/Runtime/AutomationTest/Public/AutomationState.h, строка 24 · function

```
const FString AutomationStateToString(EAutomationState InValue)
```

AST · строки 24–27

```
26 Возвращает UEnum::GetDisplayValueAsText(InValue).ToString()
```

<a id="sym-1184909"></a>

## LexToString

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 21 · function

```
FString LexToString(ETEST_RHI_Options Option)
```

AST · строки 21–32

```
23 Выбор ветви — switch (Option)
25   Ветка ETEST_RHI_Options::DirectX11
25     Возвращает TEXT("DirectX 11")
26   Ветка ETEST_RHI_Options::DirectX12
26     Возвращает TEXT("DirectX 12")
27   Ветка ETEST_RHI_Options::Vulkan
27     Возвращает TEXT("Vulkan")
28   Ветка ETEST_RHI_Options::Metal
28     Возвращает TEXT("Metal")
29   Ветка ETEST_RHI_Options::Null
29     Возвращает TEXT("Null")
30   Ветка default
30     Возвращает TEXT("Unknown")
```

<a id="sym-1184910"></a>

## LexToString

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 41 · function

```
FString LexToString(ETEST_RHI_FeatureLevel_Options Option)
```

AST · строки 41–49

```
43 Выбор ветви — switch (Option)
45   Ветка ETEST_RHI_FeatureLevel_Options::SM5
45     Возвращает TEXT("SM5")
46   Ветка ETEST_RHI_FeatureLevel_Options::SM6
46     Возвращает TEXT("SM6")
47   Ветка default
47     Возвращает TEXT("Unknown")
```

<a id="sym-1184911"></a>

## SetToString

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 51 · function

```
FString SetToString(const TSet<FName> & Set)
```

AST · строки 51–66

```
53 Если (Set.IsEmpty())
55   Возвращает TEXT("")
58 Объявляет — TArray<FString> List;
59 Перебор — for (auto& Item : Set)
61   Вызывает List.Add(Item.ToString())
63 Вызывает List.Sort()
65 Возвращает FString::Join(List, TEXT(", "))
```

<a id="sym-1184912"></a>

## SetToShortString

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 68 · function

```
FString SetToShortString(const TSet<FName> & Set)
```

AST · строки 68–87

```
70 Если (Set.IsEmpty())
72   Возвращает TEXT("")
75 Объявляет — TArray<FString> List;
76 Перебор — for (auto& Item : Set)
78   Вызывает List.Add(Item.ToString())
80 Если (List.Num() == 1)
82   Возвращает List[0]
84 Вызывает List.Sort()
86 Возвращает List[0] + TEXT("+")
```

<a id="sym-1184913"></a>

## UAutomationTestExcludelistSettings::InitializeSettingsDefault

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 100 · function

```
void UAutomationTestExcludelistSettings::InitializeSettingsDefault()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1184914"></a>

## UAutomationTestExcludelistSettings::GetSectionName

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 101 · function

```
FString UAutomationTestExcludelistSettings::GetSectionName()
```

Возвращает результат TEXT с аргументами "AutomationTestExcludelistSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает TEXT("AutomationTestExcludelistSettings")
```

<a id="sym-1184915"></a>

## FAutomationTestExcludeOptions::GetAllRHIOptionNames

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 111 · function

```
const TSet<FName> & FAutomationTestExcludeOptions::GetAllRHIOptionNames()
```

Границы Ctags · строки 111–129

```
113 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
114 Объявляет — static TSet<FName> NameSet;
115 Если (NameSet.IsEmpty())
117   Если (std::is_same_v<EnumType, ETEST_RHI_Options> || std::is_same_v<EnumType, ETEST_RHI_FeatureLevel_Options>)
119     Объявляет — UEnum* Enum = StaticEnum<EnumType>();
120     Объявляет — int32 Num_Flags = Enum->NumEnums() - 1;
121     Цикл — for (int32 i = 0; i < Num_Flags; i++)
123       Вызывает NameSet.Add(*LexToString((EnumType)Enum->GetValueByIndex(i)))
128 Возвращает NameSet
```

<a id="sym-1184916"></a>

## FAutomationTestExcludeOptions::GetAllRHIOptionNamesFromSettings

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 131 · function

```
const TSet<FName> & FAutomationTestExcludeOptions::GetAllRHIOptionNamesFromSettings()
```

Границы Ctags · строки 131–145

```
133 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
134 Объявляет — static TSet<FName> NameSet;
135 Если (NameSet.IsEmpty())
137   Перебор — for (auto Settings : AutomationTestPlatform::GetAllPlatformsSettings(UAutomationTestExcludelistSettings::StaticClass()))
139     Вызывает NameSet.Append(CastChecked<UAutomationTestExcludelistSettings>(Settings)->SupportedRHIs)
141   Вызывает NameSet.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
144 Возвращает NameSet
```

<a id="sym-1184917"></a>

## FAutomationTestExcludeOptions::GetAllRHIOptionNamesFromSettings::__anon8cfd6dd30102

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 141 · function

```
FAutomationTestExcludeOptions::GetAllRHIOptionNamesFromSettings::__anon8cfd6dd30102(const FName& A, const FName& B)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1184918"></a>

## FAutomationTestExcludeOptions::GetPlatformRHIOptionNamesFromSettings

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 147 · function

```
const TSet<FName> & FAutomationTestExcludeOptions::GetPlatformRHIOptionNamesFromSettings(const FName & Platform)
```

Границы Ctags · строки 147–160

```
149 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Settings"))
150 Объявляет — static TMap<FName, TSet<FName>> PlatformSettings;
151 Если (PlatformSettings.IsEmpty())
153   Перебор — for (auto Settings : AutomationTestPlatform::GetAllPlatformsSettings(UAutomationTestExcludelistSettings::StaticClass()))
155     Вызывает PlatformSettings.Emplace(Settings->GetPlatformName()).Append(CastChecked<UAutomationTestExcludelistSettings>(Settings)->SupportedRHIs)
159 Возвращает PlatformSettings.FindOrAdd(Platform)
```

<a id="sym-1184919"></a>

## FAutomationTestExcludeOptions::UpdateReason

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 163 · prototype

```
void FAutomationTestExcludeOptions::UpdateReason(const FString & BeautifiedReason,const FString & TaskTrackerTicketId)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184861)

<a id="sym-1184920"></a>

## FAutomationTestExcludelistEntry::FAutomationTestExcludelistEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 192 · function

```
FAutomationTestExcludelistEntry::FAutomationTestExcludelistEntry()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1184921"></a>

## FAutomationTestExcludelistEntry::FAutomationTestExcludelistEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 194 · function

```
FAutomationTestExcludelistEntry::FAutomationTestExcludelistEntry(const FAutomationTestExcludeOptions & Options)
```

AST · строки 194–200

```
195 Инициализирует — : Platforms(Options.Platforms) , Test(Options.Test) , Reason(Options.Reason) , RHIs(Options.RHIs) , Warn(Options.Warn)
200 Пустое тело функции.
```

<a id="sym-1184922"></a>

## FAutomationTestExcludelistEntry::GetOptions

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 202 · function

```
TSharedPtr<FAutomationTestExcludeOptions> FAutomationTestExcludelistEntry::GetOptions() const
```

AST · строки 202–212

```
204 Объявляет — TSharedPtr<FAutomationTestExcludeOptions> Options = MakeShareable(new FAutomationTestExcludeOptions());
205 Записывает в Options->Test значение Test
206 Записывает в Options->Reason значение Reason
207 Записывает в Options->Warn значение Warn
208 Записывает в Options->RHIs значение RHIs
209 Записывает в Options->Platforms значение Platforms
211 Возвращает Options
```

<a id="sym-1184923"></a>

## FAutomationTestExcludelistEntry::NumRHIType

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 215 · function

```
int8 FAutomationTestExcludelistEntry::NumRHIType() const
```

AST · строки 215–231

```
217 Объявляет — int8 Num = 0;
219 Объявляет — static const TSet<FName> AllRHI_OptionNames = FAutomationTestExcludeOptions::GetAllRHIOptionNamesFromSettings();
220 Если (RHIs.Difference(AllRHI_OptionNames).Num() < RHIs.Num())
222   Операция — Num++
224 Объявляет — static const TSet<FName> AllRHI_FeatureLevel_OptionNames = FAutomationTestExcludeOptions::GetAllRHIOptionNames<ETEST_RHI_FeatureLevel_Options>();
225 Если (RHIs.Difference(AllRHI_FeatureLevel_OptionNames).Num() < RHIs.Num())
227   Операция — Num++
230 Возвращает Num
```

<a id="sym-1184924"></a>

## FAutomationTestExcludelistEntry::SetPropagation

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 234 · function

```
void FAutomationTestExcludelistEntry::SetPropagation(const FString & ForTestName)
```

AST · строки 234–237

```
236 Записывает в bIsPropagated значение FullTestName != ForTestName.TrimStartAndEnd().ToLower()
```

<a id="sym-1184925"></a>

## FAutomationTestExcludelistEntry::IsEmpty

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 240 · function

```
bool FAutomationTestExcludelistEntry::IsEmpty() const
```

Возвращает результат FullTestName.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает FullTestName.IsEmpty()
```

<a id="sym-1184926"></a>

## FAutomationTestExcludelistEntry::Reset

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 246 · function

```
void FAutomationTestExcludelistEntry::Reset()
```

AST · строки 246–250

```
248 Вызывает FullTestName.Empty()
249 Записывает в bIsPropagated значение false
```

<a id="sym-1184927"></a>

## FAutomationTestExcludelistEntry::Finalize

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 253 · prototype

```
void FAutomationTestExcludelistEntry::Finalize()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184862)

Комментарий исходника

```
Make the entry specific
```

<a id="sym-1184928"></a>

## FAutomationTestExcludelistEntry::GetStringForHash

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 256 · prototype

```
FString FAutomationTestExcludelistEntry::GetStringForHash() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184863)

Комментарий исходника

```
Output string used to generate hash
```

<a id="sym-1184929"></a>

## FAutomationTestExcludelistEntry::HasConditions

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 259 · function

```
bool FAutomationTestExcludelistEntry::HasConditions() const
```

AST · строки 259–262

```
261 Возвращает !RHIs.IsEmpty() || !Platforms.IsEmpty()
```

<a id="sym-1184930"></a>

## FAutomationTestExcludelistEntry::RemoveConditions

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 265 · function

```
bool FAutomationTestExcludelistEntry::RemoveConditions(const FAutomationTestExcludelistEntry & Entry)
```

AST · строки 265–290

```
267 Если (!Entry.HasConditions())
269   Возвращает false
272 Объявляет — bool GotRemoved = false;
273 Объявляет — int Length;
275 Записывает в Length значение RHIs.Num()
276 Если (Length > 0)
278   Записывает в RHIs значение RHIs.Difference(Entry.RHIs)
279   Записывает в GotRemoved значение GotRemoved || Length != RHIs.Num()
282 Записывает в Length значение Platforms.Num()
283 Если (Length > 0)
285   Записывает в Platforms значение Platforms.Difference(Entry.Platforms)
286   Записывает в GotRemoved значение GotRemoved || Length != Platforms.Num()
289 Возвращает GotRemoved
```

<a id="sym-1184931"></a>

## UAutomationTestExcludelistConfig::Reset

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 328 · prototype

```
void UAutomationTestExcludelistConfig::Reset()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184886)

<a id="sym-1184932"></a>

## UAutomationTestExcludelistConfig::AddEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 329 · prototype

```
void UAutomationTestExcludelistConfig::AddEntry(const FAutomationTestExcludelistEntry & Entry)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184887)

<a id="sym-1184933"></a>

## UAutomationTestExcludelistConfig::GetEntries

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 330 · prototype

```
const TArray<FAutomationTestExcludelistEntry> & UAutomationTestExcludelistConfig::GetEntries() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184889)

<a id="sym-1184934"></a>

## UAutomationTestExcludelistConfig::GetTaskTrackerURLHashtag

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 331 · function

```
FString UAutomationTestExcludelistConfig::GetTaskTrackerURLHashtag() const
```

AST · строки 331–331

```
331 Возвращает TaskTrackerURLHashtag
```

<a id="sym-1184935"></a>

## UAutomationTestExcludelistConfig::GetTaskTrackerURLBase

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 332 · function

```
FString UAutomationTestExcludelistConfig::GetTaskTrackerURLBase() const
```

AST · строки 332–332

```
332 Возвращает TaskTrackerURLBase
```

<a id="sym-1184936"></a>

## UAutomationTestExcludelistConfig::SaveConfig

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 334 · prototype

```
void UAutomationTestExcludelistConfig::SaveConfig()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184893)

<a id="sym-1184937"></a>

## UAutomationTestExcludelistConfig::LoadTaskTrackerProperties

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 336 · prototype

```
void UAutomationTestExcludelistConfig::LoadTaskTrackerProperties()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184894)

<a id="sym-1184938"></a>

## UAutomationTestExcludelistConfig::PostInitProperties

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 339 · prototype

```
void UAutomationTestExcludelistConfig::PostInitProperties()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184890)

<a id="sym-1184939"></a>

## UAutomationTestExcludelistConfig::InitializeSettingsDefault

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 340 · prototype

```
void UAutomationTestExcludelistConfig::InitializeSettingsDefault()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184885)

<a id="sym-1184940"></a>

## UAutomationTestExcludelistConfig::GetSectionName

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 341 · function

```
FString UAutomationTestExcludelistConfig::GetSectionName()
```

Возвращает результат TEXT с аргументами "AutomationTestExcludelist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает TEXT("AutomationTestExcludelist")
```

<a id="sym-1184941"></a>

## UAutomationTestExcludelistConfig::UpdateHash

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 344 · prototype

```
void UAutomationTestExcludelistConfig::UpdateHash(const FAutomationTestExcludelistEntry & Entry)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184888)

<a id="sym-1184942"></a>

## UAutomationTestExcludelist::UAutomationTestExcludelist

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 368 · function

```
UAutomationTestExcludelist::UAutomationTestExcludelist()
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1184943"></a>

## UAutomationTestExcludelist::Get

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 370 · prototype

```
UAutomationTestExcludelist * UAutomationTestExcludelist::Get()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184864)

<a id="sym-1184944"></a>

## UAutomationTestExcludelist::AddToExcludeTest

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 378 · prototype

```
void UAutomationTestExcludelist::AddToExcludeTest(const FString & TestName,const FAutomationTestExcludelistEntry & ExcludelistEntry)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184868)

Комментарий исходника

```
Add an Entry to the exclusion list for TestName

@param TestName The full test name to be added.
@param Entry The FAutomationTestExcludelistEntry to be excluded.
```

<a id="sym-1184945"></a>

## UAutomationTestExcludelist::RemoveFromExcludeTest

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 385 · prototype

```
void UAutomationTestExcludelist::RemoveFromExcludeTest(const FString & TestName)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184869)

Комментарий исходника

```
Remove the Entry from the exclusion list for TestName

@param TestName The full test name to be removed.
```

<a id="sym-1184946"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 393 · prototype

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184870)

Комментарий исходника

```
Is the TestName excluded?

@param TestName The full test name to be tested.
@return True if the test is excluded
```

<a id="sym-1184947"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 404 · prototype

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName,const TSet<FName> & RHI,FName * OutReason,bool * OutWarn) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184871)

Комментарий исходника

```
Is the TestName excluded?

@param TestName The full test name to be tested.
@param RHI The RHI the test is being evaluated against.
@param OutReason The reason why it is excluded.
@param OutWarn Whether a warning is going to be returned if the test is to be excluded.
@return True if the test is excluded
```

<a id="sym-1184948"></a>

## UAutomationTestExcludelist::IsTestExcluded

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 416 · prototype

```
bool UAutomationTestExcludelist::IsTestExcluded(const FString & TestName,const FName & Platform,const TSet<FName> & RHI,FName * OutReason,bool * OutWarn) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184872)

Комментарий исходника

```
Is the TestName excluded?

@param TestName The full test name to be tested.
@param Platform The Platform the test is being evaluated against.
@param RHI The RHI the test is being evaluated against.
@param OutReason The reason why it is excluded.
@param OutWarn Whether a warning is going to be returned if the test is to be excluded.
@return True if the test is excluded
```

<a id="sym-1184949"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 424 · prototype

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184882)

Комментарий исходника

```
Get the Entry object of the TestName if excluded

@param TestName The full test name to be tested.
@return Return the corresponding FAutomationTestExcludelistEntry if excluded otherwise nullptr
```

<a id="sym-1184950"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 433 · prototype

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName,const TSet<FName> & RHI) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184883)

Комментарий исходника

```
Get the Entry object of the TestName if excluded

@param TestName The full test name to be tested.
@param Platform The Platform the test is being evaluated against.
@return Return the corresponding FAutomationTestExcludelistEntry if excluded otherwise nullptr
```

<a id="sym-1184951"></a>

## UAutomationTestExcludelist::GetExcludeTestEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 443 · prototype

```
const FAutomationTestExcludelistEntry * UAutomationTestExcludelist::GetExcludeTestEntry(const FString & TestName,const FName & Platform,const TSet<FName> & RHI) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184884)

Комментарий исходника

```
Get the Entry object of the TestName if excluded

@param TestName The full test name to be tested.
@param Platform The Platform the test is being evaluated against.
@param RHI The RHI the test is being evaluated against.
@return Return the corresponding FAutomationTestExcludelistEntry if excluded otherwise nullptr
```

<a id="sym-1184952"></a>

## UAutomationTestExcludelist::GetConfigFilename

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 446 · prototype

```
FString UAutomationTestExcludelist::GetConfigFilename() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184873)

<a id="sym-1184953"></a>

## UAutomationTestExcludelist::GetConfigFilenameForEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 454 · prototype

```
FString UAutomationTestExcludelist::GetConfigFilenameForEntry(const FAutomationTestExcludelistEntry & Entry) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184874)

Комментарий исходника

```
Get the path to the config from which the exclusion was defined from

@param Entry The FAutomationTestExcludelistEntry that is referenced.
@return Return the path to the corresponding config
```

<a id="sym-1184954"></a>

## UAutomationTestExcludelist::GetConfigFilenameForEntry

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 463 · prototype

```
FString UAutomationTestExcludelist::GetConfigFilenameForEntry(const FAutomationTestExcludelistEntry & Entry,const FName & Platform) const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184875)

Комментарий исходника

```
Get the path to the config from which the exclusion was defined from

@param Entry The FAutomationTestExcludelistEntry that is referenced.
@param Platform The Platform the test is being evaluated against.
@return Return the path to the corresponding config
```

<a id="sym-1184955"></a>

## UAutomationTestExcludelist::GetTaskTrackerURLBase

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 470 · prototype

```
FString UAutomationTestExcludelist::GetTaskTrackerURLBase() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184876)

Комментарий исходника

```
Get URL base that is used while restoring a task tracker task's URL.

@return Return the URL base.
```

<a id="sym-1184956"></a>

## UAutomationTestExcludelist::GetConfigTaskTrackerHashtag

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 477 · prototype

```
FString UAutomationTestExcludelist::GetConfigTaskTrackerHashtag() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184877)

Комментарий исходника

```
Get non-beautified task tracker's hashtag suffix (from the loaded configs).

@return Return the string that contains non-beautified task tracker's hashtag suffix.
```

<a id="sym-1184957"></a>

## UAutomationTestExcludelist::GetTaskTrackerName

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 484 · prototype

```
FString UAutomationTestExcludelist::GetTaskTrackerName() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184879)

Комментарий исходника

```
Get Task tracker's name if task tracker information is configured.

@return Return task tracker's name if it is configured or empty string otherwise.
```

<a id="sym-1184958"></a>

## UAutomationTestExcludelist::GetTaskTrackerTicketTag

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 491 · prototype

```
FString UAutomationTestExcludelist::GetTaskTrackerTicketTag() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184880)

Комментарий исходника

```
Get hashtag that is used for referencing tasks if task tracker information is configured.

@return Return hashtag that is used for referencing task tracker tasks if it is configured or empty string otherwise.
```

<a id="sym-1184959"></a>

## UAutomationTestExcludelist::SaveToConfigs

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 494 · prototype

```
void UAutomationTestExcludelist::SaveToConfigs()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184881)

Комментарий исходника

```
Save all the required configs
```

<a id="sym-1184960"></a>

## UAutomationTestExcludelist::SaveConfig

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 497 · function

```
void UAutomationTestExcludelist::SaveConfig()
```

Передаёт управление SaveToConfigs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–497

```
497 Вызывает SaveToConfigs()
```

<a id="sym-1184961"></a>

## UAutomationTestExcludelist::Initialize

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 501 · prototype

```
void UAutomationTestExcludelist::Initialize()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184865)

Комментарий исходника

```
Initiate the loading of the configs
```

<a id="sym-1184962"></a>

## UAutomationTestExcludelist::LoadPlatformConfigs

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 504 · prototype

```
void UAutomationTestExcludelist::LoadPlatformConfigs()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184866)

Комментарий исходника

```
Load all possible platform configs
```

<a id="sym-1184963"></a>

## UAutomationTestExcludelist::PopulateEntries

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 507 · prototype

```
void UAutomationTestExcludelist::PopulateEntries()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184867)

Комментарий исходника

```
Populate the exclusion entries from the loaded configs
```

<a id="sym-1184964"></a>

## UAutomationTestExcludelist::GetBeautifiedTaskTrackerTicketTagSuffix

Source/Runtime/AutomationTest/Public/AutomationTestExcludelist.h, строка 510 · prototype

```
FString UAutomationTestExcludelist::GetBeautifiedTaskTrackerTicketTagSuffix() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184878)

Комментарий исходника

```
Get beautified hashtag suffix (starts after leading#) that is used for referencing tasks if task tracker information is configured
```

<a id="sym-1184965"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AutomationTest/Public/AutomationTestModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutomationTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1184966"></a>

## UAutomationTestPlatformSettings::UAutomationTestPlatformSettings

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 16 · function

```
UAutomationTestPlatformSettings::UAutomationTestPlatformSettings()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1184967"></a>

## UAutomationTestPlatformSettings::Create

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 18 · prototype

```
UAutomationTestPlatformSettings * UAutomationTestPlatformSettings::Create(TSubclassOf<UAutomationTestPlatformSettings> SettingsClass,const FString PlatformName)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184902)

<a id="sym-1184968"></a>

## UAutomationTestPlatformSettings::OverrideConfigSection

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 21 · prototype

```
void UAutomationTestPlatformSettings::OverrideConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184903)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1184969"></a>

## UAutomationTestPlatformSettings::GetConfigOverridePlatform

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 22 · prototype

```
const TCHAR * UAutomationTestPlatformSettings::GetConfigOverridePlatform() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184904)

<a id="sym-1184970"></a>

## UAutomationTestPlatformSettings::LoadConfig

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 25 · prototype

```
void UAutomationTestPlatformSettings::LoadConfig()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184907)

<a id="sym-1184971"></a>

## UAutomationTestPlatformSettings::GetConfigFilename

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 26 · prototype

```
FString UAutomationTestPlatformSettings::GetConfigFilename() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184905)

<a id="sym-1184972"></a>

## UAutomationTestPlatformSettings::GetPlatformName

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 27 · prototype

```
const FString & UAutomationTestPlatformSettings::GetPlatformName() const
```

[Разбор связанной реализации](symbols-1185.md#sym-1184906)

<a id="sym-1184973"></a>

## UAutomationTestPlatformSettings::InitializeSettingsDefault

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 30 · function

```
void UAutomationTestPlatformSettings::InitializeSettingsDefault()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1184974"></a>

## UAutomationTestPlatformSettings::GetSectionName

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 31 · function

```
FString UAutomationTestPlatformSettings::GetSectionName()
```

AST · строки 31–31

```
31 Возвращает StaticClass()->GetPathName()
```

<a id="sym-1184975"></a>

## AutomationTestPlatform::GetAllAvailablePlatformNames

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 40 · prototype

```
const TSet<FName> & AutomationTestPlatform::GetAllAvailablePlatformNames()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184899)

Комментарий исходника

```
Return the names of all available platforms
```

<a id="sym-1184976"></a>

## AutomationTestPlatform::GetAllPlatformsSettings

Source/Runtime/AutomationTest/Public/AutomationTestPlatform.h, строка 43 · prototype

```
TArray<UAutomationTestPlatformSettings * > & AutomationTestPlatform::GetAllPlatformsSettings(TSubclassOf<UAutomationTestPlatformSettings> SettingsClass)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184901)

Комментарий исходника

```
Load and return target automation test settings collection of all platforms
```

<a id="sym-1184977"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogAutomationAnalytics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1184978"></a>

## FAutomationAnalytics::GetProvider

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 34 · function

```
IAnalyticsProvider & FAutomationAnalytics::GetProvider()
```

Границы Ctags · строки 34–39

```
36 Вызывает checkf(bIsInitialized && IsAvailable(), TEXT("FAutomationAnalytics::GetProvider called outside of Initialize/Shutdown."))
38 Возвращает *Analytics.Get()
```

<a id="sym-1184979"></a>

## FAutomationAnalytics::Initialize

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 42 · function

```
void FAutomationAnalytics::Initialize()
```

AST · строки 42–62

```
44 Вызывает checkf(!bIsInitialized, TEXT("FAutomationAnalytics::Initialize called more than once."))
47 Записывает в Analytics значение FAnalyticsET::Get().CreateAnalyticsProvider(FAnalyticsET::Config(FString::Printf(TEXT("AutomationAnalytics.%s"), GInternalProjectName), TEXT("https://datarouter.ol.epicgames.com/")))
48 Если (Analytics.IsValid())
50   Вызывает Analytics->SetUserID(FString::Printf(TEXT("%s|%s|%s"), *FPlatformMisc::GetLoginId(), *FPlatformMisc::GetEpicAccountId(), *FPlatformMisc::GetOperatingSystemId()))
51   Вызывает Analytics->StartSession()
53   Записывает в MachineSpec значение FParse::Param(FCommandLine::Get(), TEXT("60hzmin")) ? TEXT("60hzmin") : FParse::Param(FCommandLine::Get(), TEXT("30hzmin")) ? TEXT("30hzmin") : TEXT("")
59   Записывает в bIsInitialized значение true
60   Вызывает InititalizeAnalyticParameterNames()
```

<a id="sym-1184980"></a>

## FAutomationAnalytics::IsAvailable

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 65 · function

```
bool FAutomationAnalytics::IsAvailable()
```

Возвращает результат Analytics.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Analytics.IsValid()
```

<a id="sym-1184981"></a>

## FAutomationAnalytics::Shutdown

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 71 · function

```
void FAutomationAnalytics::Shutdown()
```

AST · строки 71–75

```
73 Вызывает Analytics.Reset()
74 Записывает в bIsInitialized значение false
```

<a id="sym-1184982"></a>

## FAutomationAnalytics::GetAutomationEventName

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 78 · function

```
FString FAutomationAnalytics::GetAutomationEventName(EAutomationEventName::Type InEventName)
```

AST · строки 78–82

```
80 Вызывает check(InEventName < AutomationEventNames.Num())
81 Возвращает AutomationEventNames[InEventName]
```

<a id="sym-1184983"></a>

## FAutomationAnalytics::GetAutomationParamName

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 85 · function

```
FString FAutomationAnalytics::GetAutomationParamName(EAutomationAnalyticParam::Type InEngineParam)
```

AST · строки 85–89

```
87 Вызывает check(InEngineParam < AutomationParamNames.Num())
88 Возвращает AutomationParamNames[InEngineParam]
```

<a id="sym-1184984"></a>

## FAutomationAnalytics::InititalizeAnalyticParameterNames

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 92 · function

```
void FAutomationAnalytics::InititalizeAnalyticParameterNames()
```

AST · строки 92–142

```
95 Вызывает AutomationEventNames.Reserve(EAutomationEventName::NUM_ENGINE_EVENT_NAMES)
96 Вызывает AutomationEventNames.SetNum(EAutomationEventName::NUM_ENGINE_EVENT_NAMES)
98 Записывает в AutomationEventNames[EAutomationEventName::FPSCapture] значение TEXT("FPSCapture")
99 Записывает в AutomationEventNames[EAutomationEventName::AutomationTestResults] значение TEXT("AutomationTest")
101 Цикл — for (int32 EventIndex = 0; EventIndex < EAutomationEventName::NUM_ENGINE_EVENT_NAMES; EventIndex++)
103   Если (AutomationEventNames[EventIndex].IsEmpty())
105     Вызывает UE_LOGF(LogAutomationAnalytics, Error, "Engine Events missing a event: %d!", EventIndex)
110 Вызывает AutomationParamNames.Reserve(EAutomationAnalyticParam::NUM_ENGINE_PARAMS)
111 Вызывает AutomationParamNames.SetNum(EAutomationAnalyticParam::NUM_ENGINE_PARAMS)
113 Записывает в AutomationParamNames[EAutomationAnalyticParam::MapName] значение TEXT("MapName")
114 Записывает в AutomationParamNames[EAutomationAnalyticParam::TimeStamp] значение TEXT("TimeStamp")
115 Записывает в AutomationParamNames[EAutomationAnalyticParam::Platform] значение TEXT("Platform")
116 Записывает в AutomationParamNames[EAutomationAnalyticParam::Spec] значение TEXT("Spec")
117 Записывает в AutomationParamNames[EAutomationAnalyticParam::CL] значение TEXT("CL")
118 Записывает в AutomationParamNames[EAutomationAnalyticParam::FPS] значение TEXT("FPS")
119 Записывает в AutomationParamNames[EAutomationAnalyticParam::BuildConfiguration] значение TEXT("BuildConfiguration")
120 Записывает в AutomationParamNames[EAutomationAnalyticParam::AverageFrameTime] значение TEXT("AverageFrameTime")
121 Записывает в AutomationParamNames[EAutomationAnalyticParam::AverageGameThreadTime] значение TEXT("AverageGameThreadTime")
122 Записывает в AutomationParamNames[EAutomationAnalyticParam::AverageRenderThreadTime] значение TEXT("AverageRenderThreadTime")
123 Записывает в AutomationParamNames[EAutomationAnalyticParam::AverageGPUTime] значение TEXT("AverageGPUTime")
124 Записывает в AutomationParamNames[EAutomationAnalyticParam::PercentOfFramesAtLeast30FPS] значение TEXT("PercentOfFramesAtLeast30FPS")
125 Записывает в AutomationParamNames[EAutomationAnalyticParam::PercentOfFramesAtLeast60FPS] значение TEXT("PercentOfFramesAtLeast60FPS")
127 Записывает в AutomationParamNames[EAutomationAnalyticParam::TestName] значение TEXT("TestName")
128 Записывает в AutomationParamNames[EAutomationAnalyticParam::BeautifiedName] значение TEXT("BeautifiedName")
129 Записывает в AutomationParamNames[EAutomationAnalyticParam::ExecutionCount] значение TEXT("ExecutionCount")
130 Записывает в AutomationParamNames[EAutomationAnalyticParam::IsSuccess] значение TEXT("IsSuccess")
131 Записывает в AutomationParamNames[EAutomationAnalyticParam::Duration] значение TEXT("Duration")
132 Записывает в AutomationParamNames[EAutomationAnalyticParam::ErrorCount] значение TEXT("ErrorCount")
133 Записывает в AutomationParamNames[EAutomationAnalyticParam::WarningCount] значение TEXT("WarningCount")
135 Цикл — for (int32 ParamIndex = 0; ParamIndex < EAutomationAnalyticParam::NUM_ENGINE_PARAMS; ParamIndex++)
137   Если (AutomationParamNames[ParamIndex].IsEmpty())
139     Вызывает UE_LOGF(LogAutomationAnalytics, Error, "Engine Events missing a param: %d!", ParamIndex)
```

<a id="sym-1184985"></a>

## FAutomationAnalytics::SetInitialParameters

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 145 · function

```
void FAutomationAnalytics::SetInitialParameters(TArray<FAnalyticsEventAttribute> & ParamArray)
```

AST · строки 145–155

```
147 Объявляет — int32 TimeStamp;
148 Объявляет — FString PlatformName;
150 Записывает в TimeStamp значение FApp::GetCurrentTime()
151 Записывает в PlatformName значение FPlatformProperties::PlatformName()
153 Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::TimeStamp), TimeStamp))
154 Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::Platform), PlatformName))
```

<a id="sym-1184986"></a>

## FAutomationAnalytics::FireEvent_FPSCapture

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 158 · function

```
void FAutomationAnalytics::FireEvent_FPSCapture(const FAutomationPerformanceSnapshot & PerfSnapshot)
```

AST · строки 158–201

```
182 Если (Analytics.IsValid())
184   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
185   Вызывает SetInitialParameters(ParamArray)
186   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::CL), PerfSnapshot.Changelist))
187   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::Spec), MachineSpec))
188   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::MapName), PerfSnapshot.MapName))
189   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::FPS), PerfSnapshot.AverageFPS))
191   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::BuildConfiguration), PerfSnapshot.BuildConfiguration))
192   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::AverageFrameTime), PerfSnapshot.AverageFrameTime))
193   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::AverageGameThreadTime), PerfSnapshot.AverageGameThreadTime))
194   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::AverageRenderThreadTime), PerfSnapshot.AverageRenderThreadTime))
195   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::AverageGPUTime), PerfSnapshot.AverageGPUTime))
196   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::PercentOfFramesAtLeast30FPS), PerfSnapshot.PercentOfFramesAtLeast30FPS))
197   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::PercentOfFramesAtLeast60FPS), PerfSnapshot.PercentOfFramesAtLeast60FPS))
199   Вызывает Analytics->RecordEvent(GetAutomationEventName(EAutomationEventName::FPSCapture), ParamArray)
```

<a id="sym-1184987"></a>

## FAutomationAnalytics::FireEvent_AutomationTestResults

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 204 · function

```
void FAutomationAnalytics::FireEvent_AutomationTestResults(const FAutomationWorkerRunTestsReply * TestResults,const FString & BeautifiedTestName)
```

AST · строки 204–244

```
226 Если (Analytics.IsValid())
228   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
229   Вызывает SetInitialParameters(ParamArray)
230   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::TestName), TestResults->TestName))
231   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::BeautifiedName), BeautifiedTestName))
232   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::ExecutionCount), TestResults->ExecutionCount))
233   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::IsSuccess), TestResults->State == EAutomationState::Success))
234   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::Duration), TestResults->Duration))
235   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::ErrorCount), TestResults->ErrorTotal))
236   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::WarningCount), TestResults->WarningTotal))
238   Объявляет — const int32 ChangeList = FEngineVersion::Current().GetChangelist();
239   Объявляет — FString ChangeListString = FString::FromInt(ChangeList);
240   Вызывает ParamArray.Add(FAnalyticsEventAttribute(GetAutomationParamName(EAutomationAnalyticParam::CL), ChangeListString))
242   Вызывает Analytics->RecordEvent(GetAutomationEventName(EAutomationEventName::AutomationTestResults), ParamArray)
```

<a id="sym-1184988"></a>

## FAutomationAnalytics::IsInitialized

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.cpp, строка 246 · function

```
bool FAutomationAnalytics::IsInitialized()
```

AST · строки 246–249

```
248 Возвращает bIsInitialized
```

<a id="sym-1184989"></a>

## FAutomationAnalytics::GetProvider

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 31 · prototype

```
IAnalyticsProvider & FAutomationAnalytics::GetProvider()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184978)

Комментарий исходника

```
Return the provider instance. Not valid outside of Initialize/Shutdown calls.

Note: must check IsAvailable() first else this code will assert if the provider is not valid.
```

<a id="sym-1184990"></a>

## FAutomationAnalytics::Initialize

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 34 · prototype

```
void FAutomationAnalytics::Initialize()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184979)

Комментарий исходника

```
Called to initialize the singleton.
```

<a id="sym-1184991"></a>

## FAutomationAnalytics::IsAvailable

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 37 · prototype

```
bool FAutomationAnalytics::IsAvailable()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184980)

Комментарий исходника

```
Helper function to determine if the provider is valid.
```

<a id="sym-1184992"></a>

## FAutomationAnalytics::Shutdown

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 40 · prototype

```
void FAutomationAnalytics::Shutdown()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184981)

Комментарий исходника

```
Called to shut down the singleton
```

<a id="sym-1184993"></a>

## FAutomationAnalytics::GetAutomationEventName

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 45 · prototype

```
FString FAutomationAnalytics::GetAutomationEventName(EAutomationEventName::Type InEventName)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184982)

Комментарий исходника

```
Helper function to retrieve the parameter name from a given enum
```

<a id="sym-1184994"></a>

## FAutomationAnalytics::GetAutomationParamName

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 46 · prototype

```
FString FAutomationAnalytics::GetAutomationParamName(EAutomationAnalyticParam::Type InEngineParam)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184983)

<a id="sym-1184995"></a>

## FAutomationAnalytics::InititalizeAnalyticParameterNames

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 48 · prototype

```
void FAutomationAnalytics::InititalizeAnalyticParameterNames()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184984)

<a id="sym-1184996"></a>

## FAutomationAnalytics::IsInitialized

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 51 · prototype

```
bool FAutomationAnalytics::IsInitialized()
```

[Разбор связанной реализации](symbols-1185.md#sym-1184988)

Комментарий исходника

```
Helper to check if the Analytics provider is Initialized
```

<a id="sym-1184997"></a>

## FAutomationAnalytics::FireEvent_FPSCapture

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 60 · prototype

```
void FAutomationAnalytics::FireEvent_FPSCapture(const FAutomationPerformanceSnapshot & PerfSnapshot)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184986)

Комментарий исходника

```
FPSCapture Event
```

<a id="sym-1184998"></a>

## FAutomationAnalytics::FireEvent_AutomationTestResults

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 63 · prototype

```
void FAutomationAnalytics::FireEvent_AutomationTestResults(const FAutomationWorkerRunTestsReply * TestResults,const FString & BeautifiedTestName)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184987)

Комментарий исходника

```
AutomationTest Event
```

<a id="sym-1184999"></a>

## FAutomationAnalytics::SetInitialParameters

Source/Runtime/AutomationWorker/Private/AutomationAnalytics.h, строка 67 · prototype

```
void FAutomationAnalytics::SetInitialParameters(TArray<FAnalyticsEventAttribute> & ParamArray)
```

[Разбор связанной реализации](symbols-1185.md#sym-1184985)

<a id="sym-1185000"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationWorker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

