# Записи 941001–942000

[По модулям](README.md) · [Предыдущий том](symbols-0941.md) · [Следующий том](symbols-0943.md)

<a id="sym-941001"></a>

## UE::TConcurrentChunkedSparseArray::operator =

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 34 · prototype

```
TConcurrentChunkedSparseArray & UE::TConcurrentChunkedSparseArray::operator =(const TConcurrentChunkedSparseArray &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-941002"></a>

## UE::TConcurrentChunkedSparseArray::TConcurrentChunkedSparseArray

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 37 · prototype

```
UE::TConcurrentChunkedSparseArray::TConcurrentChunkedSparseArray()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941003"></a>

## UE::TConcurrentChunkedSparseArray::~TConcurrentChunkedSparseArray

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 39 · function

```
UE::TConcurrentChunkedSparseArray::~TConcurrentChunkedSparseArray()
```

AST · строки 39–96

```
41 Объявляет — FChunkArray* Array = ChunkArray.load(std::memory_order_acquire);
42 Если (Array == &EmptyChunkArray)
44   Завершает вызов без значения
48 Объявляет — uint32 FreeElementCount = 0;
49 Цикл — for (uint32 Index = uint32(FreeElementIndexAndCounter.load(std::memory_order_relaxed) >> 32); Index != MAX_uint32;)
51   Операция — ++FreeElementCount
52   Объявляет — const FChunk* Chunk = Array->Chunks[Index / ElementsPerChunk].load(std::memory_order_acquire);
53   Записывает в Index значение reinterpret_cast<const uint32&>(Chunk->Elements[Index % ElementsPerChunk])
57 Объявляет — TArray<uint32> FreeElements;
58 Вызывает FreeElements.Reserve(FreeElementCount)
59 Цикл — for (uint32 Index = uint32(FreeElementIndexAndCounter.load(std::memory_order_relaxed) >> 32); Index != MAX_uint32;)
61   Вызывает FreeElements.Add(Index)
62   Объявляет — const FChunk* Chunk = Array->Chunks[Index / ElementsPerChunk].load(std::memory_order_acquire);
63   Записывает в Index значение reinterpret_cast<const uint32&>(Chunk->Elements[Index % ElementsPerChunk])
65 Вызывает FreeElements.Sort()
68 Объявляет — uint32 LastElementIndex = NextElementIndex.load(std::memory_order_relaxed);
69 Объявляет — typename TArray<uint32>::TConstIterator FreeIt = FreeElements.CreateConstIterator();
70 Цикл — for (uint32 ChunkIndex = 0, ChunkCount = Array->ChunkCount; ChunkIndex < ChunkCount; ++ChunkIndex)
72   Объявляет — const uint32 ElementsInChunk = FMath::Min(LastElementIndex, ElementsPerChunk);
73   Если (FChunk* Chunk = Array->Chunks[ChunkIndex].load(std::memory_order_acquire))
75     Цикл — for (uint32 IndexInChunk = 0; IndexInChunk < ElementsInChunk; ++IndexInChunk)
77       Если (FreeIt && *FreeIt == ChunkIndex * ElementsPerChunk + IndexInChunk)
79         Операция — ++FreeIt
80         Переходит к следующей итерации — continue;
82       Вызывает Chunk->Elements[IndexInChunk].DestroyUnchecked()
84     Операция — delete Chunk
86   Обновляет LastElementIndex операцией -= с ElementsInChunk
90 Цикл с условием — while (Array != &EmptyChunkArray)
92   Объявляет — FChunkArray* PrevArray = Array->Prev;
93   Вызывает FMemory::Free(Array)
94   Записывает в Array значение PrevArray
```

<a id="sym-941004"></a>

## UE::TConcurrentChunkedSparseArray::operator []

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 98 · function

```
ElementType & UE::TConcurrentChunkedSparseArray::operator [](const uint32 ElementIndex)
```

Границы Ctags · строки 98–108

```
100 Объявляет — FChunkArray* Array = ChunkArray.load(std::memory_order_acquire);
101 Объявляет — const uint32 ChunkIndex = ElementIndex / ElementsPerChunk;
102 Вызывает checkfSlow(Array && ChunkIndex < Array->ChunkCount && ElementIndex < NextElementIndex.load(std::memory_order_relaxed), TEXT("Array index out of bounds: %u into an array of size %u."), ElementIndex, NextElementIndex.load(std::memory_order_relaxed))
104 Объявляет — const uint32 IndexInChunk = ElementIndex % ElementsPerChunk;
105 Объявляет — FChunk* Chunk = Array->Chunks[ChunkIndex].load(std::memory_order_acquire);
106 Вызывает checkSlow(Chunk)
107 Возвращает Chunk->Elements[IndexInChunk].GetUnchecked()
```

<a id="sym-941005"></a>

## UE::TConcurrentChunkedSparseArray::operator []

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 110 · function

```
UE_REWRITE const ElementType & UE::TConcurrentChunkedSparseArray::operator [](const uint32 ElementIndex) const
```

Границы Ctags · строки 110–113

```
112 Возвращает (*const_cast<TConcurrentChunkedSparseArray*>(this))[ElementIndex]
```

<a id="sym-941006"></a>

## UE::TConcurrentChunkedSparseArray::Emplace

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 116 · function

```
uint32 UE::TConcurrentChunkedSparseArray::Emplace(ArgTypes &&...Args)
```

AST · строки 116–123

```
118 Объявляет — FChunk* Chunk;
119 Объявляет — const uint32 ElementIndex = PrivateAddUninitialized(Chunk);
120 Объявляет — const uint32 IndexInChunk = ElementIndex % ElementsPerChunk;
121 Вызывает Chunk->Elements[IndexInChunk].EmplaceUnchecked((ArgTypes&&)Args...)
122 Возвращает ElementIndex
```

<a id="sym-941007"></a>

## UE::TConcurrentChunkedSparseArray::AddUninitialized

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 125 · function

```
UE_REWRITE uint32 UE::TConcurrentChunkedSparseArray::AddUninitialized()
```

AST · строки 125–129

```
127 Объявляет — FChunk* Chunk;
128 Возвращает PrivateAddUninitialized(Chunk)
```

<a id="sym-941008"></a>

## UE::TConcurrentChunkedSparseArray::AddUninitialized

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 131 · function

```
uint32 UE::TConcurrentChunkedSparseArray::AddUninitialized(const uint32 ElementCount)
```

AST · строки 131–152

```
133 Если (ElementCount == 0)
135   Возвращает NextElementIndex.load(std::memory_order_relaxed)
137 Если (ElementCount == 1)
139   Возвращает AddUninitialized()
142 Объявляет — const uint32 FirstElementIndex = NextElementIndex.fetch_add(ElementCount, std::memory_order_relaxed);
143 Объявляет — const uint32 LastElementIndex = FirstElementIndex + ElementCount - 1;
144 Объявляет — FChunkArray* Array = GetOrGrowChunkArray(LastElementIndex);
145 Объявляет — const uint32 FirstChunkIndex = FirstElementIndex / ElementsPerChunk;
146 Объявляет — const uint32 LastChunkIndex = LastElementIndex / ElementsPerChunk;
147 Цикл — for (uint32 ChunkIndex = FirstChunkIndex; ChunkIndex <= LastChunkIndex; ++ChunkIndex)
149   Вызывает GetOrCreateChunk(Array, ChunkIndex)
151 Возвращает FirstElementIndex
```

<a id="sym-941009"></a>

## UE::TConcurrentChunkedSparseArray::RemoveAt

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 154 · function

```
void UE::TConcurrentChunkedSparseArray::RemoveAt(uint32 ElementIndex)
```

AST · строки 154–178

```
156 Объявляет — FChunkArray* Array = ChunkArray.load(std::memory_order_acquire);
157 Объявляет — const uint32 ChunkIndex = ElementIndex / ElementsPerChunk;
158 Вызывает checkfSlow(Array && ChunkIndex < Array->ChunkCount && ElementIndex < NextElementIndex.load(std::memory_order_relaxed), TEXT("Array index out of bounds: %u into an array of size %u."), ElementIndex, NextElementIndex.load(std::memory_order_relaxed))
160 Объявляет — const uint32 IndexInChunk = ElementIndex % ElementsPerChunk;
161 Объявляет — FChunk* Chunk = Array->Chunks[ChunkIndex].load(std::memory_order_acquire);
162 Вызывает checkSlow(Chunk)
163 Объявляет — TTypeCompatibleBytes<ElementType>& Element = Chunk->Elements[IndexInChunk];
164 Вызывает Element.DestroyUnchecked()
166 Объявляет — uint32& NextFreeElementIndex = reinterpret_cast<uint32&>(Element);
167 Объявляет — uint64 IndexAndCounter = FreeElementIndexAndCounter.load(std::memory_order_relaxed);
168 Цикл — for (;;)
170   Записывает в NextFreeElementIndex значение uint32(IndexAndCounter >> 32)
171   Объявляет — const uint32 Counter = uint32(IndexAndCounter) + 1;
172   Объявляет — const uint64 NextIndexAndCounter = (uint64(ElementIndex) << 32) | Counter;
173   Если (FreeElementIndexAndCounter.compare_exchange_strong(IndexAndCounter, NextIndexAndCounter, std::memory_order_release, std::memory_order_relaxed))
175     Завершает вызов без значения
```

<a id="sym-941010"></a>

## UE::TConcurrentChunkedSparseArray::PrivateAddUninitialized

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 196 · function

```
uint32 UE::TConcurrentChunkedSparseArray::PrivateAddUninitialized(FChunk * & OutChunk)
```

AST · строки 196–203

```
198 Объявляет — const uint32 ElementIndex = AcquireElementIndex();
199 Объявляет — FChunkArray* Array = GetOrGrowChunkArray(ElementIndex);
200 Объявляет — const uint32 ChunkIndex = ElementIndex / ElementsPerChunk;
201 Записывает в OutChunk значение GetOrCreateChunk(Array, ChunkIndex)
202 Возвращает ElementIndex
```

<a id="sym-941011"></a>

## UE::TConcurrentChunkedSparseArray::AcquireElementIndex

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 205 · function

```
uint32 UE::TConcurrentChunkedSparseArray::AcquireElementIndex()
```

AST · строки 205–230

```
208 Объявляет — uint64 IndexAndCounter = FreeElementIndexAndCounter.load(std::memory_order_acquire);
209 Цикл — for (;;)
211   Объявляет — uint32 ElementIndex = uint32(IndexAndCounter >> 32);
213   Если (LIKELY(ElementIndex == MAX_uint32))
216     Возвращает NextElementIndex.fetch_add(1, std::memory_order_relaxed)
220   Объявляет — const uint32 Counter = uint32(IndexAndCounter) + 1;
221   Объявляет — const FChunkArray* Array = ChunkArray.load(std::memory_order_acquire);
222   Объявляет — const FChunk* Chunk = Array->Chunks[ElementIndex / ElementsPerChunk].load(std::memory_order_acquire);
223   Объявляет — const uint32 NextFreeElementIndex = reinterpret_cast<const uint32&>(Chunk->Elements[ElementIndex % ElementsPerChunk]);
224   Объявляет — const uint64 NextIndexAndCounter = (uint64(NextFreeElementIndex) << 32) | Counter;
225   Если (FreeElementIndexAndCounter.compare_exchange_strong(IndexAndCounter, NextIndexAndCounter, std::memory_order_acquire))
227     Возвращает ElementIndex
```

<a id="sym-941012"></a>

## UE::TConcurrentChunkedSparseArray::GetOrGrowChunkArray

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 232 · function

```
FChunkArray * UE::TConcurrentChunkedSparseArray::GetOrGrowChunkArray(const uint32 ElementIndex)
```

Границы Ctags · строки 232–240

```
234 Объявляет — FChunkArray* Array = ChunkArray.load(std::memory_order_acquire);
235 Если (ElementIndex < Array->ChunkCount * ElementsPerChunk)
237   Возвращает Array
239 Возвращает GrowChunkArray(ElementIndex, Array)
```

<a id="sym-941013"></a>

## UE::TConcurrentChunkedSparseArray::GrowChunkArray

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 242 · function

```
FORCENOINLINE FChunkArray * UE::TConcurrentChunkedSparseArray::GrowChunkArray(const uint32 ElementIndex,FChunkArray * Array)
```

Границы Ctags · строки 242–268

```
244 Тело цикла — do
248   Объявляет — const uint32 RequiredChunkCount = FMath::DivideAndRoundUp(ElementIndex + 1, ElementsPerChunk);
249   Объявляет — const uint32 NextChunkCount = FMath::Max(FMath::RoundUpToPowerOfTwo(RequiredChunkCount), 16u);
250   Объявляет — const uint32 NextArraySize = sizeof(FChunkArray) + sizeof(std::atomic<FChunk*>) * NextChunkCount;
251   Объявляет — FChunkArray* NextArray = new(FMemory::MallocZeroed(NextArraySize, alignof(FChunkArray))) FChunkArray;
252   Записывает в NextArray->ChunkCount значение NextChunkCount
253   Записывает в NextArray->Prev значение Array
254   Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < Array->ChunkCount; ++ChunkIndex)
258     Вызывает NextArray->Chunks[ChunkIndex].store(GetOrCreateChunk(Array, ChunkIndex), std::memory_order_relaxed)
260   Если (ChunkArray.compare_exchange_strong(Array, NextArray, std::memory_order_release, std::memory_order_acquire))
262     Возвращает NextArray
264   Вызывает FMemory::Free(NextArray)
244 Условие продолжения — (ElementIndex >= Array->ChunkCount * ElementsPerChunk)
267 Возвращает Array
```

<a id="sym-941014"></a>

## UE::TConcurrentChunkedSparseArray::GetOrCreateChunk

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 270 · function

```
FChunk * UE::TConcurrentChunkedSparseArray::GetOrCreateChunk(FChunkArray * Array,uint32 ChunkIndex)
```

AST · строки 270–277

```
272 Если (FChunk* Chunk = Array->Chunks[ChunkIndex].load(std::memory_order_acquire))
274   Возвращает Chunk
276 Возвращает CreateChunk(Array, ChunkIndex)
```

<a id="sym-941015"></a>

## UE::TConcurrentChunkedSparseArray::CreateChunk

Source/Developer/DerivedDataCache/Internal/Containers/ConcurrentChunkedSparseArray.h, строка 279 · function

```
FORCENOINLINE FChunk * UE::TConcurrentChunkedSparseArray::CreateChunk(FChunkArray * Array,uint32 ChunkIndex)
```

AST · строки 279–301

```
281 Объявляет — FChunk* ExistingChunk = nullptr;
282 Объявляет — FChunk* NewChunk = new FChunk;
283 Если (Array->Chunks[ChunkIndex].compare_exchange_strong(ExistingChunk, NewChunk, std::memory_order_release, std::memory_order_acquire))
285   Возвращает NewChunk
289 Цикл — for (uint32 NextIndex = ChunkIndex + 1, ChunkCount = Array->ChunkCount; NextIndex < ChunkCount; ++NextIndex)
292   Объявляет — FChunk* Chunk = nullptr;
293   Если (Array->Chunks[NextIndex].compare_exchange_strong(Chunk, NewChunk, std::memory_order_release, std::memory_order_relaxed))
295     Возвращает ExistingChunk
299 Операция — delete NewChunk
300 Возвращает ExistingChunk
```

<a id="sym-941016"></a>

## UE::FProbingHashTable::FProbingHashTable

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 61 · prototype

```
UE::FProbingHashTable::FProbingHashTable(const FProbingHashTable &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-941017"></a>

## UE::FProbingHashTable::operator =

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 62 · prototype

```
FProbingHashTable & UE::FProbingHashTable::operator =(const FProbingHashTable &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-941018"></a>

## UE::FProbingHashTable::FProbingHashTable

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 65 · prototype

```
UE::FProbingHashTable::FProbingHashTable()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941019"></a>

## UE::FProbingHashTable::FProbingHashTable

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 67 · function

```
UE::FProbingHashTable::FProbingHashTable(FProbingHashTable && Other)
```

AST · строки 67–75

```
68 Инициализирует — : Blocks(Other.Blocks) , BlockCountMinusOne(Other.BlockCountMinusOne) , FreeSlotCount(Other.FreeSlotCount)
72 Записывает в Other.Blocks значение nullptr
73 Записывает в Other.BlockCountMinusOne значение MAX_uint32
74 Записывает в Other.FreeSlotCount значение 0
```

<a id="sym-941020"></a>

## UE::FProbingHashTable::operator =

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 77 · function

```
FProbingHashTable & UE::FProbingHashTable::operator =(FProbingHashTable && Other)
```

Границы Ctags · строки 77–90

```
79 Операция — delete[] Blocks
81 Записывает в Blocks значение Other.Blocks
82 Записывает в BlockCountMinusOne значение Other.BlockCountMinusOne
83 Записывает в FreeSlotCount значение Other.FreeSlotCount
85 Записывает в Other.Blocks значение nullptr
86 Записывает в Other.BlockCountMinusOne значение MAX_uint32
87 Записывает в Other.FreeSlotCount значение 0
89 Возвращает *this
```

<a id="sym-941021"></a>

## UE::FProbingHashTable::~FProbingHashTable

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 92 · function

```
UE::FProbingHashTable::~FProbingHashTable()
```

AST · строки 92–95

```
94 Операция — delete[] Blocks
```

<a id="sym-941022"></a>

## UE::FProbingHashTable::Empty

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 98 · function

```
UE_REWRITE void UE::FProbingHashTable::Empty()
```

AST · строки 98–101

```
100 Записывает в *this значение {}
```

<a id="sym-941023"></a>

## UE::FProbingHashTable::FSlotId::operator bool

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 106 · function

```
UE::FProbingHashTable::FSlotId::operator bool() const
```

Результат определяет оператор != для левого операнда SlotIndexPlusOne и правого операнда 0.

Границы Ctags · строки 106–109

```
108 Возвращает SlotIndexPlusOne != 0
```

<a id="sym-941024"></a>

## UE::FProbingHashTable::FSlotId::Create

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 112 · function

```
FSlotId UE::FProbingHashTable::FSlotId::Create(uint32 InBlockIndex,uint32 InSlotIndexPlusOne)
```

AST · строки 112–118

```
114 Объявляет — FSlotId Id;
115 Записывает в Id.BlockIndex значение InBlockIndex
116 Записывает в Id.SlotIndexPlusOne значение InSlotIndexPlusOne
117 Возвращает Id
```

<a id="sym-941025"></a>

## UE::FProbingHashTable::Add

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 132 · function

```
FSlotId UE::FProbingHashTable::Add(uint32 Hash,uint32 Index)
```

AST · строки 132–152

```
134 Если (UNLIKELY(FreeSlotCount == 0))
136   Вызывает ExpandCapacity(1)
139 Операция — --FreeSlotCount
140 Цикл — for (uint32 BlockIndex = Hash & BlockCountMinusOne;; BlockIndex = (BlockIndex + 1) & BlockCountMinusOne)
142   Объявляет — FBlock& Block = Blocks[BlockIndex];
143   Если (const uint64 AvailableSlots = ~Block.MaskAndHashes & FBlock::SlotMask)
145     Объявляет — const uint32 SlotIndexPlusOne = FMath::CountTrailingZeros((uint32)AvailableSlots);
146     Обновляет Block.MaskAndHashes операцией |= с (uint64(1) << SlotIndexPlusOne) | (uint64(uint8(Hash >> 24)) << (SlotIndexPlusOne * 8))
147     Записывает в Block.Slots[SlotIndexPlusOne - 1] значение {Hash, Index}
148     Возвращает FSlotId::Create(BlockIndex, SlotIndexPlusOne)
150   Обновляет Block.MaskAndHashes операцией |= с FBlock::ProbeMask
```

<a id="sym-941026"></a>

## UE::FProbingHashTable::Remove

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 159 · function

```
void UE::FProbingHashTable::Remove(FSlotId Id)
```

AST · строки 159–167

```
161 Вызывает checkSlow(Id.BlockIndex <= BlockCountMinusOne)
162 Вызывает checkSlow(Id.SlotIndexPlusOne >= 1 && Id.SlotIndexPlusOne <= SlotsPerBlock)
163 Вызывает checkSlow(Blocks && (Blocks[Id.BlockIndex].MaskAndHashes & (uint64(1) << Id.SlotIndexPlusOne)))
164 Объявляет — FBlock& Block = Blocks[Id.BlockIndex];
165 Обновляет Block.MaskAndHashes операцией &= с ~((uint64(1) << Id.SlotIndexPlusOne) | (uint64(0xff) << (Id.SlotIndexPlusOne * 8)))
166 Операция — ++FreeSlotCount
```

<a id="sym-941027"></a>

## UE::FProbingHashTable::FindFirst

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 174 · function

```
FSlotId UE::FProbingHashTable::FindFirst(uint32 Hash,uint32 & OutIndex) const
```

AST · строки 174–182

```
176 Если (UNLIKELY(BlockCountMinusOne == MAX_uint32))
178   Возвращает {}
180 Объявляет — const uint32 BlockIndex = Hash & BlockCountMinusOne;
181 Возвращает FindNext(FSlotId::Create(BlockIndex, 0), Hash, OutIndex)
```

<a id="sym-941028"></a>

## UE::FProbingHashTable::FindNext

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 189 · function

```
FSlotId UE::FProbingHashTable::FindNext(FSlotId Id,uint32 Hash,uint32 & OutIndex) const
```

AST · строки 189–254

```
191 Вызывает checkSlow(Id.BlockIndex <= BlockCountMinusOne)
194 Объявляет — uint64 HashMsb = uint8(Hash >> 24);
195 Обновляет HashMsb операцией |= с HashMsb << 32
196 Обновляет HashMsb операцией |= с HashMsb << 16
197 Обновляет HashMsb операцией |= с HashMsb << 8
199 Объявляет — uint32 BlockIndex = Id.BlockIndex;
200 Объявляет — uint32 SlotIndexPlusOne = Id.SlotIndexPlusOne;
201 Объявляет — uint32 SlotMask = (uint32(0xff) << SlotIndexPlusOne) & 0xff;
204 Операция — ++SlotIndexPlusOne
205 Обновляет SlotMask операцией &= с SlotMask - 1
207 Цикл — for (;;)
209   Объявляет — const FBlock& Block = Blocks[BlockIndex];
210   Если (Block.MaskAndHashes & SlotMask)
213     Объявляет — uint64 MatchingSlotMask = Block.MaskAndHashes ^ HashMsb;
215     Обновляет MatchingSlotMask операцией |= с MatchingSlotMask >> 4
216     Обновляет MatchingSlotMask операцией |= с MatchingSlotMask >> 2
217     Обновляет MatchingSlotMask операцией |= с MatchingSlotMask >> 1
219     Записывает в MatchingSlotMask значение ~MatchingSlotMask & 0x0101010101010101
221     Записывает в MatchingSlotMask значение (MatchingSlotMask * 0x0102040810204080) >> 56
223     Обновляет MatchingSlotMask операцией &= с uint64(0xff) << SlotIndexPlusOne
225     Обновляет MatchingSlotMask операцией &= с Block.MaskAndHashes
228     Цикл — for (; MatchingSlotMask; MatchingSlotMask &= MatchingSlotMask - 1)
230       Записывает в SlotIndexPlusOne значение FMath::CountTrailingZeros((uint32)MatchingSlotMask)
231       Объявляет — const FSlot& Slot = Block.Slots[SlotIndexPlusOne - 1];
232       Если (Slot.Hash == Hash)
234         Записывает в OutIndex значение Slot.Index
235         Возвращает FSlotId::Create(BlockIndex, SlotIndexPlusOne)
241   Если (Block.MaskAndHashes & FBlock::ProbeMask)
243     Записывает в BlockIndex значение (BlockIndex + 1) & BlockCountMinusOne
244     Если (BlockIndex != Id.BlockIndex)
246       Записывает в SlotIndexPlusOne значение 1
247       Записывает в SlotMask значение FBlock::SlotMask
248       Переходит к следующей итерации — continue;
252   Возвращает {}
```

<a id="sym-941029"></a>

## UE::FProbingHashTable::operator []

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 259 · function

```
uint32 & UE::FProbingHashTable::operator [](FSlotId Id)
```

Границы Ctags · строки 259–265

```
261 Вызывает checkSlow(Id.BlockIndex <= BlockCountMinusOne)
262 Вызывает checkSlow(Id.SlotIndexPlusOne >= 1 && Id.SlotIndexPlusOne <= SlotsPerBlock)
263 Вызывает checkSlow(Blocks && (Blocks[Id.BlockIndex].MaskAndHashes & (uint64(1) << Id.SlotIndexPlusOne)))
264 Возвращает Blocks[Id.BlockIndex].Slots[Id.SlotIndexPlusOne - 1].Index
```

<a id="sym-941030"></a>

## UE::FProbingHashTable::EnsureAdditionalCapacity

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 273 · function

```
void UE::FProbingHashTable::EnsureAdditionalCapacity(uint32 Capacity)
```

AST · строки 273–279

```
275 Если (Capacity > FreeSlotCount)
277   Вызывает ExpandCapacity(Capacity - FreeSlotCount)
```

<a id="sym-941031"></a>

## UE::FProbingHashTable::FConstIterator::FConstIterator

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 284 · prototype

```
UE::FProbingHashTable::FConstIterator::FConstIterator()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941032"></a>

## UE::FProbingHashTable::FConstIterator::FConstIterator

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 286 · function

```
UE::FProbingHashTable::FConstIterator::FConstIterator(const FProbingHashTable & HashTable)
```

AST · строки 286–292

```
287 Инициализирует — : Block(HashTable.Blocks) , BlockCount(HashTable.BlockCountMinusOne + 1) , SlotMask(BlockCount ? (Block->MaskAndHashes & FBlock::SlotMask) : 0)
291 Операция — ++*this
```

<a id="sym-941033"></a>

## UE::FProbingHashTable::FConstIterator::operator ++

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 294 · function

```
FConstIterator & UE::FProbingHashTable::FConstIterator::operator ++()
```

Границы Ctags · строки 294–313

```
296 Если (BlockCount)
298   Цикл с условием — while (SlotMask == 0)
300     Если (--BlockCount == 0)
302       Записывает в Block значение nullptr
303       Записывает в SlotIndex значение 0
304       Возвращает *this
306     Операция — ++Block
307     Записывает в SlotMask значение Block->MaskAndHashes & FBlock::SlotMask
309   Записывает в SlotIndex значение (uint8)FMath::CountTrailingZeros(SlotMask) - 1
310   Обновляет SlotMask операцией &= с SlotMask - 1
312 Возвращает *this
```

<a id="sym-941034"></a>

## UE::FProbingHashTable::FConstIterator::operator bool

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 315 · function

```
UE::FProbingHashTable::FConstIterator::operator bool() const
```

Результат определяет оператор > для левого операнда BlockCount и правого операнда 0.

Границы Ctags · строки 315–318

```
317 Возвращает BlockCount > 0
```

<a id="sym-941035"></a>

## UE::FProbingHashTable::FConstIterator::operator ==

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 320 · function

```
bool UE::FProbingHashTable::FConstIterator::operator ==(const FConstIterator & Other) const
```

AST · строки 320–323

```
322 Возвращает Block == Other.Block && SlotIndex == Other.SlotIndex
```

<a id="sym-941036"></a>

## UE::FProbingHashTable::FConstIterator::operator *

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 325 · function

```
UE_REWRITE uint32 UE::FProbingHashTable::FConstIterator::operator *() const
```

Возвращает результат GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает GetIndex()
```

<a id="sym-941037"></a>

## UE::FProbingHashTable::FConstIterator::GetHash

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 330 · function

```
uint32 UE::FProbingHashTable::FConstIterator::GetHash() const
```

AST · строки 330–333

```
332 Возвращает Block->Slots[SlotIndex].Hash
```

<a id="sym-941038"></a>

## UE::FProbingHashTable::FConstIterator::GetIndex

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 335 · function

```
uint32 UE::FProbingHashTable::FConstIterator::GetIndex() const
```

AST · строки 335–338

```
337 Возвращает Block->Slots[SlotIndex].Index
```

<a id="sym-941039"></a>

## UE::FProbingHashTable::CreateConstIterator

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 347 · function

```
UE_REWRITE FConstIterator UE::FProbingHashTable::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает FConstIterator(*this)
```

<a id="sym-941040"></a>

## UE::FProbingHashTable::ExpandCapacity

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 354 · function

```
FORCENOINLINE void UE::FProbingHashTable::ExpandCapacity(const uint32 SlotCount)
```

AST с фрагментами · строки 354–374

```
356 Объявляет — FConstIterator It(*this);
357 Объявляет — FBlock* OldBlocks = Blocks;
358 Операция — ON_SCOPE_EXIT { delete[] OldBlocks; }
360 Объявляет — const uint32 MinCapacity = CalculateCapacity(BlockCountMinusOne + 1) + SlotCount;
361 Объявляет — const uint32 MinBlockCount = FMath::DivideAndRoundUp(MinCapacity + MinCapacity * (MaxLoadFactorDen - MaxLoadFactorNum) / MaxLoadFactorNum, SlotsPerBlock);
363 Объявляет — const uint32 BlockCount = FMath::Max(16u, FMath::RoundUpToPowerOfTwo(MinBlockCount));
364 Записывает в BlockCountMinusOne значение BlockCount - 1
365 Записывает в Blocks значение new FBlock[BlockCount]
367 Записывает в FreeSlotCount значение CalculateCapacity(BlockCount)
370 Цикл — for (; It; ++It)
372   Вызывает Add(It.GetHash(), It.GetIndex())
```

<a id="sym-941041"></a>

## UE::FProbingHashTable::CalculateCapacity

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 377 · function

```
uint32 UE::FProbingHashTable::CalculateCapacity(uint32 BlockCount)
```

AST · строки 377–382

```
379 Объявляет — constexpr uint32_t Multiplier = SlotsPerBlock * MaxLoadFactorNum / MaxLoadFactorDen;
380 Объявляет — constexpr uint32_t Remainder = SlotsPerBlock * MaxLoadFactorNum - Multiplier * MaxLoadFactorDen;
381 Возвращает BlockCount * Multiplier + BlockCount * Remainder / MaxLoadFactorDen
```

<a id="sym-941042"></a>

## UE::begin

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 384 · function

```
UE_REWRITE FConstIterator UE::begin(const FProbingHashTable & HashTable)
```

Возвращает результат FConstIterator с аргументами HashTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает FConstIterator(HashTable)
```

<a id="sym-941043"></a>

## UE::end

Source/Developer/DerivedDataCache/Internal/Containers/ProbingHashTable.h, строка 385 · function

```
FConstIterator UE::end(const FProbingHashTable & HashTable)
```

Возвращает результат FConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает FConstIterator()
```

<a id="sym-941044"></a>

## UE::DerivedData::FCacheKeyFilter::Parse

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 42 · prototype

```
UE_API FCacheKeyFilter UE::DerivedData::FCacheKeyFilter::Parse(const TCHAR * Config,const TCHAR * BucketPrefix,const TCHAR * KeyPrefix,float DefaultRate=0.0f)
```

Комментарий исходника

```
Parses a filter from a configuration string.

Example:
- Config = "-DDC-Verify=Texture@2.5+StaticMesh -Unused -DDC-Verify=Audio@75"
- BucketPrefix = "-DDC-Verify="
- DefaultRate = 50.0f
- Filter matches Texture at a rate of 2.5%, StaticMesh at a rate of 100%,
  Audio at a rate of 75%, and everything else at a rate of 50%.

- Config = "-DDC-All-MissTypes=StaticMesh@50 -DDC-All-MissKeys=Texture/0123456789abcdef0123456789abcdef01234567"
- BucketPrefix = "-DDC-All-MissTypes="
- KeyPrefix = "-DDC-All-MissKeys="
- Filter matches StaticMesh at 50%, the single Texture key specified, and everything else at a rate of 0%.

Multiple buckets or keys in one argument are delimited by '+' or ','.

@param Config         The configuration in the form of command line parameters.
@param BucketPrefix   The prefix of the parameter to parse the bucket filter from. Disabled if null.
@param KeyPrefix      The prefix of the parameter to parse the key filter from. Disabled if null.
@param DefaultRate    The default rate at which to apply the filter. [0, 100]
```

<a id="sym-941045"></a>

## UE::DerivedData::FCacheKeyFilter::SetSalt

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 50 · prototype

```
UE_API void UE::DerivedData::FCacheKeyFilter::SetSalt(uint32 Salt)
```

[Разбор связанной реализации](symbols-0942.md#sym-941857)

Комментарий исходника

```
Accesses the salt that is combined with the cache key for filtering.

The filter will always produce the same output for a fixed pair of salt and key. To change
the behavior of the filter between sessions, the salt is assigned randomly by default.
```

<a id="sym-941046"></a>

## UE::DerivedData::FCacheKeyFilter::GetSalt

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 51 · prototype

```
UE_API uint32 UE::DerivedData::FCacheKeyFilter::GetSalt() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941858)

<a id="sym-941047"></a>

## UE::DerivedData::FCacheKeyFilter::RequiresSalt

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 52 · prototype

```
UE_API bool UE::DerivedData::FCacheKeyFilter::RequiresSalt() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941859)

<a id="sym-941048"></a>

## UE::DerivedData::FCacheKeyFilter::IsMatch

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 55 · prototype

```
UE_API bool UE::DerivedData::FCacheKeyFilter::IsMatch(const FCacheKey & Key) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941861)

Комментарий исходника

```
Returns true if the filter matches the key. The output is the same until the salt changes.
```

<a id="sym-941049"></a>

## UE::DerivedData::FCacheKeyFilter::operator bool

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheKeyFilter.h, строка 58 · function

```
UE::DerivedData::FCacheKeyFilter::operator bool() const
```

Возвращает результат State.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–58

```
58 Возвращает State.IsValid()
```

<a id="sym-941050"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 22 · prototype

```
UE_API FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,ECacheMethod Method)
```

[Разбор связанной реализации](symbols-0942.md#sym-941865)

<a id="sym-941051"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 23 · prototype

```
UE_API FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,ECacheMethod Method)
```

[Разбор связанной реализации](symbols-0942.md#sym-941866)

<a id="sym-941052"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 24 · prototype

```
UE_API FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,ECacheMethod Method)
```

[Разбор связанной реализации](symbols-0942.md#sym-941867)

<a id="sym-941053"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 26 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(ECacheMethod & OutMethod,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941868)

<a id="sym-941054"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 27 · prototype

```
UE_API bool UE::DerivedData::TryLexFromString(ECacheMethod & OutMethod,FWideStringView String)
```

[Разбор связанной реализации](symbols-0942.md#sym-941869)

<a id="sym-941055"></a>

## UE::DerivedData::FCacheMethodFilter::Parse

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 33 · prototype

```
UE_API FCacheMethodFilter UE::DerivedData::FCacheMethodFilter::Parse(FStringView MethodNames)
```

[Разбор связанной реализации](symbols-0942.md#sym-941870)

Комментарий исходника

```
Parse from method names delimited by ',' or '+'.
```

<a id="sym-941056"></a>

## UE::DerivedData::FCacheMethodFilter::IsMatch

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheMethod.h, строка 35 · function

```
bool UE::DerivedData::FCacheMethodFilter::IsMatch(ECacheMethod Method) const
```

AST · строки 35–38

```
37 Возвращает (MethodMask & (1 << uint32(Method))) == 0
```

<a id="sym-941057"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 31 · prototype

```
UE_API void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCachePutRequest> Requests,TConstArrayView<FCachePutResponse> Responses,EPriority Priority)
```

[Разбор связанной реализации](symbols-0942.md#sym-941999)

<a id="sym-941058"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 32 · prototype

```
UE_API void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetRequest> Requests,TConstArrayView<FCacheGetResponse> Responses,EPriority Priority)
```

[Разбор связанной реализации](symbols-0942.md#sym-942000)

<a id="sym-941059"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 33 · prototype

```
UE_API void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCachePutValueRequest> Requests,TConstArrayView<FCachePutValueResponse> Responses,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942001)

<a id="sym-941060"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 34 · prototype

```
UE_API void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetValueRequest> Requests,TConstArrayView<FCacheGetValueResponse> Responses,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942002)

<a id="sym-941061"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 35 · prototype

```
UE_API void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetChunkRequest> Requests,TConstArrayView<FCacheGetChunkResponse> Responses,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942003)

<a id="sym-941062"></a>

## UE::DerivedData::ICacheReplayWriter::~ICacheReplayWriter

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 37 · prototype

```
UE::DerivedData::ICacheReplayWriter::~ICacheReplayWriter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941063"></a>

## UE::DerivedData::ICacheReplayWriter::SerializeBatch

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 40 · prototype

```
void UE::DerivedData::ICacheReplayWriter::SerializeBatch(const FCbWriter & Batch)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941064"></a>

## UE::DerivedData::ICacheReplayReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 46 · prototype

```
void UE::DerivedData::ICacheReplayReader::Read(TConstArrayView<FCachePutRequest> Requests,TConstArrayView<FCachePutResponse> Responses,EPriority Priority)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941065"></a>

## UE::DerivedData::ICacheReplayReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 47 · prototype

```
void UE::DerivedData::ICacheReplayReader::Read(TConstArrayView<FCacheGetRequest> Requests,TConstArrayView<FCacheGetResponse> Responses,EPriority Priority)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941066"></a>

## UE::DerivedData::ICacheReplayReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 48 · prototype

```
void UE::DerivedData::ICacheReplayReader::Read(TConstArrayView<FCachePutValueRequest> Requests,TConstArrayView<FCachePutValueResponse> Responses,EPriority Priority)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941067"></a>

## UE::DerivedData::ICacheReplayReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 49 · prototype

```
void UE::DerivedData::ICacheReplayReader::Read(TConstArrayView<FCacheGetValueRequest> Requests,TConstArrayView<FCacheGetValueResponse> Responses,EPriority Priority)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941068"></a>

## UE::DerivedData::ICacheReplayReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 50 · prototype

```
void UE::DerivedData::ICacheReplayReader::Read(TConstArrayView<FCacheGetChunkRequest> Requests,TConstArrayView<FCacheGetChunkResponse> Responses,EPriority Priority)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941069"></a>

## UE::DerivedData::ICacheReplayReader::~ICacheReplayReader

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 52 · prototype

```
UE::DerivedData::ICacheReplayReader::~ICacheReplayReader()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941070"></a>

## UE::DerivedData::ICacheReplayReader::SerializeBatch

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 55 · prototype

```
bool UE::DerivedData::ICacheReplayReader::SerializeBatch(FCbObjectView Batch)
```

[Разбор связанной реализации](symbols-0943.md#sym-942006)

Комментарий исходника

```
Do not call directly unless forwarding from another ICacheReplayReader.
```

<a id="sym-941071"></a>

## UE::DerivedData::CreateReplayArchiveWriter

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 64 · prototype

```
UE_API TUniquePtr<ICacheReplayWriter> UE::DerivedData::CreateReplayArchiveWriter(TNotNull<TUniquePtr<FArchive>> Ar,uint64 CompressionBlockSize=256* 1024)
```

[Разбор связанной реализации](symbols-0943.md#sym-942018)

Комментарий исходника

```
Create a cache replay writer that serializes into an archive.

@param Ar   Archive to serialize to, and delete when the writer is deleted.
@param CompressionBlockSize   Power-of-two block size or zero to disable compression.
```

<a id="sym-941072"></a>

## UE::DerivedData::ReadReplayFromArchive

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 71 · prototype

```
UE_API bool UE::DerivedData::ReadReplayFromArchive(ICacheReplayReader & Reader,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0943.md#sym-942021)

Комментарий исходника

```
Reads a replay from an archive that was created by CreateReplayArchiveWriter.

@return True if the replay was serialized successfully, otherwise false.
```

<a id="sym-941073"></a>

## UE::DerivedData::ReadReplayFromFile

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 72 · prototype

```
UE_API bool UE::DerivedData::ReadReplayFromFile(ICacheReplayReader & Reader,const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942022)

<a id="sym-941074"></a>

## UE::DerivedData::FCacheReplayForwardingReader::FCacheReplayForwardingReader

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 80 · function

```
UE::DerivedData::FCacheReplayForwardingReader::FCacheReplayForwardingReader(ICacheReplayWriter & TargetWriter)
```

AST · строки 80–83

```
81 Инициализирует — : Writer(TargetWriter)
82 Пустое тело функции.
```

<a id="sym-941075"></a>

## UE::DerivedData::FCacheReplayForwardingReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 85 · function

```
void UE::DerivedData::FCacheReplayForwardingReader::Read(TConstArrayView<FCachePutRequest> Requests,TConstArrayView<FCachePutResponse> Responses,EPriority Priority)
```

Передаёт управление Writer.Write с аргументами Requests, Responses, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Writer.Write(Requests, Responses, Priority)
```

<a id="sym-941076"></a>

## UE::DerivedData::FCacheReplayForwardingReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 90 · function

```
void UE::DerivedData::FCacheReplayForwardingReader::Read(TConstArrayView<FCacheGetRequest> Requests,TConstArrayView<FCacheGetResponse> Responses,EPriority Priority)
```

Передаёт управление Writer.Write с аргументами Requests, Responses, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Writer.Write(Requests, Responses, Priority)
```

<a id="sym-941077"></a>

## UE::DerivedData::FCacheReplayForwardingReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 95 · function

```
void UE::DerivedData::FCacheReplayForwardingReader::Read(TConstArrayView<FCachePutValueRequest> Requests,TConstArrayView<FCachePutValueResponse> Responses,EPriority Priority)
```

Передаёт управление Writer.Write с аргументами Requests, Responses, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Writer.Write(Requests, Responses, Priority)
```

<a id="sym-941078"></a>

## UE::DerivedData::FCacheReplayForwardingReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 100 · function

```
void UE::DerivedData::FCacheReplayForwardingReader::Read(TConstArrayView<FCacheGetValueRequest> Requests,TConstArrayView<FCacheGetValueResponse> Responses,EPriority Priority)
```

Передаёт управление Writer.Write с аргументами Requests, Responses, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Writer.Write(Requests, Responses, Priority)
```

<a id="sym-941079"></a>

## UE::DerivedData::FCacheReplayForwardingReader::Read

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 105 · function

```
void UE::DerivedData::FCacheReplayForwardingReader::Read(TConstArrayView<FCacheGetChunkRequest> Requests,TConstArrayView<FCacheGetChunkResponse> Responses,EPriority Priority)
```

Передаёт управление Writer.Write с аргументами Requests, Responses, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Writer.Write(Requests, Responses, Priority)
```

<a id="sym-941080"></a>

## UE::DerivedData::FCacheReplayReader::FCacheReplayReader

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 119 · prototype

```
UE_API UE::DerivedData::FCacheReplayReader::FCacheReplayReader(ILegacyCacheStore * TargetCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-941081"></a>

## UE::DerivedData::FCacheReplayReader::SetKeyFilter

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 121 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::SetKeyFilter(FCacheKeyFilter KeyFilter)
```

[Разбор связанной реализации](symbols-0943.md#sym-942069)

<a id="sym-941082"></a>

## UE::DerivedData::FCacheReplayReader::SetMethodFilter

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 122 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::SetMethodFilter(FCacheMethodFilter MethodFilter)
```

[Разбор связанной реализации](symbols-0943.md#sym-942070)

<a id="sym-941083"></a>

## UE::DerivedData::FCacheReplayReader::SetPolicyTransform

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 123 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::SetPolicyTransform(ECachePolicy AddFlags,ECachePolicy RemoveFlags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942071)

<a id="sym-941084"></a>

## UE::DerivedData::FCacheReplayReader::SetPriorityOverride

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 124 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::SetPriorityOverride(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942072)

<a id="sym-941085"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromFileAsync

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 126 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::ReadFromFileAsync(const TCHAR * ReplayPath,ICacheStoreOwner & Owner,uint64 ScratchSize=DefaultScratchSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942064)

<a id="sym-941086"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromFile

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 127 · prototype

```
UE_API bool UE::DerivedData::FCacheReplayReader::ReadFromFile(const TCHAR * ReplayPath,uint64 ScratchSize=DefaultScratchSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942065)

<a id="sym-941087"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromArchive

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 128 · prototype

```
UE_API bool UE::DerivedData::FCacheReplayReader::ReadFromArchive(FArchive & ReplayAr,uint64 ScratchSize=DefaultScratchSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942066)

<a id="sym-941088"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromObject

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 129 · prototype

```
UE_API bool UE::DerivedData::FCacheReplayReader::ReadFromObject(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-0943.md#sym-942067)

<a id="sym-941089"></a>

## UE::DerivedData::FCacheReplayReader::WaitForAsyncReads

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheReplay.h, строка 131 · prototype

```
UE_API void UE::DerivedData::FCacheReplayReader::WaitForAsyncReads()
```

[Разбор связанной реализации](symbols-0943.md#sym-942068)

<a id="sym-941090"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 22 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCachePutRequest & Request)
```

Возвращает результат Request.Record.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает Request.Record.GetKey()
```

<a id="sym-941091"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 33 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetRequest & Request)
```

Границы Ctags · строки 33–33

```
33 Возвращает Request.Key
```

<a id="sym-941092"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 44 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCachePutValueRequest & Request)
```

Границы Ctags · строки 44–44

```
44 Возвращает Request.Key
```

<a id="sym-941093"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 55 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetValueRequest & Request)
```

Границы Ctags · строки 55–55

```
55 Возвращает Request.Key
```

<a id="sym-941094"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 66 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetChunkRequest & Request)
```

Границы Ctags · строки 66–66

```
66 Возвращает Request.Key
```

<a id="sym-941095"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 77 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCachePutResponse & Response)
```

Возвращает результат Response.Record.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает Response.Record.GetKey()
```

<a id="sym-941096"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 88 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetResponse & Response)
```

Возвращает результат Response.Record.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–88

```
88 Возвращает Response.Record.GetKey()
```

<a id="sym-941097"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 99 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCachePutValueResponse & Response)
```

Границы Ctags · строки 99–99

```
99 Возвращает Response.Key
```

<a id="sym-941098"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 110 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetValueResponse & Response)
```

Границы Ctags · строки 110–110

```
110 Возвращает Response.Key
```

<a id="sym-941099"></a>

## UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 121 · function

```
const FCacheKey & UE::DerivedData::Private::TCacheRequestResponseTraits::GetKey(const FCacheGetChunkResponse & Response)
```

Границы Ctags · строки 121–121

```
121 Возвращает Response.Key
```

<a id="sym-941100"></a>

## UE::DerivedData::GetCacheKey

Source/Developer/DerivedDataCache/Internal/DerivedDataCacheTraits.h, строка 145 · function

```
decltype(Private::TCacheRequestResponseTraits<RequestOrResponseType>::GetKey (Request)) UE::DerivedData::GetCacheKey(const RequestOrResponseType & Request)
```

AST · строки 145–148

```
147 Возвращает Private::TCacheRequestResponseTraits<RequestOrResponseType>::GetKey(Request)
```

<a id="sym-941101"></a>

## UE::DerivedData::Config::FConfigIterator::FConfigIterator

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 25 · prototype

```
UE_API UE::DerivedData::Config::FConfigIterator::FConfigIterator(FStringView Config)
```

[Разбор связанной реализации](symbols-0943.md#sym-942466)

<a id="sym-941102"></a>

## UE::DerivedData::Config::FConfigIterator::operator ++

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 27 · prototype

```
UE_API FConfigIterator & UE::DerivedData::Config::FConfigIterator::operator ++()
```

[Разбор связанной реализации](symbols-0943.md#sym-942467)

<a id="sym-941103"></a>

## UE::DerivedData::Config::FConfigIterator::HasError

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 29 · function

```
bool UE::DerivedData::Config::FConfigIterator::HasError() const
```

AST · строки 29–29

```
29 Возвращает bError
```

<a id="sym-941104"></a>

## UE::DerivedData::Config::FConfigIterator::operator bool

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 30 · function

```
UE::DerivedData::Config::FConfigIterator::operator bool() const
```

Возвращает результат применения оператора ! к bAtEnd.

Границы Ctags · строки 30–30

```
30 Возвращает !bAtEnd
```

<a id="sym-941105"></a>

## UE::DerivedData::Config::FConfigIterator::GetName

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 31 · function

```
const FStringView & UE::DerivedData::Config::FConfigIterator::GetName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Name
```

<a id="sym-941106"></a>

## UE::DerivedData::Config::FConfigIterator::GetValue

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 32 · function

```
const FStringView & UE::DerivedData::Config::FConfigIterator::GetValue() const
```

Границы Ctags · строки 32–32

```
32 Возвращает Value
```

<a id="sym-941107"></a>

## UE::DerivedData::Config::ParseQuotedString

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 50 · prototype

```
UE_API FStringView UE::DerivedData::Config::ParseQuotedString(FStringView String,FStringBuilderBase & OutScratch)
```

[Разбор связанной реализации](symbols-0943.md#sym-942468)

Комментарий исходника

```
Returns the possibly-quoted string, with quotes removed and escapes processed.

@param String       View of a string that may be surrounded by quotes and may contain escaped characters.
@param OutScratch   Builder to use as scratch space when processing escape sequences.
@return A view into String if there are no escapes, and a view into OutScratch otherwise.
```

<a id="sym-941108"></a>

## UE::DerivedData::Config::FindFirstFieldValue

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 53 · prototype

```
UE_API bool UE::DerivedData::Config::FindFirstFieldValue(FStringView Config,FStringView Name,FStringView & OutValue)
```

[Разбор связанной реализации](symbols-0943.md#sym-942469)

Комментарий исходника

```
Finds the first field in Config matching Name case-insensitively.
```

<a id="sym-941109"></a>

## UE::DerivedData::Config::VisitFieldValues

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 56 · prototype

```
UE_API bool UE::DerivedData::Config::VisitFieldValues(FStringView Config,FStringView Name,TFunctionWithContext<void (FStringView)> OnValue)
```

[Разбор связанной реализации](symbols-0943.md#sym-942470)

Комментарий исходника

```
Visits every field in Config matching Name case-insensitively.
```

<a id="sym-941110"></a>

## UE::DerivedData::Config::TrySplitNameAndConfig

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 59 · prototype

```
UE_API bool UE::DerivedData::Config::TrySplitNameAndConfig(FStringView Value,FStringView & OutName,FStringView & OutConfig)
```

[Разбор связанной реализации](symbols-0943.md#sym-942471)

Комментарий исходника

```
Splits "Name(Config)" to ("Name", "(Config)"), "Name" to ("Name", ""), "(Config)" to ("", "(Config)").
```

<a id="sym-941111"></a>

## UE::DerivedData::Config::AppendConfig

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 62 · prototype

```
UE_API void UE::DerivedData::Config::AppendConfig(FStringBuilderBase & OutConfig,FStringView Name,FStringView Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942472)

Комментарий исходника

```
Appends "Name=Value", or "Name" if Value is empty, with extra whitespace removed from any valid nested objects.
```

<a id="sym-941112"></a>

## UE::DerivedData::TryFindCacheGraphConfig

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 80 · prototype

```
UE_API bool UE::DerivedData::TryFindCacheGraphConfig(FStringView GraphNameOrConfig,FStringBuilderBase & OutConfig)
```

[Разбор связанной реализации](symbols-0943.md#sym-942480)

Комментарий исходника

```
Finds the configuration for a cache graph.

Written in the normalized format "(StoreName1, StoreName2, StoreName3)".
Store remapping and inline configuration is stripped from the output.
Example: "(StoreName1=OtherName(Key=Value))" outputs "(StoreName1)".

@param GraphNameOrConfig   Name of the cache graph, which is compared case-insensitively, or a graph configuration.
@param OutConfig           Appended with the configuration for the cache graph if it is found.
@return True if the configuration was found, otherwise false.
```

<a id="sym-941113"></a>

## UE::DerivedData::TryFindCacheStoreConfig

Source/Developer/DerivedDataCache/Internal/DerivedDataConfig.h, строка 98 · prototype

```
UE_API bool UE::DerivedData::TryFindCacheStoreConfig(FStringView StoreName,FStringView GraphNameOrConfig,FStringBuilderBase & OutConfig)
```

[Разбор связанной реализации](symbols-0943.md#sym-942489)

Комментарий исходника

```
Finds the configuration for a cache store, optionally within a specific cache graph.

The optional cache graph may contain configuration overrides for the cache store.
The configuration is appended to OutConfig from most-derived to least-derived,
such that FParse::Value() will see override values before base values.

Written in the normalized format "(Type=Value, Key1=Value1, Key2=Value2, Value3)".
Store inheritance is stripped from the output.
Example: "(Base=OtherStore, Key1 = Value1, Value2)" outputs "(Key1=Value1, Value2, KeyFromOtherStore=OtherValue)".

@param StoreName           Name of the cache store, which is compared case-insensitively.
@param GraphNameOrConfig   Name of the cache graph, which is compared case-insensitively, or a graph configuration.
@param OutConfig           Appended with the configuration for the cache store if it is found.
@return True if the configuration was found, otherwise false.
```

<a id="sym-941114"></a>

## TBatchView::TBatchView

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 26 · prototype

```
TBatchView::TBatchView()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941115"></a>

## TBatchView::TBatchView

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 35 · function

```
TBatchView::TBatchView(TArrayView<T> InItems,ShouldAddToBatchFunc && ShouldAddToBatch)
```

AST · строки 35–51

```
36 Инициализирует — : Items(InItems)
38 Если (Items.IsEmpty())
40   Завершает вызов без значения
42 Вызывает ShouldAddToBatch(Items[0])
43 Вызывает BatchStarts.Add(0)
44 Цикл — for (int32 Index = 1; Index < Items.Num(); ++Index)
46   Если (ShouldAddToBatch(Items[Index]) == EBatchView::NewBatch)
48     Вызывает BatchStarts.Add(Index)
```

<a id="sym-941116"></a>

## TBatchView::TIterator::TIterator

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 55 · function

```
TBatchView::TIterator::TIterator(const TBatchView & InBatchList,bool bEnd)
```

AST · строки 55–59

```
56 Инициализирует — : BatchList(InBatchList) , BatchIndex(bEnd ? BatchList.BatchStarts.Num() : 0)
58 Пустое тело функции.
```

<a id="sym-941117"></a>

## TBatchView::TIterator::operator ++

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 60 · function

```
TIterator & TBatchView::TIterator::operator ++()
```

Границы Ctags · строки 60–64

```
62 Операция — BatchIndex++
63 Возвращает *this
```

<a id="sym-941118"></a>

## TBatchView::TIterator::operator *

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 65 · function

```
TArrayView<T> TBatchView::TIterator::operator *() const
```

AST · строки 65–70

```
67 Объявляет — int32 Start = BatchList.BatchStarts[BatchIndex];
68 Объявляет — int32 End = BatchIndex < BatchList.BatchStarts.Num() - 1 ? BatchList.BatchStarts[BatchIndex + 1] : BatchList.Items.Num();
69 Возвращает TArrayView<T>(BatchList.Items.GetData() + Start, End - Start)
```

<a id="sym-941119"></a>

## TBatchView::TIterator::operator !=

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 71 · function

```
bool TBatchView::TIterator::operator !=(TIterator & Other) const
```

Результат определяет оператор != для левого операнда BatchIndex и правого операнда Other.BatchIndex.

AST · строки 71–74

```
73 Возвращает BatchIndex != Other.BatchIndex
```

<a id="sym-941120"></a>

## TBatchView::begin

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 78 · function

```
TIterator TBatchView::begin() const
```

Возвращает результат TIterator с аргументами *this, false /* bEnd */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TIterator(*this, false /* bEnd */)
```

<a id="sym-941121"></a>

## TBatchView::end

Source/Developer/DerivedDataCache/Private/BatchView.h, строка 82 · function

```
TIterator TBatchView::end() const
```

Возвращает результат TIterator с аргументами *this, true /* bEnd */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает TIterator(*this, true /* bEnd */)
```

<a id="sym-941122"></a>

## UE::DerivedData::FDerivedDataBackend::CreateStatic

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 51 · prototype

```
FDerivedDataBackend * UE::DerivedData::FDerivedDataBackend::CreateStatic()
```

[Разбор связанной реализации](symbols-0942.md#sym-941200)

<a id="sym-941123"></a>

## UE::DerivedData::FDerivedDataBackend::GetStatic

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 58 · prototype

```
FDerivedDataBackend & UE::DerivedData::FDerivedDataBackend::GetStatic()
```

[Разбор связанной реализации](symbols-0942.md#sym-941201)

Комментарий исходника

```
Singleton to retrieve the GLOBAL backend

@return Reference to the global cache backend
```

<a id="sym-941124"></a>

## UE::DerivedData::FDerivedDataBackend::~FDerivedDataBackend

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 60 · prototype

```
UE::DerivedData::FDerivedDataBackend::~FDerivedDataBackend()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941125"></a>

## UE::DerivedData::FDerivedDataBackend::GetRoot

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 66 · prototype

```
ILegacyCacheStore & UE::DerivedData::FDerivedDataBackend::GetRoot()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941126"></a>

## UE::DerivedData::FDerivedDataBackend::AddToAsyncCompletionCounter

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 72 · prototype

```
void UE::DerivedData::FDerivedDataBackend::AddToAsyncCompletionCounter(int32 Addend)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941127"></a>

## UE::DerivedData::FDerivedDataBackend::AnyAsyncRequestsRemaining

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 73 · prototype

```
bool UE::DerivedData::FDerivedDataBackend::AnyAsyncRequestsRemaining()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941128"></a>

## UE::DerivedData::FDerivedDataBackend::IsShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 74 · prototype

```
bool UE::DerivedData::FDerivedDataBackend::IsShuttingDown()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941129"></a>

## UE::DerivedData::FDerivedDataBackend::WaitForQuiescence

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 75 · prototype

```
void UE::DerivedData::FDerivedDataBackend::WaitForQuiescence(bool bShutdown=false)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941130"></a>

## UE::DerivedData::FDerivedDataBackend::GetUsingSharedDDC

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 76 · prototype

```
bool UE::DerivedData::FDerivedDataBackend::GetUsingSharedDDC() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941131"></a>

## UE::DerivedData::FDerivedDataBackend::GetGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 77 · prototype

```
const TCHAR * UE::DerivedData::FDerivedDataBackend::GetGraphName() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941132"></a>

## UE::DerivedData::FDerivedDataBackend::GetDefaultGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 78 · prototype

```
const TCHAR * UE::DerivedData::FDerivedDataBackend::GetDefaultGraphName() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941133"></a>

## UE::DerivedData::FDerivedDataBackend::MountPakFile

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 85 · prototype

```
ILegacyCacheStore * UE::DerivedData::FDerivedDataBackend::MountPakFile(const TCHAR * PakFilename)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941134"></a>

## UE::DerivedData::FDerivedDataBackend::UnmountPakFile

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 92 · prototype

```
bool UE::DerivedData::FDerivedDataBackend::UnmountPakFile(const TCHAR * PakFilename)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941135"></a>

## UE::DerivedData::FDerivedDataBackend::GatherUsageStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 97 · prototype

```
TSharedRef<FDerivedDataCacheStatsNode> UE::DerivedData::FDerivedDataBackend::GatherUsageStats() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941136"></a>

## UE::DerivedData::FDerivedDataBackend::GatherResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 99 · prototype

```
void UE::DerivedData::FDerivedDataBackend::GatherResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941137"></a>

## UE::DerivedData::FDerivedDataBackend::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 101 · prototype

```
void UE::DerivedData::FDerivedDataBackend::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-941138"></a>

## UE::DerivedData::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 106 · function

```
const TCHAR * UE::DerivedData::LexToString(EBackendSpeedClass SpeedClass)
```

AST · строки 106–124

```
108 Выбор ветви — switch (SpeedClass)
110   Ветка EBackendSpeedClass::Unknown
111     Возвращает TEXT("Unknown")
112   Ветка EBackendSpeedClass::Slow
113     Возвращает TEXT("Slow")
114   Ветка EBackendSpeedClass::Ok
115     Возвращает TEXT("Ok")
116   Ветка EBackendSpeedClass::Fast
117     Возвращает TEXT("Fast")
118   Ветка EBackendSpeedClass::Local
119     Возвращает TEXT("Local")
122 Вызывает checkNoEntry()
123 Возвращает TEXT("Unknown value! (Update LexToString!)")
```

<a id="sym-941139"></a>

## UE::DerivedData::LexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataBackendInterface.h, строка 126 · function

```
void UE::DerivedData::LexFromString(EBackendSpeedClass & OutValue,const TCHAR * Buffer)
```

AST · строки 126–146

```
128 Записывает в OutValue значение EBackendSpeedClass::Unknown
130 Если (FCString::Stricmp(Buffer, TEXT("Slow")) == 0)
132   Записывает в OutValue значение EBackendSpeedClass::Slow
134 Иначе
134   Если (FCString::Stricmp(Buffer, TEXT("Ok")) == 0)
136     Записывает в OutValue значение EBackendSpeedClass::Ok
138   Иначе
138     Если (FCString::Stricmp(Buffer, TEXT("Fast")) == 0)
140       Записывает в OutValue значение EBackendSpeedClass::Fast
142     Иначе
142       Если (FCString::Stricmp(Buffer, TEXT("Local")) == 0)
144         Записывает в OutValue значение EBackendSpeedClass::Local
```

<a id="sym-941140"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY(LogDerivedDataCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-941141"></a>

## LLM_DEFINE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 43 · prototype

```
LLM_DEFINE_TAG(UntaggedDDCResult)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-941142"></a>

## LLM_DEFINE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 44 · prototype

```
LLM_DEFINE_TAG(DDCBackend)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-941143"></a>

## UE::DerivedData::CreateCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 57 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreAsync(ICacheStoreOwner & Owner,ILegacyCacheStore * InnerBackend,IMemoryCacheStore * MemoryCache,bool bDeleteInnerCache)
```

[Разбор связанной реализации](symbols-0943.md#sym-942186)

<a id="sym-941144"></a>

## UE::DerivedData::CreateCacheStoreHierarchy

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 58 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreHierarchy(ICacheStoreOwner * & OutOwner,ICacheStoreMaintainer * & OutMaintainer,TFunctionRef<void (IMemoryCacheStore * &)> MemoryCacheCreator)
```

[Разбор связанной реализации](symbols-0943.md#sym-942363)

<a id="sym-941145"></a>

## UE::DerivedData::CreateCacheStoreThrottle

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 59 · prototype

```
ICacheStoreOwner * UE::DerivedData::CreateCacheStoreThrottle(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942400)

<a id="sym-941146"></a>

## UE::DerivedData::CreateCacheStoreDebug

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 60 · prototype

```
ICacheStoreOwner * UE::DerivedData::CreateCacheStoreDebug(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942203)

<a id="sym-941147"></a>

## UE::DerivedData::CreateCacheStoreVerify

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 61 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreVerify(ILegacyCacheStore * InnerCache,bool bPutOnError)
```

[Разбор связанной реализации](symbols-0943.md#sym-942454)

<a id="sym-941148"></a>

## UE::DerivedData::TryCreateCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 62 · prototype

```
ILegacyCacheStore * UE::DerivedData::TryCreateCacheStoreReplay(ILegacyCacheStore * InnerCache,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942076)

<a id="sym-941149"></a>

## UE::DerivedData::CreateFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 64 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateFileSystemCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942855)

<a id="sym-941150"></a>

## UE::DerivedData::CreateHttpCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 65 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateHttpCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943089)

<a id="sym-941151"></a>

## UE::DerivedData::CreateMemoryCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 66 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateMemoryCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943116)

<a id="sym-941152"></a>

## UE::DerivedData::CreatePakFileCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 67 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreatePakFileCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943217)

<a id="sym-941153"></a>

## UE::DerivedData::CreateS3CacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 68 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateS3CacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943322)

<a id="sym-941154"></a>

## UE::DerivedData::CreateZenCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 69 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateZenCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943483)

<a id="sym-941155"></a>

## UE::DerivedData::CreateMemoryCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 71 · prototype

```
void UE::DerivedData::CreateMemoryCacheStore(IMemoryCacheStore * & OutCache,const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943115)

<a id="sym-941156"></a>

## UE::DerivedData::CreatePakFileCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 72 · prototype

```
IPakFileCacheStore * UE::DerivedData::CreatePakFileCacheStore(const TCHAR * Name,const TCHAR * Filename,bool bWriting,bool bCompressed,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943216)

<a id="sym-941157"></a>

## UE::DerivedData::FDerivedDataBackendGraph::FDerivedDataBackendGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 84 · function

```
UE::DerivedData::FDerivedDataBackendGraph::FDerivedDataBackendGraph()
```

AST · строки 84–89

```
87 Вызывает check(IsInGameThread())
88 Вызывает check(GConfig && GConfig->IsReadyForUse())
```

<a id="sym-941158"></a>

## UE::DerivedData::FDerivedDataBackendGraph::TryCreate

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 91 · function

```
FDerivedDataBackendGraph * UE::DerivedData::FDerivedDataBackendGraph::TryCreate(FStringView GraphNameOrConfig)
```

AST · строки 91–101

```
93 Объявляет — FDerivedDataBackendGraph* Graph = new FDerivedDataBackendGraph();
94 Если (Graph->CreateGraph(GraphNameOrConfig))
96   Вызывает Graph->PostCreateGraph()
97   Возвращает Graph
99 Операция — delete Graph
100 Возвращает nullptr
```

<a id="sym-941159"></a>

## UE::DerivedData::FDerivedDataBackendGraph::CreateGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 104 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::CreateGraph(FStringView GraphNameOrConfig)
```

AST · строки 104–109

```
106 Записывает в ActiveGraphName значение GraphNameOrConfig
107 Объявляет — FParsedNodeMap ParsedNodes;
108 Возвращает ParseGraph(ActiveGraphName, ParsedNodes) && Hierarchy->HasAllFlags(ECacheStoreFlags::Query | ECacheStoreFlags::Store)
```

<a id="sym-941160"></a>

## UE::DerivedData::FDerivedDataBackendGraph::ResetGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 111 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::ResetGraph()
```

AST · строки 111–121

```
113 Операция — delete RootCache
114 Записывает в RootCache значение nullptr
115 Записывает в MemoryCache значение nullptr
116 Записывает в WritePakCache значение nullptr
117 Записывает в Hierarchy значение nullptr
118 Записывает в Maintainer значение nullptr
119 Вызывает ReadPakCache.Empty()
120 Вызывает ActiveGraphName.Empty()
```

<a id="sym-941161"></a>

## UE::DerivedData::FDerivedDataBackendGraph::PostCreateGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 123 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::PostCreateGraph()
```

AST · строки 123–146

```
126 Записывает в RootCache значение CreateCacheStoreAsync(*Hierarchy, RootCache, MemoryCache, /*bDeleteInnerCache*/ true)
129 Если (FString VerifyArg; FParse::Param(FCommandLine::Get(), TEXT("DDC-Verify")) || FParse::Value(FCommandLine::Get(), TEXT("-DDC-Verify="), VerifyArg) || FParse::Value(FCommandLine::Get(), TEXT("-DDC-VerifyKeys="), VerifyArg))
134   Если (!UE::GetMultiprocessId())
136     Вызывает IFileManager::Get().DeleteDirectory(*(FPaths::ProjectSavedDir() / TEXT("VerifyDDC/")), /*bRequireExists*/ false, /*bTree*/ true)
138   Записывает в RootCache значение CreateCacheStoreVerify(RootCache, /*bPutOnError*/ false)
142 Если (ILegacyCacheStore* ReplayNode = TryCreateCacheStoreReplay(RootCache, *Hierarchy))
144   Записывает в RootCache значение ReplayNode
```

<a id="sym-941162"></a>

## UE::DerivedData::FDerivedDataBackendGraph::ParseNode

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 158 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::ParseNode(FString StoreName,FStringView GraphNameOrConfig,FParsedNodeMap & InParsedNodes)
```

AST с фрагментами · строки 158–278

```
160 Если (const FParsedNode* ParsedNode = InParsedNodes.Find(StoreName))
162   Вызывает UE_LOGFMT(LogDerivedDataCache, Display, "Node '{Store}' was referenced more than once in cache graph '{Graph}'. Nodes may not be shared.", StoreName, GraphNameOrConfig)
163   Возвращает false
166 Объявляет — TStringBuilder<256> StoreConfig;
167 Если (!TryFindCacheStoreConfig(StoreName, GraphNameOrConfig, StoreConfig))
169   Вызывает UE_LOGFMT(LogDerivedDataCache, Log, "Failed to find config for cache store '{Store}' in cache graph '{Graph}'.", StoreName, GraphNameOrConfig)
170   Возвращает false
173 Объявляет — FString Entry(StoreConfig);
175 Вызывает Entry.TrimStartInline()
176 Вызывает Entry.RemoveFromStart(TEXT("("))
177 Вызывает Entry.RemoveFromEnd(TEXT(")"))
179 Объявляет — ICacheStoreOwner* NodeOwner = Hierarchy;
182 Объявляет — ICacheStoreOwner* ThrottleOwner = CreateCacheStoreThrottle(*StoreName, *Entry, *NodeOwner);
183 Если (ThrottleOwner)
185   Записывает в NodeOwner значение ThrottleOwner
189 Объявляет — ICacheStoreOwner* DebugOwner = CreateCacheStoreDebug(*StoreName, *Entry, *NodeOwner);
190 Если (DebugOwner)
192   Записывает в NodeOwner значение DebugOwner
195 Операция — ON_SCOPE_EXIT { if (!InParsedNodes.Contains(StoreName)) { delete DebugOwner; delete ThrottleOwner; } }
204 Объявляет — FString NodeType;
205 Если (FParse::Value(*Entry, TEXT("Type="), NodeType))
207   Если (NodeType == TEXT("FileSystem"))
209     Если (ILegacyCacheStore* CacheStore = RedirectOrCreateFileSystemCacheStore(*StoreName, *Entry, *NodeOwner, InParsedNodes))
211       Вызывает InParsedNodes.Add(StoreName, CacheStore)
212       Возвращает true
215   Иначе
215     Если (NodeType == TEXT("Memory"))
217       Если (ILegacyCacheStore* CacheStore = CreateMemoryCacheStore(*StoreName, *Entry, *NodeOwner))
219         Вызывает InParsedNodes.Add(StoreName, CacheStore)
220         Возвращает true
223     Иначе
223       Если (NodeType == TEXT("ReadPak") || NodeType == TEXT("WritePak"))
225         Если (IPakFileCacheStore* PakStore = static_cast<IPakFileCacheStore*>(CreatePakFileCacheStore(*StoreName, *Entry, *NodeOwner)))
227           Объявляет — FString PakFilename;
228           Вызывает FParse::Value(*Entry, TEXT("Filename="), PakFilename)
230           Если (PakStore->IsWritable())
232             Если (WritePakCache)
234               Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("Unable to create %s pak cache because only one pak cache write node is supported."), *StoreName)
235               Операция — delete PakStore
236               Возвращает false
238             Записывает в ReadPakFilename значение PakFilename
239             Записывает в WritePakFilename значение PakStore->GetFilename()
240             Записывает в WritePakCache значение PakStore
242           Иначе
244             Вызывает ReadPakCache.Add(PakStore)
246           Вызывает InParsedNodes.Add(StoreName, PakStore)
247           Возвращает true
250       Иначе
250         Если (NodeType == TEXT("S3"))
252           Если (ILegacyCacheStore* CacheStore = CreateS3CacheStore(*StoreName, *Entry, *NodeOwner))
254             Вызывает InParsedNodes.Add(StoreName, CacheStore)
255             Возвращает true
258         Иначе
258           Если (NodeType == TEXT("Cloud") || NodeType == TEXT("Http"))
260             Если (ILegacyCacheStore* CacheStore = CreateHttpCacheStore(*StoreName, *Entry, *NodeOwner))
262               Вызывает InParsedNodes.Add(StoreName, CacheStore)
263               Возвращает true
266           Иначе
266             Если (NodeType == TEXT("Zen"))
268               Если (ILegacyCacheStore* CacheStore = CreateZenCacheStore(*StoreName, *Entry, *NodeOwner))
270                 Вызывает InParsedNodes.Add(StoreName, CacheStore)
271                 Возвращает true
277 Возвращает false
```

<a id="sym-941163"></a>

## UE::DerivedData::FDerivedDataBackendGraph::ParseGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 280 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::ParseGraph(FStringView GraphNameOrConfig,FParsedNodeMap & InParsedNodes)
```

AST · строки 280–314

```
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDerivedDataBackendGraph::ParseGraph)
284 Вызывает UE_LOGFMT(LogDerivedDataCache, Verbose, "Parsing cache graph '{Graph}'...", GraphNameOrConfig)
286 Записывает в RootCache значение CreateCacheStoreHierarchy(Hierarchy, Maintainer, [this](IMemoryCacheStore*& OutCache) { GetMemoryCache(OutCache); })
288 Объявляет — TStringBuilder<256> GraphConfig;
289 Если (!TryFindCacheGraphConfig(GraphNameOrConfig, GraphConfig))
291   Возвращает false
294 Объявляет — bool bParsed = false;
295 Объявляет — Config::FConfigIterator It(GraphConfig);
296 Цикл — for (; It; ++It)
298   Обновляет bParsed операцией |= с ParseNode(FString(It.GetValue()), GraphNameOrConfig, InParsedNodes)
301 Если (It.HasError())
303   Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Failed to parse cache graph '{Graph}'.", GraphNameOrConfig)
304   Возвращает false
307 Если (!bParsed)
309   Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Failed to create at least one cache store for cache graph '{Graph}'.", GraphNameOrConfig)
310   Возвращает false
313 Возвращает true
```

<a id="sym-941164"></a>

## UE::DerivedData::FDerivedDataBackendGraph::ParseGraph::__anon495a7fad0102

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 286 · function

```
UE::DerivedData::FDerivedDataBackendGraph::ParseGraph::__anon495a7fad0102(IMemoryCacheStore*& OutCache)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [this]
286 Вызывает GetMemoryCache(OutCache)
```

<a id="sym-941165"></a>

## UE::DerivedData::FDerivedDataBackendGraph::RedirectOrCreateFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 316 · function

```
ILegacyCacheStore * UE::DerivedData::FDerivedDataBackendGraph::RedirectOrCreateFileSystemCacheStore(const TCHAR * NodeName,const TCHAR * Config,ICacheStoreOwner & Owner,FParsedNodeMap & InParsedNodes)
```

AST · строки 316–395

```
318 Объявляет — FString RedirectionFileName;
319 Объявляет — FString RedirectionKeyName;
320 Вызывает FParse::Value(Config, TEXT("RedirectionFileName="), RedirectionFileName)
321 Вызывает FParse::Value(Config, TEXT("RedirectionKeyName="), RedirectionKeyName)
323 Если (!RedirectionFileName.IsEmpty())
325   Объявляет — FString CachePath;
326   Вызывает FParse::Value(Config, TEXT("Path="), CachePath)
328   Объявляет — FString Key;
329   Если (FParse::Value(Config, TEXT("EnvPathOverride="), Key))
331     Если (FString Value = FPlatformMisc::GetEnvironmentVariable(*Key); !Value.IsEmpty())
333       Записывает в CachePath значение MoveTemp(Value)
335     Если (FString Value; FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), *Key, Value) && !Value.IsEmpty())
337       Записывает в CachePath значение MoveTemp(Value)
341   Если (FParse::Value(Config, TEXT("CommandLineOverride="), Key))
343     Вызывает FParse::Value(FCommandLine::Get(), *(Key + TEXT("=")), CachePath)
346   Если (!CachePath.IsEmpty() && CachePath != TEXTVIEW("None"))
348     Объявляет — FString RedirectionFilePath = FPaths::Combine(CachePath, RedirectionFileName);
349     Объявляет — FConfigFile RedirectionFile;
350     Если (FConfigCacheIni::LoadLocalIniFile(RedirectionFile, *RedirectionFilePath, false))
352       Объявляет — FString KeyName = RedirectionKeyName.IsEmpty() ? TEXT("Default") : RedirectionKeyName;
353       Объявляет — FString RedirectionData;
354       Если (RedirectionFile.GetString(TEXT("Redirect"), *KeyName, RedirectionData))
356         Вызывает RedirectionData.TrimStartInline()
357         Вызывает RedirectionData.RemoveFromStart(TEXT("("))
358         Вызывает RedirectionData.RemoveFromEnd(TEXT(")"))
360         Объявляет — FString EnvName;
361         Объявляет — FString EnvValue;
362         Если (FParse::Value(*RedirectionData, TEXT("SetEnvName="), EnvName) && FParse::Value(*RedirectionData, TEXT("SetEnvValue="), EnvValue))
364           Вызывает FPlatformMisc::SetEnvironmentVar(*EnvName, *EnvValue)
367         Объявляет — FString TargetName;
368         Если (FParse::Value(*RedirectionData, TEXT("Target="), TargetName))
370           Вызывает UE_LOGFMT(LogDerivedDataCache, Log, "{Node}: Found redirection to '{Target}'", NodeName, TargetName)
372           Если (const FParsedNode* ExistingNode = InParsedNodes.Find(TargetName))
374             Вызывает UE_LOGFMT(LogDerivedDataCache, Log, "{Node}: Successfully redirected to '{Target}'", NodeName, TargetName)
375             Возвращает *ExistingNode
378           Если (ParseNode(TargetName, ActiveGraphName, InParsedNodes))
380             Если (const FParsedNode* ParsedNode = InParsedNodes.Find(TargetName))
382               Вызывает UE_LOGFMT(LogDerivedDataCache, Log, "{Node}: Successfully redirected to '{Target}'", NodeName, TargetName)
383               Возвращает *ParsedNode
387           Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "{Node}: Failed to redirect to '{Target}'", NodeName, TargetName)
394 Возвращает CreateFileSystemCacheStore(NodeName, Config, Owner)
```

<a id="sym-941166"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetMemoryCache

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 397 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::GetMemoryCache(IMemoryCacheStore * & OutCache)
```

AST · строки 397–410

```
399 Если (MemoryCache)
401   Записывает в OutCache значение MemoryCache
403 Иначе
406   Вызывает check(Hierarchy)
407   Вызывает CreateMemoryCacheStore(OutCache, TEXT("Memory"), TEXT("-ReadOnly -StopGetStore -NoStats"), *Hierarchy)
408   Записывает в MemoryCache значение OutCache
```

<a id="sym-941167"></a>

## UE::DerivedData::FDerivedDataBackendGraph::~FDerivedDataBackendGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 413 · function

```
UE::DerivedData::FDerivedDataBackendGraph::~FDerivedDataBackendGraph()
```

AST · строки 413–416

```
415 Операция — delete RootCache
```

<a id="sym-941168"></a>

## UE::DerivedData::FDerivedDataBackendGraph::HasRoot

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 418 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::HasRoot() const
```

AST · строки 418–421

```
420 Возвращает !!RootCache
```

<a id="sym-941169"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetRoot

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 423 · function

```
ILegacyCacheStore & UE::DerivedData::FDerivedDataBackendGraph::GetRoot()
```

Границы Ctags · строки 423–427

```
425 Вызывает check(RootCache)
426 Возвращает *RootCache
```

<a id="sym-941170"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetOwner

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 429 · function

```
ICacheStoreOwner * UE::DerivedData::FDerivedDataBackendGraph::GetOwner() const
```

AST · строки 429–432

```
431 Возвращает Hierarchy
```

<a id="sym-941171"></a>

## UE::DerivedData::FDerivedDataBackendGraph::WaitForQuiescence

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 435 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::WaitForQuiescence(bool bShutdown)
```

AST · строки 435–499

```
437 Вызывает check(Hierarchy)
439 Если (bShutdown)
441   Вызывает Hierarchy->SetShuttingDown()
444 Вызывает Hierarchy->WaitForIdle()
446 Если (bShutdown)
448   Объявляет — FString MergePaks;
449   Если (WritePakCache && WritePakCache->IsWritable() && FParse::Value(FCommandLine::Get(), TEXT("MergePaks="), MergePaks))
451     Объявляет — TArray<FString> MergePakList;
452     Вызывает MergePaks.FString::ParseIntoArray(MergePakList, TEXT("+"))
454     Перебор — for(const FString& MergePakName : MergePakList)
456       Объявляет — TUniquePtr<IPakFileCacheStore> ReadPak( CreatePakFileCacheStore(TEXT("Merge"), *FPaths::Combine(*FPaths::GetPath(WritePakFilename), *MergePakName), /*bWriting*/ false, /*bCompressed*/ false, *Hierarchy));
458       Вызывает WritePakCache->MergeCache(ReadPak.Get())
461   Цикл — for (int32 ReadPakIndex = 0; ReadPakIndex < ReadPakCache.Num(); ReadPakIndex++)
463     Вызывает ReadPakCache[ReadPakIndex]->Close()
465   Вызывает ReadPakCache.Empty()
466   Если (WritePakCache && WritePakCache->IsWritable())
468     Вызывает WritePakCache->Close()
469     Записывает в WritePakCache значение nullptr
470     Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*WritePakFilename))
472       Вызывает UE_LOGF(LogDerivedDataCache, Error, "Pak file %ls was not produced?", *WritePakFilename)
474     Иначе
476       Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*ReadPakFilename))
478         Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*ReadPakFilename, false)
479         Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*ReadPakFilename))
481           Вызывает UE_LOGF(LogDerivedDataCache, Error, "Could not delete the pak file %ls to overwrite it with a new one.", *ReadPakFilename)
484       Если (!IPakFileCacheStore::SortAndCopy(WritePakFilename, ReadPakFilename))
486         Вызывает UE_LOGF(LogDerivedDataCache, Error, "Couldn't sort pak file (%ls)", *WritePakFilename)
488       Иначе
488         Если (!IFileManager::Get().Delete(*WritePakFilename))
490           Вызывает UE_LOGF(LogDerivedDataCache, Error, "Couldn't delete pak file (%ls)", *WritePakFilename)
492         Иначе
494           Вызывает UE_LOGF(LogDerivedDataCache, Display, "Successfully wrote %ls.", *ReadPakFilename)
```

<a id="sym-941172"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetUsingSharedDDC

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 502 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::GetUsingSharedDDC() const
```

AST · строки 502–505

```
504 Возвращает bUsingSharedDDC
```

<a id="sym-941173"></a>

## UE::DerivedData::FDerivedDataBackendGraph::AddToAsyncCompletionCounter

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 507 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::AddToAsyncCompletionCounter(int32 Addend)
```

AST · строки 507–511

```
509 Вызывает check(Hierarchy)
510 Вызывает verify(Hierarchy->AddToAsyncTaskCounter(Addend) + Addend >= 0)
```

<a id="sym-941174"></a>

## UE::DerivedData::FDerivedDataBackendGraph::AnyAsyncRequestsRemaining

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 513 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::AnyAsyncRequestsRemaining()
```

AST · строки 513–517

```
515 Вызывает check(Hierarchy)
516 Возвращает Hierarchy->AddToAsyncTaskCounter(0) > 0
```

<a id="sym-941175"></a>

## UE::DerivedData::FDerivedDataBackendGraph::IsShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 519 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::IsShuttingDown()
```

AST · строки 519–523

```
521 Вызывает check(Hierarchy)
522 Возвращает Hierarchy->IsShuttingDown()
```

<a id="sym-941176"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 526 · function

```
const TCHAR * UE::DerivedData::FDerivedDataBackendGraph::GetGraphName() const
```

AST · строки 526–529

```
528 Возвращает *ActiveGraphName
```

<a id="sym-941177"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetDefaultGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 531 · function

```
const TCHAR * UE::DerivedData::FDerivedDataBackendGraph::GetDefaultGraphName() const
```

AST · строки 531–534

```
533 Возвращает FApp::IsEngineInstalled() ? TEXT("Installed") : TEXT("Default")
```

<a id="sym-941178"></a>

## UE::DerivedData::FDerivedDataBackendGraph::MountPakFile

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 536 · function

```
ILegacyCacheStore * UE::DerivedData::FDerivedDataBackendGraph::MountPakFile(const TCHAR * PakFilename)
```

AST · строки 536–553

```
540 Объявляет — IPakFileCacheStore* ReadPak = nullptr;
541 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(PakFilename))
543   Вызывает check(Hierarchy)
544   Записывает в ReadPak значение CreatePakFileCacheStore(TEXT("Mount"), PakFilename, /*bWriting*/ false, /*bCompressed*/ false, *Hierarchy)
545   Вызывает ReadPakCache.Add(ReadPak)
547 Иначе
549   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Failed to add %ls read-only pak DDC backend. Make sure it exists and there's at least one hierarchical backend in the cache tree.", PakFilename)
552 Возвращает ReadPak
```

<a id="sym-941179"></a>

## UE::DerivedData::FDerivedDataBackendGraph::UnmountPakFile

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 555 · function

```
bool UE::DerivedData::FDerivedDataBackendGraph::UnmountPakFile(const TCHAR * PakFilename)
```

AST · строки 555–572

```
557 Цикл — for (int PakIndex = 0; PakIndex < ReadPakCache.Num(); ++PakIndex)
559   Объявляет — IPakFileCacheStore* ReadPak = ReadPakCache[PakIndex];
560   Если (ReadPak->GetFilename() == PakFilename)
563     Вызывает WaitForQuiescence(false)
565     Вызывает ReadPakCache.RemoveAt(PakIndex)
566     Вызывает ReadPak->Close()
567     Операция — delete ReadPak
568     Возвращает true
571 Возвращает false
```

<a id="sym-941180"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GatherUsageStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 575 · function

```
TSharedRef<FDerivedDataCacheStatsNode> UE::DerivedData::FDerivedDataBackendGraph::GatherUsageStats() const
```

AST · строки 575–583

```
577 Объявляет — TSharedRef<FDerivedDataCacheStatsNode> Stats = MakeShared<FDerivedDataCacheStatsNode>();
578 Если (RootCache)
580   Вызывает RootCache->LegacyStats(Stats.Get())
582 Возвращает Stats
```

<a id="sym-941181"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GatherResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 585 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::GatherResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats) const
```

AST · строки 585–591

```
587 Если (Hierarchy)
589   Вызывает Hierarchy->LegacyResourceStats(DDCResourceStats)
```

<a id="sym-941182"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 593 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

AST · строки 593–599

```
595 Если (RootCache)
597   Вызывает RootCache->GatherVerificationStats(OutStats)
```

<a id="sym-941183"></a>

## UE::DerivedData::FDerivedDataBackendGraph::Put

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 603 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 603–610

```
608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_Put)
609 Возвращает RootCache->Put(Requests, Owner, OnComplete ? MoveTemp(OnComplete) : FOnCachePutComplete([](auto&&) {}))
```

<a id="sym-941184"></a>

## UE::DerivedData::FDerivedDataBackendGraph::Put::__anon495a7fad0202

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 609 · function

```
UE::DerivedData::FDerivedDataBackendGraph::Put::__anon495a7fad0202(auto&&)
```

Лямбда AST · строки 609–609

```
609 Захват лямбды — []
609 Пустое тело функции.
```

<a id="sym-941185"></a>

## UE::DerivedData::FDerivedDataBackendGraph::Get

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 612 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 612–619

```
617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_Get)
618 Возвращает RootCache->Get(Requests, Owner, OnComplete ? MoveTemp(OnComplete) : FOnCacheGetComplete([](auto&&) {}))
```

<a id="sym-941186"></a>

## UE::DerivedData::FDerivedDataBackendGraph::Get::__anon495a7fad0302

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 618 · function

```
UE::DerivedData::FDerivedDataBackendGraph::Get::__anon495a7fad0302(auto&&)
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — []
618 Пустое тело функции.
```

<a id="sym-941187"></a>

## UE::DerivedData::FDerivedDataBackendGraph::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 621 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 621–628

```
626 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_PutValue)
627 Возвращает RootCache->PutValue(Requests, Owner, OnComplete ? MoveTemp(OnComplete) : FOnCachePutValueComplete([](auto&&) {}))
```

<a id="sym-941188"></a>

## UE::DerivedData::FDerivedDataBackendGraph::PutValue::__anon495a7fad0402

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 627 · function

```
UE::DerivedData::FDerivedDataBackendGraph::PutValue::__anon495a7fad0402(auto&&)
```

Лямбда AST · строки 627–627

```
627 Захват лямбды — []
627 Пустое тело функции.
```

<a id="sym-941189"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 630 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 630–637

```
635 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_GetValue)
636 Возвращает RootCache->GetValue(Requests, Owner, OnComplete ? MoveTemp(OnComplete) : FOnCacheGetValueComplete([](auto&&) {}))
```

<a id="sym-941190"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetValue::__anon495a7fad0502

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 636 · function

```
UE::DerivedData::FDerivedDataBackendGraph::GetValue::__anon495a7fad0502(auto&&)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — []
636 Пустое тело функции.
```

<a id="sym-941191"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 639 · function

```
void UE::DerivedData::FDerivedDataBackendGraph::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 639–646

```
644 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_GetChunks)
645 Возвращает RootCache->GetChunks(Requests, Owner, OnComplete ? MoveTemp(OnComplete) : FOnCacheGetChunkComplete([](auto&&) {}))
```

<a id="sym-941192"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetChunks::__anon495a7fad0602

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 645 · function

```
UE::DerivedData::FDerivedDataBackendGraph::GetChunks::__anon495a7fad0602(auto&&)
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — []
645 Пустое тело функции.
```

<a id="sym-941193"></a>

## UE::DerivedData::FDerivedDataBackendGraph::GetMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 648 · function

```
ICacheStoreMaintainer & UE::DerivedData::FDerivedDataBackendGraph::GetMaintainer()
```

Границы Ctags · строки 648–652

```
650 Вызывает check(Maintainer)
651 Возвращает *Maintainer
```

<a id="sym-941194"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::FDerivedDataBackendStaticGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 676 · function

```
UE::DerivedData::FDerivedDataBackendStaticGraph::FDerivedDataBackendStaticGraph()
```

AST · строки 676–822

```
677 Инициализирует — : MountPakCommand( TEXT("DDC.MountPak"), *LOCTEXT("CommandText_DDCMountPak", "Mounts read-only pak file").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FDerivedDataBackendStaticGraph::MountPakCommandHandler)) , UnmountPakCommand( TEXT("DDC.UnmountPak"), *LOCTEXT("CommandText_DDCUnmountPak", "Unmounts read-only pak file").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FDerivedDataBackendStaticGraph::UnmountPakCommandHandler)) , LoadReplayCommand( TEXT("DDC.LoadReplay"), *LOCTEXT("CommandText_DDCLoadReplay", "Loads a cache replay file created by -DDC-ReplaySave=<Path>").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FDerivedDataBackendStaticGraph::LoadReplayCommandHandler))
690 Вызывает check(!StaticGraph)
691 Записывает в StaticGraph значение this
693 Объявляет — TArray<FString> CandidateGraphs;
697 Объявляет — FString GraphNameOrConfig;
698 Цикл — for (const TCHAR* Remaining = FCommandLine::Get(); FParse::Value(Remaining, TEXT("-DDC="), GraphNameOrConfig, /*bShouldStopOnSeparator*/ false, &Remaining);)
700   Вызывает CandidateGraphs.Add(MoveTemp(GraphNameOrConfig))
705 Если (FString GraphNameOrConfig = GDerivedDataCacheGraphName.GetValueOnGameThread(); !GraphNameOrConfig.IsEmpty())
707   Вызывает CandidateGraphs.Add(MoveTemp(GraphNameOrConfig))
711 Если (!FParse::Param(FCommandLine::Get(), TEXT("DDC-NoDefaultGraph")))
714   Объявляет — const TCHAR* const LegacyDefaultGraphName = FApp::IsEngineInstalled() ? TEXT("InstalledDerivedDataBackendGraph") : TEXT("DerivedDataBackendGraph");
715   Если (GConfig->DoesSectionExist(LegacyDefaultGraphName, GEngineIni))
717     Вызывает CandidateGraphs.Add(LegacyDefaultGraphName)
720   Вызывает CandidateGraphs.Add(GetDefaultGraphName())
724 Объявляет — bool bCreatedGraph = false;
725 Объявляет — FStringView GraphNameOrConfig;
726 Перебор — for (const FString& CandidateGraph : CandidateGraphs)
728   Объявляет — const FStringView FailedGraphNameOrConfig = GraphNameOrConfig;
729   Записывает в GraphNameOrConfig значение CandidateGraph
731   Если (!FailedGraphNameOrConfig.IsEmpty())
733     Объявляет — ICacheStoreOwner* Owner = GetOwner();
734     Объявляет — const ANSICHAR* MissingTypes = Owner->HasAllFlags(ECacheStoreFlags::Query) ? "writable" : Owner->HasAllFlags(ECacheStoreFlags::Store) ? "readable" : "readable or writable";
737     Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Failed to create graph '{Graph}' because it has no {MissingTypes} nodes available. " "Attempting to create graph '{NextGraph}'...", FailedGraphNameOrConfig, MissingTypes, GraphNameOrConfig)
741     Вызывает ResetGraph()
744   Записывает в bCreatedGraph значение CreateGraph(GraphNameOrConfig)
745   Если (bCreatedGraph)
747     Выходит из ближайшего цикла или switch — break;
751 Если (!bCreatedGraph)
753   Объявляет — ICacheStoreOwner* Owner = GetOwner();
754   Объявляет — TStringBuilder<256> GraphConfig;
755   Если (!TryFindCacheGraphConfig(GraphNameOrConfig, GraphConfig))
757     Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Failed to create cache graph '{Graph}' because its config is missing in the '{Config}' config.", GraphNameOrConfig, GEngineIni)
762   Объявляет — const ANSICHAR* MissingTypes = Owner->HasAllFlags(ECacheStoreFlags::Query) ? "writable" : Owner->HasAllFlags(ECacheStoreFlags::Store) ? "readable" : "readable or writable";
766   Если (FParse::Param(FCommandLine::Get(), TEXT("DDC-ForceMemoryCache")))
768     Вызывает UE_LOGFMT(LogDerivedDataCache, Error, "Unable to use cache graph '{Graph}' because it has no {MissingTypes} nodes available. " "Creating a memory cache as a fallback to avoid crashing immediately.", GraphNameOrConfig, MissingTypes)
772     Объявляет — IMemoryCacheStore* Memory = nullptr;
773     Вызывает CreateMemoryCacheStore(Memory, TEXT("ForceMemoryCache"), TEXT(""), *Owner)
774     Вызывает check(Owner->HasAllFlags(ECacheStoreFlags::Query | ECacheStoreFlags::Store))
776   Иначе
776     Если (!FParse::Param(FCommandLine::Get(), TEXT("DDC-AllowNoActiveStores")))
778       Ветка препроцессора — #if WITH_EDITOR
779         Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
781           Объявляет — const FString StoreId = TEXT("Epic Games");
782           Объявляет — const FString SectionName = TEXT("GlobalDataCachePath");
783           Объявляет — const FString KeyName = TEXT("UE-LocalDataCachePath");
786           Если (FString LocalDataCachePath; FPlatformMisc::GetStoredValue(StoreId, SectionName, KeyName, LocalDataCachePath))
788             Объявляет — const FText ErrorTitle = LOCTEXT("DDC_NoActiveStore_ErrorMsgTitle", "Derived Data Cache Error");
789             Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("DDC_NoActiveStore_ErrorMsgText", "Unable to use cache graph '{Graph}'.\n\n" "The local cache path is currently overridden by the setting\nUE-LocalDataCachePath: {LocalDataCachePath}\n\n" "Do you want to reset this setting and restart the editor?"), FText::FromStringView(GraphNameOrConfig), FText::FromString(LocalDataCachePath));
794             Объявляет — const EAppReturnType::Type Result = FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *ErrorMessage.ToString(), *ErrorTitle.ToString());
795             Если (Result == EAppReturnType::Yes)
797               Вызывает UE_LOGFMT(LogDerivedDataCache, Error, "Unable to use default cache graph '{Graph}' because it has no {MissingTypes} nodes available." "'UE-LocalDataCachePath' setting will be reset.", GraphNameOrConfig, MissingTypes)
802               Вызывает FPlatformMisc::DeleteStoredValue(StoreId, SectionName, KeyName)
803               Вызывает FPlatformProcess::CreateProc(FPlatformProcess::ExecutablePath(), FCommandLine::GetOriginal(), /*bLaunchDetached*/true, /*bLaunchHidden*/false, /*bLaunchReallyHidden*/false, /*OutProcessId*/nullptr, /*PriorityModifier*/0, /*OptionalWorkingDirectory*/nullptr, /*PipeWriteChild*/nullptr)
806               Вызывает FPlatformMisc::RequestExit(/*Force*/false)
807               Завершает вызов без значения
813       Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Unable to use cache graph '{Graph}' because it has no {MissingTypes} nodes available. " "Add -DDC-ForceMemoryCache to the command line to bypass this if you need access " "to the editor settings to fix the cache configuration.", GraphNameOrConfig, MissingTypes)
821 Вызывает PostCreateGraph()
```

<a id="sym-941195"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::~FDerivedDataBackendStaticGraph

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 824 · function

```
UE::DerivedData::FDerivedDataBackendStaticGraph::~FDerivedDataBackendStaticGraph()
```

AST · строки 824–829

```
826 Вызывает check(StaticGraph == this)
827 Записывает в StaticGraph значение nullptr
828 Вызывает Replays.Empty()
```

<a id="sym-941196"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::GetStatic

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 831 · function

```
FDerivedDataBackendGraph & UE::DerivedData::FDerivedDataBackendStaticGraph::GetStatic()
```

Границы Ctags · строки 831–835

```
833 Вызывает check(StaticGraph)
834 Возвращает *StaticGraph
```

<a id="sym-941197"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::MountPakCommandHandler

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 838 · function

```
void UE::DerivedData::FDerivedDataBackendStaticGraph::MountPakCommandHandler(const TArray<FString> & Args)
```

AST · строки 838–846

```
840 Если (Args.Num() < 1)
842   Вызывает UE_LOGF(LogDerivedDataCache, Log, "Usage: DDC.MountPak PakFilename")
843   Завершает вызов без значения
845 Вызывает MountPakFile(*Args[0])
```

<a id="sym-941198"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::UnmountPakCommandHandler

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 848 · function

```
void UE::DerivedData::FDerivedDataBackendStaticGraph::UnmountPakCommandHandler(const TArray<FString> & Args)
```

AST · строки 848–856

```
850 Если (Args.Num() < 1)
852   Вызывает UE_LOGF(LogDerivedDataCache, Log, "Usage: DDC.UnmountPak PakFilename")
853   Завершает вызов без значения
855 Вызывает UnmountPakFile(*Args[0])
```

<a id="sym-941199"></a>

## UE::DerivedData::FDerivedDataBackendStaticGraph::LoadReplayCommandHandler

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 858 · function

```
void UE::DerivedData::FDerivedDataBackendStaticGraph::LoadReplayCommandHandler(const TArray<FString> & Args)
```

AST · строки 858–937

```
860 Если (Args.Num() < 1)
862   Вызывает UE_LOGF(LogDerivedDataCache, Log, "Usage: DDC.LoadReplay ReplayPath" " [Methods=Get+GetValue+GetChunks]" " [Rate=<0-100>]" " [Types=Type1[@Rate1][+Type2[@Rate2]]..." " [Salt=PositiveInt32]" " [Priority=<Lowest-Blocking>]" " [AddPolicy=Query,SkipData]" " [RemovePolicy=SkipMeta]")
870   Завершает вызов без значения
873 Объявляет — TStringBuilder<512> JoinedArgs;
874 Вызывает JoinedArgs.Join(MakeArrayView(Args).RightChop(1), TEXT(' '))
876 Объявляет — FCacheReplayReader Replay(&GetRoot());
879 Объявляет — const bool bDefaultMatch = String::FindFirst(*JoinedArgs, TEXT("Types="), ESearchCase::IgnoreCase) == INDEX_NONE;
880 Объявляет — float DefaultRate = bDefaultMatch ? 100.0f : 0.0f;
881 Вызывает FParse::Value(*JoinedArgs, TEXT("Rate="), DefaultRate)
883 Объявляет — FCacheKeyFilter KeyFilter = FCacheKeyFilter::Parse(*JoinedArgs, TEXT("Types="), nullptr, DefaultRate);
885 Объявляет — uint32 Salt;
886 Если (FParse::Value(*JoinedArgs, TEXT("Salt="), Salt))
888   Если (Salt == 0)
890     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Replay: Ignoring salt of 0. The salt must be a positive integer.")
893   Иначе
895     Вызывает KeyFilter.SetSalt(Salt)
899 Вызывает UE_CLOGF(KeyFilter.RequiresSalt(), LogDerivedDataCache, Display, "Replay: Using salt %u to filter cache keys to replay.", KeyFilter.GetSalt())
902 Вызывает Replay.SetKeyFilter(MoveTemp(KeyFilter))
905 Объявляет — FString MethodNames;
906 Если (FParse::Value(*JoinedArgs, TEXT("Methods="), MethodNames))
908   Вызывает Replay.SetMethodFilter(FCacheMethodFilter::Parse(MethodNames))
912 Объявляет — ECachePolicy FlagsToAdd = ECachePolicy::None;
913 Объявляет — FString FlagNamesToAdd;
914 Если (FParse::Value(*JoinedArgs, TEXT("AddPolicy="), FlagNamesToAdd))
916   Вызывает TryLexFromString(FlagsToAdd, FlagNamesToAdd)
918 Объявляет — ECachePolicy FlagsToRemove = ECachePolicy::None;
919 Объявляет — FString FlagNamesToRemove;
920 Если (FParse::Value(*JoinedArgs, TEXT("RemovePolicy="), FlagNamesToRemove))
922   Вызывает TryLexFromString(FlagsToRemove, FlagNamesToRemove)
924 Вызывает Replay.SetPolicyTransform(FlagsToAdd, FlagsToRemove)
927 Объявляет — EPriority Priority{};
928 Объявляет — FString PriorityName;
929 Если (FParse::Value(*JoinedArgs, TEXT("Priority="), PriorityName) && TryLexFromString(Priority, PriorityName))
932   Вызывает Replay.SetPriorityOverride(Priority)
935 Вызывает Replay.ReadFromFileAsync(*Args[0], *GetOwner())
936 Вызывает Replays.Add(MoveTemp(Replay))
```

<a id="sym-941200"></a>

## UE::DerivedData::FDerivedDataBackend::CreateStatic

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 954 · function

```
FDerivedDataBackend * UE::DerivedData::FDerivedDataBackend::CreateStatic()
```

AST · строки 954–957

```
956 Возвращает new FDerivedDataBackendStaticGraph()
```

<a id="sym-941201"></a>

## UE::DerivedData::FDerivedDataBackend::GetStatic

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 959 · function

```
FDerivedDataBackend & UE::DerivedData::FDerivedDataBackend::GetStatic()
```

Возвращает результат FDerivedDataBackendStaticGraph::GetStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 959–962

```
961 Возвращает FDerivedDataBackendStaticGraph::GetStatic()
```

<a id="sym-941202"></a>

## UE::DerivedData::Private::TryCreateCache

Source/Developer/DerivedDataCache/Private/DerivedDataBackends.cpp, строка 969 · function

```
ICache * UE::DerivedData::Private::TryCreateCache(FStringView GraphNameOrConfig)
```

Возвращает результат FDerivedDataBackendGraph::TryCreate с аргументами GraphNameOrConfig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает FDerivedDataBackendGraph::TryCreate(GraphNameOrConfig)
```

<a id="sym-941203"></a>

## UE::DerivedData::DEFINE_LOG_CATEGORY

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 25 · prototype

```
UE::DerivedData::DEFINE_LOG_CATEGORY(LogDerivedDataBuild)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-941204"></a>

## UE::DerivedData::Private::FBuild::FBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 80 · function

```
UE::DerivedData::Private::FBuild::FBuild(ICache * InCache)
```

AST · строки 80–83

```
81 Инициализирует — : Cache(InCache)
82 Пустое тело функции.
```

<a id="sym-941205"></a>

## UE::DerivedData::Private::FBuild::CreateDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 85 · function

```
FBuildDefinitionBuilder UE::DerivedData::Private::FBuild::CreateDefinition(const FSharedString & Name,const FUtf8SharedString & Function)
```

Возвращает результат CreateBuildDefinition с аргументами Name, Function. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает CreateBuildDefinition(Name, Function)
```

<a id="sym-941206"></a>

## UE::DerivedData::Private::FBuild::CreateAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 90 · function

```
FBuildActionBuilder UE::DerivedData::Private::FBuild::CreateAction(const FSharedString & Name,const FUtf8SharedString & Function)
```

AST · строки 90–93

```
92 Возвращает CreateBuildAction(Name, Function, FunctionRegistry->FindFunctionVersion(Function), Version)
```

<a id="sym-941207"></a>

## UE::DerivedData::Private::FBuild::CreateInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 95 · function

```
FBuildInputsBuilder UE::DerivedData::Private::FBuild::CreateInputs(const FSharedString & Name)
```

Возвращает результат CreateBuildInputs с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает CreateBuildInputs(Name)
```

<a id="sym-941208"></a>

## UE::DerivedData::Private::FBuild::CreateOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 100 · function

```
FBuildOutputBuilder UE::DerivedData::Private::FBuild::CreateOutput(const FSharedString & Name,const FUtf8SharedString & Function)
```

Возвращает результат CreateBuildOutput с аргументами Name, Function. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает CreateBuildOutput(Name, Function)
```

<a id="sym-941209"></a>

## UE::DerivedData::Private::FBuild::CreateSession

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 105 · function

```
FBuildSession UE::DerivedData::Private::FBuild::CreateSession(const FSharedString & Name,IBuildInputResolver * InputResolver,IBuildScheduler * Scheduler)
```

Возвращает результат CreateBuildSession с аргументами Name, Cache, *this, Scheduler ? *Scheduler : *DefaultScheduler, InputResolver. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает CreateBuildSession(Name, Cache, *this, Scheduler ? *Scheduler : *DefaultScheduler, InputResolver)
```

<a id="sym-941210"></a>

## UE::DerivedData::Private::FBuild::GetVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 110 · function

```
const FGuid & UE::DerivedData::Private::FBuild::GetVersion() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Version
```

<a id="sym-941211"></a>

## UE::DerivedData::Private::FBuild::GetFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 115 · function

```
IBuildFunctionRegistry & UE::DerivedData::Private::FBuild::GetFunctionRegistry() const
```

Границы Ctags · строки 115–118

```
117 Возвращает *FunctionRegistry
```

<a id="sym-941212"></a>

## UE::DerivedData::Private::FBuild::GetWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 120 · function

```
IBuildWorkerRegistry & UE::DerivedData::Private::FBuild::GetWorkerRegistry() const
```

Границы Ctags · строки 120–123

```
122 Возвращает *WorkerRegistry
```

<a id="sym-941213"></a>

## UE::DerivedData::Private::CreateBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 135 · function

```
IBuild * UE::DerivedData::Private::CreateBuild(ICache * Cache)
```

AST · строки 135–139

```
137 Вызывает LLM_SCOPE_BYTAG(DerivedDataBuild)
138 Возвращает new FBuild(Cache)
```

<a id="sym-941214"></a>

## UE::DerivedData::Private::FBuildPolicyShared::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 151 · function

```
void UE::DerivedData::Private::FBuildPolicyShared::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941215"></a>

## UE::DerivedData::Private::FBuildPolicyShared::Release

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 156 · function

```
void UE::DerivedData::Private::FBuildPolicyShared::Release() const
```

AST · строки 156–162

```
158 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
160   Операция — delete this
```

<a id="sym-941216"></a>

## UE::DerivedData::Private::FBuildPolicyShared::GetValuePolicies

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 164 · function

```
TConstArrayView<FBuildValuePolicy> UE::DerivedData::Private::FBuildPolicyShared::GetValuePolicies() const
```

AST · строки 164–167

```
166 Возвращает Values
```

<a id="sym-941217"></a>

## UE::DerivedData::Private::FBuildPolicyShared::AddValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 169 · function

```
void UE::DerivedData::Private::FBuildPolicyShared::AddValuePolicy(const FBuildValuePolicy & Value)
```

AST · строки 169–177

```
171 Вызывает checkf(Value.Id.IsValid(), TEXT("Failed to add value policy because the ID is null."))
172 Объявляет — const int32 Index = Algo::LowerBoundBy(Values, Value.Id, &FBuildValuePolicy::Id);
173 Вызывает checkf(!(Values.IsValidIndex(Index) && Values[Index].Id == Value.Id), TEXT("Failed to add value policy with ID %s because it has an existing value policy with that ID."), *WriteToString<32>(Value.Id))
176 Вызывает Values.Insert(Value, Index)
```

<a id="sym-941218"></a>

## UE::DerivedData::FBuildPolicy::GetValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 184 · function

```
EBuildPolicy UE::DerivedData::FBuildPolicy::GetValuePolicy(const FValueId & Id) const
```

AST · строки 184–195

```
186 Если (Shared)
188   Объявляет — const TConstArrayView<FBuildValuePolicy> Values = Shared->GetValuePolicies();
189   Если (const int32 Index = Algo::BinarySearchBy(Values, Id, &FBuildValuePolicy::Id); Index != INDEX_NONE)
191     Возвращает Values[Index].Policy
194 Возвращает DefaultPolicy
```

<a id="sym-941219"></a>

## UE::DerivedData::FBuildPolicy::Transform

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 197 · function

```
FBuildPolicy UE::DerivedData::FBuildPolicy::Transform(TFunctionRef<EBuildPolicy (EBuildPolicy)> Op) const
```

AST · строки 197–209

```
199 Если (IsUniform())
201   Возвращает Op(CombinedPolicy)
203 Объявляет — FBuildPolicyBuilder Builder(Op(DefaultPolicy));
204 Перебор — for (const FBuildValuePolicy& Value : GetValuePolicies())
206   Вызывает Builder.AddValuePolicy({Value.Id, Op(Value.Policy)})
208 Возвращает Builder.Build()
```

<a id="sym-941220"></a>

## UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 211 · function

```
void UE::DerivedData::FBuildPolicyBuilder::AddValuePolicy(const FBuildValuePolicy & Value)
```

AST · строки 211–222

```
213 Если (Value.Policy == BasePolicy)
215   Завершает вызов без значения
217 Если (!Shared)
219   Записывает в Shared значение new Private::FBuildPolicyShared
221 Вызывает Shared->AddValuePolicy(Value)
```

<a id="sym-941221"></a>

## UE::DerivedData::FBuildPolicyBuilder::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 224 · function

```
FBuildPolicy UE::DerivedData::FBuildPolicyBuilder::Build()
```

AST · строки 224–238

```
226 Объявляет — FBuildPolicy Policy(BasePolicy);
227 Если (Shared)
229   Объявляет — const auto Add = [](const EBuildPolicy A, const EBuildPolicy B) { return ((A | B) & ~EBuildPolicy::SkipData) | ((A & B) & EBuildPolicy::SkipData); };
233   Объявляет — const TConstArrayView<FBuildValuePolicy> Values = Shared->GetValuePolicies();
234   Записывает в Policy.CombinedPolicy значение Algo::TransformAccumulate(Values, &FBuildValuePolicy::Policy, BasePolicy, Add)
235   Записывает в Policy.Shared значение MoveTemp(Shared)
237 Возвращает Policy
```

<a id="sym-941222"></a>

## UE::DerivedData::FBuildPolicyBuilder::Build::__anon71545d820102

Source/Developer/DerivedDataCache/Private/DerivedDataBuild.cpp, строка 230 · function

```
UE::DerivedData::FBuildPolicyBuilder::Build::__anon71545d820102(const EBuildPolicy A, const EBuildPolicy B)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Возвращает ((A | B) & ~EBuildPolicy::SkipData) | ((A & B) & EBuildPolicy::SkipData)
```

<a id="sym-941223"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::FBuildActionBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 27 · function

```
UE::DerivedData::Private::FBuildActionBuilderInternal::FBuildActionBuilderInternal(const FSharedString & InName,const FUtf8SharedString & InFunction,const FGuid & InFunctionVersion,const FGuid & InBuildSystemVersion)
```

AST · строки 27–39

```
32 Инициализирует — : Name(InName) , Function(InFunction) , FunctionVersion(InFunctionVersion) , BuildSystemVersion(InBuildSystemVersion)
37 Вызывает checkf(!Name.IsEmpty(), TEXT("A build action requires a non-empty name."))
38 Вызывает AssertValidBuildFunctionName(Function, Name)
```

<a id="sym-941224"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::~FBuildActionBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 41 · prototype

```
UE::DerivedData::Private::FBuildActionBuilderInternal::~FBuildActionBuilderInternal()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941225"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::AddConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 43 · function

```
void UE::DerivedData::Private::FBuildActionBuilderInternal::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

Передаёт управление Add с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Add(Key, Value)
```

<a id="sym-941226"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::AddInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 48 · function

```
void UE::DerivedData::Private::FBuildActionBuilderInternal::AddInput(FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)
```

AST · строки 48–51

```
50 Вызывает Add(Key, MakeTuple(RawHash, RawSize))
```

<a id="sym-941227"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 53 · prototype

```
FBuildAction UE::DerivedData::Private::FBuildActionBuilderInternal::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941253)

<a id="sym-941228"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::Add

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 65 · function

```
void UE::DerivedData::Private::FBuildActionBuilderInternal::Add(FUtf8StringView Key,const ValueType & Value)
```

AST · строки 65–75

```
67 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
68 Вызывает checkf(!Key.IsEmpty(), TEXT("Empty key used in action for build of '%s' by %s."), *Name, *WriteToString<32>(Function))
71 Вызывает checkf(!Inputs.ContainsByHash(KeyHash, Key), TEXT("Duplicate key '%s' used in action for build of '%s' by %s."), *WriteToString<64>(Key), *Name, *WriteToString<32>(Function))
74 Вызывает Inputs.EmplaceByHash(KeyHash, Key, InputType(TInPlaceType<ValueType>(), Value))
```

<a id="sym-941229"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 83 · prototype

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal(FBuildActionBuilderInternal && ActionBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941244)

<a id="sym-941230"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 84 · prototype

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal(const FSharedString & Name,FCbObject && Action,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0942.md#sym-941245)

<a id="sym-941231"></a>

## UE::DerivedData::Private::FBuildActionInternal::~FBuildActionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 86 · prototype

```
UE::DerivedData::Private::FBuildActionInternal::~FBuildActionInternal()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941232"></a>

## UE::DerivedData::Private::FBuildActionInternal::GetKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 88 · function

```
const FBuildActionKey & UE::DerivedData::Private::FBuildActionInternal::GetKey() const
```

Границы Ctags · строки 88–88

```
88 Возвращает Key
```

<a id="sym-941233"></a>

## UE::DerivedData::Private::FBuildActionInternal::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 90 · function

```
const FSharedString & UE::DerivedData::Private::FBuildActionInternal::GetName() const
```

Границы Ctags · строки 90–90

```
90 Возвращает Name
```

<a id="sym-941234"></a>

## UE::DerivedData::Private::FBuildActionInternal::GetFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 91 · function

```
const FUtf8SharedString & UE::DerivedData::Private::FBuildActionInternal::GetFunction() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Function
```

<a id="sym-941235"></a>

## UE::DerivedData::Private::FBuildActionInternal::GetFunctionVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 92 · function

```
const FGuid & UE::DerivedData::Private::FBuildActionInternal::GetFunctionVersion() const
```

Границы Ctags · строки 92–92

```
92 Возвращает FunctionVersion
```

<a id="sym-941236"></a>

## UE::DerivedData::Private::FBuildActionInternal::GetBuildSystemVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 93 · function

```
const FGuid & UE::DerivedData::Private::FBuildActionInternal::GetBuildSystemVersion() const
```

Границы Ctags · строки 93–93

```
93 Возвращает BuildSystemVersion
```

<a id="sym-941237"></a>

## UE::DerivedData::Private::FBuildActionInternal::HasConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 95 · prototype

```
bool UE::DerivedData::Private::FBuildActionInternal::HasConstants() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941248)

<a id="sym-941238"></a>

## UE::DerivedData::Private::FBuildActionInternal::HasInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 96 · prototype

```
bool UE::DerivedData::Private::FBuildActionInternal::HasInputs() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941249)

<a id="sym-941239"></a>

## UE::DerivedData::Private::FBuildActionInternal::IterateConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 98 · prototype

```
void UE::DerivedData::Private::FBuildActionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941250)

<a id="sym-941240"></a>

## UE::DerivedData::Private::FBuildActionInternal::IterateInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 99 · prototype

```
void UE::DerivedData::Private::FBuildActionInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941251)

<a id="sym-941241"></a>

## UE::DerivedData::Private::FBuildActionInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 101 · prototype

```
void UE::DerivedData::Private::FBuildActionInternal::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941252)

<a id="sym-941242"></a>

## UE::DerivedData::Private::FBuildActionInternal::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 103 · function

```
void UE::DerivedData::Private::FBuildActionInternal::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941243"></a>

## UE::DerivedData::Private::FBuildActionInternal::Release

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 108 · function

```
void UE::DerivedData::Private::FBuildActionInternal::Release() const
```

AST · строки 108–114

```
110 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
112   Операция — delete this
```

<a id="sym-941244"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 128 · function

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal(FBuildActionBuilderInternal && ActionBuilder)
```

AST · строки 128–190

```
129 Инициализирует — : Name(MoveTemp(ActionBuilder.Name)) , Function(MoveTemp(ActionBuilder.Function)) , FunctionVersion(MoveTemp(ActionBuilder.FunctionVersion)) , BuildSystemVersion(MoveTemp(ActionBuilder.BuildSystemVersion))
134 Вызывает ActionBuilder.Inputs.KeySort(TLess<>())
136 Объявляет — bool bHasConstants = false;
137 Объявляет — bool bHasInputs = false;
139 Перебор — for (const TPair<FUtf8SharedString, FBuildActionBuilderInternal::InputType>& Pair : ActionBuilder.Inputs)
141   Если (Pair.Value.IsType<FCbObject>())
143     Записывает в bHasConstants значение true
145   Иначе
145     Если (Pair.Value.IsType<TTuple<FIoHash, uint64>>())
147       Записывает в bHasInputs значение true
151 Объявляет — TCbWriter<2048> Writer;
152 Вызывает Writer.BeginObject()
153 Вызывает Writer.AddString(ANSITEXTVIEW("Function"), Function)
154 Вызывает Writer.AddUuid(ANSITEXTVIEW("FunctionVersion"), FunctionVersion)
155 Вызывает Writer.AddUuid(ANSITEXTVIEW("BuildSystemVersion"), BuildSystemVersion)
157 Если (bHasConstants)
159   Вызывает Writer.BeginObject(ANSITEXTVIEW("Constants"))
160   Перебор — for (const TPair<FUtf8SharedString, FBuildActionBuilderInternal::InputType>& Pair : ActionBuilder.Inputs)
162     Если (Pair.Value.IsType<FCbObject>())
164       Вызывает Writer.AddObject(Pair.Key, Pair.Value.Get<FCbObject>())
167   Вызывает Writer.EndObject()
170 Если (bHasInputs)
172   Вызывает Writer.BeginObject(ANSITEXTVIEW("Inputs"))
173   Перебор — for (const TPair<FUtf8SharedString, FBuildActionBuilderInternal::InputType>& Pair : ActionBuilder.Inputs)
175     Если (Pair.Value.IsType<TTuple<FIoHash, uint64>>())
177       Объявляет — const TTuple<FIoHash, uint64>& Input = Pair.Value.Get<TTuple<FIoHash, uint64>>();
178       Вызывает Writer.BeginObject(Pair.Key)
179       Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Input.Get<FIoHash>())
180       Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Input.Get<uint64>())
181       Вызывает Writer.EndObject()
184   Вызывает Writer.EndObject()
187 Вызывает Writer.EndObject()
188 Записывает в Action значение Writer.Save().AsObject()
189 Записывает в Key.Hash значение Action.GetHash()
```

<a id="sym-941245"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 192 · function

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal(const FSharedString & InName,FCbObject && InAction,bool & bOutIsValid)
```

AST · строки 192–214

```
193 Инициализирует — : Name(InName) , Function(InAction.FindView(ANSITEXTVIEW("Function")).AsString()) , FunctionVersion(InAction.FindView(ANSITEXTVIEW("FunctionVersion")).AsUuid()) , BuildSystemVersion(InAction.FindView(ANSITEXTVIEW("BuildSystemVersion")).AsUuid()) , Action(MoveTemp(InAction)) , Key{Action.GetHash()}
200 Вызывает checkf(!Name.IsEmpty(), TEXT("A build action requires a non-empty name."))
201 Вызывает Action.MakeOwned()
202 Записывает в bOutIsValid значение Action && IsValidBuildFunctionName(Function) && FunctionVersion.IsValid() && BuildSystemVersion.IsValid() && Algo::AllOf(Action.AsView()[ANSITEXTVIEW("Constants")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsObject(); }) && Algo::AllOf(Action.AsView()[ANSITEXTVIEW("Inputs")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsObject() && Field[ANSITEXTVIEW("RawHash")].IsBinaryAttachment() && Field[ANSITEXTVIEW("RawSize")].IsInteger(); })
```

<a id="sym-941246"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal::__anon0d3f79600102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 207 · function

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal::__anon0d3f79600102(FCbFieldView Field)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает Field.GetName().Len() > 0 && Field.IsObject()
```

<a id="sym-941247"></a>

## UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal::__anon0d3f79600202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 209 · function

```
UE::DerivedData::Private::FBuildActionInternal::FBuildActionInternal::__anon0d3f79600202(FCbFieldView Field)
```

Лямбда AST · строки 209–213

```
208 Захват лямбды — []
210 Возвращает Field.GetName().Len() > 0 && Field.IsObject() && Field[ANSITEXTVIEW("RawHash")].IsBinaryAttachment() && Field[ANSITEXTVIEW("RawSize")].IsInteger()
```

<a id="sym-941248"></a>

## UE::DerivedData::Private::FBuildActionInternal::HasConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 216 · function

```
bool UE::DerivedData::Private::FBuildActionInternal::HasConstants() const
```

AST · строки 216–219

```
218 Возвращает Action[ANSITEXTVIEW("Constants")].HasValue()
```

<a id="sym-941249"></a>

## UE::DerivedData::Private::FBuildActionInternal::HasInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 221 · function

```
bool UE::DerivedData::Private::FBuildActionInternal::HasInputs() const
```

AST · строки 221–224

```
223 Возвращает Action[ANSITEXTVIEW("Inputs")].HasValue()
```

<a id="sym-941250"></a>

## UE::DerivedData::Private::FBuildActionInternal::IterateConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 226 · function

```
void UE::DerivedData::Private::FBuildActionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

AST · строки 226–232

```
228 Перебор — for (FCbField Field : Action[ANSITEXTVIEW("Constants")])
230   Вызывает Visitor(Field.GetName(), Field.AsObject())
```

<a id="sym-941251"></a>

## UE::DerivedData::Private::FBuildActionInternal::IterateInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 234 · function

```
void UE::DerivedData::Private::FBuildActionInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

AST · строки 234–240

```
236 Перебор — for (FCbFieldView Field : Action.AsView()[ANSITEXTVIEW("Inputs")])
238   Вызывает Visitor(Field.GetName(), Field[ANSITEXTVIEW("RawHash")].AsHash(), Field[ANSITEXTVIEW("RawSize")].AsUInt64())
```

<a id="sym-941252"></a>

## UE::DerivedData::Private::FBuildActionInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 242 · function

```
void UE::DerivedData::Private::FBuildActionInternal::Save(FCbWriter & Writer) const
```

Передаёт управление Writer.AddObject с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Writer.AddObject(Action)
```

<a id="sym-941253"></a>

## UE::DerivedData::Private::FBuildActionBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 249 · function

```
FBuildAction UE::DerivedData::Private::FBuildActionBuilderInternal::Build()
```

AST · строки 249–252

```
251 Возвращает CreateBuildAction(new FBuildActionInternal(MoveTemp(*this)))
```

<a id="sym-941254"></a>

## UE::DerivedData::Private::CreateBuildAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 256 · function

```
FBuildAction UE::DerivedData::Private::CreateBuildAction(IBuildActionInternal * Action)
```

Возвращает результат FBuildAction с аргументами Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает FBuildAction(Action)
```

<a id="sym-941255"></a>

## UE::DerivedData::Private::CreateBuildActionBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 261 · function

```
FBuildActionBuilder UE::DerivedData::Private::CreateBuildActionBuilder(IBuildActionBuilderInternal * ActionBuilder)
```

Возвращает результат FBuildActionBuilder с аргументами ActionBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FBuildActionBuilder(ActionBuilder)
```

<a id="sym-941256"></a>

## UE::DerivedData::Private::CreateBuildAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 266 · function

```
FBuildActionBuilder UE::DerivedData::Private::CreateBuildAction(const FSharedString & Name,const FUtf8SharedString & Function,const FGuid & FunctionVersion,const FGuid & BuildSystemVersion)
```

AST · строки 266–273

```
272 Возвращает CreateBuildActionBuilder(new FBuildActionBuilderInternal(Name, Function, FunctionVersion, BuildSystemVersion))
```

<a id="sym-941257"></a>

## UE::DerivedData::FBuildAction::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildAction.cpp, строка 280 · function

```
FOptionalBuildAction UE::DerivedData::FBuildAction::Load(const FSharedString & Name,FCbObject && Action)
```

AST · строки 280–290

```
282 Объявляет — bool bIsValid = false;
283 Объявляет — FOptionalBuildAction Out = Private::CreateBuildAction( new Private::FBuildActionInternal(Name, MoveTemp(Action), bIsValid));
285 Если (!bIsValid)
287   Вызывает Out.Reset()
289 Возвращает Out
```

<a id="sym-941258"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::FBuildDefinitionBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 25 · function

```
UE::DerivedData::Private::FBuildDefinitionBuilderInternal::FBuildDefinitionBuilderInternal(const FSharedString & InName,const FUtf8SharedString & InFunction)
```

AST · строки 25–31

```
26 Инициализирует — : Name(InName) , Function(InFunction)
29 Вызывает checkf(!Name.IsEmpty(), TEXT("A build definition requires a non-empty name."))
30 Вызывает AssertValidBuildFunctionName(Function, Name)
```

<a id="sym-941259"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::~FBuildDefinitionBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 33 · prototype

```
UE::DerivedData::Private::FBuildDefinitionBuilderInternal::~FBuildDefinitionBuilderInternal()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941260"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 35 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddConstant(FUtf8StringView Key,const FCbObject & Value)
```

AST · строки 35–38

```
37 Вызывает Add<FCbObject>(Key, Value)
```

<a id="sym-941261"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 40 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputBuild(FUtf8StringView Key,const FBuildValueKey & ValueKey)
```

AST · строки 40–43

```
42 Вызывает Add<FBuildValueKey>(Key, ValueKey)
```

<a id="sym-941262"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputBulkData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 45 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputBulkData(FUtf8StringView Key,const FGuid & BulkDataId)
```

AST · строки 45–48

```
47 Вызывает Add<FGuid>(Key, BulkDataId)
```

<a id="sym-941263"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputFile

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 50 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputFile(FUtf8StringView Key,FUtf8StringView Path)
```

AST · строки 50–53

```
52 Вызывает Add<FUtf8SharedString>(Key, Path)
```

<a id="sym-941264"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputHash

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 55 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::AddInputHash(FUtf8StringView Key,const FIoHash & RawHash)
```

AST · строки 55–58

```
57 Вызывает Add<FIoHash>(Key, RawHash)
```

<a id="sym-941265"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 60 · prototype

```
FBuildDefinition UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941298)

<a id="sym-941266"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Add

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 70 · function

```
void UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Add(FUtf8StringView Key,ArgType && Value)
```

AST · строки 70–80

```
72 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
73 Вызывает checkf(!Key.IsEmpty(), TEXT("Empty key used in definition for build of '%s' by %s."), *Name, *WriteToString<32>(Function))
76 Вызывает checkf(!Inputs.ContainsByHash(KeyHash, Key), TEXT("Duplicate key '%s' used in definition for build of '%s' by %s."), *WriteToString<64>(Key), *Name, *WriteToString<32>(Function))
79 Вызывает Inputs.EmplaceByHash(KeyHash, Key, InputType(TInPlaceType<ValueType>(), Forward<ArgType>(Value)))
```

<a id="sym-941267"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 88 · prototype

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal(FBuildDefinitionBuilderInternal && DefinitionBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941283)

<a id="sym-941268"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 89 · prototype

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal(const FSharedString & Name,FCbObject && Definition,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0942.md#sym-941284)

<a id="sym-941269"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::~FBuildDefinitionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 91 · prototype

```
UE::DerivedData::Private::FBuildDefinitionInternal::~FBuildDefinitionInternal()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941270"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::GetKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 93 · function

```
const FBuildKey & UE::DerivedData::Private::FBuildDefinitionInternal::GetKey() const
```

Границы Ctags · строки 93–93

```
93 Возвращает Key
```

<a id="sym-941271"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 95 · function

```
const FSharedString & UE::DerivedData::Private::FBuildDefinitionInternal::GetName() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Name
```

<a id="sym-941272"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::GetFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 96 · function

```
const FUtf8SharedString & UE::DerivedData::Private::FBuildDefinitionInternal::GetFunction() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Function
```

<a id="sym-941273"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::HasConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 98 · prototype

```
bool UE::DerivedData::Private::FBuildDefinitionInternal::HasConstants() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941290)

<a id="sym-941274"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::HasInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 99 · prototype

```
bool UE::DerivedData::Private::FBuildDefinitionInternal::HasInputs() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941291)

<a id="sym-941275"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 101 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941292)

<a id="sym-941276"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBuilds

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 102 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBuilds(TFunctionRef<void (FUtf8StringView Key,const FBuildValueKey & ValueKey)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941293)

<a id="sym-941277"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBulkData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 103 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBulkData(TFunctionRef<void (FUtf8StringView Key,const FGuid & BulkDataId)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941294)

<a id="sym-941278"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputFiles

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 104 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputFiles(TFunctionRef<void (FUtf8StringView Key,FUtf8StringView Path)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941295)

<a id="sym-941279"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputHashes

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 105 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputHashes(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941296)

<a id="sym-941280"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 107 · prototype

```
void UE::DerivedData::Private::FBuildDefinitionInternal::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941297)

<a id="sym-941281"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 109 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941282"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::Release

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 114 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::Release() const
```

AST · строки 114–120

```
116 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
118   Операция — delete this
```

<a id="sym-941283"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 132 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal(FBuildDefinitionBuilderInternal && DefinitionBuilder)
```

AST · строки 132–256

```
133 Инициализирует — : Name(MoveTemp(DefinitionBuilder.Name)) , Function(MoveTemp(DefinitionBuilder.Function))
136 Вызывает DefinitionBuilder.Inputs.KeySort(TLess<>())
138 Объявляет — bool bHasConstants = false;
139 Объявляет — bool bHasBuilds = false;
140 Объявляет — bool bHasBulkData = false;
141 Объявляет — bool bHasFiles = false;
142 Объявляет — bool bHasHashes = false;
144 Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
146   Если (Pair.Value.IsType<FCbObject>())
148     Записывает в bHasConstants значение true
150   Иначе
150     Если (Pair.Value.IsType<FBuildValueKey>())
152       Записывает в bHasBuilds значение true
154     Иначе
154       Если (Pair.Value.IsType<FGuid>())
156         Записывает в bHasBulkData значение true
158       Иначе
158         Если (Pair.Value.IsType<FUtf8SharedString>())
160           Записывает в bHasFiles значение true
162         Иначе
162           Если (Pair.Value.IsType<FIoHash>())
164             Записывает в bHasHashes значение true
168 Объявляет — const bool bHasInputs = bHasBuilds | bHasBulkData | bHasFiles | bHasHashes;
170 Объявляет — TCbWriter<2048> Writer;
171 Вызывает Writer.BeginObject()
172 Вызывает Writer.AddString(ANSITEXTVIEW("Function"), Function)
174 Если (bHasConstants)
176   Вызывает Writer.BeginObject(ANSITEXTVIEW("Constants"))
177   Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
179     Если (Pair.Value.IsType<FCbObject>())
181       Вызывает Writer.AddObject(Pair.Key, Pair.Value.Get<FCbObject>())
184   Вызывает Writer.EndObject()
187 Если (bHasInputs)
189   Вызывает Writer.BeginObject(ANSITEXTVIEW("Inputs"))
192 Если (bHasBuilds)
194   Вызывает Writer.BeginObject(ANSITEXTVIEW("Builds"))
195   Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
197     Если (Pair.Value.IsType<FBuildValueKey>())
199       Объявляет — const FBuildValueKey& ValueKey = Pair.Value.Get<FBuildValueKey>();
200       Вызывает Writer.BeginObject(Pair.Key)
201       Вызывает Writer.AddHash(ANSITEXTVIEW("Build"), ValueKey.BuildKey.Hash)
202       Вызывает Writer.AddObjectId(ANSITEXTVIEW("Id"), ValueKey.Id)
203       Вызывает Writer.EndObject()
206   Вызывает Writer.EndObject()
209 Если (bHasBulkData)
211   Вызывает Writer.BeginObject(ANSITEXTVIEW("BulkData"))
212   Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
214     Если (Pair.Value.IsType<FGuid>())
216       Вызывает Writer.AddUuid(Pair.Key, Pair.Value.Get<FGuid>())
219   Вызывает Writer.EndObject()
222 Если (bHasFiles)
224   Вызывает Writer.BeginObject(ANSITEXTVIEW("Files"))
225   Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
227     Если (Pair.Value.IsType<FUtf8SharedString>())
229       Вызывает Writer.AddString(Pair.Key, Pair.Value.Get<FUtf8SharedString>())
232   Вызывает Writer.EndObject()
235 Если (bHasHashes)
237   Вызывает Writer.BeginObject(ANSITEXTVIEW("Hashes"))
238   Перебор — for (const TPair<FUtf8SharedString, FBuildDefinitionBuilderInternal::InputType>& Pair : DefinitionBuilder.Inputs)
240     Если (Pair.Value.IsType<FIoHash>())
242       Вызывает Writer.AddBinaryAttachment(Pair.Key, Pair.Value.Get<FIoHash>())
245   Вызывает Writer.EndObject()
248 Если (bHasInputs)
250   Вызывает Writer.EndObject()
253 Вызывает Writer.EndObject()
254 Записывает в Definition значение Writer.Save().AsObject()
255 Записывает в Key.Hash значение Definition.GetHash()
```

<a id="sym-941284"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 258 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal(const FSharedString & InName,FCbObject && InDefinition,bool & bOutIsValid)
```

AST · строки 258–282

```
259 Инициализирует — : Name(InName) , Function(InDefinition.FindView(ANSITEXTVIEW("Function")).AsString()) , Definition(MoveTemp(InDefinition)) , Key{Definition.GetHash()}
264 Вызывает checkf(!Name.IsEmpty(), TEXT("A build definition requires a non-empty name."))
265 Вызывает Definition.MakeOwned()
266 Записывает в bOutIsValid значение Definition && IsValidBuildFunctionName(Function) && Algo::AllOf(Definition.AsView()[ANSITEXTVIEW("Constants")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsObject(); }) && Algo::AllOf(Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Builds")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsObject() && Field[ANSITEXTVIEW("Build")].IsHash() && Field[ANSITEXTVIEW("Id")].IsObjectId(); }) && Algo::AllOf(Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("BulkData")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsUuid(); }) && Algo::AllOf(Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Files")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.AsString().Len() > 0; }) && Algo::AllOf(Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Hashes")], [](FCbFieldView Field) { return Field.GetName().Len() > 0 && Field.IsBinaryAttachment(); })
```

<a id="sym-941285"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 269 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0102(FCbFieldView Field)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает Field.GetName().Len() > 0 && Field.IsObject()
```

<a id="sym-941286"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 271 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0202(FCbFieldView Field)
```

Лямбда AST · строки 271–275

```
270 Захват лямбды — []
272 Возвращает Field.GetName().Len() > 0 && Field.IsObject() && Field[ANSITEXTVIEW("Build")].IsHash() && Field[ANSITEXTVIEW("Id")].IsObjectId()
```

<a id="sym-941287"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 277 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0302(FCbFieldView Field)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает Field.GetName().Len() > 0 && Field.IsUuid()
```

<a id="sym-941288"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0402

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 279 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0402(FCbFieldView Field)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Возвращает Field.GetName().Len() > 0 && Field.AsString().Len() > 0
```

<a id="sym-941289"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0502

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 281 · function

```
UE::DerivedData::Private::FBuildDefinitionInternal::FBuildDefinitionInternal::__anone7533dab0502(FCbFieldView Field)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Возвращает Field.GetName().Len() > 0 && Field.IsBinaryAttachment()
```

<a id="sym-941290"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::HasConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 284 · function

```
bool UE::DerivedData::Private::FBuildDefinitionInternal::HasConstants() const
```

AST · строки 284–287

```
286 Возвращает Definition[ANSITEXTVIEW("Constants")].HasValue()
```

<a id="sym-941291"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::HasInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 289 · function

```
bool UE::DerivedData::Private::FBuildDefinitionInternal::HasInputs() const
```

AST · строки 289–292

```
291 Возвращает Definition[ANSITEXTVIEW("Inputs")].HasValue()
```

<a id="sym-941292"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateConstants

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 294 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateConstants(TFunctionRef<void (FUtf8StringView Key,FCbObject && Value)> Visitor) const
```

AST · строки 294–300

```
296 Перебор — for (FCbField Field : Definition[ANSITEXTVIEW("Constants")])
298   Вызывает Visitor(Field.GetName(), Field.AsObject())
```

<a id="sym-941293"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBuilds

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 302 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBuilds(TFunctionRef<void (FUtf8StringView Key,const FBuildValueKey & ValueKey)> Visitor) const
```

AST · строки 302–310

```
304 Перебор — for (FCbFieldView Field : Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Builds")])
306   Объявляет — const FBuildKey BuildKey{Field[ANSITEXTVIEW("Build")].AsHash()};
307   Объявляет — const FValueId Id = Field[ANSITEXTVIEW("Id")].AsObjectId();
308   Вызывает Visitor(Field.GetName(), FBuildValueKey{BuildKey, Id})
```

<a id="sym-941294"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBulkData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 312 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputBulkData(TFunctionRef<void (FUtf8StringView Key,const FGuid & BulkDataId)> Visitor) const
```

AST · строки 312–318

```
314 Перебор — for (FCbFieldView Field : Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("BulkData")])
316   Вызывает Visitor(Field.GetName(), Field.AsUuid())
```

<a id="sym-941295"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputFiles

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 320 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputFiles(TFunctionRef<void (FUtf8StringView Key,FUtf8StringView Path)> Visitor) const
```

AST · строки 320–326

```
322 Перебор — for (FCbFieldView Field : Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Files")])
324   Вызывает Visitor(Field.GetName(), Field.AsString())
```

<a id="sym-941296"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputHashes

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 328 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::IterateInputHashes(TFunctionRef<void (FUtf8StringView Key,const FIoHash & RawHash)> Visitor) const
```

AST · строки 328–334

```
330 Перебор — for (FCbFieldView Field : Definition.AsView()[ANSITEXTVIEW("Inputs")][ANSITEXTVIEW("Hashes")])
332   Вызывает Visitor(Field.GetName(), Field.AsBinaryAttachment())
```

<a id="sym-941297"></a>

## UE::DerivedData::Private::FBuildDefinitionInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 336 · function

```
void UE::DerivedData::Private::FBuildDefinitionInternal::Save(FCbWriter & Writer) const
```

Передаёт управление Writer.AddObject с аргументами Definition. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает Writer.AddObject(Definition)
```

<a id="sym-941298"></a>

## UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 343 · function

```
FBuildDefinition UE::DerivedData::Private::FBuildDefinitionBuilderInternal::Build()
```

AST · строки 343–346

```
345 Возвращает CreateBuildDefinition(new FBuildDefinitionInternal(MoveTemp(*this)))
```

<a id="sym-941299"></a>

## UE::DerivedData::Private::CreateBuildDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 350 · function

```
FBuildDefinition UE::DerivedData::Private::CreateBuildDefinition(IBuildDefinitionInternal * Definition)
```

Возвращает результат FBuildDefinition с аргументами Definition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FBuildDefinition(Definition)
```

<a id="sym-941300"></a>

## UE::DerivedData::Private::CreateBuildDefinitionBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 355 · function

```
FBuildDefinitionBuilder UE::DerivedData::Private::CreateBuildDefinitionBuilder(IBuildDefinitionBuilderInternal * DefinitionBuilder)
```

Возвращает результат FBuildDefinitionBuilder с аргументами DefinitionBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает FBuildDefinitionBuilder(DefinitionBuilder)
```

<a id="sym-941301"></a>

## UE::DerivedData::Private::CreateBuildDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 360 · function

```
FBuildDefinitionBuilder UE::DerivedData::Private::CreateBuildDefinition(const FSharedString & Name,const FUtf8SharedString & Function)
```

AST · строки 360–363

```
362 Возвращает CreateBuildDefinitionBuilder(new FBuildDefinitionBuilderInternal(Name, Function))
```

<a id="sym-941302"></a>

## UE::DerivedData::FBuildDefinition::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildDefinition.cpp, строка 370 · function

```
FOptionalBuildDefinition UE::DerivedData::FBuildDefinition::Load(const FSharedString & Name,FCbObject && Definition)
```

AST · строки 370–380

```
372 Объявляет — bool bIsValid = false;
373 Объявляет — FOptionalBuildDefinition Out = Private::CreateBuildDefinition( new Private::FBuildDefinitionInternal(Name, MoveTemp(Definition), bIsValid));
375 Если (!bIsValid)
377   Вызывает Out.Reset()
379 Возвращает Out
```

<a id="sym-941303"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 23 · prototype

```
UE::DerivedData::Private::FBuildFunctionRegistry::FBuildFunctionRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941312)

<a id="sym-941304"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::~FBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 24 · prototype

```
UE::DerivedData::Private::FBuildFunctionRegistry::~FBuildFunctionRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941313)

<a id="sym-941305"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FindFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 26 · prototype

```
const IBuildFunction * UE::DerivedData::Private::FBuildFunctionRegistry::FindFunction(FUtf8StringView Function) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941318)

<a id="sym-941306"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FindFunctionVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 27 · prototype

```
FGuid UE::DerivedData::Private::FBuildFunctionRegistry::FindFunctionVersion(FUtf8StringView Function) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941319)

<a id="sym-941307"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::IterateFunctionVersions

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 28 · prototype

```
void UE::DerivedData::Private::FBuildFunctionRegistry::IterateFunctionVersions(TFunctionRef<void (FUtf8StringView Function,const FGuid & Version)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941320)

<a id="sym-941308"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 31 · prototype

```
void UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941314)

<a id="sym-941309"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 32 · prototype

```
void UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941315)

<a id="sym-941310"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::AddFunctionNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 34 · prototype

```
void UE::DerivedData::Private::FBuildFunctionRegistry::AddFunctionNoLock(IBuildFunctionFactory * Factory)
```

[Разбор связанной реализации](symbols-0942.md#sym-941316)

<a id="sym-941311"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::RemoveFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 35 · prototype

```
void UE::DerivedData::Private::FBuildFunctionRegistry::RemoveFunction(IBuildFunctionFactory * Factory)
```

[Разбор связанной реализации](symbols-0942.md#sym-941317)

<a id="sym-941312"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 42 · function

```
UE::DerivedData::Private::FBuildFunctionRegistry::FBuildFunctionRegistry()
```

AST · строки 42–51

```
44 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
45 Перебор — for (IBuildFunctionFactory* Factory : ModularFeatures.GetModularFeatureImplementations<IBuildFunctionFactory>(IBuildFunctionFactory::FeatureName))
47   Вызывает AddFunctionNoLock(Factory)
49 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FBuildFunctionRegistry::OnModularFeatureRegistered)
50 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FBuildFunctionRegistry::OnModularFeatureUnregistered)
```

<a id="sym-941313"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::~FBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 53 · function

```
UE::DerivedData::Private::FBuildFunctionRegistry::~FBuildFunctionRegistry()
```

AST · строки 53–58

```
55 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
56 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
57 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-941314"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 60 · function

```
void UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 60–67

```
62 Если (Type == IBuildFunctionFactory::FeatureName)
64   Объявляет — FWriteScopeLock WriteLock(Lock);
65   Вызывает AddFunctionNoLock(static_cast<IBuildFunctionFactory*>(ModularFeature))
```

<a id="sym-941315"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 69 · function

```
void UE::DerivedData::Private::FBuildFunctionRegistry::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 69–75

```
71 Если (Type == IBuildFunctionFactory::FeatureName)
73   Вызывает RemoveFunction(static_cast<IBuildFunctionFactory*>(ModularFeature))
```

<a id="sym-941316"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::AddFunctionNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 77 · function

```
void UE::DerivedData::Private::FBuildFunctionRegistry::AddFunctionNoLock(IBuildFunctionFactory * Factory)
```

AST · строки 77–87

```
79 Объявляет — const IBuildFunction& Function = Factory->GetFunction();
80 Объявляет — const FUtf8SharedString& FunctionName = Function.GetName();
81 Объявляет — const uint32 FunctionHash = GetTypeHash(FunctionName);
82 Вызывает UE_CLOGF(!Function.GetVersion().IsValid(), LogDerivedDataBuild, Error, "Version of zero is not allowed in build function with the name %ls.", *WriteToString<32>(FunctionName))
84 Вызывает UE_CLOGF(Functions.FindByHash(FunctionHash, FunctionName), LogDerivedDataBuild, Error, "More than one build function has been registered with the name %ls.", *WriteToString<32>(FunctionName))
86 Вызывает Functions.EmplaceByHash(FunctionHash, FunctionName, Factory)
```

<a id="sym-941317"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::RemoveFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 89 · function

```
void UE::DerivedData::Private::FBuildFunctionRegistry::RemoveFunction(IBuildFunctionFactory * Factory)
```

AST · строки 89–95

```
91 Объявляет — const FUtf8SharedString& Function = Factory->GetFunction().GetName();
92 Объявляет — const uint32 FunctionHash = GetTypeHash(Function);
93 Объявляет — FWriteScopeLock WriteLock(Lock);
94 Вызывает Functions.RemoveByHash(FunctionHash, Function)
```

<a id="sym-941318"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FindFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 97 · function

```
const IBuildFunction * UE::DerivedData::Private::FBuildFunctionRegistry::FindFunction(FUtf8StringView Function) const
```

AST · строки 97–106

```
99 Объявляет — const uint32 FunctionHash = GetTypeHash(Function);
100 Объявляет — FReadScopeLock ReadLock(Lock);
101 Если (IBuildFunctionFactory* const* Factory = Functions.FindByHash(FunctionHash, Function))
103   Возвращает &(**Factory).GetFunction()
105 Возвращает nullptr
```

<a id="sym-941319"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::FindFunctionVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 108 · function

```
FGuid UE::DerivedData::Private::FBuildFunctionRegistry::FindFunctionVersion(FUtf8StringView Function) const
```

AST · строки 108–117

```
110 Объявляет — const uint32 FunctionHash = GetTypeHash(Function);
111 Объявляет — FReadScopeLock ReadLock(Lock);
112 Если (IBuildFunctionFactory* const* Factory = Functions.FindByHash(FunctionHash, Function))
114   Возвращает (**Factory).GetFunction().GetVersion()
116 Возвращает FGuid()
```

<a id="sym-941320"></a>

## UE::DerivedData::Private::FBuildFunctionRegistry::IterateFunctionVersions

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 119 · function

```
void UE::DerivedData::Private::FBuildFunctionRegistry::IterateFunctionVersions(TFunctionRef<void (FUtf8StringView Function,const FGuid & Version)> Visitor) const
```

AST · строки 119–135

```
121 Объявляет — TArray<TPair<FUtf8SharedString, FGuid>> FunctionVersions;
123 Объявляет — FReadScopeLock ReadLock(Lock);
124 Вызывает FunctionVersions.Reserve(Functions.Num())
125 Перебор — for (const TPair<FUtf8SharedString, IBuildFunctionFactory*>& Function : Functions)
127   Вызывает FunctionVersions.Emplace(Function.Key, Function.Value->GetFunction().GetVersion())
131 Перебор — for (const TPair<FUtf8SharedString, FGuid>& Function : FunctionVersions)
133   Вызывает Visitor(Function.Key, Function.Value)
```

<a id="sym-941321"></a>

## UE::DerivedData::Private::CreateBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 137 · function

```
IBuildFunctionRegistry * UE::DerivedData::Private::CreateBuildFunctionRegistry()
```

AST · строки 137–140

```
139 Возвращает new FBuildFunctionRegistry()
```

<a id="sym-941322"></a>

## UE::DerivedData::Private::IsValidBuildFunctionName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 142 · function

```
bool UE::DerivedData::Private::IsValidBuildFunctionName(FUtf8StringView Function)
```

AST · строки 142–146

```
144 Объявляет — constexpr FAsciiSet Valid("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789");
145 Возвращает !Function.IsEmpty() && FAsciiSet::HasOnly(Function, Valid)
```

<a id="sym-941323"></a>

## UE::DerivedData::Private::AssertValidBuildFunctionName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildFunctionRegistry.cpp, строка 148 · function

```
void UE::DerivedData::Private::AssertValidBuildFunctionName(FUtf8StringView Function,FStringView Name)
```

AST · строки 148–153

```
150 Вызывает checkf(IsValidBuildFunctionName(Function), TEXT("A build function name must be alphanumeric and non-empty for build of '%.*s' by '%s'."), Name.Len(), Name.GetData(), *WriteToString<32>(Function))
```

<a id="sym-941324"></a>

## UE::DerivedData::Private::FBuildInputsBuilderInternal::FBuildInputsBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 19 · function

```
UE::DerivedData::Private::FBuildInputsBuilderInternal::FBuildInputsBuilderInternal(const FSharedString & InName)
```

AST · строки 19–23

```
20 Инициализирует — : Name(InName)
22 Вызывает checkf(!Name.IsEmpty(), TEXT("Build inputs require a non-empty name."))
```

<a id="sym-941325"></a>

## UE::DerivedData::Private::FBuildInputsBuilderInternal::~FBuildInputsBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 25 · prototype

```
UE::DerivedData::Private::FBuildInputsBuilderInternal::~FBuildInputsBuilderInternal()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941326"></a>

## UE::DerivedData::Private::FBuildInputsBuilderInternal::AddInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 27 · function

```
void UE::DerivedData::Private::FBuildInputsBuilderInternal::AddInput(FUtf8StringView Key,const FCompressedBuffer & Buffer)
```

AST · строки 27–36

```
29 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
30 Вызывает checkf(Buffer, TEXT("Null buffer used in input for build of '%s'."), *Name)
31 Вызывает checkf(!Key.IsEmpty(), TEXT("Empty key used in input for build of '%s'."), *Name)
32 Вызывает checkf(!Inputs.ContainsByHash(KeyHash, Key), TEXT("Duplicate key '%s' used in input for build of '%s'."), *WriteToString<64>(Key), *Name)
35 Вызывает Inputs.EmplaceByHash(KeyHash, Key, Buffer)
```

<a id="sym-941327"></a>

## UE::DerivedData::Private::FBuildInputsBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 38 · prototype

```
FBuildInputs UE::DerivedData::Private::FBuildInputsBuilderInternal::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941338)

<a id="sym-941328"></a>

## UE::DerivedData::Private::FBuildInputsInternal::FBuildInputsInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 49 · prototype

```
UE::DerivedData::Private::FBuildInputsInternal::FBuildInputsInternal(FBuildInputsBuilderInternal && InputsBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941335)

<a id="sym-941329"></a>

## UE::DerivedData::Private::FBuildInputsInternal::~FBuildInputsInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 51 · prototype

```
UE::DerivedData::Private::FBuildInputsInternal::~FBuildInputsInternal()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941330"></a>

## UE::DerivedData::Private::FBuildInputsInternal::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 53 · function

```
const FSharedString & UE::DerivedData::Private::FBuildInputsInternal::GetName() const
```

Границы Ctags · строки 53–53

```
53 Возвращает Name
```

<a id="sym-941331"></a>

## UE::DerivedData::Private::FBuildInputsInternal::FindInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 55 · prototype

```
const FCompressedBuffer & UE::DerivedData::Private::FBuildInputsInternal::FindInput(FUtf8StringView Key) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941336)

<a id="sym-941332"></a>

## UE::DerivedData::Private::FBuildInputsInternal::IterateInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 56 · prototype

```
void UE::DerivedData::Private::FBuildInputsInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FCompressedBuffer & Buffer)> Visitor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941337)

<a id="sym-941333"></a>

## UE::DerivedData::Private::FBuildInputsInternal::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 58 · function

```
void UE::DerivedData::Private::FBuildInputsInternal::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941334"></a>

## UE::DerivedData::Private::FBuildInputsInternal::Release

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 63 · function

```
void UE::DerivedData::Private::FBuildInputsInternal::Release() const
```

AST · строки 63–69

```
65 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
67   Операция — delete this
```

<a id="sym-941335"></a>

## UE::DerivedData::Private::FBuildInputsInternal::FBuildInputsInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 79 · function

```
UE::DerivedData::Private::FBuildInputsInternal::FBuildInputsInternal(FBuildInputsBuilderInternal && InputsBuilder)
```

AST · строки 79–84

```
80 Инициализирует — : Name(MoveTemp(InputsBuilder.Name)) , Inputs(MoveTemp(InputsBuilder.Inputs))
83 Вызывает Inputs.KeySort(TLess<>())
```

<a id="sym-941336"></a>

## UE::DerivedData::Private::FBuildInputsInternal::FindInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 86 · function

```
const FCompressedBuffer & UE::DerivedData::Private::FBuildInputsInternal::FindInput(FUtf8StringView Key) const
```

Границы Ctags · строки 86–93

```
88 Если (const FCompressedBuffer* Buffer = Inputs.FindByHash(GetTypeHash(Key), Key))
90   Возвращает *Buffer
92 Возвращает FCompressedBuffer::Null
```

<a id="sym-941337"></a>

## UE::DerivedData::Private::FBuildInputsInternal::IterateInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 95 · function

```
void UE::DerivedData::Private::FBuildInputsInternal::IterateInputs(TFunctionRef<void (FUtf8StringView Key,const FCompressedBuffer & Buffer)> Visitor) const
```

AST · строки 95–101

```
97 Перебор — for (const TPair<FUtf8SharedString, FCompressedBuffer>& Input : Inputs)
99   Вызывает Input.ApplyAfter(Visitor)
```

<a id="sym-941338"></a>

## UE::DerivedData::Private::FBuildInputsBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 105 · function

```
FBuildInputs UE::DerivedData::Private::FBuildInputsBuilderInternal::Build()
```

AST · строки 105–108

```
107 Возвращает CreateBuildInputs(new FBuildInputsInternal(MoveTemp(*this)))
```

<a id="sym-941339"></a>

## UE::DerivedData::Private::CreateBuildInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 112 · function

```
FBuildInputs UE::DerivedData::Private::CreateBuildInputs(IBuildInputsInternal * Inputs)
```

Возвращает результат FBuildInputs с аргументами Inputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FBuildInputs(Inputs)
```

<a id="sym-941340"></a>

## UE::DerivedData::Private::CreateBuildInputsBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 117 · function

```
FBuildInputsBuilder UE::DerivedData::Private::CreateBuildInputsBuilder(IBuildInputsBuilderInternal * InputsBuilder)
```

Возвращает результат FBuildInputsBuilder с аргументами InputsBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FBuildInputsBuilder(InputsBuilder)
```

<a id="sym-941341"></a>

## UE::DerivedData::Private::CreateBuildInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildInputs.cpp, строка 122 · function

```
FBuildInputsBuilder UE::DerivedData::Private::CreateBuildInputs(const FSharedString & Name)
```

AST · строки 122–125

```
124 Возвращает CreateBuildInputsBuilder(new FBuildInputsBuilderInternal(Name))
```

<a id="sym-941342"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 98 · prototype

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildKey & Key,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941393)

Комментарий исходника

```
Resolve the key to a definition, then build like the definition constructor.
```

<a id="sym-941343"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 105 · prototype

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941394)

Комментарий исходника

```
Resolve the definition to an action, then build like the action constructor.
```

<a id="sym-941344"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 113 · prototype

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941395)

Комментарий исходника

```
Query the cache, attempt remote execution, resolve inputs, fall back to local execution, store to the cache.
```

<a id="sym-941345"></a>

## UE::DerivedData::Private::FBuildJob::~FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 121 · prototype

```
UE::DerivedData::Private::FBuildJob::~FBuildJob()
```

[Разбор связанной реализации](symbols-0942.md#sym-941396)

Комментарий исходника

```
Destroy the job, which must be complete or not started.
```

<a id="sym-941346"></a>

## UE::DerivedData::Private::FBuildJob::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 125 · function

```
const FSharedString & UE::DerivedData::Private::FBuildJob::GetName() const
```

Границы Ctags · строки 125–125

```
125 Возвращает Name
```

<a id="sym-941347"></a>

## UE::DerivedData::Private::FBuildJob::GetFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 126 · function

```
const FUtf8SharedString & UE::DerivedData::Private::FBuildJob::GetFunction() const
```

Границы Ctags · строки 126–126

```
126 Возвращает FunctionName
```

<a id="sym-941348"></a>

## UE::DerivedData::Private::FBuildJob::GetCache

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 128 · function

```
ICache * UE::DerivedData::Private::FBuildJob::GetCache() const
```

AST · строки 128–128

```
128 Возвращает Cache
```

<a id="sym-941349"></a>

## UE::DerivedData::Private::FBuildJob::GetBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 129 · function

```
IBuild & UE::DerivedData::Private::FBuildJob::GetBuild() const
```

Границы Ctags · строки 129–129

```
129 Возвращает BuildSystem
```

<a id="sym-941350"></a>

## UE::DerivedData::Private::FBuildJob::StepExecution

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 131 · prototype

```
void UE::DerivedData::Private::FBuildJob::StepExecution()
```

[Разбор связанной реализации](symbols-0942.md#sym-941397)

<a id="sym-941351"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 134 · prototype

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FSharedString & Name,const FUtf8SharedString & FunctionName,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941392)

<a id="sym-941352"></a>

## UE::DerivedData::Private::FBuildJob::BeginJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 140 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginJob()
```

[Разбор связанной реализации](symbols-0942.md#sym-941398)

<a id="sym-941353"></a>

## UE::DerivedData::Private::FBuildJob::EndJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 141 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndJob()
```

[Разбор связанной реализации](symbols-0942.md#sym-941399)

<a id="sym-941354"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 143 · prototype

```
void UE::DerivedData::Private::FBuildJob::CreateContext()
```

[Разбор связанной реализации](symbols-0942.md#sym-941400)

<a id="sym-941355"></a>

## UE::DerivedData::Private::FBuildJob::EnterCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 145 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterCacheQuery()
```

[Разбор связанной реализации](symbols-0942.md#sym-941407)

<a id="sym-941356"></a>

## UE::DerivedData::Private::FBuildJob::EnterCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 146 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterCacheStore()
```

[Разбор связанной реализации](symbols-0942.md#sym-941412)

<a id="sym-941357"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 147 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterResolveKey()
```

[Разбор связанной реализации](symbols-0942.md#sym-941416)

<a id="sym-941358"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 148 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterResolveInputMeta()
```

[Разбор связанной реализации](symbols-0942.md#sym-941420)

<a id="sym-941359"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 149 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterResolveInputData()
```

[Разбор связанной реализации](symbols-0942.md#sym-941424)

<a id="sym-941360"></a>

## UE::DerivedData::Private::FBuildJob::EnterExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 150 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterExecuteRemote()
```

[Разбор связанной реализации](symbols-0942.md#sym-941434)

<a id="sym-941361"></a>

## UE::DerivedData::Private::FBuildJob::EnterExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 151 · prototype

```
void UE::DerivedData::Private::FBuildJob::EnterExecuteLocal()
```

[Разбор связанной реализации](symbols-0942.md#sym-941440)

<a id="sym-941362"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 153 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginCacheQuery()
```

[Разбор связанной реализации](symbols-0942.md#sym-941408)

<a id="sym-941363"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 154 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginCacheStore()
```

[Разбор связанной реализации](symbols-0942.md#sym-941413)

<a id="sym-941364"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 155 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginResolveKey()
```

[Разбор связанной реализации](symbols-0942.md#sym-941417)

<a id="sym-941365"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 156 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta()
```

[Разбор связанной реализации](symbols-0942.md#sym-941421)

<a id="sym-941366"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 157 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginResolveInputData()
```

[Разбор связанной реализации](symbols-0942.md#sym-941427)

<a id="sym-941367"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 158 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginExecuteRemote()
```

[Разбор связанной реализации](symbols-0942.md#sym-941435)

<a id="sym-941368"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 159 · prototype

```
void UE::DerivedData::Private::FBuildJob::BeginExecuteLocal()
```

[Разбор связанной реализации](symbols-0942.md#sym-941442)

<a id="sym-941369"></a>

## UE::DerivedData::Private::FBuildJob::EndCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 161 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndCacheQuery(FCacheGetResponse && Response)
```

[Разбор связанной реализации](symbols-0942.md#sym-941410)

<a id="sym-941370"></a>

## UE::DerivedData::Private::FBuildJob::EndCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 162 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndCacheStore(FCachePutResponse && Response)
```

[Разбор связанной реализации](symbols-0942.md#sym-941415)

<a id="sym-941371"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 163 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndResolveKey(FBuildKeyResolvedParams && Params)
```

[Разбор связанной реализации](symbols-0942.md#sym-941419)

<a id="sym-941372"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 164 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndResolveInputMeta(FBuildInputMetaResolvedParams && Params)
```

[Разбор связанной реализации](symbols-0942.md#sym-941423)

<a id="sym-941373"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 165 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndResolveInputData(FBuildInputDataResolvedParams && Params)
```

[Разбор связанной реализации](symbols-0942.md#sym-941432)

<a id="sym-941374"></a>

## UE::DerivedData::Private::FBuildJob::EndExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 166 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndExecuteRemote(FBuildWorkerActionCompleteParams && Params)
```

[Разбор связанной реализации](symbols-0942.md#sym-941438)

<a id="sym-941375"></a>

## UE::DerivedData::Private::FBuildJob::EndExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 167 · prototype

```
void UE::DerivedData::Private::FBuildJob::EndExecuteLocal()
```

[Разбор связанной реализации](symbols-0942.md#sym-941444)

<a id="sym-941376"></a>

## UE::DerivedData::Private::FBuildJob::SkipExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 169 · prototype

```
void UE::DerivedData::Private::FBuildJob::SkipExecuteRemote()
```

[Разбор связанной реализации](symbols-0942.md#sym-941439)

<a id="sym-941377"></a>

## UE::DerivedData::Private::FBuildJob::CreateAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 171 · prototype

```
void UE::DerivedData::Private::FBuildJob::CreateAction(TConstArrayView<FBuildInputMetaByKey> InputMeta)
```

[Разбор связанной реализации](symbols-0942.md#sym-941445)

<a id="sym-941378"></a>

## UE::DerivedData::Private::FBuildJob::SetDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 173 · prototype

```
void UE::DerivedData::Private::FBuildJob::SetDefinition(FBuildDefinition && Definition)
```

[Разбор связанной реализации](symbols-0942.md#sym-941447)

<a id="sym-941379"></a>

## UE::DerivedData::Private::FBuildJob::SetAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 174 · prototype

```
void UE::DerivedData::Private::FBuildJob::SetAction(FBuildAction && Action)
```

[Разбор связанной реализации](symbols-0942.md#sym-941448)

<a id="sym-941380"></a>

## UE::DerivedData::Private::FBuildJob::SetInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 175 · prototype

```
void UE::DerivedData::Private::FBuildJob::SetInputs(FBuildInputs && Inputs)
```

[Разбор связанной реализации](symbols-0942.md#sym-941449)

<a id="sym-941381"></a>

## UE::DerivedData::Private::FBuildJob::SetOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 176 · prototype

```
void UE::DerivedData::Private::FBuildJob::SetOutput(const FBuildOutput & Output)
```

[Разбор связанной реализации](symbols-0942.md#sym-941450)

<a id="sym-941382"></a>

## UE::DerivedData::Private::FBuildJob::CompleteWithError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 179 · function

```
void UE::DerivedData::Private::FBuildJob::CompleteWithError(FUtf8StringView Error)
```

Передаёт управление AdvanceToState с аргументами EBuildJobState::Complete, Error. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает AdvanceToState(EBuildJobState::Complete, Error)
```

<a id="sym-941383"></a>

## UE::DerivedData::Private::FBuildJob::AdvanceToState

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 182 · prototype

```
void UE::DerivedData::Private::FBuildJob::AdvanceToState(EBuildJobState NewState,FUtf8StringView NewError={})
```

[Разбор связанной реализации](symbols-0942.md#sym-941451)

Комментарий исходника

```
Advance to the new state, dispatching to the scheduler and invoking callbacks as appropriate.
```

<a id="sym-941384"></a>

## UE::DerivedData::Private::FBuildJob::ExecuteTransition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 185 · prototype

```
void UE::DerivedData::Private::FBuildJob::ExecuteTransition(EBuildJobState OldState,EBuildJobState NewState)
```

[Разбор связанной реализации](symbols-0942.md#sym-941452)

Комментарий исходника

```
Execute a transition from the old state to the new state.
```

<a id="sym-941385"></a>

## UE::DerivedData::Private::FBuildJob::ExecuteState

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 188 · prototype

```
void UE::DerivedData::Private::FBuildJob::ExecuteState(EBuildJobState NewState)
```

[Разбор связанной реализации](symbols-0942.md#sym-941453)

Комментарий исходника

```
Execute the new state.
```

<a id="sym-941386"></a>

## UE::DerivedData::Private::FBuildJob::AppendExportPath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 191 · prototype

```
void UE::DerivedData::Private::FBuildJob::AppendExportPath(FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941454)

Комментарий исходника

```
Appends the export path to the builder.
```

<a id="sym-941387"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 194 · prototype

```
void UE::DerivedData::Private::FBuildJob::ExportBuild() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941455)

Комментарий исходника

```
Exports the action and inputs for this build to disk.
```

<a id="sym-941388"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuildOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 197 · prototype

```
void UE::DerivedData::Private::FBuildJob::ExportBuildOutput() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941459)

Комментарий исходника

```
Exports the outputs for this build to disk. ExportBuild() must be called before this.
```

<a id="sym-941389"></a>

## UE::DerivedData::Private::FBuildJob::ShouldExportBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 200 · prototype

```
bool UE::DerivedData::Private::FBuildJob::ShouldExportBuild() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941460)

Комментарий исходника

```
Determine whether the action and inputs for this build should be exported to disk.
```

<a id="sym-941390"></a>

## UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 203 · prototype

```
TArray<FName> UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes(bool & bOutExportAll)
```

[Разбор связанной реализации](symbols-0942.md#sym-941461)

Комментарий исходника

```
Parse the types to export from the command line. Sorted by FNameFastLess.
```

<a id="sym-941391"></a>

## UE::DerivedData::Private::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 266 · function

```
const TCHAR * UE::DerivedData::Private::LexToString(EBuildJobState State)
```

AST · строки 266–292

```
268 Выбор ветви — switch (State)
270   Ветка EBuildJobState::NotStarted
270     Возвращает TEXT("NotStarted")
271   Ветка EBuildJobState::ResolveKey
271     Возвращает TEXT("ResolveKey")
272   Ветка EBuildJobState::ResolveKeyWait
272     Возвращает TEXT("ResolveKeyWait")
273   Ветка EBuildJobState::ResolveInputMeta
273     Возвращает TEXT("ResolveInputMeta")
274   Ветка EBuildJobState::ResolveInputMetaWait
274     Возвращает TEXT("ResolveInputMetaWait")
275   Ветка EBuildJobState::CacheQuery
275     Возвращает TEXT("CacheQuery")
276   Ветка EBuildJobState::CacheQueryWait
276     Возвращает TEXT("CacheQueryWait")
277   Ветка EBuildJobState::ExecuteRemote
277     Возвращает TEXT("ExecuteRemote")
278   Ветка EBuildJobState::ExecuteRemoteWait
278     Возвращает TEXT("ExecuteRemoteWait")
279   Ветка EBuildJobState::ResolveRemoteInputData
279     Возвращает TEXT("ResolveRemoteInputData")
280   Ветка EBuildJobState::ResolveRemoteInputDataWait
280     Возвращает TEXT("ResolveRemoteInputDataWait")
281   Ветка EBuildJobState::ExecuteRemoteRetry
281     Возвращает TEXT("ExecuteRemoteRetry")
282   Ветка EBuildJobState::ExecuteRemoteRetryWait
282     Возвращает TEXT("ExecuteRemoteRetryWait")
283   Ветка EBuildJobState::ResolveInputData
283     Возвращает TEXT("ResolveInputData")
284   Ветка EBuildJobState::ResolveInputDataWait
284     Возвращает TEXT("ResolveInputDataWait")
285   Ветка EBuildJobState::ExecuteLocal
285     Возвращает TEXT("ExecuteLocal")
286   Ветка EBuildJobState::ExecuteLocalWait
286     Возвращает TEXT("ExecuteLocalWait")
287   Ветка EBuildJobState::CacheStore
287     Возвращает TEXT("CacheStore")
288   Ветка EBuildJobState::CacheStoreWait
288     Возвращает TEXT("CacheStoreWait")
289   Ветка EBuildJobState::Complete
289     Возвращает TEXT("Complete")
290   Ветка default
290     Вызывает checkNoEntry()
290     Возвращает TEXT("Unknown")
```

<a id="sym-941392"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 296 · function

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FSharedString & InName,const FUtf8SharedString & InFunctionName,FOnBuildComplete && InOnComplete)
```

AST · строки 296–311

```
301 Инициализирует — : Name(InName) , FunctionName(InFunctionName) , OutputBuilder(Params.BuildSystem.CreateOutput(Name, FunctionName)) , Owner(Params.Owner) , Scheduler(Params.Scheduler) , InputResolver(Params.InputResolver) , OnComplete(MoveTemp(InOnComplete)) , Cache(Params.Cache) , BuildSystem(Params.BuildSystem)
310 Пустое тело функции.
```

<a id="sym-941393"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 313 · function

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildKey & InKey,const FBuildPolicy & InPolicy,FOnBuildComplete && InOnComplete)
```

AST · строки 313–324

```
318 Инициализирует — : FBuildJob(Params, {WriteToString<64>(TEXTVIEW("Resolve: "), InKey)}, UTF8TEXTVIEW("Unknown"), MoveTemp(InOnComplete))
320 Записывает в BuildPolicy значение InPolicy
321 Записывает в DefinitionKey значение InKey
322 Объявляет — FRequestBarrier Barrier(Owner, ERequestBarrierFlags::Priority);
323 Вызывает AdvanceToState(EBuildJobState::ResolveKey)
```

<a id="sym-941394"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 326 · function

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildDefinition & InDefinition,const FOptionalBuildInputs & InInputs,const FBuildPolicy & InPolicy,FOnBuildComplete && InOnComplete)
```

AST · строки 326–340

```
332 Инициализирует — : FBuildJob(Params, InDefinition.GetName(), InDefinition.GetFunction(), MoveTemp(InOnComplete))
334 Записывает в BuildPolicy значение InPolicy
335 Записывает в DefinitionKey значение InDefinition.GetKey()
336 Записывает в Definition значение InDefinition
337 Записывает в Inputs значение InInputs
338 Объявляет — FRequestBarrier Barrier(Owner, ERequestBarrierFlags::Priority);
339 Вызывает AdvanceToState(EBuildJobState::ResolveKey)
```

<a id="sym-941395"></a>

## UE::DerivedData::Private::FBuildJob::FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 342 · function

```
UE::DerivedData::Private::FBuildJob::FBuildJob(const FBuildJobCreateParams & Params,const FBuildAction & InAction,const FOptionalBuildInputs & InInputs,const FBuildPolicy & InPolicy,FOnBuildComplete && InOnComplete)
```

AST · строки 342–355

```
348 Инициализирует — : FBuildJob(Params, InAction.GetName(), InAction.GetFunction(), MoveTemp(InOnComplete))
350 Записывает в BuildPolicy значение InPolicy
351 Записывает в Action значение InAction
352 Записывает в Inputs значение InInputs
353 Объявляет — FRequestBarrier Barrier(Owner, ERequestBarrierFlags::Priority);
354 Вызывает AdvanceToState(EBuildJobState::ResolveKey)
```

<a id="sym-941396"></a>

## UE::DerivedData::Private::FBuildJob::~FBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 357 · function

```
UE::DerivedData::Private::FBuildJob::~FBuildJob()
```

AST · строки 357–365

```
359 Вызывает checkf(State == EBuildJobState::NotStarted || State == EBuildJobState::Complete, TEXT("Job in state %s must complete before being destroyed for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
362 Вызывает checkf(!OnComplete, TEXT("Job in state %s must invoke its completion callback before being destroyed for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
```

<a id="sym-941397"></a>

## UE::DerivedData::Private::FBuildJob::StepExecution

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 367 · function

```
void UE::DerivedData::Private::FBuildJob::StepExecution()
```

AST · строки 367–385

```
369 Выбор ветви — switch (State)
371   Ветка EBuildJobState::ResolveKey
371     Возвращает AdvanceToState(EBuildJobState::ResolveKeyWait)
372   Ветка EBuildJobState::ResolveInputMeta
372     Возвращает AdvanceToState(EBuildJobState::ResolveInputMetaWait)
373   Ветка EBuildJobState::CacheQuery
373     Возвращает AdvanceToState(EBuildJobState::CacheQueryWait)
374   Ветка EBuildJobState::ExecuteRemote
374     Возвращает AdvanceToState(EBuildJobState::ExecuteRemoteWait)
375   Ветка EBuildJobState::ResolveRemoteInputData
375     Возвращает AdvanceToState(EBuildJobState::ResolveRemoteInputDataWait)
376   Ветка EBuildJobState::ExecuteRemoteRetry
376     Возвращает AdvanceToState(EBuildJobState::ExecuteRemoteRetryWait)
377   Ветка EBuildJobState::ResolveInputData
377     Возвращает AdvanceToState(EBuildJobState::ResolveInputDataWait)
378   Ветка EBuildJobState::ExecuteLocal
378     Возвращает AdvanceToState(EBuildJobState::ExecuteLocalWait)
379   Ветка EBuildJobState::CacheStore
379     Возвращает AdvanceToState(EBuildJobState::CacheStoreWait)
380   Ветка default
381     Вызывает checkf(false, TEXT("Job in state %s is not valid to be scheduled for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
```

<a id="sym-941398"></a>

## UE::DerivedData::Private::FBuildJob::BeginJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 389 · function

```
void UE::DerivedData::Private::FBuildJob::BeginJob()
```

AST · строки 389–393

```
391 Вызывает check(!Schedule)
392 Записывает в Schedule значение Scheduler.BeginJob(*this, Owner)
```

<a id="sym-941399"></a>

## UE::DerivedData::Private::FBuildJob::EndJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 395 · function

```
void UE::DerivedData::Private::FBuildJob::EndJob()
```

AST · строки 395–399

```
397 Вызывает Schedule->EndJob()
398 Операция — delete this
```

<a id="sym-941400"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 403 · function

```
void UE::DerivedData::Private::FBuildJob::CreateContext()
```

AST · строки 403–470

```
405 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::CreateContext)
407 Объявляет — const IBuildFunction* Function = BuildSystem.GetFunctionRegistry().FindFunction(FunctionName);
408 Если (BuildSystem.GetVersion() != Action.Get().GetBuildSystemVersion())
410   Возвращает CompleteWithError(WriteToUtf8String<192>(ANSITEXTVIEW("Failed because the build system is version "), BuildSystem.GetVersion(), ANSITEXTVIEW(" when version "), Action.Get().GetBuildSystemVersion(), ANSITEXTVIEW(" is expected.")))
414 Иначе
414   Если (!Function)
416     Возвращает CompleteWithError(WriteToUtf8String<128>(ANSITEXTVIEW("Failed because the function "), FunctionName, ANSITEXTVIEW(" was not found.")))
419   Иначе
419     Если (!Function->GetVersion().IsValid())
421       Возвращает CompleteWithError(WriteToUtf8String<128>(ANSITEXTVIEW("Failed because the function "), FunctionName, ANSITEXTVIEW(" has a version of zero.")))
424     Иначе
424       Если (Function->GetVersion() != Action.Get().GetFunctionVersion())
426         Возвращает CompleteWithError(WriteToUtf8String<192>(ANSITEXTVIEW("Failed because the function "), FunctionName, ANSITEXTVIEW(" is version "), Function->GetVersion(), ANSITEXTVIEW(" when version "), Action.Get().GetFunctionVersion(), ANSITEXTVIEW(" is expected.")))
430       Иначе
432         Объявляет — const FCacheKey CacheKey{FCacheBucket(FunctionName), Action.Get().GetKey().Hash};
433         Записывает в Context значение new FBuildJobContext(*this, CacheKey, *Function, OutputBuilder)
434         Вызывает Action.Get().IterateConstants([this](FUtf8StringView Key, FCbObject&& Value) { Context->AddConstant(Key, MoveTemp(Value)); })
438         Вызывает Function->Configure(*Context)
439         Вызывает EnumAddFlags(BuildStatus, ShouldExportBuild() ? EBuildStatus::BuildTryExport : EBuildStatus::None)
440         Вызывает EnumAddFlags(BuildStatus, EBuildStatus::CacheKey)
443 Если (OutputBuilder.HasError())
445   Возвращает AdvanceToState(EBuildJobState::Complete)
449 Объявляет — FBuildSchedulerParams& SchedulerParams = Schedule->EditParameters();
450 Записывает в SchedulerParams.TypeName значение Context->GetTypeName()
451 Записывает в SchedulerParams.Key значение Action.Get().GetKey()
452 Вызывает Action.Get().IterateConstants([&SchedulerParams](FUtf8StringView Key, FCbObject&& Value) { const uint64 ValueSize = Value.GetSize(); SchedulerParams.TotalInputsSize += ValueSize; SchedulerParams.ResolvedInputsSize += ValueSize; })
458 Вызывает Action.Get().IterateInputs([&SchedulerParams](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { SchedulerParams.TotalInputsSize += RawSize; })
462 Если (Inputs)
464   Вызывает Inputs.Get().IterateInputs([&SchedulerParams](FUtf8StringView Key, const FCompressedBuffer& Buffer) { SchedulerParams.ResolvedInputsSize += Buffer.GetRawSize(); })
469 Записывает в SchedulerParams.TotalRequiredMemory значение SchedulerParams.TotalInputsSize + Context->GetRequiredMemory()
```

<a id="sym-941401"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 435 · function

```
UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0102(FUtf8StringView Key, FCbObject&& Value)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [this]
436 Вызывает Context->AddConstant(Key, MoveTemp(Value))
```

<a id="sym-941402"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 453 · function

```
UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0202(FUtf8StringView Key, FCbObject&& Value)
```

Лямбда AST · строки 453–457

```
452 Захват лямбды — [&SchedulerParams]
454 Объявляет — const uint64 ValueSize = Value.GetSize();
455 Обновляет SchedulerParams.TotalInputsSize операцией += с ValueSize
456 Обновляет SchedulerParams.ResolvedInputsSize операцией += с ValueSize
```

<a id="sym-941403"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 459 · function

```
UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0302(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [&SchedulerParams]
460 Обновляет SchedulerParams.TotalInputsSize операцией += с RawSize
```

<a id="sym-941404"></a>

## UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0402

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 465 · function

```
UE::DerivedData::Private::FBuildJob::CreateContext::__anon9a573edd0402(FUtf8StringView Key, const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — [&SchedulerParams]
466 Обновляет SchedulerParams.ResolvedInputsSize операцией += с Buffer.GetRawSize()
```

<a id="sym-941405"></a>

## UE::DerivedData::Private::MakeCacheQueryPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 474 · function

```
ECachePolicy UE::DerivedData::Private::MakeCacheQueryPolicy(EBuildPolicy BuildPolicy,const FBuildJobContext & Context)
```

AST · строки 474–496

```
476 Обновляет BuildPolicy операцией &= с Context.GetBuildPolicyMask()
477 Объявляет — ECachePolicy CachePolicy = ECachePolicy::None;
478 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheQuery))
480   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::Query)
482 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheStoreOnQuery))
484   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::Store)
486 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheKeepAlive))
488   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::KeepAlive)
490 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::SkipData))
492   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::SkipData)
494 Обновляет CachePolicy операцией &= с Context.GetCachePolicyMask()
495 Возвращает CachePolicy
```

<a id="sym-941406"></a>

## UE::DerivedData::Private::MakeCacheRecordQueryPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 498 · function

```
FCacheRecordPolicy UE::DerivedData::Private::MakeCacheRecordQueryPolicy(const FBuildPolicy & BuildPolicy,const FBuildJobContext & Context)
```

AST · строки 498–519

```
500 Объявляет — const ECachePolicy DefaultCachePolicy = MakeCacheQueryPolicy(BuildPolicy.GetDefaultPolicy(), Context);
501 Объявляет — const ECachePolicy CombinedCachePolicy = MakeCacheQueryPolicy(BuildPolicy.GetCombinedPolicy(), Context);
503 Объявляет — FCacheRecordPolicyBuilder Builder(DefaultCachePolicy | (CombinedCachePolicy & ECachePolicy::KeepAlive));
504 Перебор — for (const FBuildValuePolicy& Value : BuildPolicy.GetValuePolicies())
506   Вызывает Builder.AddValuePolicy(Value.Id, MakeCacheQueryPolicy(Value.Policy, Context) & ~ECachePolicy::KeepAlive)
511 Если (EnumHasAnyFlags(CombinedCachePolicy, ECachePolicy::Query) && (EnumHasAnyFlags(DefaultCachePolicy, ECachePolicy::SkipData) || (CombinedCachePolicy & ECachePolicy::Default) != (DefaultCachePolicy & ECachePolicy::Default)))
515   Вызывает Builder.AddValuePolicy(GetBuildOutputValueId(), CombinedCachePolicy & ~ECachePolicy::SkipData)
518 Возвращает Builder.Build()
```

<a id="sym-941407"></a>

## UE::DerivedData::Private::FBuildJob::EnterCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 521 · function

```
void UE::DerivedData::Private::FBuildJob::EnterCacheQuery()
```

AST · строки 521–529

```
523 Если (!Cache || !Context || !EnumHasAnyFlags(Context->GetCachePolicyMask(), ECachePolicy::Query) || !EnumHasAnyFlags(Context->GetBuildPolicyMask() & BuildPolicy.GetCombinedPolicy(), EBuildPolicy::CacheQuery))
527   Возвращает AdvanceToState(EBuildJobState::ExecuteRemote)
```

<a id="sym-941408"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 531 · function

```
void UE::DerivedData::Private::FBuildJob::BeginCacheQuery()
```

AST · строки 531–537

```
533 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::CacheQuery)
534 Вызывает EnumAddFlags(BuildStatus, EBuildStatus::CacheQuery)
535 Вызывает Cache->Get({{Name, Context->GetCacheKey(), MakeCacheRecordQueryPolicy(BuildPolicy, *Context)}}, Owner, [this](FCacheGetResponse&& Response) { EndCacheQuery(MoveTemp(Response)); })
```

<a id="sym-941409"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheQuery::__anon9a573edd0502

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 536 · function

```
UE::DerivedData::Private::FBuildJob::BeginCacheQuery::__anon9a573edd0502(FCacheGetResponse&& Response)
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [this]
536 Вызывает EndCacheQuery(MoveTemp(Response))
```

<a id="sym-941410"></a>

## UE::DerivedData::Private::FBuildJob::EndCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 539 · function

```
void UE::DerivedData::Private::FBuildJob::EndCacheQuery(FCacheGetResponse && Response)
```

AST · строки 539–559

```
541 Если (Response.Status == EStatus::Canceled)
543   Возвращает CompleteWithError(ANSITEXTVIEW("Build was canceled."))
545 Если (Response.Status == EStatus::Ok)
547   Если (FOptionalBuildOutput CacheOutput = FBuildOutput::Load(Name, FunctionName, Response.Record))
549     Записывает в Output значение MoveTemp(CacheOutput).Get()
550     Вызывает EnumAddFlags(BuildStatus, EBuildStatus::CacheQueryHit)
551     Возвращает AdvanceToState(EBuildJobState::Complete)
554 Если (!EnumHasAnyFlags(BuildPolicy.GetCombinedPolicy() & Context->GetBuildPolicyMask(), EBuildPolicy::Build))
556   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to fetch from the cache and build policy does not allow execution."))
558 Возвращает AdvanceToState(EBuildJobState::ExecuteRemote)
```

<a id="sym-941411"></a>

## UE::DerivedData::Private::MakeCacheStorePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 563 · function

```
ECachePolicy UE::DerivedData::Private::MakeCacheStorePolicy(EBuildPolicy BuildPolicy,const FBuildJobContext & Context)
```

AST · строки 563–581

```
565 Обновляет BuildPolicy операцией &= с Context.GetBuildPolicyMask()
566 Объявляет — ECachePolicy CachePolicy = ECachePolicy::None;
567 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheQuery))
569   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::Query)
571 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheStoreOnBuild))
573   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::Store)
575 Если (EnumHasAnyFlags(BuildPolicy, EBuildPolicy::CacheKeepAlive))
577   Вызывает EnumAddFlags(CachePolicy, ECachePolicy::KeepAlive)
579 Обновляет CachePolicy операцией &= с Context.GetCachePolicyMask()
580 Возвращает CachePolicy
```

<a id="sym-941412"></a>

## UE::DerivedData::Private::FBuildJob::EnterCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 583 · function

```
void UE::DerivedData::Private::FBuildJob::EnterCacheStore()
```

AST · строки 583–597

```
585 Вызывает checkf(!EnumHasAnyFlags(BuildStatus, EBuildStatus::CacheQueryHit), TEXT("Job is not expected to store to the cache after a cache query hit for build of '%s' by %s."), *Name, *WriteToString<32>(FunctionName))
589 Если (!Cache || !Context || !EnumHasAnyFlags(Context->GetCachePolicyMask(), ECachePolicy::Store) || !EnumHasAnyFlags(Context->GetBuildPolicyMask() & BuildPolicy.GetCombinedPolicy(), EBuildPolicy::CacheStoreOnBuild) || Output.Get().HasError() || Output.Get().HasLogs())
595   Возвращает AdvanceToState(EBuildJobState::Complete)
```

<a id="sym-941413"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 599 · function

```
void UE::DerivedData::Private::FBuildJob::BeginCacheStore()
```

AST · строки 599–607

```
601 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::CacheStore)
602 Вызывает EnumAddFlags(BuildStatus, EBuildStatus::CacheStore)
603 Объявляет — FCacheRecordBuilder RecordBuilder(Context->GetCacheKey());
604 Вызывает Output.Get().Save(RecordBuilder)
605 Вызывает Cache->Put({{Name, RecordBuilder.Build(), MakeCacheStorePolicy(BuildPolicy.GetCombinedPolicy(), *Context)}}, Owner, [this](FCachePutResponse&& Response) { EndCacheStore(MoveTemp(Response)); })
```

<a id="sym-941414"></a>

## UE::DerivedData::Private::FBuildJob::BeginCacheStore::__anon9a573edd0602

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 606 · function

```
UE::DerivedData::Private::FBuildJob::BeginCacheStore::__anon9a573edd0602(FCachePutResponse&& Response)
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [this]
606 Вызывает EndCacheStore(MoveTemp(Response))
```

<a id="sym-941415"></a>

## UE::DerivedData::Private::FBuildJob::EndCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 609 · function

```
void UE::DerivedData::Private::FBuildJob::EndCacheStore(FCachePutResponse && Response)
```

AST · строки 609–616

```
611 Если (Response.Status == EStatus::Ok)
613   Вызывает EnumAddFlags(BuildStatus, EBuildStatus::CacheStoreHit)
615 Возвращает AdvanceToState(EBuildJobState::Complete)
```

<a id="sym-941416"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 620 · function

```
void UE::DerivedData::Private::FBuildJob::EnterResolveKey()
```

AST · строки 620–638

```
622 Если (Action)
624   Возвращает AdvanceToState(EBuildJobState::CacheQuery)
626 Если (Definition)
628   Возвращает AdvanceToState(EBuildJobState::ResolveInputMeta)
630 Если (DefinitionKey != FBuildKey::Empty)
632   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve null key."))
634 Если (!InputResolver)
636   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve key due to null input resolver."))
```

<a id="sym-941417"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 640 · function

```
void UE::DerivedData::Private::FBuildJob::BeginResolveKey()
```

AST · строки 640–645

```
642 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::ResolveKey)
643 Вызывает InputResolver->ResolveKey(DefinitionKey, Owner, [this](FBuildKeyResolvedParams&& Params) { EndResolveKey(MoveTemp(Params)); })
```

<a id="sym-941418"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveKey::__anon9a573edd0702

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 644 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveKey::__anon9a573edd0702(FBuildKeyResolvedParams&& Params)
```

Лямбда AST · строки 644–644

```
644 Захват лямбды — [this]
644 Вызывает EndResolveKey(MoveTemp(Params))
```

<a id="sym-941419"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 647 · function

```
void UE::DerivedData::Private::FBuildJob::EndResolveKey(FBuildKeyResolvedParams && Params)
```

AST · строки 647–661

```
649 Если (Params.Status == EStatus::Canceled)
651   Возвращает CompleteWithError(ANSITEXTVIEW("Build was canceled."))
653 Если (Params.Status == EStatus::Ok && Params.Definition)
655   Возвращает SetDefinition(MoveTemp(Params.Definition).Get())
657 Иначе
659   Возвращает CompleteWithError(WriteToUtf8String<128>(ANSITEXTVIEW("Failed to resolve key "), Params.Key, ANSITEXTVIEW(".")))
```

<a id="sym-941420"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 665 · function

```
void UE::DerivedData::Private::FBuildJob::EnterResolveInputMeta()
```

AST · строки 665–675

```
667 Если (!Definition.Get().HasInputs())
669   Возвращает CreateAction({})
671 Если (!InputResolver)
673   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve input metadata due to null input resolver."))
```

<a id="sym-941421"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 677 · function

```
void UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta()
```

AST · строки 677–682

```
679 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::ResolveInputMeta)
680 Вызывает InputResolver->ResolveInputMeta(Definition.Get(), Owner, [this](FBuildInputMetaResolvedParams&& Params) { EndResolveInputMeta(MoveTemp(Params)); })
```

<a id="sym-941422"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta::__anon9a573edd0802

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 681 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveInputMeta::__anon9a573edd0802(FBuildInputMetaResolvedParams&& Params)
```

Лямбда AST · строки 681–681

```
681 Захват лямбды — [this]
681 Вызывает EndResolveInputMeta(MoveTemp(Params))
```

<a id="sym-941423"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 684 · function

```
void UE::DerivedData::Private::FBuildJob::EndResolveInputMeta(FBuildInputMetaResolvedParams && Params)
```

AST · строки 684–698

```
686 Если (Params.Status == EStatus::Canceled)
688   Возвращает CompleteWithError(ANSITEXTVIEW("Build was canceled."))
690 Если (Params.Status == EStatus::Ok)
692   Возвращает CreateAction(Params.Inputs)
694 Иначе
696   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve input metadata."))
```

<a id="sym-941424"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 702 · function

```
void UE::DerivedData::Private::FBuildJob::EnterResolveInputData()
```

AST · строки 702–748

```
704 Объявляет — FBuildSchedulerParams& SchedulerParams = Schedule->EditParameters();
705 Записывает в SchedulerParams.MissingLocalInputsSize значение 0
706 Записывает в SchedulerParams.MissingRemoteInputsSize значение 0
707 Если (State == EBuildJobState::ResolveInputData)
709   Вызывает MissingInputs.Reset()
710   Вызывает Action.Get().IterateInputs([this, &SchedulerParams](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { if (!Inputs || Inputs.Get().FindInput(Key).IsNull()) { MissingInputs.Emplace(Key); SchedulerParams.MissingLocalInputsSize += RawSize; } })
718   Если (MissingInputs.IsEmpty())
720     Возвращает AdvanceToState(EBuildJobState::ExecuteLocal)
723   Если (!EnumHasAnyFlags(BuildPolicy.GetCombinedPolicy() & Context->GetBuildPolicyMask(), EBuildPolicy::BuildLocal) && !EnumHasAnyFlags(BuildStatus, EBuildStatus::BuildTryExport))
726     Возвращает AdvanceToState(EBuildJobState::ExecuteLocal)
729 Иначе
731   Вызывает Action.Get().IterateInputs([this, &SchedulerParams](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { if (MissingInputs.FindByKey(Key)) { SchedulerParams.MissingRemoteInputsSize += RawSize; } })
740 Вызывает checkf(!MissingInputs.IsEmpty(), TEXT("Job is not expected to be in state %s without missing inputs for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
744 Если (!InputResolver)
746   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve input data due to null input resolver."))
```

<a id="sym-941425"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputData::__anon9a573edd0902

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 711 · function

```
UE::DerivedData::Private::FBuildJob::EnterResolveInputData::__anon9a573edd0902(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 711–717

```
710 Захват лямбды — [this, &SchedulerParams]
712 Если (!Inputs || Inputs.Get().FindInput(Key).IsNull())
714   Вызывает MissingInputs.Emplace(Key)
715   Обновляет SchedulerParams.MissingLocalInputsSize операцией += с RawSize
```

<a id="sym-941426"></a>

## UE::DerivedData::Private::FBuildJob::EnterResolveInputData::__anon9a573edd0a02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 732 · function

```
UE::DerivedData::Private::FBuildJob::EnterResolveInputData::__anon9a573edd0a02(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 732–737

```
731 Захват лямбды — [this, &SchedulerParams]
733 Если (MissingInputs.FindByKey(Key))
735   Обновляет SchedulerParams.MissingRemoteInputsSize операцией += с RawSize
```

<a id="sym-941427"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 750 · function

```
void UE::DerivedData::Private::FBuildJob::BeginResolveInputData()
```

AST · строки 750–765

```
752 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::ResolveInputData)
753 Если (Definition)
755   Вызывает InputResolver->ResolveInputData(Definition.Get(), Owner, [this](FBuildInputDataResolvedParams&& Params) { EndResolveInputData(MoveTemp(Params)); }, [this](FUtf8StringView Key) { return !!Algo::Find(MissingInputs, Key); })
759 Иначе
761   Вызывает InputResolver->ResolveInputData(Action.Get(), Owner, [this](FBuildInputDataResolvedParams&& Params) { EndResolveInputData(MoveTemp(Params)); }, [this](FUtf8StringView Key) { return !!Algo::Find(MissingInputs, Key); })
```

<a id="sym-941428"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0b02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 756 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0b02(FBuildInputDataResolvedParams&& Params)
```

Лямбда AST · строки 756–756

```
756 Захват лямбды — [this]
756 Вызывает EndResolveInputData(MoveTemp(Params))
```

<a id="sym-941429"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0c02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 757 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0c02(FUtf8StringView Key)
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — [this]
757 Возвращает !!Algo::Find(MissingInputs, Key)
```

<a id="sym-941430"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0d02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 762 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0d02(FBuildInputDataResolvedParams&& Params)
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — [this]
762 Вызывает EndResolveInputData(MoveTemp(Params))
```

<a id="sym-941431"></a>

## UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0e02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 763 · function

```
UE::DerivedData::Private::FBuildJob::BeginResolveInputData::__anon9a573edd0e02(FUtf8StringView Key)
```

Лямбда AST · строки 763–763

```
763 Захват лямбды — [this]
763 Возвращает !!Algo::Find(MissingInputs, Key)
```

<a id="sym-941432"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 767 · function

```
void UE::DerivedData::Private::FBuildJob::EndResolveInputData(FBuildInputDataResolvedParams && Params)
```

AST · строки 767–795

```
769 Если (Params.Status == EStatus::Canceled)
771   Возвращает CompleteWithError(ANSITEXTVIEW("Build was canceled."))
773 Если (Params.Status == EStatus::Ok)
775   Объявляет — FBuildSchedulerParams& SchedulerParams = Schedule->EditParameters();
776   Объявляет — FBuildInputsBuilder Builder = BuildSystem.CreateInputs(Name);
777   Перебор — for (const FBuildInputDataByKey& Input : Params.Inputs)
779     Вызывает Builder.AddInput(Input.Key, Input.Data)
780     Обновляет SchedulerParams.ResolvedInputsSize операцией += с Input.Data.GetRawSize()
782   Если (Inputs)
784     Вызывает Inputs.Get().IterateInputs([&Builder](FUtf8StringView Key, const FCompressedBuffer& Buffer) { Builder.AddInput(Key, Buffer); })
789   Возвращает SetInputs(Builder.Build())
791 Иначе
793   Возвращает CompleteWithError(ANSITEXTVIEW("Failed to resolve input data."))
```

<a id="sym-941433"></a>

## UE::DerivedData::Private::FBuildJob::EndResolveInputData::__anon9a573edd0f02

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 785 · function

```
UE::DerivedData::Private::FBuildJob::EndResolveInputData::__anon9a573edd0f02(FUtf8StringView Key, const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — [&Builder]
786 Вызывает Builder.AddInput(Key, Buffer)
```

<a id="sym-941434"></a>

## UE::DerivedData::Private::FBuildJob::EnterExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 799 · function

```
void UE::DerivedData::Private::FBuildJob::EnterExecuteRemote()
```

AST · строки 799–820

```
801 Если (!EnumHasAnyFlags(BuildPolicy.GetCombinedPolicy() & Context->GetBuildPolicyMask(), EBuildPolicy::BuildRemote) || EnumHasAnyFlags(BuildStatus, EBuildStatus::BuildTryExport))
804   Возвращает AdvanceToState(EBuildJobState::ResolveInputData)
807 Если (!Worker || !WorkerExecutor)
809   Записывает в Worker значение BuildSystem.GetWorkerRegistry().FindWorker( Action.Get().GetFunction(), Action.Get().GetFunctionVersion(), Action.Get().GetBuildSystemVersion(), WorkerExecutor)
816 Если (!Worker || !WorkerExecutor)
818   Возвращает AdvanceToState(EBuildJobState::ResolveInputData)
```

<a id="sym-941435"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 822 · function

```
void UE::DerivedData::Private::FBuildJob::BeginExecuteRemote()
```

AST · строки 822–841

```
824 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::ExecuteRemote)
825 Вызывает checkf(Worker && WorkerExecutor, TEXT("Job requires a worker in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
827 Вызывает EnumAddFlags(BuildStatus, EBuildStatus::BuildTryRemote)
829 Объявляет — FBuildPolicy RemoteBuildPolicy;
830 Если (EBuildPolicy Mask = Context->GetBuildPolicyMask(); Mask == ~EBuildPolicy::None)
832   Записывает в RemoteBuildPolicy значение BuildPolicy
834 Иначе
836   Записывает в RemoteBuildPolicy значение BuildPolicy.Transform([Mask](EBuildPolicy Policy) { return Policy & Mask; })
839 Вызывает WorkerExecutor->Build(Action.Get(), Inputs, RemoteBuildPolicy, *Worker, BuildSystem, Owner, [this](FBuildWorkerActionCompleteParams&& Params) { EndExecuteRemote(MoveTemp(Params)); })
```

<a id="sym-941436"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteRemote::__anon9a573edd1002

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 836 · function

```
UE::DerivedData::Private::FBuildJob::BeginExecuteRemote::__anon9a573edd1002(EBuildPolicy Policy)
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [Mask]
836 Возвращает Policy & Mask
```

<a id="sym-941437"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteRemote::__anon9a573edd1102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 840 · function

```
UE::DerivedData::Private::FBuildJob::BeginExecuteRemote::__anon9a573edd1102(FBuildWorkerActionCompleteParams&& Params)
```

Лямбда AST · строки 840–840

```
840 Захват лямбды — [this]
840 Вызывает EndExecuteRemote(MoveTemp(Params))
```

<a id="sym-941438"></a>

## UE::DerivedData::Private::FBuildJob::EndExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 843 · function

```
void UE::DerivedData::Private::FBuildJob::EndExecuteRemote(FBuildWorkerActionCompleteParams && Params)
```

AST · строки 843–874

```
845 Если (Params.Status == EStatus::Canceled)
847   Возвращает CompleteWithError(ANSITEXTVIEW("Build was canceled."))
849 Если (Params.Output)
851   Записывает в Output значение MoveTemp(Params.Output).Get()
852   Вызывает EnumAddFlags(BuildStatus, EBuildStatus::BuildRemote)
853   Возвращает AdvanceToState(EBuildJobState::CacheStore)
855 Иначе
857   Выбор ветви — switch (State)
859     Ветка EBuildJobState::ExecuteRemote
860     Ветка EBuildJobState::ExecuteRemoteWait
861       Записывает в MissingInputs значение Params.MissingInputs
862       Если (!MissingInputs.IsEmpty())
864         Вызывает MissingInputs.Sort()
865         Возвращает AdvanceToState(EBuildJobState::ResolveRemoteInputData)
867       Операция — [[fallthrough]];
868     Ветка EBuildJobState::ExecuteRemoteRetry
869     Ветка EBuildJobState::ExecuteRemoteRetryWait
870     Ветка default
871       Возвращает AdvanceToState(EBuildJobState::ResolveInputData)
```

<a id="sym-941439"></a>

## UE::DerivedData::Private::FBuildJob::SkipExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 876 · function

```
void UE::DerivedData::Private::FBuildJob::SkipExecuteRemote()
```

AST · строки 876–883

```
878 Вызывает checkf(State == EBuildJobState::ResolveRemoteInputData || State == EBuildJobState::ExecuteRemote || State == EBuildJobState::ExecuteRemoteRetry, TEXT("Job is not expecting SkipExecuteRemote to be called in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
882 Возвращает AdvanceToState(EBuildJobState::ResolveInputData)
```

<a id="sym-941440"></a>

## UE::DerivedData::Private::FBuildJob::EnterExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 887 · function

```
void UE::DerivedData::Private::FBuildJob::EnterExecuteLocal()
```

AST · строки 887–931

```
889 Если (EnumHasAnyFlags(BuildStatus, EBuildStatus::BuildTryExport))
891   Вызывает ExportBuild()
892   Вызывает EnumAddFlags(BuildStatus, EBuildStatus::BuildExport)
894 Объявляет — const EBuildPolicy LocalBuildPolicy = BuildPolicy.GetCombinedPolicy() & Context->GetBuildPolicyMask();
895 Если (!EnumHasAnyFlags(LocalBuildPolicy, EBuildPolicy::BuildLocal))
897   Если (!EnumHasAnyFlags(LocalBuildPolicy, EBuildPolicy::BuildRemote))
899     Возвращает AdvanceToState(EBuildJobState::Complete)
901   Иначе
901     Если (EnumHasAnyFlags(BuildStatus, EBuildStatus::BuildTryRemote))
903       Возвращает CompleteWithError(ANSITEXTVIEW("Failed because build policy does not allow local execution, " "and remote execution failed to build."))
906     Иначе
908       Возвращает CompleteWithError(ANSITEXTVIEW("Failed because build policy does not allow local execution, " "and remote execution was not available."))
913 Вызывает Action.Get().IterateInputs([this](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { const FCompressedBuffer& Buffer = Inputs.Get().FindInput(Key); if (Buffer.GetRawHash() == RawHash && Buffer.GetRawSize() == RawSize) { Context->AddInput(Key, Buffer); } else { CompleteWithError(WriteToUtf8String<256>(ANSITEXTVIEW("Failed because input '"), Key, ANSITEXTVIEW("' with hash "), RawHash, ANSITEXTVIEW(" ("), RawSize, ANSITEXTVIEW(" bytes) was resolved with hash "), Buffer.GetRawHash(), ANSITEXTVIEW(" ("), Buffer.GetRawSize(), ANSITEXTVIEW(" bytes)."))); } })
928 Вызывает Action.Reset()
929 Вызывает Inputs.Reset()
930 Записывает в Schedule->EditParameters().ResolvedInputsSize значение 0
```

<a id="sym-941441"></a>

## UE::DerivedData::Private::FBuildJob::EnterExecuteLocal::__anon9a573edd1202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 914 · function

```
UE::DerivedData::Private::FBuildJob::EnterExecuteLocal::__anon9a573edd1202(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 914–927

```
913 Захват лямбды — [this]
915 Объявляет — const FCompressedBuffer& Buffer = Inputs.Get().FindInput(Key);
916 Если (Buffer.GetRawHash() == RawHash && Buffer.GetRawSize() == RawSize)
918   Вызывает Context->AddInput(Key, Buffer)
920 Иначе
922   Вызывает CompleteWithError(WriteToUtf8String<256>(ANSITEXTVIEW("Failed because input '"), Key, ANSITEXTVIEW("' with hash "), RawHash, ANSITEXTVIEW(" ("), RawSize, ANSITEXTVIEW(" bytes) was resolved with hash "), Buffer.GetRawHash(), ANSITEXTVIEW(" ("), Buffer.GetRawSize(), ANSITEXTVIEW(" bytes).")))
```

<a id="sym-941442"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 933 · function

```
void UE::DerivedData::Private::FBuildJob::BeginExecuteLocal()
```

AST · строки 933–937

```
935 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuildJob::ExecuteLocal)
936 Вызывает Context->BeginBuild(Owner, [this] { EndExecuteLocal(); })
```

<a id="sym-941443"></a>

## UE::DerivedData::Private::FBuildJob::BeginExecuteLocal::__anon9a573edd1302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 936 · function

```
UE::DerivedData::Private::FBuildJob::BeginExecuteLocal::__anon9a573edd1302
```

Лямбда AST · строки 936–936

```
936 Захват лямбды — [this]
936 Вызывает EndExecuteLocal()
```

<a id="sym-941444"></a>

## UE::DerivedData::Private::FBuildJob::EndExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 939 · function

```
void UE::DerivedData::Private::FBuildJob::EndExecuteLocal()
```

AST · строки 939–944

```
941 Записывает в Output значение OutputBuilder.Build()
942 Вызывает EnumAddFlags(BuildStatus, EBuildStatus::BuildLocal)
943 Возвращает AdvanceToState(EBuildJobState::CacheStore)
```

<a id="sym-941445"></a>

## UE::DerivedData::Private::FBuildJob::CreateAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 948 · function

```
void UE::DerivedData::Private::FBuildJob::CreateAction(TConstArrayView<FBuildInputMetaByKey> InputMeta)
```

AST · строки 948–961

```
950 Объявляет — const FBuildDefinition& LocalDefinition = Definition.Get();
951 Объявляет — FBuildActionBuilder Builder = BuildSystem.CreateAction(Name, FunctionName);
952 Вызывает LocalDefinition.IterateConstants([this, &Builder](FUtf8StringView Key, FCbObject&& Value) { Builder.AddConstant(Key, Value); })
956 Перебор — for (const FBuildInputMetaByKey& Input : InputMeta)
958   Вызывает Builder.AddInput(Input.Key, Input.RawHash, Input.RawSize)
960 Возвращает SetAction(Builder.Build())
```

<a id="sym-941446"></a>

## UE::DerivedData::Private::FBuildJob::CreateAction::__anon9a573edd1402

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 953 · function

```
UE::DerivedData::Private::FBuildJob::CreateAction::__anon9a573edd1402(FUtf8StringView Key, FCbObject&& Value)
```

Лямбда AST · строки 953–955

```
952 Захват лямбды — [this, &Builder]
954 Вызывает Builder.AddConstant(Key, Value)
```

<a id="sym-941447"></a>

## UE::DerivedData::Private::FBuildJob::SetDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 965 · function

```
void UE::DerivedData::Private::FBuildJob::SetDefinition(FBuildDefinition && InDefinition)
```

AST · строки 965–977

```
967 Записывает в Name значение InDefinition.GetName()
968 Записывает в FunctionName значение InDefinition.GetFunction()
969 Вызывает checkf(Definition.IsNull(), TEXT("Job already has a definition for build of '%s' by %s."), *Name, *WriteToString<32>(FunctionName))
971 Вызывает checkf(State == EBuildJobState::ResolveKey || State == EBuildJobState::ResolveKeyWait, TEXT("Job is not expecting a definition in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
974 Записывает в OutputBuilder значение BuildSystem.CreateOutput(Name, FunctionName)
975 Записывает в Definition значение MoveTemp(InDefinition)
976 Возвращает AdvanceToState(EBuildJobState::ResolveInputMeta)
```

<a id="sym-941448"></a>

## UE::DerivedData::Private::FBuildJob::SetAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 979 · function

```
void UE::DerivedData::Private::FBuildJob::SetAction(FBuildAction && InAction)
```

AST · строки 979–989

```
981 Вызывает checkf(Action.IsNull(), TEXT("Job already has an action for build of '%s' by %s."), *Name, *WriteToString<32>(FunctionName))
983 Вызывает checkf(State == EBuildJobState::ResolveKey || State == EBuildJobState::ResolveInputMeta || State == EBuildJobState::ResolveInputMetaWait, TEXT("Job is not expecting an action in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
987 Записывает в Action значение MoveTemp(InAction)
988 Возвращает AdvanceToState(EBuildJobState::CacheQuery)
```

<a id="sym-941449"></a>

## UE::DerivedData::Private::FBuildJob::SetInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 991 · function

```
void UE::DerivedData::Private::FBuildJob::SetInputs(FBuildInputs && InInputs)
```

AST · строки 991–1014

```
993 Объявляет — EBuildJobState ExecuteState;
994 Выбор ветви — switch (State)
996   Ветка EBuildJobState::ResolveRemoteInputData
997   Ветка EBuildJobState::ResolveRemoteInputDataWait
998     Записывает в ExecuteState значение EBuildJobState::ExecuteRemoteRetry
999     Выходит из ближайшего цикла или switch — break;
1000   Ветка EBuildJobState::ResolveInputData
1001   Ветка EBuildJobState::ResolveInputDataWait
1002     Записывает в ExecuteState значение EBuildJobState::ExecuteLocal
1003     Выходит из ближайшего цикла или switch — break;
1004   Ветка default
1005     Вызывает checkf(false, TEXT("Job is not expecting inputs in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
1007     Завершает вызов без значения
1009 Записывает в Inputs значение MoveTemp(InInputs)
1010 Объявляет — FBuildSchedulerParams& SchedulerParams = Schedule->EditParameters();
1011 Записывает в SchedulerParams.MissingLocalInputsSize значение 0
1012 Записывает в SchedulerParams.MissingRemoteInputsSize значение 0
1013 Возвращает AdvanceToState(ExecuteState)
```

<a id="sym-941450"></a>

## UE::DerivedData::Private::FBuildJob::SetOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1016 · function

```
void UE::DerivedData::Private::FBuildJob::SetOutput(const FBuildOutput & InOutput)
```

AST · строки 1016–1027

```
1018 Вызывает checkf(State == EBuildJobState::ResolveKey || State == EBuildJobState::ResolveInputMeta || State == EBuildJobState::CacheQuery || State == EBuildJobState::ResolveInputData || State == EBuildJobState::ExecuteRemote || State == EBuildJobState::ExecuteRemoteRetry || State == EBuildJobState::ExecuteLocal, TEXT("Job is not expecting an output in state %s for build of '%s' by %s."), LexToString(State), *Name, *WriteToString<32>(FunctionName))
1024 Вызывает checkf(Output.IsNull(), TEXT("Job already has an output for build of '%s' by %s."), *Name, *WriteToString<32>(FunctionName))
1025 Записывает в Output значение InOutput
1026 Возвращает AdvanceToState(EBuildJobState::CacheStore)
```

<a id="sym-941451"></a>

## UE::DerivedData::Private::FBuildJob::AdvanceToState

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1031 · function

```
void UE::DerivedData::Private::FBuildJob::AdvanceToState(EBuildJobState NewState,FUtf8StringView NewError)
```

AST · строки 1031–1088

```
1033 Объявляет — EBuildJobState OldState = EBuildJobState::Complete;
1035 Если (FWriteScopeLock WriteLock(Lock); NextState < NewState)
1037   Если (Owner.IsCanceled() && NewError.IsEmpty())
1039     Записывает в NewState значение EBuildJobState::Complete
1040     Записывает в NewError значение ANSITEXTVIEW("Build was canceled.")
1043   Если (!NewError.IsEmpty() && Output.IsNull())
1045     Вызывает OutputBuilder.AddLog({ANSITEXTVIEW("LogDerivedDataBuild"), NewError, EBuildOutputLogLevel::Error})
1048   Записывает в NextState значение NewState
1050   Если (bInAdvanceToState)
1052     Завершает вызов без значения
1054   Иначе
1056     Записывает в bInAdvanceToState значение true
1057     Записывает в OldState значение State
1058     Записывает в State значение NewState
1062 Цикл с условием — while (OldState < NewState)
1064   Вызывает ExecuteTransition(OldState, NewState)
1066   Если (NewState == EBuildJobState::Complete)
1068     Завершает вызов без значения
1071   Если (FWriteScopeLock WriteLock(Lock); NewState < NextState)
1073     Записывает в OldState значение NewState
1074     Записывает в NewState значение NextState
1075     Записывает в State значение NewState
1077   Иначе
1079     Записывает в bInAdvanceToState значение false
1080     Выходит из ближайшего цикла или switch — break;
1084 Если (OldState < NewState)
1086   Вызывает ExecuteState(NewState)
```

<a id="sym-941452"></a>

## UE::DerivedData::Private::FBuildJob::ExecuteTransition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1090 · function

```
void UE::DerivedData::Private::FBuildJob::ExecuteTransition(EBuildJobState OldState,EBuildJobState NewState)
```

AST · строки 1090–1163

```
1092 Если (OldState == EBuildJobState::NotStarted)
1094   Вызывает BeginJob()
1096 Если (OldState < EBuildJobState::CacheQuery && EBuildJobState::CacheQuery <= NewState && NewState <= EBuildJobState::CacheStoreWait)
1098   Вызывает CreateContext()
1100 Если (OldState <= EBuildJobState::ExecuteRemoteRetryWait && EBuildJobState::ExecuteRemoteRetryWait < NewState)
1102   Записывает в Worker значение nullptr
1103   Записывает в WorkerExecutor значение nullptr
1105 Если (OldState <= EBuildJobState::ResolveInputDataWait && EBuildJobState::ResolveInputDataWait < NewState)
1107   Вызывает MissingInputs.Empty()
1109 Если (OldState <= EBuildJobState::ExecuteLocalWait && EBuildJobState::ExecuteLocalWait < NewState)
1111   Вызывает Definition.Reset()
1112   Вызывает Action.Reset()
1113   Вызывает Inputs.Reset()
1114   Если (Context)
1116     Вызывает Context->ResetInputs()
1118   Записывает в Schedule->EditParameters().ResolvedInputsSize значение 0
1120 Если (OldState < EBuildJobState::CacheStore && EBuildJobState::CacheStore <= NewState && !Output)
1122   Записывает в Output значение OutputBuilder.Build()
1124 Если (NewState == EBuildJobState::Complete)
1126   Если (EnumHasAnyFlags(BuildStatus, EBuildStatus::BuildExport))
1128     Вызывает ExportBuildOutput()
1130   Если (OnComplete)
1132     Объявляет — const FCacheKey& CacheKey = Context ? Context->GetCacheKey() : FCacheKey::Empty;
1133     Объявляет — const EStatus Status = Owner.IsCanceled() ? EStatus::Canceled : Output.Get().HasError() ? EStatus::Error : EStatus::Ok;
1134     Вызывает OnComplete({CacheKey, FBuildOutput(Output.Get()), BuildStatus, Status})
1135     Записывает в OnComplete значение nullptr
1137   Вызывает Output.Reset()
1138   Записывает в Context значение nullptr
1141 Выбор ветви — switch (NewState)
1143   Ветка EBuildJobState::ResolveKey
1143     Возвращает EnterResolveKey()
1144   Ветка EBuildJobState::ResolveKeyWait
1144     Возвращает BeginResolveKey()
1145   Ветка EBuildJobState::ResolveInputMeta
1145     Возвращает EnterResolveInputMeta()
1146   Ветка EBuildJobState::ResolveInputMetaWait
1146     Возвращает BeginResolveInputMeta()
1147   Ветка EBuildJobState::CacheQuery
1147     Возвращает EnterCacheQuery()
1148   Ветка EBuildJobState::CacheQueryWait
1148     Возвращает BeginCacheQuery()
1149   Ветка EBuildJobState::ExecuteRemote
1149     Возвращает EnterExecuteRemote()
1150   Ветка EBuildJobState::ExecuteRemoteWait
1150     Возвращает BeginExecuteRemote()
1151   Ветка EBuildJobState::ResolveRemoteInputData
1151     Возвращает EnterResolveInputData()
1152   Ветка EBuildJobState::ResolveRemoteInputDataWait
1152     Возвращает BeginResolveInputData()
1153   Ветка EBuildJobState::ExecuteRemoteRetry
1153     Возвращает EnterExecuteRemote()
1154   Ветка EBuildJobState::ExecuteRemoteRetryWait
1154     Возвращает BeginExecuteRemote()
1155   Ветка EBuildJobState::ResolveInputData
1155     Возвращает EnterResolveInputData()
1156   Ветка EBuildJobState::ResolveInputDataWait
1156     Возвращает BeginResolveInputData()
1157   Ветка EBuildJobState::ExecuteLocal
1157     Возвращает EnterExecuteLocal()
1158   Ветка EBuildJobState::ExecuteLocalWait
1158     Возвращает BeginExecuteLocal()
1159   Ветка EBuildJobState::CacheStore
1159     Возвращает EnterCacheStore()
1160   Ветка EBuildJobState::CacheStoreWait
1160     Возвращает BeginCacheStore()
1161   Ветка EBuildJobState::Complete
1161     Возвращает EndJob()
```

<a id="sym-941453"></a>

## UE::DerivedData::Private::FBuildJob::ExecuteState

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1165 · function

```
void UE::DerivedData::Private::FBuildJob::ExecuteState(EBuildJobState NewState)
```

AST · строки 1165–1179

```
1167 Выбор ветви — switch (NewState)
1169   Ветка EBuildJobState::ResolveKey
1169     Возвращает Schedule->ScheduleResolveKey()
1170   Ветка EBuildJobState::ResolveInputMeta
1170     Возвращает Schedule->ScheduleResolveInputMeta()
1171   Ветка EBuildJobState::CacheQuery
1171     Возвращает Schedule->ScheduleCacheQuery()
1172   Ветка EBuildJobState::ExecuteRemote
1172     Возвращает Schedule->ScheduleExecuteRemote()
1173   Ветка EBuildJobState::ResolveRemoteInputData
1173     Возвращает Schedule->ScheduleResolveInputData()
1174   Ветка EBuildJobState::ExecuteRemoteRetry
1174     Возвращает Schedule->ScheduleExecuteRemote()
1175   Ветка EBuildJobState::ResolveInputData
1175     Возвращает Schedule->ScheduleResolveInputData()
1176   Ветка EBuildJobState::ExecuteLocal
1176     Возвращает Schedule->ScheduleExecuteLocal()
1177   Ветка EBuildJobState::CacheStore
1177     Возвращает Schedule->ScheduleCacheStore()
```

<a id="sym-941454"></a>

## UE::DerivedData::Private::FBuildJob::AppendExportPath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1181 · function

```
void UE::DerivedData::Private::FBuildJob::AppendExportPath(FStringBuilderBase & OutPath) const
```

AST · строки 1181–1191

```
1184 Объявляет — const FCacheKey& Key = Context->GetCacheKey();
1185 Вызывает FPathViews::Append(OutPath, FPaths::ProjectSavedDir(), TEXT("DerivedDataBuildExport"), Key.Bucket)
1186 Если (!Key.Bucket.ToString().Equals(FunctionName))
1188   Вызывает FPathViews::Append(OutPath, FunctionName)
1190 Вызывает FPathViews::Append(OutPath, Key.Hash)
```

<a id="sym-941455"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1193 · function

```
void UE::DerivedData::Private::FBuildJob::ExportBuild() const
```

AST с фрагментами · строки 1193–1264

```
1195 Объявляет — static constexpr uint64 MaxMetaConstantSize = 16 * 1024;
1197 Объявляет — TStringBuilder<256> ExportPath;
1198 Вызывает AppendExportPath(ExportPath)
1199 Объявляет — int32 ExportRootLen = ExportPath.Len();
1201 Объявляет — TUtf8StringBuilder<512> Meta;
1202 Операция — Meta << "Name: " << Name << LINE_TERMINATOR_ANSI
1203 Операция — Meta << "Cache: " << Context->GetCacheKey() << LINE_TERMINATOR_ANSI
1204 Операция — Meta << "Function: " << FunctionName << LINE_TERMINATOR_ANSI
1205 Операция — Meta << "FunctionVersion: " << Action.Get().GetFunctionVersion() << LINE_TERMINATOR_ANSI
1206 Операция — Meta << "BuildSystemVersion: " << Action.Get().GetBuildSystemVersion() << LINE_TERMINATOR_ANSI
1207 Если (Action.Get().HasConstants())
1209   Операция — Meta << "Constants:" << LINE_TERMINATOR_ANSI
1210   Вызывает Action.Get().IterateConstants([&Meta](FUtf8StringView Key, FCbObject&& Value) { Meta << "  " << Key << ":" LINE_TERMINATOR_ANSI; Meta << "    RawHash: " << FIoHash(Value.GetHash()) << LINE_TERMINATOR_ANSI; Meta << "    RawSize: " << Value.GetSize() << LINE_TERMINATOR_ANSI; if (Value.GetSize() <= MaxMetaConstantSize) { Meta << "    Value: "; CompactBinaryToCompactJson(Value, Meta); Meta << LINE_TERMINATOR_ANSI; } })
1223 Если (Action.Get().HasInputs())
1225   Операция — Meta << "Inputs:" << LINE_TERMINATOR_ANSI
1226   Вызывает Action.Get().IterateInputs([&Meta](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { Meta << "  " << Key << ":" LINE_TERMINATOR_ANSI; Meta << "    RawHash: " << RawHash << LINE_TERMINATOR_ANSI; Meta << "    RawSize: " << RawSize << LINE_TERMINATOR_ANSI; })
1234 Вызывает FPathViews::Append(ExportPath, TEXT("Meta.yaml"))
1235 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)})
1237   Вызывает Ar->Serialize(Meta.GetData(), Meta.Len())
1239 Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
1241 Вызывает FPathViews::Append(ExportPath, TEXT("Build.action"))
1242 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)})
1244   Объявляет — FCbWriter Writer;
1245   Вызывает Action.Get().Save(Writer)
1246   Вызывает Writer.Save(*Ar)
1248 Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
1250 Если (Inputs)
1252   Вызывает FPathViews::Append(ExportPath, TEXT("Inputs"))
1253   Записывает в ExportRootLen значение ExportPath.Len()
1254   Вызывает Inputs.Get().IterateInputs([&ExportPath, ExportRootLen](FUtf8StringView Key, const FCompressedBuffer& Buffer) { FPathViews::Append(ExportPath, FIoHash(Buffer.GetRawHash())); if (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)}) { Buffer.Save(*Ar); } ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen); })
```

<a id="sym-941456"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1502

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1211 · function

```
UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1502(FUtf8StringView Key, FCbObject&& Value)
```

Лямбда AST с фрагментами · строки 1211–1221

```
1210 Захват лямбды — [&Meta]
1212 Операция — Meta << "  " << Key << ":" LINE_TERMINATOR_ANSI
1213 Операция — Meta << "    RawHash: " << FIoHash(Value.GetHash()) << LINE_TERMINATOR_ANSI
1214 Операция — Meta << "    RawSize: " << Value.GetSize() << LINE_TERMINATOR_ANSI
1215 Если (Value.GetSize() <= MaxMetaConstantSize)
1217   Операция — Meta << "    Value: "
1218   Вызывает CompactBinaryToCompactJson(Value, Meta)
1219   Операция — Meta << LINE_TERMINATOR_ANSI
```

<a id="sym-941457"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1602

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1227 · function

```
UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1602(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST с фрагментами · строки 1227–1231

```
1226 Захват лямбды — [&Meta]
1228 Операция — Meta << "  " << Key << ":" LINE_TERMINATOR_ANSI
1229 Операция — Meta << "    RawHash: " << RawHash << LINE_TERMINATOR_ANSI
1230 Операция — Meta << "    RawSize: " << RawSize << LINE_TERMINATOR_ANSI
```

<a id="sym-941458"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1702

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1255 · function

```
UE::DerivedData::Private::FBuildJob::ExportBuild::__anon9a573edd1702(FUtf8StringView Key, const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 1255–1262

```
1254 Захват лямбды — [&ExportPath, ExportRootLen]
1256 Вызывает FPathViews::Append(ExportPath, FIoHash(Buffer.GetRawHash()))
1257 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)})
1259   Вызывает Buffer.Save(*Ar)
1261 Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
```

<a id="sym-941459"></a>

## UE::DerivedData::Private::FBuildJob::ExportBuildOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1266 · function

```
void UE::DerivedData::Private::FBuildJob::ExportBuildOutput() const
```

AST с фрагментами · строки 1266–1351

```
1268 Объявляет — static bool bExportOutput = FParse::Param(FCommandLine::Get(), TEXT("ExportBuildOutput"));
1269 Если (!bExportOutput || !Output)
1271   Завершает вызов без значения
1274 Объявляет — const FBuildOutput& LocalOutput = Output.Get();
1276 Объявляет — TStringBuilder<256> ExportPath;
1277 Вызывает AppendExportPath(ExportPath)
1278 Объявляет — int32 ExportRootLen = ExportPath.Len();
1280 Объявляет — TUtf8StringBuilder<512> Meta;
1281 Если (!Output.Get().GetValues().IsEmpty())
1283   Операция — Meta << "Outputs:" << LINE_TERMINATOR_ANSI
1284   Перебор — for (const FValueWithId& Value : Output.Get().GetValues())
1286     Операция — Meta << "  " << Value.GetId() << ":" LINE_TERMINATOR_ANSI
1287     Операция — Meta << "    RawHash: " << Value.GetRawHash() << LINE_TERMINATOR_ANSI
1288     Операция — Meta << "    RawSize: " << Value.GetRawSize() << LINE_TERMINATOR_ANSI
1291 Если (!Output.Get().GetMessages().IsEmpty())
1293   Объявляет — TCbWriter<256> MessageWriter;
1294   Операция — Meta << "Messages:" << LINE_TERMINATOR_ANSI
1295   Перебор — for (const FBuildOutputMessage& Message : Output.Get().GetMessages())
1297     Операция — Meta << "  - Level: " << Message.Level << LINE_TERMINATOR_ANSI
1298     Операция — Meta << "    Message: "
1299     Вызывает MessageWriter.AddString(Message.Message)
1300     Вызывает CompactBinaryToCompactJson(MessageWriter.Save(), Meta)
1301     Вызывает MessageWriter.Reset()
1302     Операция — Meta << LINE_TERMINATOR_ANSI
1305 Если (!Output.Get().GetLogs().IsEmpty())
1307   Объявляет — TCbWriter<256> LogWriter;
1308   Операция — Meta << "Logs:" << LINE_TERMINATOR_ANSI
1309   Перебор — for (const FBuildOutputLog& Log : Output.Get().GetLogs())
1311     Операция — Meta << "  - Category: " << Log.Category << LINE_TERMINATOR_ANSI
1312     Операция — Meta << "    Level: " << Log.Level << LINE_TERMINATOR_ANSI
1313     Операция — Meta << "    Message: "
1314     Вызывает LogWriter.AddString(Log.Message)
1315     Вызывает CompactBinaryToCompactJson(LogWriter.Save(), Meta)
1316     Вызывает LogWriter.Reset()
1317     Операция — Meta << LINE_TERMINATOR_ANSI
1321 Вызывает FPathViews::Append(ExportPath, TEXT("Meta.yaml"))
1322 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath, FILEWRITE_Append)})
1324   Вызывает Ar->Serialize(Meta.GetData(), Meta.Len())
1326 Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
1328 Вызывает FPathViews::Append(ExportPath, TEXT("Build.output"))
1329 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)})
1331   Объявляет — FCbWriter Writer;
1332   Вызывает Output.Get().Save(Writer)
1333   Вызывает Writer.Save(*Ar)
1335 Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
1337 Вызывает FPathViews::Append(ExportPath, TEXT("Outputs"))
1338 Записывает в ExportRootLen значение ExportPath.Len()
1339 Перебор — for (const FValueWithId& Value : Output.Get().GetValues())
1341   Если (Value.GetData())
1343     Вызывает FPathViews::Append(ExportPath, FIoHash(Value.GetRawHash()))
1344     Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*ExportPath)})
1346       Вызывает Value.GetData().Save(*Ar)
1348     Вызывает ExportPath.RemoveSuffix(ExportPath.Len() - ExportRootLen)
```

<a id="sym-941460"></a>

## UE::DerivedData::Private::FBuildJob::ShouldExportBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1353 · function

```
bool UE::DerivedData::Private::FBuildJob::ShouldExportBuild() const
```

AST · строки 1353–1360

```
1355 Объявляет — static bool bExportAll;
1356 Объявляет — static TArray<FName> ExportTypes = ParseExportBuildTypes(bExportAll);
1357 Возвращает bExportAll || Algo::BinarySearch(ExportTypes, FName(FUtf8StringView(FunctionName)), FNameFastLess()) != INDEX_NONE || Algo::BinarySearch(ExportTypes, FName(Context->GetCacheKey().Bucket.ToString()), FNameFastLess()) != INDEX_NONE
```

<a id="sym-941461"></a>

## UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1362 · function

```
TArray<FName> UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes(bool & bOutExportAll)
```

AST · строки 1362–1376

```
1364 Объявляет — TArray<FName> ExportTypes;
1365 Если (FString ExportTypesArg; FParse::Value(FCommandLine::Get(), TEXT("-ExportBuilds="), ExportTypesArg))
1367   Вызывает String::ParseTokens(ExportTypesArg, TEXT('+'), [&ExportTypes](FStringView Type) { ExportTypes.Emplace(Type); })
1368   Вызывает ExportTypes.Sort(FNameFastLess())
1369   Записывает в bOutExportAll значение false
1371 Иначе
1373   Записывает в bOutExportAll значение FParse::Param(FCommandLine::Get(), TEXT("ExportBuilds"))
1375 Возвращает ExportTypes
```

<a id="sym-941462"></a>

## UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes::__anon9a573edd1802

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1367 · function

```
UE::DerivedData::Private::FBuildJob::ParseExportBuildTypes::__anon9a573edd1802(FStringView Type)
```

Лямбда AST · строки 1367–1367

```
1367 Захват лямбды — [&ExportTypes]
1367 Вызывает ExportTypes.Emplace(Type)
```

<a id="sym-941463"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1380 · function

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildKey & Key,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

AST · строки 1380–1387

```
1386 Операция — new FBuildJob(Params, Key, Policy, MoveTemp(OnComplete))
```

<a id="sym-941464"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1389 · function

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

AST · строки 1389–1397

```
1396 Операция — new FBuildJob(Params, Definition, Inputs, Policy, MoveTemp(OnComplete))
```

<a id="sym-941465"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJob.cpp, строка 1399 · function

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

AST · строки 1399–1407

```
1406 Операция — new FBuildJob(Params, Action, Inputs, Policy, MoveTemp(OnComplete))
```

<a id="sym-941466"></a>

## UE::DerivedData::Private::FBuildJobContext::FBuildJobContext

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 21 · function

```
UE::DerivedData::Private::FBuildJobContext::FBuildJobContext(IBuildJob & InJob,const FCacheKey & InCacheKey,const IBuildFunction & InFunction,FBuildOutputBuilder & InOutputBuilder)
```

AST · строки 21–34

```
26 Инициализирует — : Job(InJob) , CacheKey(InCacheKey) , TypeName(InFunction.GetName()) , Function(InFunction) , OutputBuilder(InOutputBuilder) , CachePolicyMask(~ECachePolicy::None) , BuildPolicyMask(~EBuildPolicy::None)
33 Пустое тело функции.
```

<a id="sym-941467"></a>

## UE::DerivedData::Private::FBuildJobContext::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 36 · function

```
const FSharedString & UE::DerivedData::Private::FBuildJobContext::GetName() const
```

Возвращает результат Job.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–39

```
38 Возвращает Job.GetName()
```

<a id="sym-941468"></a>

## UE::DerivedData::Private::FBuildJobContext::AddConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 41 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddConstant(FUtf8StringView Key,FCbObject && Value)
```

AST · строки 41–44

```
43 Вызывает Constants.EmplaceByHash(GetTypeHash(Key), Key, MoveTemp(Value))
```

<a id="sym-941469"></a>

## UE::DerivedData::Private::FBuildJobContext::AddInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 46 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddInput(FUtf8StringView Key,const FCompressedBuffer & Value)
```

AST · строки 46–49

```
48 Вызывает Inputs.EmplaceByHash(GetTypeHash(Key), Key, Value)
```

<a id="sym-941470"></a>

## UE::DerivedData::Private::FBuildJobContext::AddError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 51 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddError(FStringView Message)
```

AST · строки 51–54

```
53 Вызывает OutputBuilder.AddMessage({FTCHARToUTF8(Message), EBuildOutputMessageLevel::Error})
```

<a id="sym-941471"></a>

## UE::DerivedData::Private::FBuildJobContext::AddWarning

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 56 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddWarning(FStringView Message)
```

AST · строки 56–59

```
58 Вызывает OutputBuilder.AddMessage({FTCHARToUTF8(Message), EBuildOutputMessageLevel::Warning})
```

<a id="sym-941472"></a>

## UE::DerivedData::Private::FBuildJobContext::AddMessage

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 61 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddMessage(FStringView Message)
```

AST · строки 61–64

```
63 Вызывает OutputBuilder.AddMessage({FTCHARToUTF8(Message), EBuildOutputMessageLevel::Display})
```

<a id="sym-941473"></a>

## UE::DerivedData::Private::FBuildJobContext::ResetInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 66 · function

```
void UE::DerivedData::Private::FBuildJobContext::ResetInputs()
```

AST · строки 66–70

```
68 Вызывает Constants.Empty()
69 Вызывает Inputs.Empty()
```

<a id="sym-941474"></a>

## UE::DerivedData::Private::FBuildJobContext::FindConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 72 · function

```
FCbObject UE::DerivedData::Private::FBuildJobContext::FindConstant(FUtf8StringView Key) const
```

AST · строки 72–79

```
74 Если (const FCbObject* Object = Constants.FindByHash(GetTypeHash(Key), Key))
76   Возвращает *Object
78 Возвращает FCbObject()
```

<a id="sym-941475"></a>

## UE::DerivedData::Private::FBuildJobContext::FindInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 81 · function

```
FSharedBuffer UE::DerivedData::Private::FBuildJobContext::FindInput(FUtf8StringView Key) const
```

AST · строки 81–103

```
83 Если (const FCompressedBuffer* Input = Inputs.FindByHash(GetTypeHash(Key), Key))
85   Объявляет — FSharedBuffer Buffer = Input->Decompress();
86   Объявляет — const FBlake3Hash RawHash = FBlake3::HashBuffer(Buffer);
87   Если (RawHash == Input->GetRawHash() && Buffer.GetSize() == Input->GetRawSize())
89     Возвращает Buffer
91   Иначе
93     Объявляет — TStringBuilder<256> Error;
94     Операция — Error << TEXT("Input '") << Key << TEXT("' was expected to have raw hash ") << Input->GetRawHash() << TEXT(" and raw size ") << Input->GetRawSize() << TEXT(" but has raw hash ") << RawHash << TEXT(" and raw size ") << Buffer.GetSize() << TEXT(" after decompression for build of '") << Job.GetName() << TEXT("' by ") << Job.GetFunction() << TEXT(".")
98     Вызывает OutputBuilder.AddLog({ANSITEXTVIEW("LogDerivedDataBuild"), FTCHARToUTF8(Error), EBuildOutputLogLevel::Error})
99     Вызывает UE_LOGF(LogDerivedDataBuild, Error, "%.*ls", Error.Len(), Error.GetData())
102 Возвращает FSharedBuffer()
```

<a id="sym-941476"></a>

## UE::DerivedData::Private::FBuildJobContext::AddMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 105 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

AST · строки 105–111

```
107 Объявляет — constexpr FAsciiSet Valid("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789");
108 Вызывает checkf(!Key.IsEmpty() && FAsciiSet::HasOnly(Key, Valid), TEXT("Key '%s' for metadata must be alphanumeric and non-empty."), *WriteToString<32>(Key))
110 Вызывает OutputBuilder.AddMeta(Key, Meta)
```

<a id="sym-941477"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 113 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FValue & Value)
```

Передаёт управление OutputBuilder.AddValue с аргументами Id, Value. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OutputBuilder.AddValue(Id, Value)
```

<a id="sym-941478"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 118 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCompressedBuffer & Buffer)
```

AST · строки 118–121

```
120 Вызывает AddValue(Id, FValue(Buffer))
```

<a id="sym-941479"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 123 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCompositeBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 123–126

```
125 Вызывает AddValue(Id, FValue::Compress(Buffer, BlockSize))
```

<a id="sym-941480"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 128 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FSharedBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 128–131

```
130 Вызывает AddValue(Id, FValue::Compress(Buffer, BlockSize))
```

<a id="sym-941481"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 133 · function

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCbObject & Object)
```

AST · строки 133–136

```
135 Вызывает AddValue(Id, FValue::Compress(Object.GetBuffer()))
```

<a id="sym-941482"></a>

## UE::DerivedData::Private::FBuildJobContext::BeginBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 138 · function

```
void UE::DerivedData::Private::FBuildJobContext::BeginBuild(IRequestOwner & InOwner,TUniqueFunction<void ()> && InOnEndBuild)
```

AST · строки 138–147

```
140 Записывает в Owner значение &InOwner
141 Записывает в OnEndBuild значение MoveTemp(InOnEndBuild)
142 Вызывает Function.Build(*this)
143 Если (!bIsAsyncBuild)
145   Вызывает EndBuild()
```

<a id="sym-941483"></a>

## UE::DerivedData::Private::FBuildJobContext::EndBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 149 · function

```
void UE::DerivedData::Private::FBuildJobContext::EndBuild()
```

AST · строки 149–154

```
151 Вызывает OnEndBuild()
152 Вызывает BuildCompleteEvent.Notify()
153 Записывает в Owner значение nullptr
```

<a id="sym-941484"></a>

## UE::DerivedData::Private::FBuildJobContext::BeginAsyncBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 156 · function

```
void UE::DerivedData::Private::FBuildJobContext::BeginAsyncBuild()
```

AST · строки 156–162

```
158 Вызывает checkf(!bIsAsyncBuild, TEXT("BeginAsyncBuild may only be called once for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
160 Записывает в bIsAsyncBuild значение true
161 Вызывает Owner->Begin(this)
```

<a id="sym-941485"></a>

## UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 164 · function

```
void UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild()
```

AST · строки 164–172

```
166 Вызывает checkf(bIsAsyncBuild, TEXT("EndAsyncBuild may only be called after BeginAsyncBuild for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
168 Вызывает checkf(!bIsAsyncBuildComplete, TEXT("EndAsyncBuild may only be called once for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
170 Записывает в bIsAsyncBuildComplete значение true
171 Вызывает Owner->End(this, [this] { EndBuild(); })
```

<a id="sym-941486"></a>

## UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild::__anon00f56d220102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 171 · function

```
UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild::__anon00f56d220102
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Вызывает EndBuild()
```

<a id="sym-941487"></a>

## UE::DerivedData::Private::FBuildJobContext::SetTypeName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 174 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetTypeName(const FUtf8SharedString & InTypeName)
```

AST · строки 174–179

```
176 Вызывает checkf(!TypeName.IsEmpty(), TEXT("Empty type name not allowed for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
178 Записывает в TypeName значение InTypeName
```

<a id="sym-941488"></a>

## UE::DerivedData::Private::FBuildJobContext::SetCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 181 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetCacheBucket(FCacheBucket Bucket)
```

AST · строки 181–187

```
183 Вызывает checkf(!Bucket.IsNull(), TEXT("Null cache bucket not allowed for build of '%s' by %s. " "The cache can be disabled by calling SetCachePolicyMask(~ECachePolicy::Default)."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
186 Записывает в CacheKey.Bucket значение Bucket
```

<a id="sym-941489"></a>

## UE::DerivedData::Private::FBuildJobContext::SetCachePolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 189 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetCachePolicyMask(ECachePolicy Policy)
```

AST · строки 189–203

```
191 Вызывает checkf(EnumHasAllFlags(Policy, ECachePolicy::SkipData), TEXT("SkipData flags may not be masked out on the cache policy for build of '%s' by %s. " "Flags for skipping data may be set indirectly through FBuildPolicy."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
195 Вызывает checkf(EnumHasAllFlags(Policy, ECachePolicy::KeepAlive), TEXT("KeepAlive flag may not be masked out on the cache policy for build of '%s' by %s. " "Flags for cache record lifetime may be set indirectly through FBuildPolicy."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
199 Вызывает checkf(EnumHasAllFlags(Policy, ECachePolicy::PartialRecord), TEXT("PartialRecord flag may not be masked out on the cache policy for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
202 Записывает в CachePolicyMask значение Policy
```

<a id="sym-941490"></a>

## UE::DerivedData::Private::FBuildJobContext::SetBuildPolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 205 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetBuildPolicyMask(EBuildPolicy Policy)
```

AST · строки 205–220

```
207 Вызывает checkf(EnumHasAllFlags(Policy, EBuildPolicy::Cache), TEXT("Cache flags may not be masked out on the build policy for build of '%s' by %s. " "Flags for modifying cache operations may be set through SetCachePolicyMask."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
211 Вызывает checkf(EnumHasAllFlags(Policy, EBuildPolicy::CacheKeepAlive), TEXT("CacheKeepAlive flag may not be masked out on the build policy for build of '%s' by %s. " "Flags for cache record lifetime may only be set through the build session."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
215 Вызывает checkf(EnumHasAllFlags(Policy, EBuildPolicy::SkipData), TEXT("SkipData flag may not be masked out on the build policy for build of '%s' by %s. " "Flags for skipping the data may only be set through the build session."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
219 Записывает в BuildPolicyMask значение Policy
```

<a id="sym-941491"></a>

## UE::DerivedData::Private::FBuildJobContext::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 222 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetPriority(EPriority Priority)
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-941492"></a>

## UE::DerivedData::Private::FBuildJobContext::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 226 · function

```
void UE::DerivedData::Private::FBuildJobContext::Cancel()
```

AST · строки 226–231

```
228 Вызывает checkf(bIsAsyncBuild, TEXT("Cancel may only be called after BeginAsyncBuild for build of '%s' by %s."), *Job.GetName(), *WriteToString<32>(Job.GetFunction()))
230 Вызывает Function.CancelAsyncBuild(*this)
```

<a id="sym-941493"></a>

## UE::DerivedData::Private::FBuildJobContext::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.cpp, строка 233 · function

```
void UE::DerivedData::Private::FBuildJobContext::Wait()
```

Передаёт управление BuildCompleteEvent.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает BuildCompleteEvent.Wait()
```

<a id="sym-941494"></a>

## UE::DerivedData::Private::FBuildJobContext::FBuildJobContext

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 30 · prototype

```
UE::DerivedData::Private::FBuildJobContext::FBuildJobContext(IBuildJob & Job,const FCacheKey & CacheKey,const IBuildFunction & Function,FBuildOutputBuilder & OutputBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941466)

<a id="sym-941495"></a>

## UE::DerivedData::Private::FBuildJobContext::BeginBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 36 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::BeginBuild(IRequestOwner & Owner,TUniqueFunction<void ()> && OnEndBuild)
```

[Разбор связанной реализации](symbols-0942.md#sym-941482)

<a id="sym-941496"></a>

## UE::DerivedData::Private::FBuildJobContext::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 38 · prototype

```
const FSharedString & UE::DerivedData::Private::FBuildJobContext::GetName() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941467)

<a id="sym-941497"></a>

## UE::DerivedData::Private::FBuildJobContext::GetTypeName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 40 · function

```
const FUtf8SharedString & UE::DerivedData::Private::FBuildJobContext::GetTypeName() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TypeName
```

<a id="sym-941498"></a>

## UE::DerivedData::Private::FBuildJobContext::GetCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 42 · function

```
const FCacheKey & UE::DerivedData::Private::FBuildJobContext::GetCacheKey() const
```

Границы Ctags · строки 42–42

```
42 Возвращает CacheKey
```

<a id="sym-941499"></a>

## UE::DerivedData::Private::FBuildJobContext::GetCachePolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 44 · function

```
ECachePolicy UE::DerivedData::Private::FBuildJobContext::GetCachePolicyMask() const
```

AST · строки 44–44

```
44 Возвращает CachePolicyMask
```

<a id="sym-941500"></a>

## UE::DerivedData::Private::FBuildJobContext::GetBuildPolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 45 · function

```
EBuildPolicy UE::DerivedData::Private::FBuildJobContext::GetBuildPolicyMask() const
```

AST · строки 45–45

```
45 Возвращает BuildPolicyMask
```

<a id="sym-941501"></a>

## UE::DerivedData::Private::FBuildJobContext::GetRequiredMemory

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 46 · function

```
uint64 UE::DerivedData::Private::FBuildJobContext::GetRequiredMemory() const
```

AST · строки 46–46

```
46 Возвращает RequiredMemory
```

<a id="sym-941502"></a>

## UE::DerivedData::Private::FBuildJobContext::ShouldCheckDeterministicOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 47 · function

```
bool UE::DerivedData::Private::FBuildJobContext::ShouldCheckDeterministicOutput() const
```

AST · строки 47–47

```
47 Возвращает bDeterministicOutputCheck
```

<a id="sym-941503"></a>

## UE::DerivedData::Private::FBuildJobContext::AddConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 49 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddConstant(FUtf8StringView Key,FCbObject && Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941468)

<a id="sym-941504"></a>

## UE::DerivedData::Private::FBuildJobContext::AddInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 50 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddInput(FUtf8StringView Key,const FCompressedBuffer & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941469)

<a id="sym-941505"></a>

## UE::DerivedData::Private::FBuildJobContext::AddError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 52 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddError(FStringView Message)
```

[Разбор связанной реализации](symbols-0942.md#sym-941470)

<a id="sym-941506"></a>

## UE::DerivedData::Private::FBuildJobContext::AddWarning

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 53 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddWarning(FStringView Message)
```

[Разбор связанной реализации](symbols-0942.md#sym-941471)

<a id="sym-941507"></a>

## UE::DerivedData::Private::FBuildJobContext::AddMessage

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 54 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddMessage(FStringView Message)
```

[Разбор связанной реализации](symbols-0942.md#sym-941472)

<a id="sym-941508"></a>

## UE::DerivedData::Private::FBuildJobContext::ResetInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 56 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::ResetInputs()
```

[Разбор связанной реализации](symbols-0942.md#sym-941473)

<a id="sym-941509"></a>

## UE::DerivedData::Private::FBuildJobContext::FindConstant

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 59 · prototype

```
FCbObject UE::DerivedData::Private::FBuildJobContext::FindConstant(FUtf8StringView Key) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941474)

<a id="sym-941510"></a>

## UE::DerivedData::Private::FBuildJobContext::FindInput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 60 · prototype

```
FSharedBuffer UE::DerivedData::Private::FBuildJobContext::FindInput(FUtf8StringView Key) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941475)

<a id="sym-941511"></a>

## UE::DerivedData::Private::FBuildJobContext::AddMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 62 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

[Разбор связанной реализации](symbols-0942.md#sym-941476)

<a id="sym-941512"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 64 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FValue & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941477)

<a id="sym-941513"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 65 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCompressedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-0942.md#sym-941478)

<a id="sym-941514"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 66 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCompositeBuffer & Buffer,uint64 BlockSize)
```

[Разбор связанной реализации](symbols-0942.md#sym-941479)

<a id="sym-941515"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 67 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FSharedBuffer & Buffer,uint64 BlockSize)
```

[Разбор связанной реализации](symbols-0942.md#sym-941480)

<a id="sym-941516"></a>

## UE::DerivedData::Private::FBuildJobContext::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 68 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::AddValue(const FValueId & Id,const FCbObject & Object)
```

[Разбор связанной реализации](symbols-0942.md#sym-941481)

<a id="sym-941517"></a>

## UE::DerivedData::Private::FBuildJobContext::EndBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 70 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::EndBuild()
```

[Разбор связанной реализации](symbols-0942.md#sym-941483)

<a id="sym-941518"></a>

## UE::DerivedData::Private::FBuildJobContext::BeginAsyncBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 71 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::BeginAsyncBuild()
```

[Разбор связанной реализации](symbols-0942.md#sym-941484)

<a id="sym-941519"></a>

## UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 72 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::EndAsyncBuild()
```

[Разбор связанной реализации](symbols-0942.md#sym-941485)

<a id="sym-941520"></a>

## UE::DerivedData::Private::FBuildJobContext::SetTypeName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 74 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::SetTypeName(const FUtf8SharedString & TypeName)
```

[Разбор связанной реализации](symbols-0942.md#sym-941487)

<a id="sym-941521"></a>

## UE::DerivedData::Private::FBuildJobContext::SetCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 75 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::SetCacheBucket(FCacheBucket Bucket)
```

[Разбор связанной реализации](symbols-0942.md#sym-941488)

<a id="sym-941522"></a>

## UE::DerivedData::Private::FBuildJobContext::SetCachePolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 76 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::SetCachePolicyMask(ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941489)

<a id="sym-941523"></a>

## UE::DerivedData::Private::FBuildJobContext::SetBuildPolicyMask

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 77 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::SetBuildPolicyMask(EBuildPolicy Policy)
```

[Разбор связанной реализации](symbols-0942.md#sym-941490)

<a id="sym-941524"></a>

## UE::DerivedData::Private::FBuildJobContext::SetRequiredMemory

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 78 · function

```
void UE::DerivedData::Private::FBuildJobContext::SetRequiredMemory(uint64 InRequiredMemory)
```

Выполняет присваивание RequiredMemory из InRequiredMemory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в RequiredMemory значение InRequiredMemory
```

<a id="sym-941525"></a>

## UE::DerivedData::Private::FBuildJobContext::SkipDeterministicOutputCheck

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 79 · function

```
void UE::DerivedData::Private::FBuildJobContext::SkipDeterministicOutputCheck()
```

Выполняет присваивание bDeterministicOutputCheck из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bDeterministicOutputCheck значение false
```

<a id="sym-941526"></a>

## UE::DerivedData::Private::FBuildJobContext::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 81 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::SetPriority(EPriority Priority)
```

[Разбор связанной реализации](symbols-0942.md#sym-941491)

<a id="sym-941527"></a>

## UE::DerivedData::Private::FBuildJobContext::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 82 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::Cancel()
```

[Разбор связанной реализации](symbols-0942.md#sym-941492)

<a id="sym-941528"></a>

## UE::DerivedData::Private::FBuildJobContext::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataBuildJobContext.h, строка 83 · prototype

```
void UE::DerivedData::Private::FBuildJobContext::Wait()
```

[Разбор связанной реализации](symbols-0942.md#sym-941493)

<a id="sym-941529"></a>

## UE::DerivedData::Private::GetBuildOutputValueId

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 23 · function

```
FValueId UE::DerivedData::Private::GetBuildOutputValueId()
```

AST · строки 23–26

```
25 Возвращает GBuildOutputValueId
```

<a id="sym-941530"></a>

## UE::DerivedData::Private::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 30 · function

```
FUtf8StringView UE::DerivedData::Private::LexToString(EBuildOutputMessageLevel Level)
```

AST · строки 30–39

```
32 Выбор ветви — switch (Level)
34   Ветка EBuildOutputMessageLevel::Error
34     Возвращает UTF8TEXTVIEW("Error")
35   Ветка EBuildOutputMessageLevel::Warning
35     Возвращает UTF8TEXTVIEW("Warning")
36   Ветка EBuildOutputMessageLevel::Display
36     Возвращает UTF8TEXTVIEW("Display")
37   Ветка default
37     Возвращает UTF8TEXTVIEW("Unknown")
```

<a id="sym-941531"></a>

## UE::DerivedData::Private::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 41 · function

```
bool UE::DerivedData::Private::TryLexFromString(EBuildOutputMessageLevel & OutLevel,FUtf8StringView String)
```

AST · строки 41–59

```
43 Если (String.Equals(UTF8TEXTVIEW("Error"), ESearchCase::CaseSensitive))
45   Записывает в OutLevel значение EBuildOutputMessageLevel::Error
46   Возвращает true
48 Если (String.Equals(UTF8TEXTVIEW("Warning"), ESearchCase::CaseSensitive))
50   Записывает в OutLevel значение EBuildOutputMessageLevel::Warning
51   Возвращает true
53 Если (String.Equals(UTF8TEXTVIEW("Display"), ESearchCase::CaseSensitive))
55   Записывает в OutLevel значение EBuildOutputMessageLevel::Display
56   Возвращает true
58 Возвращает false
```

<a id="sym-941532"></a>

## UE::DerivedData::Private::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 61 · function

```
FUtf8StringView UE::DerivedData::Private::LexToString(EBuildOutputLogLevel Level)
```

AST · строки 61–69

```
63 Выбор ветви — switch (Level)
65   Ветка EBuildOutputLogLevel::Error
65     Возвращает UTF8TEXTVIEW("Error")
66   Ветка EBuildOutputLogLevel::Warning
66     Возвращает UTF8TEXTVIEW("Warning")
67   Ветка default
67     Возвращает UTF8TEXTVIEW("Unknown")
```

<a id="sym-941533"></a>

## UE::DerivedData::Private::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 71 · function

```
bool UE::DerivedData::Private::TryLexFromString(EBuildOutputLogLevel & OutLevel,FUtf8StringView String)
```

AST · строки 71–84

```
73 Если (String.Equals(UTF8TEXTVIEW("Error"), ESearchCase::CaseSensitive))
75   Записывает в OutLevel значение EBuildOutputLogLevel::Error
76   Возвращает true
78 Если (String.Equals(UTF8TEXTVIEW("Warning"), ESearchCase::CaseSensitive))
80   Записывает в OutLevel значение EBuildOutputLogLevel::Warning
81   Возвращает true
83 Возвращает false
```

<a id="sym-941534"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::FBuildOutputBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 91 · function

```
UE::DerivedData::Private::FBuildOutputBuilderInternal::FBuildOutputBuilderInternal(const FSharedString & InName,const FUtf8SharedString & InFunction)
```

AST · строки 91–100

```
92 Инициализирует — : Name(InName) , Function(InFunction)
95 Вызывает checkf(!Name.IsEmpty(), TEXT("A build output requires a non-empty name."))
96 Вызывает AssertValidBuildFunctionName(Function, Name)
97 Вызывает MetaWriter.BeginObject()
98 Вызывает MessageWriter.BeginArray()
99 Вызывает LogWriter.BeginArray()
```

<a id="sym-941535"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::~FBuildOutputBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 102 · prototype

```
UE::DerivedData::Private::FBuildOutputBuilderInternal::~FBuildOutputBuilderInternal()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941536"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 104 · prototype

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

[Разбор связанной реализации](symbols-0942.md#sym-941571)

<a id="sym-941537"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 105 · prototype

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941572)

<a id="sym-941538"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMessage

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 106 · prototype

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMessage(const FBuildOutputMessage & Message)
```

[Разбор связанной реализации](symbols-0942.md#sym-941573)

<a id="sym-941539"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddLog

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 107 · prototype

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddLog(const FBuildOutputLog & Log)
```

[Разбор связанной реализации](symbols-0942.md#sym-941574)

<a id="sym-941540"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::HasError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 108 · function

```
bool UE::DerivedData::Private::FBuildOutputBuilderInternal::HasError() const
```

AST · строки 108–108

```
108 Возвращает bHasError
```

<a id="sym-941541"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 109 · prototype

```
FBuildOutput UE::DerivedData::Private::FBuildOutputBuilderInternal::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941575)

<a id="sym-941542"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 125 · prototype

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(FSharedString && Name,FUtf8SharedString && Function,FCbObject && Meta,FCbObject && Output,TArray<FValueWithId> && Values)
```

[Разбор связанной реализации](symbols-0942.md#sym-941561)

<a id="sym-941543"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 131 · prototype

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(const FSharedString & Name,const FUtf8SharedString & Function,const FCbObject & Output,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0942.md#sym-941562)

<a id="sym-941544"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 136 · prototype

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(const FSharedString & Name,const FUtf8SharedString & Function,const FCacheRecord & Output,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0942.md#sym-941563)

<a id="sym-941545"></a>

## UE::DerivedData::Private::FBuildOutputInternal::~FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 142 · prototype

```
UE::DerivedData::Private::FBuildOutputInternal::~FBuildOutputInternal()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941546"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 144 · function

```
const FSharedString & UE::DerivedData::Private::FBuildOutputInternal::GetName() const
```

Границы Ctags · строки 144–144

```
144 Возвращает Name
```

<a id="sym-941547"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 145 · function

```
const FUtf8SharedString & UE::DerivedData::Private::FBuildOutputInternal::GetFunction() const
```

Границы Ctags · строки 145–145

```
145 Возвращает Function
```

<a id="sym-941548"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 147 · function

```
const FCbObject & UE::DerivedData::Private::FBuildOutputInternal::GetMeta() const
```

Границы Ctags · строки 147–147

```
147 Возвращает Meta
```

<a id="sym-941549"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FindMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 148 · prototype

```
bool UE::DerivedData::Private::FBuildOutputInternal::FindMeta(FUtf8StringView Key,FCbField & OutMeta) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941565)

<a id="sym-941550"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 150 · prototype

```
const FValueWithId & UE::DerivedData::Private::FBuildOutputInternal::GetValue(const FValueId & Id) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941566)

<a id="sym-941551"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetValues

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 151 · function

```
TConstArrayView<FValueWithId> UE::DerivedData::Private::FBuildOutputInternal::GetValues() const
```

AST · строки 151–151

```
151 Возвращает Values
```

<a id="sym-941552"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetMessages

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 152 · function

```
TConstArrayView<FBuildOutputMessage> UE::DerivedData::Private::FBuildOutputInternal::GetMessages() const
```

AST · строки 152–152

```
152 Возвращает Messages
```

<a id="sym-941553"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetLogs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 153 · function

```
TConstArrayView<FBuildOutputLog> UE::DerivedData::Private::FBuildOutputInternal::GetLogs() const
```

AST · строки 153–153

```
153 Возвращает Logs
```

<a id="sym-941554"></a>

## UE::DerivedData::Private::FBuildOutputInternal::HasLogs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 154 · function

```
bool UE::DerivedData::Private::FBuildOutputInternal::HasLogs() const
```

AST · строки 154–154

```
154 Возвращает !Logs.IsEmpty()
```

<a id="sym-941555"></a>

## UE::DerivedData::Private::FBuildOutputInternal::HasError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 155 · prototype

```
bool UE::DerivedData::Private::FBuildOutputInternal::HasError() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941567)

<a id="sym-941556"></a>

## UE::DerivedData::Private::FBuildOutputInternal::TryLoad

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 157 · prototype

```
bool UE::DerivedData::Private::FBuildOutputInternal::TryLoad()
```

[Разбор связанной реализации](symbols-0942.md#sym-941568)

<a id="sym-941557"></a>

## UE::DerivedData::Private::FBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 159 · prototype

```
void UE::DerivedData::Private::FBuildOutputInternal::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941569)

<a id="sym-941558"></a>

## UE::DerivedData::Private::FBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 160 · prototype

```
void UE::DerivedData::Private::FBuildOutputInternal::Save(FCacheRecordBuilder & RecordBuilder) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941570)

<a id="sym-941559"></a>

## UE::DerivedData::Private::FBuildOutputInternal::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 162 · function

```
void UE::DerivedData::Private::FBuildOutputInternal::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941560"></a>

## UE::DerivedData::Private::FBuildOutputInternal::Release

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 167 · function

```
void UE::DerivedData::Private::FBuildOutputInternal::Release() const
```

AST · строки 167–173

```
169 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
171   Операция — delete this
```

<a id="sym-941561"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 188 · function

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(FSharedString && InName,FUtf8SharedString && InFunction,FCbObject && InMeta,FCbObject && InOutput,TArray<FValueWithId> && InValues)
```

AST · строки 188–203

```
194 Инициализирует — : Name(MoveTemp(InName)) , Function(MoveTemp(InFunction)) , Meta(MoveTemp(InMeta)) , Output(MoveTemp(InOutput)) , Values(MoveTemp(InValues))
200 Вызывает Meta.MakeOwned()
201 Вызывает Output.MakeOwned()
202 Вызывает TryLoad()
```

<a id="sym-941562"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 205 · function

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(const FSharedString & InName,const FUtf8SharedString & InFunction,const FCbObject & InOutput,bool & bOutIsValid)
```

AST · строки 205–220

```
210 Инициализирует — : Name(InName) , Function(InFunction) , Output(InOutput)
214 Вызывает checkf(!Name.IsEmpty(), TEXT("A build output requires a non-empty name."))
215 Вызывает AssertValidBuildFunctionName(Function, Name)
216 Вызывает Output.MakeOwned()
217 Объявляет — FCbField MetaField = InOutput[ANSITEXTVIEW("Meta")];
218 Записывает в bOutIsValid значение TryLoad() && (!MetaField || MetaField.IsObject())
219 Записывает в Meta значение MoveTemp(MetaField).AsObject()
```

<a id="sym-941563"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 222 · function

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal(const FSharedString & InName,const FUtf8SharedString & InFunction,const FCacheRecord & InOutput,bool & bOutIsValid)
```

AST · строки 222–237

```
227 Инициализирует — : Name(InName) , Function(InFunction) , Meta(InOutput.GetMeta()) , Output(InOutput.GetValue(GBuildOutputValueId).GetData().Decompress()) , Values(InOutput.GetValues())
233 Вызывает checkf(!Name.IsEmpty(), TEXT("A build output requires a non-empty name."))
234 Вызывает AssertValidBuildFunctionName(Function, Name)
235 Вызывает Values.RemoveAll([](const FValueWithId& Value) { return Value.GetId() == GBuildOutputValueId; })
236 Записывает в bOutIsValid значение TryLoad()
```

<a id="sym-941564"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal::__anon9fd68b530102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 235 · function

```
UE::DerivedData::Private::FBuildOutputInternal::FBuildOutputInternal::__anon9fd68b530102(const FValueWithId& Value)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Возвращает Value.GetId() == GBuildOutputValueId
```

<a id="sym-941565"></a>

## UE::DerivedData::Private::FBuildOutputInternal::FindMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 239 · function

```
bool UE::DerivedData::Private::FBuildOutputInternal::FindMeta(FUtf8StringView Key,FCbField & OutMeta) const
```

AST · строки 239–243

```
241 Записывает в OutMeta значение Meta.Find(Key)
242 Возвращает !!OutMeta
```

<a id="sym-941566"></a>

## UE::DerivedData::Private::FBuildOutputInternal::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 245 · function

```
const FValueWithId & UE::DerivedData::Private::FBuildOutputInternal::GetValue(const FValueId & Id) const
```

Границы Ctags · строки 245–249

```
247 Объявляет — const int32 Index = Algo::BinarySearchBy(Values, Id, &FValueWithId::GetId);
248 Возвращает Values.IsValidIndex(Index) ? Values[Index] : FValueWithId::Null
```

<a id="sym-941567"></a>

## UE::DerivedData::Private::FBuildOutputInternal::HasError

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 251 · function

```
bool UE::DerivedData::Private::FBuildOutputInternal::HasError() const
```

AST · строки 251–255

```
253 Возвращает Algo::FindBy(Messages, EBuildOutputMessageLevel::Error, &FBuildOutputMessage::Level) || Algo::FindBy(Logs, EBuildOutputLogLevel::Error, &FBuildOutputLog::Level)
```

<a id="sym-941568"></a>

## UE::DerivedData::Private::FBuildOutputInternal::TryLoad

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 257 · function

```
bool UE::DerivedData::Private::FBuildOutputInternal::TryLoad()
```

AST · строки 257–322

```
259 Объявляет — const FCbObjectView OutputView = Output;
261 Если (Values.IsEmpty())
263   Перебор — for (FCbFieldView Value : OutputView[ANSITEXTVIEW("Values")])
265     Объявляет — const FValueId Id = Value[ANSITEXTVIEW("Id")].AsObjectId();
266     Объявляет — const FIoHash& RawHash = Value[ANSITEXTVIEW("RawHash")].AsAttachment();
267     Объявляет — const uint64 RawSize = Value[ANSITEXTVIEW("RawSize")].AsUInt64(MAX_uint64);
268     Если (Id.IsNull() || RawHash.IsZero() || RawSize == MAX_uint64)
270       Возвращает false
272     Вызывает Values.Emplace(Id, RawHash, RawSize)
276 Если (FCbFieldView MessagesField = OutputView[ANSITEXTVIEW("Messages")])
278   Объявляет — const FCbArrayView MessagesArray = MessagesField.AsArrayView();
279   Объявляет — const uint64 MessageCount = MessagesArray.Num();
280   Если (MessagesField.HasError() || MessageCount > MAX_int32)
282     Возвращает false
284   Вызывает Messages.Reserve(int32(MessageCount))
285   Перебор — for (FCbFieldView MessageField : MessagesArray)
287     Объявляет — const FUtf8StringView LevelName = MessageField[ANSITEXTVIEW("Level")].AsString();
288     Объявляет — const FUtf8StringView Message = MessageField[ANSITEXTVIEW("Message")].AsString();
289     Объявляет — EBuildOutputMessageLevel Level;
290     Если (LevelName.IsEmpty() || Message.IsEmpty() || !TryLexFromString(Level, LevelName))
292       Возвращает false
294     Вызывает Messages.Add({Message, Level})
298 Если (FCbFieldView LogsField = OutputView[ANSITEXTVIEW("Logs")])
300   Объявляет — const FCbArrayView LogsArray = LogsField.AsArrayView();
301   Объявляет — const uint64 LogCount = LogsArray.Num();
302   Если (LogsField.HasError() || LogCount > MAX_int32)
304     Возвращает false
306   Вызывает Logs.Reserve(int32(LogCount))
307   Перебор — for (FCbFieldView LogField : LogsArray)
309     Объявляет — const FUtf8StringView LevelName = LogField[ANSITEXTVIEW("Level")].AsString();
310     Объявляет — const FUtf8StringView Category = LogField[ANSITEXTVIEW("Category")].AsString();
311     Объявляет — const FUtf8StringView Message = LogField[ANSITEXTVIEW("Message")].AsString();
312     Объявляет — EBuildOutputLogLevel Level;
313     Если (LevelName.IsEmpty() || Category.IsEmpty() || Message.IsEmpty() || !TryLexFromString(Level, LevelName))
315       Возвращает false
317     Вызывает Logs.Add({Category, Message, Level})
321 Возвращает true
```

<a id="sym-941569"></a>

## UE::DerivedData::Private::FBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 324 · function

```
void UE::DerivedData::Private::FBuildOutputInternal::Save(FCbWriter & Writer) const
```

AST · строки 324–353

```
326 Вызывает Writer.BeginObject()
327 Если (!Values.IsEmpty())
329   Вызывает Writer.BeginArray(ANSITEXTVIEW("Values"))
330   Перебор — for (const FValueWithId& Value : Values)
332     Вызывает Writer.BeginObject()
333     Вызывает Writer.AddObjectId(ANSITEXTVIEW("Id"), Value.GetId())
334     Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Value.GetRawHash())
335     Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Value.GetRawSize())
336     Вызывает Writer.EndObject()
338   Вызывает Writer.EndArray()
340 Если (FCbField MessagesField = Output[ANSITEXTVIEW("Messages")])
342   Вызывает Writer.AddField(ANSITEXTVIEW("Messages"), MessagesField)
344 Если (FCbField LogsField = Output[ANSITEXTVIEW("Logs")])
346   Вызывает Writer.AddField(ANSITEXTVIEW("Logs"), LogsField)
348 Если (Meta)
350   Вызывает Writer.AddObject(ANSITEXTVIEW("Meta"), Meta)
352 Вызывает Writer.EndObject()
```

<a id="sym-941570"></a>

## UE::DerivedData::Private::FBuildOutputInternal::Save

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 355 · function

```
void UE::DerivedData::Private::FBuildOutputInternal::Save(FCacheRecordBuilder & RecordBuilder) const
```

AST · строки 355–375

```
357 Вызывает RecordBuilder.SetMeta(FCbObject(Meta))
358 Если (!Messages.IsEmpty() || !Logs.IsEmpty())
360   Объявляет — TCbWriter<1024> Writer;
361   Если (FCbField MessagesField = Output[ANSITEXTVIEW("Messages")])
363     Вызывает Writer.AddField(ANSITEXTVIEW("Messages"), MessagesField)
365   Если (FCbField LogsField = Output[ANSITEXTVIEW("Logs")])
367     Вызывает Writer.AddField(ANSITEXTVIEW("Logs"), LogsField)
369   Вызывает RecordBuilder.AddValue(GBuildOutputValueId, Writer.Save().GetBuffer())
371 Перебор — for (const FValueWithId& Value : Values)
373   Вызывает RecordBuilder.AddValue(Value)
```

<a id="sym-941571"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 379 · function

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMeta(FUtf8StringView Key,const FCbField & Meta)
```

AST · строки 379–383

```
381 Вызывает checkf(!Key.IsEmpty(), TEXT("Key for metadata must be non-empty."))
382 Вызывает MetaWriter.AddField(Key, Meta)
```

<a id="sym-941572"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 385 · function

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

AST · строки 385–397

```
387 Вызывает checkf(Id.IsValid(), TEXT("Null value added in output for build of '%s' by %s."), *Name, *WriteToString<32>(Function))
389 Вызывает checkf(Id != GBuildOutputValueId, TEXT("Value added with reserved ID %s from name '%hs' for build of '%s' by %s."), *WriteToString<32>(Id), GBuildOutputValueName, *Name, *WriteToString<32>(Function))
392 Объявляет — const int32 Index = Algo::LowerBoundBy(Values, Id, &FValueWithId::GetId);
393 Вызывает checkf(!(Values.IsValidIndex(Index) && Values[Index].GetId() == Id), TEXT("Duplicate ID %s used by value for build of '%s' by %s."), *WriteToString<32>(Id), *Name, *WriteToString<32>(Function))
396 Вызывает Values.Insert(FValueWithId(Id, Value), Index)
```

<a id="sym-941573"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMessage

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 399 · function

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddMessage(const FBuildOutputMessage & Message)
```

AST · строки 399–407

```
401 Обновляет bHasError операцией |= с Message.Level == EBuildOutputMessageLevel::Error
402 Записывает в bHasMessages значение true
403 Вызывает MessageWriter.BeginObject()
404 Вызывает MessageWriter.AddString(ANSITEXTVIEW("Level"), LexToString(Message.Level))
405 Вызывает MessageWriter.AddString(ANSITEXTVIEW("Message"), Message.Message)
406 Вызывает MessageWriter.EndObject()
```

<a id="sym-941574"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::AddLog

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 409 · function

```
void UE::DerivedData::Private::FBuildOutputBuilderInternal::AddLog(const FBuildOutputLog & Log)
```

AST · строки 409–418

```
411 Обновляет bHasError операцией |= с Log.Level == EBuildOutputLogLevel::Error
412 Записывает в bHasLogs значение true
413 Вызывает LogWriter.BeginObject()
414 Вызывает LogWriter.AddString(ANSITEXTVIEW("Level"), LexToString(Log.Level))
415 Вызывает LogWriter.AddString(ANSITEXTVIEW("Category"), Log.Category)
416 Вызывает LogWriter.AddString(ANSITEXTVIEW("Message"), Log.Message)
417 Вызывает LogWriter.EndObject()
```

<a id="sym-941575"></a>

## UE::DerivedData::Private::FBuildOutputBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 420 · function

```
FBuildOutput UE::DerivedData::Private::FBuildOutputBuilderInternal::Build()
```

AST · строки 420–448

```
422 Если (bHasError)
424   Вызывает Values.Empty()
426 Вызывает MetaWriter.EndObject()
427 Вызывает MessageWriter.EndArray()
428 Вызывает LogWriter.EndArray()
429 Объявляет — FCbObject Output;
430 Если (bHasMessages || bHasLogs)
432   Объявляет — TCbWriter<1024> Writer;
433   Вызывает Writer.BeginObject()
434   Если (bHasMessages)
436     Вызывает Writer.AddArray(ANSITEXTVIEW("Messages"), MessageWriter.Save().AsArray())
437     Вызывает MessageWriter.Reset()
439   Если (bHasLogs)
441     Вызывает Writer.AddArray(ANSITEXTVIEW("Logs"), LogWriter.Save().AsArray())
442     Вызывает LogWriter.Reset()
444   Вызывает Writer.EndObject()
445   Записывает в Output значение Writer.Save().AsObject()
447 Возвращает CreateBuildOutput(new FBuildOutputInternal(MoveTemp(Name), MoveTemp(Function), MetaWriter.Save().AsObject(), MoveTemp(Output), MoveTemp(Values)))
```

<a id="sym-941576"></a>

## UE::DerivedData::Private::CreateBuildOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 452 · function

```
FBuildOutput UE::DerivedData::Private::CreateBuildOutput(IBuildOutputInternal * Output)
```

Возвращает результат FBuildOutput с аргументами Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает FBuildOutput(Output)
```

<a id="sym-941577"></a>

## UE::DerivedData::Private::CreateBuildOutputBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 457 · function

```
FBuildOutputBuilder UE::DerivedData::Private::CreateBuildOutputBuilder(IBuildOutputBuilderInternal * OutputBuilder)
```

Возвращает результат FBuildOutputBuilder с аргументами OutputBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает FBuildOutputBuilder(OutputBuilder)
```

<a id="sym-941578"></a>

## UE::DerivedData::Private::CreateBuildOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 462 · function

```
FBuildOutputBuilder UE::DerivedData::Private::CreateBuildOutput(const FSharedString & Name,const FUtf8SharedString & Function)
```

AST · строки 462–465

```
464 Возвращает CreateBuildOutputBuilder(new FBuildOutputBuilderInternal(Name, Function))
```

<a id="sym-941579"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 472 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EBuildOutputMessageLevel Level)
```

Границы Ctags · строки 472–475

```
474 Возвращает Builder << Private::LexToString(Level)
```

<a id="sym-941580"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 477 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EBuildOutputLogLevel Level)
```

Границы Ctags · строки 477–480

```
479 Возвращает Builder << Private::LexToString(Level)
```

<a id="sym-941581"></a>

## UE::DerivedData::FBuildOutput::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 482 · function

```
FOptionalBuildOutput UE::DerivedData::FBuildOutput::Load(const FSharedString & Name,const FUtf8SharedString & Function,const FCbObject & Output)
```

AST · строки 482–495

```
487 Объявляет — bool bIsValid = false;
488 Объявляет — FOptionalBuildOutput Out = Private::CreateBuildOutput( new Private::FBuildOutputInternal(Name, Function, Output, bIsValid));
490 Если (!bIsValid)
492   Вызывает Out.Reset()
494 Возвращает Out
```

<a id="sym-941582"></a>

## UE::DerivedData::FBuildOutput::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildOutput.cpp, строка 497 · function

```
FOptionalBuildOutput UE::DerivedData::FBuildOutput::Load(const FSharedString & Name,const FUtf8SharedString & Function,const FCacheRecord & Output)
```

AST · строки 497–510

```
502 Объявляет — bool bIsValid = false;
503 Объявляет — FOptionalBuildOutput Out = Private::CreateBuildOutput( new Private::FBuildOutputInternal(Name, Function, Output, bIsValid));
505 Если (!bIsValid)
507   Вызывает Out.Reset()
509 Возвращает Out
```

<a id="sym-941583"></a>

## UE::DerivedData::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 35 · prototype

```
UE::DerivedData::DECLARE_LOG_CATEGORY_EXTERN(LogDerivedDataBuild,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-941584"></a>

## UE::DerivedData::Private::CreateBuild

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 43 · prototype

```
IBuild * UE::DerivedData::Private::CreateBuild(ICache * Cache)
```

[Разбор связанной реализации](symbols-0942.md#sym-941213)

Комментарий исходника

```
Implemented in DerivedDataBuild.cpp
```

<a id="sym-941585"></a>

## UE::DerivedData::Private::CreateBuildFunctionRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 46 · prototype

```
IBuildFunctionRegistry * UE::DerivedData::Private::CreateBuildFunctionRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941321)

Комментарий исходника

```
Implemented in DerivedDataBuildFunctionRegistry.cpp
```

<a id="sym-941586"></a>

## UE::DerivedData::Private::IsValidBuildFunctionName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 47 · prototype

```
bool UE::DerivedData::Private::IsValidBuildFunctionName(FUtf8StringView Function)
```

[Разбор связанной реализации](symbols-0942.md#sym-941322)

<a id="sym-941587"></a>

## UE::DerivedData::Private::AssertValidBuildFunctionName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 48 · prototype

```
void UE::DerivedData::Private::AssertValidBuildFunctionName(FUtf8StringView Function,FStringView Name)
```

[Разбор связанной реализации](symbols-0942.md#sym-941323)

<a id="sym-941588"></a>

## UE::DerivedData::Private::CreateBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 51 · prototype

```
IBuildWorkerRegistry * UE::DerivedData::Private::CreateBuildWorkerRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941732)

Комментарий исходника

```
Implemented in DerivedDataBuildWorkerRegistry.cpp
```

<a id="sym-941589"></a>

## UE::DerivedData::Private::CreateBuildScheduler

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 54 · prototype

```
IBuildScheduler * UE::DerivedData::Private::CreateBuildScheduler()
```

[Разбор связанной реализации](symbols-0942.md#sym-941652)

Комментарий исходника

```
Implemented in DerivedDataBuildScheduler.cpp
```

<a id="sym-941590"></a>

## UE::DerivedData::Private::CreateBuildDefinition

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 57 · prototype

```
FBuildDefinitionBuilder UE::DerivedData::Private::CreateBuildDefinition(const FSharedString & Name,const FUtf8SharedString & Function)
```

[Разбор связанной реализации](symbols-0942.md#sym-941301)

Комментарий исходника

```
Implemented in DerivedDataBuildDefinition.cpp
```

<a id="sym-941591"></a>

## UE::DerivedData::Private::CreateBuildAction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 60 · prototype

```
FBuildActionBuilder UE::DerivedData::Private::CreateBuildAction(const FSharedString & Name,const FUtf8SharedString & Function,const FGuid & FunctionVersion,const FGuid & BuildSystemVersion)
```

[Разбор связанной реализации](symbols-0942.md#sym-941256)

Комментарий исходника

```
Implemented in DerivedDataBuildAction.cpp
```

<a id="sym-941592"></a>

## UE::DerivedData::Private::CreateBuildInputs

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 63 · prototype

```
FBuildInputsBuilder UE::DerivedData::Private::CreateBuildInputs(const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0942.md#sym-941341)

Комментарий исходника

```
Implemented in DerivedDataBuildInput.cpp
```

<a id="sym-941593"></a>

## UE::DerivedData::Private::CreateBuildOutput

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 66 · prototype

```
FBuildOutputBuilder UE::DerivedData::Private::CreateBuildOutput(const FSharedString & Name,const FUtf8SharedString & Function)
```

[Разбор связанной реализации](symbols-0942.md#sym-941578)

Комментарий исходника

```
Implemented in DerivedDataBuildOutput.cpp
```

<a id="sym-941594"></a>

## UE::DerivedData::Private::GetBuildOutputValueId

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 67 · prototype

```
FValueId UE::DerivedData::Private::GetBuildOutputValueId()
```

[Разбор связанной реализации](symbols-0942.md#sym-941529)

<a id="sym-941595"></a>

## UE::DerivedData::Private::CreateBuildSession

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 70 · prototype

```
FBuildSession UE::DerivedData::Private::CreateBuildSession(const FSharedString & Name,ICache * Cache,IBuild & BuildSystem,IBuildScheduler & Scheduler,IBuildInputResolver * InputResolver)
```

[Разбор связанной реализации](symbols-0942.md#sym-941665)

Комментарий исходника

```
Implemented in DerivedDataBuildSession.cpp
```

<a id="sym-941596"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 86 · prototype

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildKey & Key,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941463)

<a id="sym-941597"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 91 · prototype

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941464)

<a id="sym-941598"></a>

## UE::DerivedData::Private::CreateBuildJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildPrivate.h, строка 97 · prototype

```
void UE::DerivedData::Private::CreateBuildJob(const FBuildJobCreateParams & Params,const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941465)

<a id="sym-941599"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::FBuildSchedulerTypeQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 23 · prototype

```
UE::DerivedData::Private::FBuildSchedulerTypeQueue::FBuildSchedulerTypeQueue()
```

[Разбор связанной реализации](symbols-0942.md#sym-941606)

<a id="sym-941600"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::~FBuildSchedulerTypeQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 24 · prototype

```
UE::DerivedData::Private::FBuildSchedulerTypeQueue::~FBuildSchedulerTypeQueue()
```

[Разбор связанной реализации](symbols-0942.md#sym-941607)

<a id="sym-941601"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::Queue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 26 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::Queue(const FUtf8SharedString & TypeName,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941612)

<a id="sym-941602"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 29 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941608)

<a id="sym-941603"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 30 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941609)

<a id="sym-941604"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::AddQueueNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 32 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::AddQueueNoLock(IBuildSchedulerTypeQueue * Queue)
```

[Разбор связанной реализации](symbols-0942.md#sym-941610)

<a id="sym-941605"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::RemoveQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 33 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::RemoveQueue(IBuildSchedulerTypeQueue * Queue)
```

[Разбор связанной реализации](symbols-0942.md#sym-941611)

<a id="sym-941606"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::FBuildSchedulerTypeQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 42 · function

```
UE::DerivedData::Private::FBuildSchedulerTypeQueue::FBuildSchedulerTypeQueue()
```

AST · строки 42–51

```
44 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
45 Перебор — for (IBuildSchedulerTypeQueue* Queue : ModularFeatures.GetModularFeatureImplementations<IBuildSchedulerTypeQueue>(IBuildSchedulerTypeQueue::FeatureName))
47   Вызывает AddQueueNoLock(Queue)
49 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FBuildSchedulerTypeQueue::OnModularFeatureRegistered)
50 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FBuildSchedulerTypeQueue::OnModularFeatureUnregistered)
```

<a id="sym-941607"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::~FBuildSchedulerTypeQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 53 · function

```
UE::DerivedData::Private::FBuildSchedulerTypeQueue::~FBuildSchedulerTypeQueue()
```

AST · строки 53–58

```
55 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
56 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
57 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-941608"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 60 · function

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 60–67

```
62 Если (Type == IBuildSchedulerTypeQueue::FeatureName)
64   Объявляет — FWriteScopeLock WriteLock(Lock);
65   Вызывает AddQueueNoLock(static_cast<IBuildSchedulerTypeQueue*>(ModularFeature))
```

<a id="sym-941609"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 69 · function

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 69–75

```
71 Если (Type == IBuildSchedulerTypeQueue::FeatureName)
73   Вызывает RemoveQueue(static_cast<IBuildSchedulerTypeQueue*>(ModularFeature))
```

<a id="sym-941610"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::AddQueueNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 77 · function

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::AddQueueNoLock(IBuildSchedulerTypeQueue * Queue)
```

AST · строки 77–96

```
79 Объявляет — const FUtf8SharedString& TypeName = Queue->GetTypeName();
80 Объявляет — const uint32 TypeNameHash = GetTypeHash(TypeName);
81 Если (TypeName.IsEmpty())
83   Вызывает UE_LOGF(LogDerivedDataBuild, Error, "An empty type name is not allowed in a build scheduler type queue.")
86 Иначе
86   Если (Queues.FindByHash(TypeNameHash, TypeName))
88     Вызывает UE_LOGF(LogDerivedDataBuild, Error, "More than one build scheduler type queue has been registered with the type name %ls.", *WriteToString<64>(TypeName))
92   Иначе
94     Вызывает Queues.EmplaceByHash(TypeNameHash, TypeName, Queue)
```

<a id="sym-941611"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::RemoveQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 98 · function

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::RemoveQueue(IBuildSchedulerTypeQueue * Queue)
```

AST · строки 98–104

```
100 Объявляет — const FUtf8SharedString& TypeName = Queue->GetTypeName();
101 Объявляет — const uint32 TypeNameHash = GetTypeHash(TypeName);
102 Объявляет — FWriteScopeLock WriteLock(Lock);
103 Вызывает Queues.RemoveByHash(TypeNameHash, TypeName)
```

<a id="sym-941612"></a>

## UE::DerivedData::Private::FBuildSchedulerTypeQueue::Queue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 106 · function

```
void UE::DerivedData::Private::FBuildSchedulerTypeQueue::Queue(const FUtf8SharedString & TypeName,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

AST · строки 106–117

```
111 Если (FReadScopeLock ReadLock(Lock); IBuildSchedulerTypeQueue* Queue = Queues.FindRef(TypeName))
113   Возвращает Queue->Queue(Owner, MoveTemp(OnComplete))
116 Вызывает OnComplete()
```

<a id="sym-941613"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::FBuildSchedulerMemoryQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 124 · prototype

```
UE::DerivedData::Private::FBuildSchedulerMemoryQueue::FBuildSchedulerMemoryQueue()
```

[Разбор связанной реализации](symbols-0942.md#sym-941620)

<a id="sym-941614"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::~FBuildSchedulerMemoryQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 125 · prototype

```
UE::DerivedData::Private::FBuildSchedulerMemoryQueue::~FBuildSchedulerMemoryQueue()
```

[Разбор связанной реализации](symbols-0942.md#sym-941621)

<a id="sym-941615"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::Reserve

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 127 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::Reserve(uint64 Memory,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941626)

<a id="sym-941616"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 130 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941622)

<a id="sym-941617"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 131 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941623)

<a id="sym-941618"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::AddQueueNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 133 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::AddQueueNoLock(IBuildSchedulerMemoryQueue * Queue)
```

[Разбор связанной реализации](symbols-0942.md#sym-941624)

<a id="sym-941619"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::RemoveQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 134 · prototype

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::RemoveQueue(IBuildSchedulerMemoryQueue * Queue)
```

[Разбор связанной реализации](symbols-0942.md#sym-941625)

<a id="sym-941620"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::FBuildSchedulerMemoryQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 143 · function

```
UE::DerivedData::Private::FBuildSchedulerMemoryQueue::FBuildSchedulerMemoryQueue()
```

AST · строки 143–152

```
145 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
146 Перебор — for (IBuildSchedulerMemoryQueue* Queue : ModularFeatures.GetModularFeatureImplementations<IBuildSchedulerMemoryQueue>(IBuildSchedulerMemoryQueue::FeatureName))
148   Вызывает AddQueueNoLock(Queue)
150 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FBuildSchedulerMemoryQueue::OnModularFeatureRegistered)
151 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FBuildSchedulerMemoryQueue::OnModularFeatureUnregistered)
```

<a id="sym-941621"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::~FBuildSchedulerMemoryQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 154 · function

```
UE::DerivedData::Private::FBuildSchedulerMemoryQueue::~FBuildSchedulerMemoryQueue()
```

AST · строки 154–159

```
156 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
157 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
158 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-941622"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 161 · function

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 161–168

```
163 Если (Type == IBuildSchedulerMemoryQueue::FeatureName)
165   Объявляет — FWriteScopeLock WriteLock(Lock);
166   Вызывает AddQueueNoLock(static_cast<IBuildSchedulerMemoryQueue*>(ModularFeature))
```

<a id="sym-941623"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 170 · function

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 170–176

```
172 Если (Type == IBuildSchedulerMemoryQueue::FeatureName)
174   Вызывает RemoveQueue(static_cast<IBuildSchedulerMemoryQueue*>(ModularFeature))
```

<a id="sym-941624"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::AddQueueNoLock

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 178 · function

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::AddQueueNoLock(IBuildSchedulerMemoryQueue * Queue)
```

AST · строки 178–188

```
180 Если (GlobalQueue)
182   Вызывает UE_LOGF(LogDerivedDataBuild, Error, "More than one build scheduler memory queue has been registered.")
184 Иначе
186   Записывает в GlobalQueue значение Queue
```

<a id="sym-941625"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::RemoveQueue

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 190 · function

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::RemoveQueue(IBuildSchedulerMemoryQueue * Queue)
```

AST · строки 190–197

```
192 Объявляет — FWriteScopeLock WriteLock(Lock);
193 Если (GlobalQueue == Queue)
195   Записывает в GlobalQueue значение nullptr
```

<a id="sym-941626"></a>

## UE::DerivedData::Private::FBuildSchedulerMemoryQueue::Reserve

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 199 · function

```
void UE::DerivedData::Private::FBuildSchedulerMemoryQueue::Reserve(const uint64 Memory,IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

AST · строки 199–207

```
201 Если (FReadScopeLock ReadLock(Lock); IBuildSchedulerMemoryQueue* Queue = GlobalQueue)
203   Возвращает Queue->Reserve(Memory, Owner, MoveTemp(OnComplete))
206 Вызывает OnComplete()
```

<a id="sym-941627"></a>

## UE::DerivedData::Private::FBuildJobSchedule::FBuildJobSchedule

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 214 · function

```
UE::DerivedData::Private::FBuildJobSchedule::FBuildJobSchedule(IBuildJob & InJob,IRequestOwner & InOwner,FBuildSchedulerTypeQueue & InTypeQueue,FBuildSchedulerMemoryQueue & InMemoryQueue)
```

AST · строки 214–224

```
219 Инициализирует — : Job(InJob) , Owner(InOwner) , TypeQueue(InTypeQueue) , MemoryQueue(InMemoryQueue)
223 Пустое тело функции.
```

<a id="sym-941628"></a>

## UE::DerivedData::Private::FBuildJobSchedule::EditParameters

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 226 · function

```
FBuildSchedulerParams & UE::DerivedData::Private::FBuildJobSchedule::EditParameters()
```

Границы Ctags · строки 226–226

```
226 Возвращает Params
```

<a id="sym-941629"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheQuery

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 228 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheQuery()
```

AST · строки 228–228

```
228 Вызывает QueueForType([this] { StepSync(); })
```

<a id="sym-941630"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheQuery::__anon1d5418010102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 228 · function

```
UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheQuery::__anon1d5418010102
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Вызывает StepSync()
```

<a id="sym-941631"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 229 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleCacheStore()
```

Передаёт управление StepSync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает StepSync()
```

<a id="sym-941632"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveKey

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 231 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveKey()
```

AST · строки 231–231

```
231 Вызывает StepAsync(TEXT("ResolveKey"))
```

<a id="sym-941633"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputMeta

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 232 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputMeta()
```

AST · строки 232–232

```
232 Вызывает StepAsync(TEXT("ResolveInputMeta"))
```

<a id="sym-941634"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 234 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData()
```

AST · строки 234–244

```
236 Если (Params.MissingRemoteInputsSize)
238   Вызывает QueueForType([this] { StepAsync(TEXT("ResolveInputData")); })
240 Иначе
242   Вызывает QueueForTypeThenMemory([this] { StepAsync(TEXT("ResolveInputData")); })
```

<a id="sym-941635"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData::__anon1d5418010202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 238 · function

```
UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData::__anon1d5418010202
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [this]
238 Вызывает StepAsync(TEXT("ResolveInputData"))
```

<a id="sym-941636"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData::__anon1d5418010302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 242 · function

```
UE::DerivedData::Private::FBuildJobSchedule::ScheduleResolveInputData::__anon1d5418010302
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Вызывает StepAsync(TEXT("ResolveInputData"))
```

<a id="sym-941637"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteRemote

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 246 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteRemote()
```

AST · строки 246–246

```
246 Вызывает QueueForType([this] { StepAsync(TEXT("ExecuteRemote")); })
```

<a id="sym-941638"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteRemote::__anon1d5418010402

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 246 · function

```
UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteRemote::__anon1d5418010402
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [this]
246 Вызывает StepAsync(TEXT("ExecuteRemote"))
```

<a id="sym-941639"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteLocal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 247 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteLocal()
```

AST · строки 247–247

```
247 Вызывает QueueForTypeThenMemory([this] { StepAsync(TEXT("ExecuteLocal")); })
```

<a id="sym-941640"></a>

## UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteLocal::__anon1d5418010502

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 247 · function

```
UE::DerivedData::Private::FBuildJobSchedule::ScheduleExecuteLocal::__anon1d5418010502
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [this]
247 Вызывает StepAsync(TEXT("ExecuteLocal"))
```

<a id="sym-941641"></a>

## UE::DerivedData::Private::FBuildJobSchedule::EndJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 249 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::EndJob()
```

Выполняет присваивание MemoryExecutionResources из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в MemoryExecutionResources значение nullptr
```

<a id="sym-941642"></a>

## UE::DerivedData::Private::FBuildJobSchedule::StepSync

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 255 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::StepSync()
```

Передаёт управление Job.StepExecution без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–259

```
257 Вызывает Job.StepExecution()
```

<a id="sym-941643"></a>

## UE::DerivedData::Private::FBuildJobSchedule::StepAsync

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 261 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::StepAsync(const TCHAR * DebugName)
```

AST · строки 261–272

```
263 Если (Owner.GetPriority() == EPriority::Blocking)
265   Вызывает StepSync()
267 Иначе
269   Вызывает Owner.LaunchTask(DebugName, [this] { Job.StepExecution(); })
```

<a id="sym-941644"></a>

## UE::DerivedData::Private::FBuildJobSchedule::StepAsync::__anon1d5418010602

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 269 · function

```
UE::DerivedData::Private::FBuildJobSchedule::StepAsync::__anon1d5418010602
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Вызывает Job.StepExecution()
```

<a id="sym-941645"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForType

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 274 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::QueueForType(TUniqueFunction<void ()> && OnComplete)
```

AST · строки 274–288

```
276 Если (bQueued)
278   Возвращает OnComplete()
281 Записывает в bQueued значение true
282 Вызывает TypeQueue.Queue(Params.TypeName, Owner, [this, OnComplete = MoveTemp(OnComplete)] { TypeExecutionResources = FExecutionResourceContext::Get(); OnComplete(); })
```

<a id="sym-941646"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForType::__anon1d5418010702

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 283 · function

```
UE::DerivedData::Private::FBuildJobSchedule::QueueForType::__anon1d5418010702
```

Лямбда AST · строки 283–286

```
282 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
284 Записывает в TypeExecutionResources значение FExecutionResourceContext::Get()
285 Вызывает OnComplete()
```

<a id="sym-941647"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForMemory

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 290 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::QueueForMemory(TUniqueFunction<void ()> && OnComplete)
```

AST · строки 290–311

```
292 Вызывает check(Params.TotalRequiredMemory >= Params.ResolvedInputsSize)
293 Объявляет — const uint64 CurrentMemory = Params.TotalRequiredMemory - Params.ResolvedInputsSize;
299 Если (ReservedMemory || CurrentMemory == 0)
301   Возвращает OnComplete()
304 Записывает в ReservedMemory значение CurrentMemory
305 Вызывает MemoryQueue.Reserve(CurrentMemory, Owner, [this, OnComplete = MoveTemp(OnComplete)] { MemoryExecutionResources = FExecutionResourceContext::Get(); OnComplete(); })
```

<a id="sym-941648"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForMemory::__anon1d5418010802

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 306 · function

```
UE::DerivedData::Private::FBuildJobSchedule::QueueForMemory::__anon1d5418010802
```

Лямбда AST · строки 306–309

```
305 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
307 Записывает в MemoryExecutionResources значение FExecutionResourceContext::Get()
308 Вызывает OnComplete()
```

<a id="sym-941649"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForTypeThenMemory

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 313 · function

```
void UE::DerivedData::Private::FBuildJobSchedule::QueueForTypeThenMemory(TUniqueFunction<void ()> && OnComplete)
```

AST · строки 313–316

```
315 Вызывает QueueForType([this, OnComplete = MoveTemp(OnComplete)]() mutable { QueueForMemory(MoveTemp(OnComplete)); })
```

<a id="sym-941650"></a>

## UE::DerivedData::Private::FBuildJobSchedule::QueueForTypeThenMemory::__anon1d5418010902

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 315 · function

```
UE::DerivedData::Private::FBuildJobSchedule::QueueForTypeThenMemory::__anon1d5418010902()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
315 Вызывает QueueForMemory(MoveTemp(OnComplete))
```

<a id="sym-941651"></a>

## UE::DerivedData::Private::FBuildScheduler::BeginJob

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 334 · function

```
TUniquePtr<IBuildJobSchedule> UE::DerivedData::Private::FBuildScheduler::BeginJob(IBuildJob & Job,IRequestOwner & Owner)
```

AST · строки 334–337

```
336 Возвращает MakeUnique<FBuildJobSchedule>(Job, Owner, TypeQueue, MemoryQueue)
```

<a id="sym-941652"></a>

## UE::DerivedData::Private::CreateBuildScheduler

Source/Developer/DerivedDataCache/Private/DerivedDataBuildScheduler.cpp, строка 343 · function

```
IBuildScheduler * UE::DerivedData::Private::CreateBuildScheduler()
```

AST · строки 343–346

```
345 Возвращает new FBuildScheduler()
```

<a id="sym-941653"></a>

## UE::DerivedData::Private::FBuildSessionInternal::FBuildSessionInternal

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 19 · function

```
UE::DerivedData::Private::FBuildSessionInternal::FBuildSessionInternal(const FSharedString & InName,ICache * InCache,IBuild & InBuildSystem,IBuildScheduler & InScheduler,IBuildInputResolver * InInputResolver)
```

AST · строки 19–31

```
25 Инициализирует — : Name(InName) , Cache(InCache) , BuildSystem(InBuildSystem) , Scheduler(InScheduler) , InputResolver(InInputResolver)
30 Пустое тело функции.
```

<a id="sym-941654"></a>

## UE::DerivedData::Private::FBuildSessionInternal::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 33 · function

```
const FSharedString & UE::DerivedData::Private::FBuildSessionInternal::GetName() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Name
```

<a id="sym-941655"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 35 · prototype

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildKey & Key,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941658)

<a id="sym-941656"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 41 · prototype

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941660)

<a id="sym-941657"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 48 · prototype

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941662)

<a id="sym-941658"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 64 · function

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildKey & Key,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 64–72

```
70 Вызывает CreateBuildJob({Cache, BuildSystem, Scheduler, InputResolver, Owner}, Key, Policy, OnComplete ? MoveTemp(OnComplete) : FOnBuildComplete([](FBuildCompleteParams&&){}))
```

<a id="sym-941659"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 71 · function

```
UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660102(FBuildCompleteParams&&)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Пустое тело функции.
```

<a id="sym-941660"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 74 · function

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildDefinition & Definition,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 74–83

```
81 Вызывает CreateBuildJob({Cache, BuildSystem, Scheduler, InputResolver, Owner}, Definition, Inputs, Policy, OnComplete ? MoveTemp(OnComplete) : FOnBuildComplete([](FBuildCompleteParams&&){}))
```

<a id="sym-941661"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 82 · function

```
UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660202(FBuildCompleteParams&&)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Пустое тело функции.
```

<a id="sym-941662"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 85 · function

```
void UE::DerivedData::Private::FBuildSessionInternal::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,IRequestOwner & Owner,FOnBuildComplete && OnComplete)
```

AST · строки 85–94

```
92 Вызывает CreateBuildJob({Cache, BuildSystem, Scheduler, InputResolver, Owner}, Action, Inputs, Policy, OnComplete ? MoveTemp(OnComplete) : FOnBuildComplete([](FBuildCompleteParams&&){}))
```

<a id="sym-941663"></a>

## UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 93 · function

```
UE::DerivedData::Private::FBuildSessionInternal::Build::__anon1cbefb660302(FBuildCompleteParams&&)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Пустое тело функции.
```

<a id="sym-941664"></a>

## UE::DerivedData::Private::CreateBuildSession

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 98 · function

```
FBuildSession UE::DerivedData::Private::CreateBuildSession(IBuildSessionInternal * Session)
```

Возвращает результат FBuildSession с аргументами Session. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FBuildSession(Session)
```

<a id="sym-941665"></a>

## UE::DerivedData::Private::CreateBuildSession

Source/Developer/DerivedDataCache/Private/DerivedDataBuildSession.cpp, строка 103 · function

```
FBuildSession UE::DerivedData::Private::CreateBuildSession(const FSharedString & Name,ICache * Cache,IBuild & BuildSystem,IBuildScheduler & Scheduler,IBuildInputResolver * InputResolver)
```

AST · строки 103–111

```
110 Возвращает CreateBuildSession(new FBuildSessionInternal(Name, Cache, BuildSystem, Scheduler, InputResolver))
```

<a id="sym-941666"></a>

## UE::DerivedData::Private::FBuildWorkerPackageAttachment::GetRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 37 · function

```
uint64 UE::DerivedData::Private::FBuildWorkerPackageAttachment::GetRawSize() const
```

AST · строки 37–40

```
39 Возвращает (uint64(RawSizeHi) << 32) | RawSizeLo
```

<a id="sym-941667"></a>

## UE::DerivedData::Private::FBuildWorkerPackageAttachment::SetRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 42 · function

```
void UE::DerivedData::Private::FBuildWorkerPackageAttachment::SetRawSize(uint64 Size)
```

AST · строки 42–46

```
44 Записывает в RawSizeHi значение uint16(Size >> 32)
45 Записывает в RawSizeLo значение uint32(Size)
```

<a id="sym-941668"></a>

## UE::DerivedData::Private::FBuildWorkerPackageAttachment::GetCompressedSize

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 48 · function

```
uint64 UE::DerivedData::Private::FBuildWorkerPackageAttachment::GetCompressedSize() const
```

AST · строки 48–51

```
50 Возвращает (uint64(CompressedSizeHi) << 16) | CompressedSizeLo
```

<a id="sym-941669"></a>

## UE::DerivedData::Private::FBuildWorkerPackageAttachment::SetCompressedSize

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 53 · function

```
void UE::DerivedData::Private::FBuildWorkerPackageAttachment::SetCompressedSize(uint64 Size)
```

AST · строки 53–57

```
55 Записывает в CompressedSizeHi значение uint32(Size >> 16)
56 Записывает в CompressedSizeLo значение uint16(Size)
```

<a id="sym-941670"></a>

## UE::DerivedData::Private::FBuildWorkerPackageHeader::CalculateHash

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 81 · function

```
uint32 UE::DerivedData::Private::FBuildWorkerPackageHeader::CalculateHash() const
```

AST · строки 81–87

```
83 Объявляет — const uint32 HeaderSize = sizeof(*this) + sizeof(*Attachments) * AttachmentCount;
84 Объявляет — const uint32 HashOffset = offsetof(FBuildWorkerPackageHeader, AttachmentCount);
85 Объявляет — const FMemoryView HeaderView = MakeMemoryView(this, HeaderSize);
86 Возвращает (uint32)FXxHash64::HashBuffer(HeaderView.RightChop(HashOffset)).Hash
```

<a id="sym-941671"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 93 · prototype

```
UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver(TNotNull<FBuildWorkerPackageHeader * > Header,FStringView PackagePath)
```

[Разбор связанной реализации](symbols-0942.md#sym-941677)

<a id="sym-941672"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::~FBuildWorkerPackageResolver

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 94 · prototype

```
UE::DerivedData::Private::FBuildWorkerPackageResolver::~FBuildWorkerPackageResolver()
```

[Разбор связанной реализации](symbols-0942.md#sym-941678)

<a id="sym-941673"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 96 · prototype

```
UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver(const FBuildWorkerPackageResolver &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-941674"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 97 · prototype

```
FBuildWorkerPackageResolver & UE::DerivedData::Private::FBuildWorkerPackageResolver::operator =(const FBuildWorkerPackageResolver &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-941675"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::Resolve

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 99 · prototype

```
void UE::DerivedData::Private::FBuildWorkerPackageResolver::Resolve(TConstArrayView<FIoHash> RawHashes,IRequestOwner & Owner,FOnBuildWorkerResolved && OnResolved)
```

[Разбор связанной реализации](symbols-0942.md#sym-941679)

<a id="sym-941676"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::GetPackagePath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 101 · function

```
FStringView UE::DerivedData::Private::FBuildWorkerPackageResolver::GetPackagePath() const
```

AST · строки 101–104

```
103 Возвращает PackagePath
```

<a id="sym-941677"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 111 · function

```
UE::DerivedData::Private::FBuildWorkerPackageResolver::FBuildWorkerPackageResolver(TNotNull<FBuildWorkerPackageHeader * > InHeader,FStringView InPackagePath)
```

AST · строки 111–115

```
112 Инициализирует — : Header(InHeader) , PackagePath(InPackagePath)
114 Пустое тело функции.
```

<a id="sym-941678"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::~FBuildWorkerPackageResolver

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 117 · function

```
UE::DerivedData::Private::FBuildWorkerPackageResolver::~FBuildWorkerPackageResolver()
```

AST · строки 117–121

```
119 Операция — static_assert(std::is_trivially_destructible_v<FBuildWorkerPackageHeader>);
120 Вызывает FMemory::Free(Header)
```

<a id="sym-941679"></a>

## UE::DerivedData::Private::FBuildWorkerPackageResolver::Resolve

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 123 · function

```
void UE::DerivedData::Private::FBuildWorkerPackageResolver::Resolve(TConstArrayView<FIoHash> RawHashes,IRequestOwner & Owner,FOnBuildWorkerResolved && OnResolved)
```

AST · строки 123–161

```
125 Объявляет — TConstArrayView<FBuildWorkerPackageAttachment> Attachments(Header->Attachments, (int32)Header->AttachmentCount);
126 Объявляет — TArray<FCompressedBuffer> ResolvedData;
128 Если (!RawHashes.IsEmpty())
130   Если (TUniquePtr<FArchive> PackageAr{IFileManager::Get().CreateFileReader(*PackagePath, FILEREAD_Silent)})
132     Объявляет — const uint64 PackageSize = (uint64)FPlatformMath::Max(0, PackageAr->TotalSize());
133     Вызывает ResolvedData.Reserve(RawHashes.Num())
134     Перебор — for (const FIoHash& RawHash : RawHashes)
136       Объявляет — const int32 AttachmentIndex = Algo::BinarySearchBy(Attachments, RawHash, &FBuildWorkerPackageAttachment::RawHash);
137       Если (AttachmentIndex >= 0)
139         Объявляет — const FBuildWorkerPackageAttachment& Attachment = Attachments[AttachmentIndex];
140         Объявляет — const uint64 CompressedOffset = Attachment.CompressedOffset + Header->AttachmentOffset;
141         Объявляет — const uint64 CompressedSize = Attachment.GetCompressedSize();
142         Объявляет — const uint64 CompressedEndOffset = CompressedOffset + CompressedSize;
143         Если (CompressedOffset <= CompressedEndOffset && CompressedEndOffset <= PackageSize)
145           Объявляет — FUniqueBuffer CompressedData = FUniqueBuffer::Alloc(CompressedSize);
146           Вызывает PackageAr->Seek((int64)CompressedOffset)
147           Вызывает PackageAr->Serialize(CompressedData.GetData(), (int64)CompressedSize)
148           Объявляет — FCompressedBuffer Data = FCompressedBuffer::FromCompressed(CompressedData.MoveToShared());
149           Если (Data.GetRawHash() == RawHash)
151             Вызывает ResolvedData.Add(MoveTemp(Data))
159 Объявляет — const EStatus Status = ResolvedData.Num() == RawHashes.Num() ? EStatus::Ok : EStatus::Error;
160 Вызывает OnResolved({ResolvedData, Status})
```

<a id="sym-941680"></a>

## UE::DerivedData::FBuildWorker::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 170 · function

```
FUtf8StringView UE::DerivedData::FBuildWorker::GetName() const
```

AST · строки 170–173

```
172 Возвращает Object.FindView(ANSITEXTVIEW("Name")).AsString()
```

<a id="sym-941681"></a>

## UE::DerivedData::FBuildWorker::GetPath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 175 · function

```
FUtf8StringView UE::DerivedData::FBuildWorker::GetPath() const
```

AST · строки 175–178

```
177 Возвращает Object.FindView(ANSITEXTVIEW("Path")).AsString()
```

<a id="sym-941682"></a>

## UE::DerivedData::FBuildWorker::GetHostPlatform

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 180 · function

```
FUtf8StringView UE::DerivedData::FBuildWorker::GetHostPlatform() const
```

AST · строки 180–183

```
182 Возвращает Object.FindView(ANSITEXTVIEW("HostPlatform")).AsString()
```

<a id="sym-941683"></a>

## UE::DerivedData::FBuildWorker::GetBuildSystemVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 185 · function

```
FGuid UE::DerivedData::FBuildWorker::GetBuildSystemVersion() const
```

AST · строки 185–188

```
187 Возвращает Object.FindView(ANSITEXTVIEW("BuildSystemVersion")).AsUuid()
```

<a id="sym-941684"></a>

## UE::DerivedData::FBuildWorker::IterateFunctions

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 190 · function

```
void UE::DerivedData::FBuildWorker::IterateFunctions(TFunctionRef<void (FUtf8StringView Name,const FGuid & Version)> Visitor) const
```

AST · строки 190–196

```
192 Перебор — for (FCbFieldView It : Object.FindView(ANSITEXTVIEW("Functions")))
194   Вызывает Visitor(It[ANSITEXTVIEW("Name")].AsString(), It[ANSITEXTVIEW("Version")].AsUuid())
```

<a id="sym-941685"></a>

## UE::DerivedData::FBuildWorker::IterateDirectories

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 198 · function

```
void UE::DerivedData::FBuildWorker::IterateDirectories(TFunctionRef<void (FUtf8StringView Path)> Visitor) const
```

AST · строки 198–204

```
200 Перебор — for (FCbFieldView It : Object.FindView(ANSITEXTVIEW("Directories")))
202   Вызывает Visitor(It[ANSITEXTVIEW("Path")].AsString())
```

<a id="sym-941686"></a>

## UE::DerivedData::FBuildWorker::IterateFiles

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 206 · function

```
void UE::DerivedData::FBuildWorker::IterateFiles(TFunctionRef<void (FUtf8StringView Path,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

AST · строки 206–212

```
208 Перебор — for (FCbFieldView It : Object.FindView(ANSITEXTVIEW("Files")))
210   Вызывает Visitor(It[ANSITEXTVIEW("Path")].AsString(), It[ANSITEXTVIEW("RawHash")].AsHash(), It[ANSITEXTVIEW("RawSize")].AsUInt64())
```

<a id="sym-941687"></a>

## UE::DerivedData::FBuildWorker::IterateExecutables

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 214 · function

```
void UE::DerivedData::FBuildWorker::IterateExecutables(TFunctionRef<void (FUtf8StringView Path,const FIoHash & RawHash,uint64 RawSize)> Visitor) const
```

AST · строки 214–220

```
216 Перебор — for (FCbFieldView It : Object.FindView(ANSITEXTVIEW("Executables")))
218   Вызывает Visitor(It[ANSITEXTVIEW("Path")].AsString(), It[ANSITEXTVIEW("RawHash")].AsHash(), It[ANSITEXTVIEW("RawSize")].AsUInt64())
```

<a id="sym-941688"></a>

## UE::DerivedData::FBuildWorker::IterateEnvironment

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 222 · function

```
void UE::DerivedData::FBuildWorker::IterateEnvironment(TFunctionRef<void (FUtf8StringView Name,FUtf8StringView Value)> Visitor) const
```

AST · строки 222–228

```
224 Перебор — for (FCbFieldView It : Object.FindView(ANSITEXTVIEW("Environment")))
226   Вызывает Visitor(It[ANSITEXTVIEW("Name")].AsString(), It[ANSITEXTVIEW("Value")].AsString())
```

<a id="sym-941689"></a>

## UE::DerivedData::FBuildWorker::Resolve

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 230 · function

```
void UE::DerivedData::FBuildWorker::Resolve(TConstArrayView<FIoHash> RawHashes,IRequestOwner & Owner,FOnBuildWorkerResolved && OnResolved) const
```

AST · строки 230–233

```
232 Вызывает Resolver->Resolve(RawHashes, Owner, MoveTemp(OnResolved))
```

<a id="sym-941690"></a>

## UE::DerivedData::FBuildWorker::Extract

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 235 · function

```
bool UE::DerivedData::FBuildWorker::Extract(FStringView OutputPathView) const
```

AST · строки 235–326

```
237 Объявляет — std::atomic<bool> bOk = true;
238 Объявляет — IFileManager& FileManager = IFileManager::Get();
241 Объявляет — TStringBuilder<256> OutputPath(InPlace, OutputPathView);
242 Объявляет — TStringBuilder<256> ScratchPath(InPlace, OutputPath, '.', FGuid::NewGuid());
245 Вызывает IterateDirectories([this, &FileManager, &ScratchPath, &bOk](FUtf8StringView Path) { TStringBuilder<256> DirectoryPath; FPathViews::Append(DirectoryPath, ScratchPath, Path); if (!FileManager.MakeDirectory(*DirectoryPath, /*bTree*/ true)) { UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to create directory '{Path}' for build worker {WorkerName}.", DirectoryPath, GetName()); bOk.store(false, std::memory_order_relaxed); } })
258 Объявляет — TArray<FIoHash> WorkerFileHashes;
259 Объявляет — TArray<TTuple<FUtf8StringView, bool>> WorkerFileMeta;
261 Вызывает IterateExecutables([&WorkerFileHashes, &WorkerFileMeta](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { WorkerFileHashes.Emplace(RawHash); WorkerFileMeta.Emplace(Path, true); })
267 Вызывает IterateFiles([&WorkerFileHashes, &WorkerFileMeta](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { WorkerFileHashes.Emplace(RawHash); WorkerFileMeta.Emplace(Path, false); })
274 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
275 Вызывает Resolve(WorkerFileHashes, BlockingOwner, [this, &FileManager, &ScratchPath, &WorkerFileMeta, &bOk](FBuildWorkerResolvedParams&& Params) { if (Params.Status != EStatus::Ok) { bOk.store(false, std::memory_order_relaxed); } uint32 MetaIndex = 0; for (const FCompressedBuffer& CompressedData : Params.Files) { TStringBuilder<256> FilePath; FPathViews::Append(FilePath, ScratchPath, WorkerFileMeta[MetaIndex].Key); if (TUniquePtr<FArchive> Ar{FileManager.CreateFileWriter(*FilePath, FILEWRITE_Silent)}) { if (FCompositeBuffer RawData = CompressedData.DecompressToComposite()) { for (auto& Segment : RawData.GetSegments()) { Ar->Serialize((void*)Segment.GetData(), Segment.GetSize()); } } else { UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to decompress data for '{Path}' for build worker {WorkerName}.", FilePath, GetName()); bOk.store(false, std::memory_order_relaxed); } } else { UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to open '{Path}' for writing for build worker {WorkerName}.", FilePath, GetName()); bOk.store(false, std::memory_order_relaxed); } ++MetaIndex; } })
312 Вызывает BlockingOwner.Wait()
315 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
316 Если (bOk.load(std::memory_order_relaxed) && !PlatformFile.DirectoryExists(*OutputPath))
318   Вызывает PlatformFile.MoveFile(*OutputPath, *ScratchPath)
320 Вызывает PlatformFile.DeleteDirectoryRecursively(*ScratchPath)
321 Объявляет — const bool bExists = PlatformFile.DirectoryExists(*OutputPath);
322 Вызывает UE_CLOGFMT(!bExists, LogDerivedDataBuild, Display, "Failed to rename '{TempPath}' to '{Path}' for build worker {WorkerName}.", ScratchPath, OutputPath, GetName())
325 Возвращает bExists
```

<a id="sym-941691"></a>

## UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 246 · function

```
UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0102(FUtf8StringView Path)
```

Лямбда AST · строки 246–255

```
245 Захват лямбды — [this, &FileManager, &ScratchPath, &bOk]
247 Объявляет — TStringBuilder<256> DirectoryPath;
248 Вызывает FPathViews::Append(DirectoryPath, ScratchPath, Path)
249 Если (!FileManager.MakeDirectory(*DirectoryPath, /*bTree*/ true))
251   Вызывает UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to create directory '{Path}' for build worker {WorkerName}.", DirectoryPath, GetName())
253   Вызывает bOk.store(false, std::memory_order_relaxed)
```

<a id="sym-941692"></a>

## UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 262 · function

```
UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0202(FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — [&WorkerFileHashes, &WorkerFileMeta]
263 Вызывает WorkerFileHashes.Emplace(RawHash)
264 Вызывает WorkerFileMeta.Emplace(Path, true)
```

<a id="sym-941693"></a>

## UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0302

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 268 · function

```
UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0302(FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [&WorkerFileHashes, &WorkerFileMeta]
269 Вызывает WorkerFileHashes.Emplace(RawHash)
270 Вызывает WorkerFileMeta.Emplace(Path, false)
```

<a id="sym-941694"></a>

## UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0402

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 276 · function

```
UE::DerivedData::FBuildWorker::Extract::__anon8662d9bc0402(FBuildWorkerResolvedParams&& Params)
```

Лямбда AST · строки 276–311

```
275 Захват лямбды — [this, &FileManager, &ScratchPath, &WorkerFileMeta, &bOk]
277 Если (Params.Status != EStatus::Ok)
279   Вызывает bOk.store(false, std::memory_order_relaxed)
281 Объявляет — uint32 MetaIndex = 0;
282 Перебор — for (const FCompressedBuffer& CompressedData : Params.Files)
284   Объявляет — TStringBuilder<256> FilePath;
285   Вызывает FPathViews::Append(FilePath, ScratchPath, WorkerFileMeta[MetaIndex].Key)
286   Если (TUniquePtr<FArchive> Ar{FileManager.CreateFileWriter(*FilePath, FILEWRITE_Silent)})
288     Если (FCompositeBuffer RawData = CompressedData.DecompressToComposite())
290       Перебор — for (auto& Segment : RawData.GetSegments())
292         Вызывает Ar->Serialize((void*)Segment.GetData(), Segment.GetSize())
295     Иначе
297       Вызывает UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to decompress data for '{Path}' for build worker {WorkerName}.", FilePath, GetName())
299       Вызывает bOk.store(false, std::memory_order_relaxed)
302   Иначе
304     Вызывает UE_LOGFMT(LogDerivedDataBuild, Display, "Failed to open '{Path}' for writing for build worker {WorkerName}.", FilePath, GetName())
306     Вызывает bOk.store(false, std::memory_order_relaxed)
309   Операция — ++MetaIndex
```

<a id="sym-941695"></a>

## UE::DerivedData::FBuildWorker::GetPackagePath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 328 · function

```
FStringView UE::DerivedData::FBuildWorker::GetPackagePath() const
```

Возвращает результат Resolver->GetPackagePath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает Resolver->GetPackagePath()
```

<a id="sym-941696"></a>

## UE::DerivedData::FBuildWorker::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 333 · function

```
TOptional<FBuildWorker> UE::DerivedData::FBuildWorker::Load(FStringView PackagePath)
```

AST · строки 333–425

```
335 Объявляет — using namespace UE::DerivedData::Private;
336 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileReader(*WriteToString<256>(PackagePath), FILEREAD_Silent));
337 Если (!PackageAr)
339   Возвращает {}
342 Объявляет — const int64 TotalSize = PackageAr->TotalSize();
344 Объявляет — FBuildWorkerPackageHeader HeaderOnly{};
345 Если (TotalSize < sizeof(HeaderOnly))
347   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the file size {FileSize} is below the minimum header size {HeaderSize}.", PackagePath, TotalSize, sizeof(HeaderOnly))
350   Возвращает {}
353 Вызывает PackageAr->Serialize(&HeaderOnly, sizeof(HeaderOnly))
355 Если (HeaderOnly.Magic != HeaderOnly.ExpectedMagic)
357   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the magic number in the header is incorrect.", PackagePath)
359   Возвращает {}
362 Объявляет — const int64 HeaderSize = sizeof(HeaderOnly) + sizeof(*HeaderOnly.Attachments) * (int64)HeaderOnly.AttachmentCount;
363 Если (TotalSize < HeaderSize)
365   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the file size {FileSize} is below the reported header size {HeaderSize}.", PackagePath, TotalSize, HeaderSize)
368   Возвращает {}
371 Операция — struct FDeleteByFree { void operator()(void* Ptr) const { FMemory::Free(Ptr); } }
378 Объявляет — TUniquePtr<FBuildWorkerPackageHeader, FDeleteByFree> Header(new(FMemory::Malloc(HeaderSize, alignof(FBuildWorkerPackageHeader))) FBuildWorkerPackageHeader(HeaderOnly));
380 Вызывает PackageAr->Serialize(Header->Attachments, HeaderSize - sizeof(HeaderOnly))
382 Если (Header->CalculateHash() != Header->HeaderHash)
384   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the header hash does not match.", PackagePath)
386   Возвращает {}
389 Объявляет — int64 PackageSize = HeaderSize + Header->WorkerSize;
390 Если (Header->AttachmentCount)
392   Если (Header->AttachmentOffset < PackageSize)
394     Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the attachment offset {AttachmentOffset} is before the end of the header and worker object at {PackageSize}.", PackagePath, Header->AttachmentOffset, PackageSize)
397     Возвращает {}
399   Объявляет — const FBuildWorkerPackageAttachment& LastAttachment = Header->Attachments[Header->AttachmentCount - 1];
400   Записывает в PackageSize значение Header->AttachmentOffset + LastAttachment.CompressedOffset + (int64)LastAttachment.GetCompressedSize()
402 Если (TotalSize < PackageSize)
404   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the file size {FileSize} is below the reported package size {PackageSize}.", PackagePath, TotalSize, PackageSize)
407   Возвращает {}
410 Объявляет — FUniqueBuffer WorkerObjectData = FUniqueBuffer::Alloc(Header->WorkerSize);
411 Вызывает PackageAr->Serialize(WorkerObjectData.GetData(), Header->WorkerSize)
412 Если (FIoHash::HashBuffer(WorkerObjectData) != Header->WorkerHash)
414   Вызывает UE_LOGFMT(LogDerivedDataBuild, Warning, "Failed to load build worker package '{Package}' because " "the worker hash does not match. Package has been corrupted.", PackagePath)
416   Возвращает {}
419 Объявляет — FCbObject WorkerObject(WorkerObjectData.MoveToShared());
420 Объявляет — FBuildWorker Worker;
421 Записывает в Worker.Key значение {Header->WorkerHash}
422 Записывает в Worker.Object значение MoveTemp(WorkerObject)
423 Записывает в Worker.Resolver значение MakeUnique<FBuildWorkerPackageResolver>(Header.Release(), PackagePath)
424 Возвращает Worker
```

<a id="sym-941697"></a>

## UE::DerivedData::FBuildWorker::Load::FDeleteByFree::operator ()

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 373 · function

```
void UE::DerivedData::FBuildWorker::Load::FDeleteByFree::operator ()(void * Ptr) const
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает FMemory::Free(Ptr)
```

<a id="sym-941698"></a>

## UE::DerivedData::FBuildWorker::Load

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 427 · function

```
FBuildWorker UE::DerivedData::FBuildWorker::Load(FCbObject Object,TNotNull<TUniquePtr<IBuildWorkerResolver>> Resolver)
```

AST · строки 427–435

```
429 Вызывает Object.MakeOwned()
430 Объявляет — FBuildWorker Worker;
431 Записывает в Worker.Object значение MoveTemp(Object)
432 Записывает в Worker.Resolver значение MoveTemp(Resolver)
433 Записывает в Worker.Key значение {Worker.Object.GetHash()}
434 Возвращает Worker
```

<a id="sym-941699"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetName

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 447 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetName(FUtf8StringView Name)
```

Выполняет присваивание WorkerName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 447–450

```
449 Записывает в WorkerName значение Name
```

<a id="sym-941700"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetPath

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 452 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetPath(FUtf8StringView Path)
```

Выполняет присваивание WorkerPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в WorkerPath значение Path
```

<a id="sym-941701"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetHostPlatform

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 457 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetHostPlatform(FUtf8StringView Name)
```

Выполняет присваивание HostPlatform из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 457–460

```
459 Записывает в HostPlatform значение Name
```

<a id="sym-941702"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetBuildSystemVersion

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 462 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetBuildSystemVersion(const FGuid & Version)
```

Выполняет присваивание BuildSystemVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–465

```
464 Записывает в BuildSystemVersion значение Version
```

<a id="sym-941703"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddDirectory

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 467 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddDirectory(FUtf8StringView Path)
```

Передаёт управление Directories.Emplace с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает Directories.Emplace(Path)
```

<a id="sym-941704"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddFunction

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 472 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddFunction(FUtf8StringView Name,const FGuid & Version)
```

Передаёт управление Functions.Emplace с аргументами Name, Version. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает Functions.Emplace(Name, Version)
```

<a id="sym-941705"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddFile

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 477 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddFile(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Передаёт управление Files.Emplace с аргументами Path, Data. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает Files.Emplace(Path, Data)
```

<a id="sym-941706"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddExecutable

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 482 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::AddExecutable(FUtf8StringView Path,const FCompressedBuffer & Data)
```

Передаёт управление Executables.Emplace с аргументами Path, Data. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает Executables.Emplace(Path, Data)
```

<a id="sym-941707"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetEnvironment

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 487 · function

```
void UE::DerivedData::Private::FBuildWorkerBuilderInternal::SetEnvironment(FUtf8StringView Name,FUtf8StringView Value)
```

Передаёт управление Environment.Emplace с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает Environment.Emplace(Name, Value)
```

<a id="sym-941708"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 492 · prototype

```
FBuildWorker UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build(FStringView PackagePath)
```

[Разбор связанной реализации](symbols-0942.md#sym-941709)

<a id="sym-941709"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 506 · function

```
FBuildWorker UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build(FStringView PackagePath)
```

AST · строки 506–658

```
508 Объявляет — constexpr static uint32 AttachmentAlignment = 64;
510 Объявляет — TArray<FCompressedBuffer> Attachments;
513 Вызывает Algo::Sort(Functions)
514 Вызывает Algo::Sort(Directories)
515 Вызывает Algo::SortBy(Files, &TTuple<FUtf8String, FCompressedBuffer>::Key)
516 Вызывает Algo::SortBy(Executables, &TTuple<FUtf8String, FCompressedBuffer>::Key)
517 Вызывает Algo::Sort(Environment)
519 Объявляет — TCbWriter<4096> Writer;
520 Вызывает Writer.BeginObject()
522 Вызывает Writer.AddString(ANSITEXTVIEW("Name"), WorkerName)
523 Вызывает Writer.AddString(ANSITEXTVIEW("Path"), WorkerPath)
524 Вызывает Writer.AddString(ANSITEXTVIEW("HostPlatform"), HostPlatform)
525 Вызывает Writer.AddUuid(ANSITEXTVIEW("BuildSystemVersion"), BuildSystemVersion)
527 Если (!Functions.IsEmpty())
529   Вызывает Writer.BeginArray(ANSITEXTVIEW("Functions"))
530   Перебор — for (const TTuple<FUtf8String, FGuid>& Function : Functions)
532     Объявляет — const FUtf8String& Name = Function.Get<FUtf8String>();
533     Объявляет — const FGuid& Version = Function.Get<FGuid>();
534     Вызывает UE_CLOGF(!Version.IsValid(), LogDerivedDataBuild, Error, "Version of zero is not allowed in build function with the name %s in build worker '%s'.", *WriteToUtf8String<32>(Name), *WorkerName)
537     Вызывает Writer.BeginObject()
538     Вызывает Writer.AddString(ANSITEXTVIEW("Name"), Name)
539     Вызывает Writer.AddUuid(ANSITEXTVIEW("Version"), Version)
540     Вызывает Writer.EndObject()
542   Вызывает Writer.EndArray()
545 Если (!Directories.IsEmpty())
547   Вызывает Writer.BeginArray(ANSITEXTVIEW("Directories"))
548   Перебор — for (const FUtf8String& Directory : Directories)
550     Вызывает Writer.BeginObject()
551     Вызывает Writer.AddString(ANSITEXTVIEW("Path"), Directory)
552     Вызывает Writer.EndObject()
554   Вызывает Writer.EndArray()
557 Если (!Files.IsEmpty())
559   Вызывает Writer.BeginArray(ANSITEXTVIEW("Files"))
560   Перебор — for (const TTuple<FUtf8String, FCompressedBuffer>& File : Files)
562     Объявляет — const FCompressedBuffer& Attachment = File.Get<FCompressedBuffer>();
563     Вызывает Attachments.Add(Attachment)
564     Вызывает Writer.BeginObject()
565     Вызывает Writer.AddString(ANSITEXTVIEW("Path"), File.Get<FUtf8String>())
566     Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Attachment.GetRawHash())
567     Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Attachment.GetRawSize())
568     Вызывает Writer.EndObject()
570   Вызывает Writer.EndArray()
573 Если (!Executables.IsEmpty())
575   Вызывает Writer.BeginArray(ANSITEXTVIEW("Executables"))
576   Перебор — for (const TTuple<FUtf8String, FCompressedBuffer>& Executable : Executables)
578     Объявляет — const FCompressedBuffer& Attachment = Executable.Get<FCompressedBuffer>();
579     Вызывает Attachments.Add(Attachment)
580     Вызывает Writer.BeginObject()
581     Вызывает Writer.AddString(ANSITEXTVIEW("Path"), Executable.Get<FUtf8String>())
582     Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Attachment.GetRawHash())
583     Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Attachment.GetRawSize())
584     Вызывает Writer.EndObject()
586   Вызывает Writer.EndArray()
589 Если (!Environment.IsEmpty())
591   Вызывает Writer.BeginArray(ANSITEXTVIEW("Environment"))
592   Перебор — for (const TTuple<FUtf8String, FUtf8String>& Var : Environment)
594     Вызывает Writer.BeginObject()
595     Вызывает Writer.AddString(ANSITEXTVIEW("Name"), Var.Get<0>())
596     Вызывает Writer.AddString(ANSITEXTVIEW("Value"), Var.Get<1>())
597     Вызывает Writer.EndObject()
599   Вызывает Writer.EndArray()
602 Вызывает Writer.EndObject()
603 Объявляет — FCbObject WorkerObject = Writer.Save().AsObject();
606 Вызывает Algo::SortBy(Attachments, &FCompressedBuffer::GetRawHash)
607 Вызывает Attachments.SetNum(Algo::UniqueBy(Attachments, &FCompressedBuffer::GetRawHash), EAllowShrinking::No)
609 Объявляет — const uint32 HeaderSize = sizeof(FBuildWorkerPackageHeader) + sizeof(FBuildWorkerPackageAttachment) * Attachments.Num();
610 Объявляет — FBuildWorkerPackageHeader* Header = new(FMemory::Malloc(HeaderSize, alignof(FBuildWorkerPackageHeader))) FBuildWorkerPackageHeader;
611 Записывает в Header->AttachmentCount значение (uint32)Attachments.Num()
613 Объявляет — uint64 CompressedOffset = 0;
614 Цикл — for (int32 AttachmentIndex = 0, AttachmentCount = Attachments.Num(); AttachmentIndex < AttachmentCount; ++AttachmentIndex)
616   Объявляет — const FCompressedBuffer& Attachment = Attachments[AttachmentIndex];
617   Объявляет — const uint64 CompressedSize = Attachment.GetCompressedSize();
618   Объявляет — FBuildWorkerPackageAttachment& AttachmentHeader = Header->Attachments[AttachmentIndex];
619   Записывает в AttachmentHeader.RawHash значение Attachment.GetRawHash()
620   Вызывает AttachmentHeader.SetRawSize(Attachment.GetRawSize())
621   Вызывает AttachmentHeader.SetCompressedSize(CompressedSize)
622   Записывает в AttachmentHeader.CompressedOffset значение CompressedOffset
623   Записывает в CompressedOffset значение Align(CompressedOffset + CompressedSize, AttachmentAlignment)
627 Объявляет — FBuildWorker Worker = FBuildWorker::Load(WorkerObject, MakeUnique<FBuildWorkerPackageResolver>(Header, PackagePath));
629 Записывает в Header->WorkerSize значение (uint32)WorkerObject.GetSize()
630 Записывает в Header->WorkerHash значение Worker.GetKey().Hash
631 Записывает в Header->AttachmentOffset значение Align(HeaderSize + Header->WorkerSize, AttachmentAlignment)
633 Записывает в Header->HeaderHash значение Header->CalculateHash()
636 Объявляет — uint8 AttachmentPadding[AttachmentAlignment]{};
637 Объявляет — const auto SerializeAttachmentPadding = [&AttachmentPadding](FArchive& Ar) { const int64 Offset = Ar.Tell(); if (const int64 Size = Align(Offset, AttachmentAlignment) - Offset) { Ar.Serialize(AttachmentPadding, Size); } };
645 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileWriter(*WriteToString<256>(PackagePath), FILEWRITE_NoFail));
646 Вызывает PackageAr->Serialize(Header, HeaderSize)
647 Вызывает WorkerObject.CopyTo(*PackageAr)
648 Цикл — for (int32 AttachmentIndex = 0, AttachmentCount = Attachments.Num(); AttachmentIndex < AttachmentCount; ++AttachmentIndex)
650   Объявляет — const FCompressedBuffer& Attachment = Attachments[AttachmentIndex];
651   Объявляет — const FBuildWorkerPackageAttachment& AttachmentHeader = Header->Attachments[AttachmentIndex];
652   Вызывает SerializeAttachmentPadding(*PackageAr)
653   Вызывает check((uint64)PackageAr->Tell() == Header->AttachmentOffset + AttachmentHeader.CompressedOffset)
654   Вызывает Attachment.Save(*PackageAr)
657 Возвращает Worker
```

<a id="sym-941710"></a>

## UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build::__anon8662d9bc0502

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 638 · function

```
UE::DerivedData::Private::FBuildWorkerBuilderInternal::Build::__anon8662d9bc0502(FArchive& Ar)
```

Лямбда AST · строки 638–644

```
637 Захват лямбды — [&AttachmentPadding]
639 Объявляет — const int64 Offset = Ar.Tell();
640 Если (const int64 Size = Align(Offset, AttachmentAlignment) - Offset)
642   Вызывает Ar.Serialize(AttachmentPadding, Size)
```

<a id="sym-941711"></a>

## UE::DerivedData::FBuildWorkerBuilder::FBuildWorkerBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorker.cpp, строка 667 · function

```
UE::DerivedData::FBuildWorkerBuilder::FBuildWorkerBuilder()
```

AST · строки 667–670

```
668 Инициализирует — : Builder(MakeUnique<Private::FBuildWorkerBuilderInternal>())
669 Пустое тело функции.
```

<a id="sym-941712"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::FBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 22 · prototype

```
UE::DerivedData::Private::FBuildWorkerRegistry::FBuildWorkerRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941722)

<a id="sym-941713"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::~FBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 23 · prototype

```
UE::DerivedData::Private::FBuildWorkerRegistry::~FBuildWorkerRegistry()
```

[Разбор связанной реализации](symbols-0942.md#sym-941723)

<a id="sym-941714"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 25 · prototype

```
void UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker(FBuildWorker && Worker,TNotNull<IBuildWorkerFactory * > Factory)
```

[Разбор связанной реализации](symbols-0942.md#sym-941729)

<a id="sym-941715"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::FindWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 27 · prototype

```
FBuildWorker * UE::DerivedData::Private::FBuildWorkerRegistry::FindWorker(const FUtf8SharedString & Function,const FGuid & FunctionVersion,const FGuid & BuildSystemVersion,IBuildWorkerExecutor * & OutWorkerExecutor) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941731)

<a id="sym-941716"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::CreateWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 33 · function

```
FBuildWorkerBuilder UE::DerivedData::Private::FBuildWorkerRegistry::CreateWorker() const
```

AST · строки 33–33

```
33 Возвращает {}
```

<a id="sym-941717"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::LoadWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 35 · function

```
TOptional<FBuildWorker> UE::DerivedData::Private::FBuildWorkerRegistry::LoadWorker(FStringView PackagePath) const
```

Возвращает результат FBuildWorker::Load с аргументами PackagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FBuildWorker::Load(PackagePath)
```

<a id="sym-941718"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 38 · prototype

```
void UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941724)

<a id="sym-941719"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 39 · prototype

```
void UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0942.md#sym-941725)

<a id="sym-941720"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::AddWorkers

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 41 · prototype

```
void UE::DerivedData::Private::FBuildWorkerRegistry::AddWorkers(IBuildWorkerFactory * Factory)
```

[Разбор связанной реализации](symbols-0942.md#sym-941726)

<a id="sym-941721"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 42 · prototype

```
void UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers(IBuildWorkerFactory * Factory)
```

[Разбор связанной реализации](symbols-0942.md#sym-941727)

<a id="sym-941722"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::FBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 51 · function

```
UE::DerivedData::Private::FBuildWorkerRegistry::FBuildWorkerRegistry()
```

AST · строки 51–64

```
53 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
54 Если (ModularFeatures.IsModularFeatureAvailable(IBuildWorkerExecutor::FeatureName))
56   Записывает в Executor значение &ModularFeatures.GetModularFeature<IBuildWorkerExecutor>(IBuildWorkerExecutor::FeatureName)
58 Перебор — for (IBuildWorkerFactory* Worker : ModularFeatures.GetModularFeatureImplementations<IBuildWorkerFactory>(IBuildWorkerFactory::FeatureName))
60   Вызывает AddWorkers(Worker)
62 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FBuildWorkerRegistry::OnModularFeatureRegistered)
63 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FBuildWorkerRegistry::OnModularFeatureUnregistered)
```

<a id="sym-941723"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::~FBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 66 · function

```
UE::DerivedData::Private::FBuildWorkerRegistry::~FBuildWorkerRegistry()
```

AST · строки 66–71

```
68 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
69 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
70 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-941724"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureRegistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 73 · function

```
void UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 73–84

```
75 Если (!Executor && Type == IBuildWorkerExecutor::FeatureName)
77   Объявляет — TUniqueLock Lock(Mutex);
78   Записывает в Executor значение static_cast<IBuildWorkerExecutor*>(ModularFeature)
80 Иначе
80   Если (Type == IBuildWorkerFactory::FeatureName)
82     Вызывает AddWorkers(static_cast<IBuildWorkerFactory*>(ModularFeature))
```

<a id="sym-941725"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureUnregistered

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 86 · function

```
void UE::DerivedData::Private::FBuildWorkerRegistry::OnModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 86–103

```
88 Если (Executor == ModularFeature && Type == IBuildWorkerExecutor::FeatureName)
90   Объявляет — IModularFeature* NextExecutor = nullptr;
91   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
92   Если (ModularFeatures.IsModularFeatureAvailable(IBuildWorkerExecutor::FeatureName))
94     Записывает в NextExecutor значение &ModularFeatures.GetModularFeature<IBuildWorkerExecutor>(IBuildWorkerExecutor::FeatureName)
96   Объявляет — TUniqueLock Lock(Mutex);
97   Записывает в Executor значение static_cast<IBuildWorkerExecutor*>(NextExecutor)
99 Иначе
99   Если (Type == IBuildWorkerFactory::FeatureName)
101     Вызывает RemoveWorkers(static_cast<IBuildWorkerFactory*>(ModularFeature))
```

<a id="sym-941726"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::AddWorkers

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 105 · function

```
void UE::DerivedData::Private::FBuildWorkerRegistry::AddWorkers(IBuildWorkerFactory * Factory)
```

Передаёт управление Factory->CreateWorkers с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Factory->CreateWorkers(*this)
```

<a id="sym-941727"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 110 · function

```
void UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers(IBuildWorkerFactory * Factory)
```

AST · строки 110–126

```
112 Вызывает Factory->AbortCreateWorkers()
114 Объявляет — TUniqueLock Lock(Mutex);
115 Если (TArray<TUniquePtr<FBuildWorker>>* WorkerPtrs = Workers.Find(Factory))
117   Перебор — for (TUniquePtr<FBuildWorker>& Worker : *WorkerPtrs)
119     Вызывает Worker->IterateFunctions([this, Worker = Worker.Get()](FUtf8StringView Name, const FGuid& Version) { Functions.Remove(MakeTuple(FUtf8SharedString(Name), Version), Worker); })
124   Вызывает Workers.Remove(Factory)
```

<a id="sym-941728"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers::__anon7e45f3550102

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 120 · function

```
UE::DerivedData::Private::FBuildWorkerRegistry::RemoveWorkers::__anon7e45f3550102(FUtf8StringView Name, const FGuid& Version)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this, Worker = Worker.Get()]
121 Вызывает Functions.Remove(MakeTuple(FUtf8SharedString(Name), Version), Worker)
```

<a id="sym-941729"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 128 · function

```
void UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker(FBuildWorker && InWorker,TNotNull<IBuildWorkerFactory * > Factory)
```

AST · строки 128–137

```
130 Объявляет — TUniquePtr<FBuildWorker> Worker = MakeUnique<FBuildWorker>(MoveTemp(InWorker));
131 Объявляет — TUniqueLock Lock(Mutex);
132 Вызывает Worker->IterateFunctions([this, Worker = Worker.Get()](FUtf8StringView Name, const FGuid& Version) { Functions.Emplace(MakeTuple(FUtf8SharedString(Name), Version), Worker); })
136 Вызывает Workers.FindOrAdd(Factory).Emplace(MoveTemp(Worker))
```

<a id="sym-941730"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker::__anon7e45f3550202

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 133 · function

```
UE::DerivedData::Private::FBuildWorkerRegistry::RegisterWorker::__anon7e45f3550202(FUtf8StringView Name, const FGuid& Version)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this, Worker = Worker.Get()]
134 Вызывает Functions.Emplace(MakeTuple(FUtf8SharedString(Name), Version), Worker)
```

<a id="sym-941731"></a>

## UE::DerivedData::Private::FBuildWorkerRegistry::FindWorker

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 139 · function

```
FBuildWorker * UE::DerivedData::Private::FBuildWorkerRegistry::FindWorker(const FUtf8SharedString & Function,const FGuid & FunctionVersion,const FGuid & BuildSystemVersion,IBuildWorkerExecutor * & OutWorkerExecutor) const
```

AST · строки 139–163

```
145 Объявляет — TSharedLock Lock(Mutex);
146 Если (Executor)
148   Объявляет — TConstArrayView<FUtf8StringView> ExecutorHostPlatforms = Executor->GetHostPlatforms();
149   Объявляет — TArray<FBuildWorker*, TInlineAllocator<8>> FunctionWorkers;
150   Вызывает Functions.MultiFind(MakeTuple(Function, FunctionVersion), FunctionWorkers)
151   Перебор — for (FBuildWorker* Worker : FunctionWorkers)
153     Если (Worker->GetBuildSystemVersion() == BuildSystemVersion && Algo::Find(ExecutorHostPlatforms, Worker->GetHostPlatform()))
156       Записывает в OutWorkerExecutor значение Executor
157       Возвращает Worker
161 Записывает в OutWorkerExecutor значение nullptr
162 Возвращает nullptr
```

<a id="sym-941732"></a>

## UE::DerivedData::Private::CreateBuildWorkerRegistry

Source/Developer/DerivedDataCache/Private/DerivedDataBuildWorkerRegistry.cpp, строка 165 · function

```
IBuildWorkerRegistry * UE::DerivedData::Private::CreateBuildWorkerRegistry()
```

AST · строки 165–168

```
167 Возвращает new FBuildWorkerRegistry()
```

<a id="sym-941733"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_DDC_NumGets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941734"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_DDC_NumPuts)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941735"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_DDC_NumBuilds)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941736"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_DDC_NumExist)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941737"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_DDC_SyncGetTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941738"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_DDC_ASyncWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941739"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_DDC_PutTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941740"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_DDC_SyncBuildTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941741"></a>

## DEFINE_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_DDC_ExistTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-941742"></a>

## UE::DerivedData::CookStats::SafeDivide

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 52 · function

```
double UE::DerivedData::CookStats::SafeDivide(const int64 Numerator,const int64 Denominator)
```

AST · строки 52–55

```
54 Возвращает Denominator != 0 ? (double)Numerator / (double)Denominator : 0.0
```

<a id="sym-941743"></a>

## UE::DerivedData::CookStats::AddCookStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 59 · function

```
void UE::DerivedData::CookStats::AddCookStats(FCookStatsManager::AddStatFuncRef AddStat)
```

AST с фрагментами · строки 59–216

```
61 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<FDerivedDataCacheStatsNode> RootNode = GetDerivedDataCacheRef().GatherUsageStats();
63 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { const FString StatName(TEXT("DDC.Usage"))
67 Перебор — for (const auto& UsageStatPair : RootNode->ToLegacyUsageMap())
69   Вызывает UsageStatPair.Value.LogStats(AddStat, StatName, UsageStatPair.Key)
```

<a id="sym-941744"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660102

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 75 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660102(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — [&Nodes]
76 Если (Node->Children.IsEmpty())
78   Вызывает Nodes.Add(Node)
```

<a id="sym-941745"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660202

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 88 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660202(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает Node->GetCacheType() == TEXT("File System") && Node->IsLocal()
```

<a id="sym-941746"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660302

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 89 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660302(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает Node->GetCacheType() == TEXT("File System") && !Node->IsLocal()
```

<a id="sym-941747"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660402

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 90 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660402(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает Node->GetCacheType() == TEXT("Unreal Cloud DDC")
```

<a id="sym-941748"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660502

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 91 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660502(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает Node->GetCacheType() == TEXT("Zen") && Node->IsLocal()
```

<a id="sym-941749"></a>

## UE::DerivedData::CookStats::AddCookStats::__anon998c36660602

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 92 · function

```
UE::DerivedData::CookStats::AddCookStats::__anon998c36660602(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает (Node->GetCacheType() == TEXT("Zen") || Node->GetCacheType() == TEXT("Horde")) && !Node->IsLocal()
```

<a id="sym-941750"></a>

## UE::DerivedData::CookStats::RegisterCookStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 218 · prototype

```
FCookStatsManager::FAutoRegisterCallback UE::DerivedData::CookStats::RegisterCookStats(AddCookStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-941751"></a>

## GatherDerivedDataCacheSummaryStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 222 · prototype

```
void GatherDerivedDataCacheSummaryStats(FDerivedDataCacheSummaryStats & DDCSummaryStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-941752"></a>

## UE::DerivedData::FCachePutRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 230 · function

```
FCachePutResponse UE::DerivedData::FCachePutRequest::MakeResponse(const EStatus Status) const
```

AST · строки 230–235

```
232 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
233 Возвращает {Name, Record.GetKey(), ApplySkipPolicy(Record, Policy), UserData, Status}
234 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-941753"></a>

## UE::DerivedData::FCacheGetRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 237 · function

```
FCacheGetResponse UE::DerivedData::FCacheGetRequest::MakeResponse(const EStatus Status) const
```

AST · строки 237–240

```
239 Возвращает {Name, FCacheRecord(Key), UserData, Status}
```

<a id="sym-941754"></a>

## UE::DerivedData::FCachePutValueRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 242 · function

```
FCachePutValueResponse UE::DerivedData::FCachePutValueRequest::MakeResponse(const EStatus Status) const
```

AST · строки 242–247

```
244 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
245 Возвращает {Name, Key, ApplySkipPolicy(Value, Policy), UserData, Status}
246 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-941755"></a>

## UE::DerivedData::FCacheGetValueRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 249 · function

```
FCacheGetValueResponse UE::DerivedData::FCacheGetValueRequest::MakeResponse(const EStatus Status) const
```

AST · строки 249–252

```
251 Возвращает {Name, Key, {}, UserData, Status}
```

<a id="sym-941756"></a>

## UE::DerivedData::FCacheGetChunkRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 254 · function

```
FCacheGetChunkResponse UE::DerivedData::FCacheGetChunkRequest::MakeResponse(const EStatus Status) const
```

AST · строки 254–257

```
256 Возвращает {Name, Key, Id, RawOffset, 0, {}, {}, UserData, Status}
```

<a id="sym-941757"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::FLegacyFetchOrBuildTask

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 267 · function

```
UE::DerivedData::Private::FLegacyFetchOrBuildTask::FLegacyFetchOrBuildTask(FDerivedDataBackend * InBackend,FStringView InDebugContext,const TCHAR * InCacheKey,FDerivedDataPluginInterface * InDataDeriver,EPriority InPriority)
```

AST · строки 267–279

```
273 Инициализирует — : Backend(InBackend) , DebugContext(InDebugContext) , CacheKey(InCacheKey) , DataDeriver(InDataDeriver) , Owner(InPriority)
278 Пустое тело функции.
```

<a id="sym-941758"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::~FLegacyFetchOrBuildTask

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 281 · function

```
UE::DerivedData::Private::FLegacyFetchOrBuildTask::~FLegacyFetchOrBuildTask()
```

AST · строки 281–286

```
283 Вызывает Owner.Wait()
284 Операция — delete DataDeriver
285 Записывает в DataDeriver значение nullptr
```

<a id="sym-941759"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::StartAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 289 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::StartAsync()
```

AST · строки 289–293

```
291 Вызывает Backend->AddToAsyncCompletionCounter(1)
292 Вызывает BeginGet()
```

<a id="sym-941760"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::PollAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 296 · function

```
bool UE::DerivedData::Private::FLegacyFetchOrBuildTask::PollAsync() const
```

Возвращает результат Owner.Poll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Owner.Poll()
```

<a id="sym-941761"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::WaitAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 302 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::WaitAsync()
```

AST · строки 302–314

```
304 Вызывает Owner.Wait()
306 Если (bNeedsSyncBuild)
309   Объявляет — FRequestBarrier Barrier(Owner);
310   Вызывает ExecuteBuild(Status == EStatus::Ok ? EBuildMode::Verify : EBuildMode::Normal)
312   Вызывает Owner.Wait()
```

<a id="sym-941762"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::ExecuteSync

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 317 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::ExecuteSync()
```

AST · строки 317–321

```
319 Вызывает StartAsync()
320 Вызывает WaitAsync()
```

<a id="sym-941763"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetData

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 323 · function

```
TArray64<uint8> & UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetData()
```

Границы Ctags · строки 323–323

```
323 Возвращает Data
```

<a id="sym-941764"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetStatus

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 324 · function

```
EStatus UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetStatus() const
```

AST · строки 324–324

```
324 Возвращает Status
```

<a id="sym-941765"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetDataWasBuilt

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 325 · function

```
bool UE::DerivedData::Private::FLegacyFetchOrBuildTask::GetDataWasBuilt() const
```

AST · строки 325–325

```
325 Возвращает bDataWasBuilt
```

<a id="sym-941766"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginGet

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 331 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginGet()
```

AST с фрагментами · строки 331–385

```
333 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_Get)
334 Вызывает ContinueCounter.store(2, std::memory_order_relaxed)
336 Вызывает INC_DWORD_STAT(STAT_DDC_NumGets)
337 Вложенное определение — STAT(double ThisTime = 0);
371 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_SyncGetTime, Owner.GetPriority() == EPriority::Blocking ? (float)ThisTime : 0.0f)
373 Если (Owner.GetPriority() == EPriority::Blocking)
377   Вызывает Owner.Wait()
380 Если (ContinueCounter.fetch_sub(1, std::memory_order_acquire) == 1)
382   Объявляет — FRequestBarrier Barrier(Owner);
383   Вызывает EndGet(EBuildThread::Caller)
```

<a id="sym-941767"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginGet::__anon998c36660702

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 346 · function

```
UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginGet::__anon998c36660702(FLegacyCacheGetResponse&& Response)
```

Лямбда AST с фрагментами · строки 346–369

```
345 Захват лямбды — [this]
347 Объявляет — const uint64 RawSize = Response.Value.GetRawSize();
348 Если (Response.Status == EStatus::Ok && (RawSize == 0 || RawSize > MAX_int64))
350   Записывает в Response.Status значение EStatus::Error
352 Если (Response.Status == EStatus::Ok)
354   Объявляет — const FCompositeBuffer& RawData = Response.Value.GetRawData();
355   Вызывает Data.Reset(int64(RawSize))
356   Перебор — for (const FSharedBuffer& Segment : RawData.GetSegments())
358     Вызывает Data.Append(static_cast<const uint8*>(Segment.GetData()), int64(Segment.GetSize()))
360   Вызывает UE_CLOG(Data.Num() != int64(RawSize), LogDerivedDataCache, Display, TEXT("Copied %" INT64_FMT " bytes when %" INT64_FMT " bytes were expected for %s from '%s'"), Data.Num(), int64(RawSize), *CacheKey, *Response.Name)
364 Записывает в Status значение Response.Status
365 Если (ContinueCounter.fetch_sub(1, std::memory_order_release) == 1)
367   Вызывает EndGet(EBuildThread::Unknown)
```

<a id="sym-941768"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndGet

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 387 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndGet(EBuildThread BuildThread)
```

AST · строки 387–402

```
389 Если (Status == EStatus::Ok && GVerifyDDC && DataDeriver && DataDeriver->IsDeterministic())
391   Вызывает BeginBuild(EBuildMode::Verify, BuildThread)
393 Иначе
393   Если (Status == EStatus::Error && DataDeriver)
395     Записывает в bDataWasBuilt значение true
396     Вызывает BeginBuild(EBuildMode::Normal, BuildThread)
398   Иначе
400     Вызывает EndTask()
```

<a id="sym-941769"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginBuild

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 404 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginBuild(EBuildMode BuildMode,EBuildThread BuildThread)
```

AST · строки 404–418

```
406 Если (DataDeriver->IsBuildThreadsafe())
408   Вызывает Owner.LaunchTask(*DebugContext, [this, BuildMode] { ExecuteBuild(BuildMode); })
410 Иначе
410   Если (BuildThread == EBuildThread::Caller)
412     Вызывает ExecuteBuild(BuildMode)
414   Иначе
416     Записывает в bNeedsSyncBuild значение true
```

<a id="sym-941770"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginBuild::__anon998c36660802

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 408 · function

```
UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginBuild::__anon998c36660802
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — [this, BuildMode]
408 Вызывает ExecuteBuild(BuildMode)
```

<a id="sym-941771"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::ExecuteBuild

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 420 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::ExecuteBuild(EBuildMode BuildMode)
```

AST с фрагментами · строки 420–446

```
422 Если (Owner.IsCanceled())
424   Записывает в Status значение EStatus::Canceled
425   Вызывает EndTask()
426   Завершает вызов без значения
429 Объявляет — TArray64<uint8> BuildData;
432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_Build)
434 Вызывает INC_DWORD_STAT(STAT_DDC_NumBuilds)
435 Вложенное определение — STAT(double ThisTime = 0);
442 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_SyncBuildTime, Owner.GetPriority() == EPriority::Blocking || bNeedsSyncBuild ? (float)ThisTime : 0.0f)
445 Вызывает EndBuild(BuildMode, MoveTemp(BuildData))
```

<a id="sym-941772"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndBuild

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 448 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndBuild(EBuildMode BuildMode,TArray64<uint8> && BuildData)
```

AST с фрагментами · строки 448–487

```
450 Если (Status == EStatus::Ok && BuildMode == EBuildMode::Verify)
452   Объявляет — const bool bMatchesInSize = Data.Num() == BuildData.Num();
453   Объявляет — bool bDifferentMemory = !bMatchesInSize;
454   Объявляет — int64 DifferentOffset = 0;
455   Если (bMatchesInSize)
457     Цикл — for (int64 Index = 0, Count = Data.Num(); Index < Count; ++Index)
459       Если (Data[Index] != BuildData[Index])
461         Записывает в bDifferentMemory значение true
462         Записывает в DifferentOffset значение Index
463         Выходит из ближайшего цикла или switch — break;
468   Если (!bMatchesInSize || bDifferentMemory)
470     Объявляет — FString ErrMsg = FString::Printf(TEXT("There is a mismatch between the DDC data and the generated data for plugin (%s) for asset (%s). BytesInDDC:%" INT64_FMT ", BytesGenerated:%" INT64_FMT ", bDifferentMemory:%d, Offset:%" INT64_FMT), DataDeriver->GetPluginName(), *DataDeriver->GetDebugContextString(), Data.Num(), BuildData.Num(), bDifferentMemory, DifferentOffset);
472     Вызывает ensureMsgf(false, TEXT("%s"), *ErrMsg)
473     Вызывает UE_LOGF(LogDerivedDataCache, Error, "%ls", *ErrMsg)
477 Операция — delete DataDeriver
478 Записывает в DataDeriver значение nullptr
480 Если (Status == EStatus::Ok && BuildMode == EBuildMode::Normal)
482   Записывает в Data значение MoveTemp(BuildData)
483   Вызывает BeginAsyncPut()
486 Вызывает EndTask()
```

<a id="sym-941773"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginAsyncPut

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 489 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginAsyncPut()
```

AST с фрагментами · строки 489–508

```
491 Вызывает check(Data.Num())
493 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DDC_Put)
495 Вызывает INC_DWORD_STAT(STAT_DDC_NumPuts)
496 Вложенное определение — STAT(double ThisTime = 0);
507 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_PutTime, Owner.GetPriority() == EPriority::Blocking ? (float)ThisTime : 0.0f)
```

<a id="sym-941774"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginAsyncPut::__anon998c36660902

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 504 · function

```
UE::DerivedData::Private::FLegacyFetchOrBuildTask::BeginAsyncPut::__anon998c36660902(auto&&)
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — []
504 Пустое тело функции.
```

<a id="sym-941775"></a>

## UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndTask

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 510 · function

```
void UE::DerivedData::Private::FLegacyFetchOrBuildTask::EndTask()
```

AST · строки 510–517

```
512 Если (Status != EStatus::Ok)
514   Вызывает Data.Empty()
516 Вызывает Backend->AddToAsyncCompletionCounter(-1)
```

<a id="sym-941776"></a>

## UE::DerivedData::Private::FDerivedDataCache::FDerivedDataCache

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 541 · function

```
UE::DerivedData::Private::FDerivedDataCache::FDerivedDataCache()
```

AST · строки 541–549

```
542 Инициализирует — : CurrentHandle(19248)
544 Записывает в Backend значение FDerivedDataBackend::CreateStatic()
546 Записывает в GVerifyDDC значение FParse::Param(FCommandLine::Get(), TEXT("VerifyDDC"))
548 Вызывает UE_CLOGF(GVerifyDDC, LogDerivedDataCache, Display, "Items retrieved from the DDC will be verified (-VerifyDDC)")
```

<a id="sym-941777"></a>

## UE::DerivedData::Private::FDerivedDataCache::~FDerivedDataCache

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 552 · function

```
UE::DerivedData::Private::FDerivedDataCache::~FDerivedDataCache()
```

AST · строки 552–558

```
554 Вызывает WaitForQuiescence(true)
555 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
556 Вызывает PendingTasks.Empty()
557 Операция — delete Backend
```

<a id="sym-941778"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetSynchronous

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 560 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetSynchronous(FDerivedDataPluginInterface * DataDeriver,TArray<uint8> & OutData,bool * bDataWasBuilt)
```

AST · строки 560–574

```
562 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_GetSynchronous)
563 Вызывает check(DataDeriver)
564 Объявляет — FString CacheKey = FDerivedDataCache::BuildCacheKey(DataDeriver);
565 Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "GetSynchronous %ls from '%ls'", *CacheKey, *DataDeriver->GetDebugContextString())
566 Объявляет — FLegacyFetchOrBuildTask PendingTask(Backend, DataDeriver->GetDebugContextString(), *CacheKey, DataDeriver, EPriority::Blocking);
567 Вызывает PendingTask.ExecuteSync()
568 Записывает в OutData значение TArray<uint8>(MoveTemp(PendingTask.GetData()))
569 Если (bDataWasBuilt)
571   Записывает в *bDataWasBuilt значение PendingTask.GetDataWasBuilt()
573 Возвращает PendingTask.GetStatus() == EStatus::Ok
```

<a id="sym-941779"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetAsynchronous

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 576 · function

```
uint32 UE::DerivedData::Private::FDerivedDataCache::GetAsynchronous(FDerivedDataPluginInterface * DataDeriver)
```

AST · строки 576–590

```
578 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_GetAsynchronous)
579 Объявляет — const uint32 Handle = NextHandle();
580 Объявляет — FString CacheKey = FDerivedDataCache::BuildCacheKey(DataDeriver);
581 Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "GetAsynchronous %ls from '%ls', Handle %d", *CacheKey, *DataDeriver->GetDebugContextString(), Handle)
582 Объявляет — TUniquePtr<FLegacyFetchOrBuildTask> AsyncTask = MakeUnique<FLegacyFetchOrBuildTask>(Backend, DataDeriver->GetDebugContextString(), *CacheKey, DataDeriver, EPriority::Normal);
583 Объявляет — FLegacyFetchOrBuildTask* LocalAsyncTask = AsyncTask.Get();
584 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
585 Вызывает check(!PendingTasks.Contains(Handle))
586 Вызывает PendingTasks.Add(Handle, MoveTemp(AsyncTask))
587 Вызывает LocalAsyncTask->StartAsync()
588 Вызывает check(Handle != 0)
589 Возвращает Handle
```

<a id="sym-941780"></a>

## UE::DerivedData::Private::FDerivedDataCache::PollAsynchronousCompletion

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 592 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::PollAsynchronousCompletion(uint32 Handle)
```

AST · строки 592–605

```
594 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_PollAsynchronousCompletion)
595 Объявляет — FLegacyFetchOrBuildTask* AsyncTask = nullptr;
597 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
598 Если (TUniquePtr<FLegacyFetchOrBuildTask>* LocalAsyncTask = PendingTasks.Find(Handle))
600   Записывает в AsyncTask значение LocalAsyncTask->Get()
603 Вызывает check(AsyncTask)
604 Возвращает AsyncTask->PollAsync()
```

<a id="sym-941781"></a>

## UE::DerivedData::Private::FDerivedDataCache::WaitAsynchronousCompletion

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 607 · function

```
void UE::DerivedData::Private::FDerivedDataCache::WaitAsynchronousCompletion(uint32 Handle)
```

AST с фрагментами · строки 607–626

```
609 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_WaitAsynchronousCompletion)
610 Вложенное определение — STAT(double ThisTime = 0);
625 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_ASyncWaitTime,(float)ThisTime)
```

<a id="sym-941782"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResultsByHandle

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 629 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResultsByHandle(uint32 Handle,DataType & OutData,bool * bOutDataWasBuilt)
```

AST · строки 629–653

```
631 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_GetAsynchronousResults)
632 Объявляет — TUniquePtr<FLegacyFetchOrBuildTask> AsyncTask;
634 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
635 Вызывает PendingTasks.RemoveAndCopyValue(Handle, AsyncTask)
637 Вызывает check(AsyncTask)
638 Объявляет — const bool bDataWasBuilt = AsyncTask->GetDataWasBuilt();
639 Если (bOutDataWasBuilt)
641   Записывает в *bOutDataWasBuilt значение bDataWasBuilt
643 Если (AsyncTask->GetStatus() != EStatus::Ok)
645   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "GetAsynchronousResults, bDataWasBuilt: %d, Handle %d, FAILED", (int32)bDataWasBuilt, Handle)
646   Возвращает false
649 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "GetAsynchronousResults, bDataWasBuilt: %d, Handle %d, SUCCESS", (int32)bDataWasBuilt, Handle)
650 Записывает в OutData значение DataType(MoveTemp(AsyncTask->GetData()))
651 Вызывает check(OutData.Num())
652 Возвращает true
```

<a id="sym-941783"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResults

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 655 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResults(uint32 Handle,TArray<uint8> & OutData,bool * bOutDataWasBuilt)
```

Возвращает результат GetAsynchronousResultsByHandle с аргументами Handle, OutData, bOutDataWasBuilt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает GetAsynchronousResultsByHandle(Handle, OutData, bOutDataWasBuilt)
```

<a id="sym-941784"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResults

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 660 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetAsynchronousResults(uint32 Handle,TArray64<uint8> & OutData,bool * bOutDataWasBuilt)
```

Возвращает результат GetAsynchronousResultsByHandle с аргументами Handle, OutData, bOutDataWasBuilt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает GetAsynchronousResultsByHandle(Handle, OutData, bOutDataWasBuilt)
```

<a id="sym-941785"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetSynchronousByKey

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 666 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetSynchronousByKey(const TCHAR * CacheKey,DataType & OutData,FStringView DebugContext)
```

AST · строки 666–674

```
668 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_GetSynchronous_Data)
669 Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "GetSynchronous %ls from '%.*ls'", CacheKey, DebugContext.Len(), DebugContext.GetData())
670 Объявляет — FLegacyFetchOrBuildTask PendingTask(Backend, DebugContext, CacheKey, nullptr, EPriority::Blocking);
671 Вызывает PendingTask.ExecuteSync()
672 Записывает в OutData значение DataType(MoveTemp(PendingTask.GetData()))
673 Возвращает PendingTask.GetStatus() == EStatus::Ok
```

<a id="sym-941786"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetSynchronous

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 676 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetSynchronous(const TCHAR * CacheKey,TArray<uint8> & OutData,FStringView DebugContext)
```

Возвращает результат GetSynchronousByKey с аргументами CacheKey, OutData, DebugContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает GetSynchronousByKey(CacheKey, OutData, DebugContext)
```

<a id="sym-941787"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetSynchronous

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 681 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetSynchronous(const TCHAR * CacheKey,TArray64<uint8> & OutData,FStringView DebugContext)
```

Возвращает результат GetSynchronousByKey с аргументами CacheKey, OutData, DebugContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает GetSynchronousByKey(CacheKey, OutData, DebugContext)
```

<a id="sym-941788"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetAsynchronous

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 686 · function

```
uint32 UE::DerivedData::Private::FDerivedDataCache::GetAsynchronous(const TCHAR * CacheKey,FStringView DebugContext)
```

AST · строки 686–699

```
688 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_GetAsynchronous_Handle)
689 Объявляет — const uint32 Handle = NextHandle();
690 Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "GetAsynchronous %ls from '%.*ls', Handle %d", CacheKey, DebugContext.Len(), DebugContext.GetData(), Handle)
691 Объявляет — TUniquePtr<FLegacyFetchOrBuildTask> AsyncTask = MakeUnique<FLegacyFetchOrBuildTask>(Backend, DebugContext, CacheKey, nullptr, EPriority::Normal);
692 Объявляет — FLegacyFetchOrBuildTask* LocalAsyncTask = AsyncTask.Get();
693 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
694 Вызывает check(!PendingTasks.Contains(Handle))
695 Вызывает PendingTasks.Add(Handle, MoveTemp(AsyncTask))
696 Вызывает LocalAsyncTask->StartAsync()
697 Вызывает check(Handle != 0)
698 Возвращает Handle
```

<a id="sym-941789"></a>

## UE::DerivedData::Private::FDerivedDataCache::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 701 · function

```
void UE::DerivedData::Private::FDerivedDataCache::Put(const TCHAR * CacheKey,TArrayView64<const uint8> Data,FStringView DebugContext,bool bPutEvenIfExists=false)
```

AST с фрагментами · строки 701–718

```
703 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_Put)
704 Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "Put %ls from '%.*ls'", CacheKey, DebugContext.Len(), DebugContext.GetData())
705 Вложенное определение — STAT(double ThisTime = 0);
716 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_PutTime,(float)ThisTime)
717 Вызывает INC_DWORD_STAT(STAT_DDC_NumPuts)
```

<a id="sym-941790"></a>

## UE::DerivedData::Private::FDerivedDataCache::Put::__anon998c36660a02

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 713 · function

```
UE::DerivedData::Private::FDerivedDataCache::Put::__anon998c36660a02(auto&&)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — []
713 Пустое тело функции.
```

<a id="sym-941791"></a>

## UE::DerivedData::Private::FDerivedDataCache::MarkTransient

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 720 · function

```
void UE::DerivedData::Private::FDerivedDataCache::MarkTransient(const TCHAR * CacheKey)
```

AST · строки 720–730

```
722 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_MarkTransient)
723 Объявляет — FLegacyCacheDeleteRequest LegacyRequest;
724 Записывает в LegacyRequest.Key значение FLegacyCacheKey(CacheKey)
725 Записывает в LegacyRequest.Name значение LegacyRequest.Key.GetFullKey()
726 Записывает в LegacyRequest.bTransient значение true
727 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
728 Вызывает Backend->GetRoot().LegacyDelete({LegacyRequest}, BlockingOwner, [](auto&&){})
729 Вызывает BlockingOwner.Wait()
```

<a id="sym-941792"></a>

## UE::DerivedData::Private::FDerivedDataCache::MarkTransient::__anon998c36660b02

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 728 · function

```
UE::DerivedData::Private::FDerivedDataCache::MarkTransient::__anon998c36660b02(auto&&)
```

Лямбда AST · строки 728–728

```
728 Захват лямбды — []
728 Пустое тело функции.
```

<a id="sym-941793"></a>

## UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExists

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 732 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExists(const TCHAR * CacheKey)
```

AST с фрагментами · строки 732–751

```
734 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_CachedDataProbablyExists)
735 Объявляет — bool bResult;
736 Вызывает INC_DWORD_STAT(STAT_DDC_NumExist)
737 Вложенное определение — STAT(double ThisTime = 0);
749 Вызывает INC_FLOAT_STAT_BY(STAT_DDC_ExistTime, (float)ThisTime)
750 Возвращает bResult
```

<a id="sym-941794"></a>

## UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExists::__anon998c36660c02

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 746 · function

```
UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExists::__anon998c36660c02(FLegacyCacheGetResponse&& Response)
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [&bResult]
746 Записывает в bResult значение Response.Status == EStatus::Ok
```

<a id="sym-941795"></a>

## UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExistsBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 753 · function

```
TBitArray<> UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExistsBatch(TConstArrayView<FString> CacheKeys)
```

AST с фрагментами · строки 753–788

```
755 Объявляет — FMutex ResultMutex;
756 Объявляет — TBitArray<> Result(false, CacheKeys.Num());
757 Если (!CacheKeys.IsEmpty())
759   Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_CachedDataProbablyExistsBatch)
760   Вызывает INC_DWORD_STAT(STAT_DDC_NumExist)
761   Вложенное определение — STAT(double ThisTime = 0);
785   Вызывает INC_FLOAT_STAT_BY(STAT_DDC_ExistTime, (float)ThisTime)
787 Возвращает Result
```

<a id="sym-941796"></a>

## UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExistsBatch::__anon998c36660d02

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 778 · function

```
UE::DerivedData::Private::FDerivedDataCache::CachedDataProbablyExistsBatch::__anon998c36660d02(FLegacyCacheGetResponse&& Response)
```

Лямбда AST · строки 778–782

```
777 Захват лямбды — [&Result, &ResultMutex]
780 Объявляет — TUniqueLock Lock(ResultMutex);
781 Записывает в Result[int32(Response.UserData)] значение Response.Status == EStatus::Ok
```

<a id="sym-941797"></a>

## UE::DerivedData::Private::FDerivedDataCache::AllCachedDataProbablyExists

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 790 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::AllCachedDataProbablyExists(TConstArrayView<FString> CacheKeys)
```

AST · строки 790–793

```
792 Возвращает CacheKeys.Num() == 0 || CachedDataProbablyExistsBatch(CacheKeys).CountSetBits() == CacheKeys.Num()
```

<a id="sym-941798"></a>

## UE::DerivedData::Private::FDerivedDataCache::TryToPrefetch

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 795 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::TryToPrefetch(TConstArrayView<FString> CacheKeys,FStringView DebugContext)
```

AST · строки 795–828

```
797 Если (!CacheKeys.IsEmpty())
799   Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_TryToPrefetch)
800   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "TryToPrefetch %d keys including %ls from '%.*ls'", CacheKeys.Num(), *CacheKeys[0], DebugContext.Len(), DebugContext.GetData())
802   Объявляет — TArray<FLegacyCacheGetRequest, TInlineAllocator<8>> LegacyRequests;
803   Объявляет — int32 Index = 0;
804   Объявляет — const FSharedString Name = DebugContext;
805   Перебор — for (const FString& CacheKey : CacheKeys)
807     Объявляет — FLegacyCacheGetRequest& LegacyRequest = LegacyRequests.AddDefaulted_GetRef();
808     Записывает в LegacyRequest.Name значение Name
809     Записывает в LegacyRequest.Key значение FLegacyCacheKey(CacheKey)
810     Записывает в LegacyRequest.Policy значение ECachePolicy::Default | ECachePolicy::SkipData
811     Записывает в LegacyRequest.UserData значение uint64(Index)
812     Операция — ++Index
814   Объявляет — std::atomic<bool> bOk = true;
815   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
816   Вызывает Backend->GetRoot().LegacyGet(LegacyRequests, BlockingOwner, [&bOk](FLegacyCacheGetResponse&& Response) { if (Response.Status != EStatus::Ok) { bOk.store(false, std::memory_order_relaxed); } })
824   Вызывает BlockingOwner.Wait()
825   Возвращает bOk.load(std::memory_order_relaxed)
827 Возвращает true
```

<a id="sym-941799"></a>

## UE::DerivedData::Private::FDerivedDataCache::TryToPrefetch::__anon998c36660e02

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 818 · function

```
UE::DerivedData::Private::FDerivedDataCache::TryToPrefetch::__anon998c36660e02(FLegacyCacheGetResponse&& Response)
```

Лямбда AST · строки 818–823

```
817 Захват лямбды — [&bOk]
819 Если (Response.Status != EStatus::Ok)
821   Вызывает bOk.store(false, std::memory_order_relaxed)
```

<a id="sym-941800"></a>

## UE::DerivedData::Private::FDerivedDataCache::AddToAsyncCompletionCounter

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 830 · function

```
void UE::DerivedData::Private::FDerivedDataCache::AddToAsyncCompletionCounter(int32 Addend)
```

Передаёт управление Backend->AddToAsyncCompletionCounter с аргументами Addend. Сам вызов записан как отдельная инструкция.

AST · строки 830–833

```
832 Вызывает Backend->AddToAsyncCompletionCounter(Addend)
```

<a id="sym-941801"></a>

## UE::DerivedData::Private::FDerivedDataCache::AnyAsyncRequestsRemaining

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 835 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::AnyAsyncRequestsRemaining() const
```

Возвращает результат Backend->AnyAsyncRequestsRemaining без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает Backend->AnyAsyncRequestsRemaining()
```

<a id="sym-941802"></a>

## UE::DerivedData::Private::FDerivedDataCache::WaitForQuiescence

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 840 · function

```
void UE::DerivedData::Private::FDerivedDataCache::WaitForQuiescence(bool bShutdown)
```

AST · строки 840–844

```
842 Вызывает DDC_SCOPE_CYCLE_COUNTER(DDC_WaitForQuiescence)
843 Вызывает Backend->WaitForQuiescence(bShutdown)
```

<a id="sym-941803"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetUsingSharedDDC

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 847 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::GetUsingSharedDDC() const
```

Возвращает результат Backend->GetUsingSharedDDC без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает Backend->GetUsingSharedDDC()
```

<a id="sym-941804"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 852 · function

```
const TCHAR * UE::DerivedData::Private::FDerivedDataCache::GetGraphName() const
```

Возвращает результат Backend->GetGraphName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает Backend->GetGraphName()
```

<a id="sym-941805"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetDefaultGraphName

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 857 · function

```
const TCHAR * UE::DerivedData::Private::FDerivedDataCache::GetDefaultGraphName() const
```

Возвращает результат Backend->GetDefaultGraphName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает Backend->GetDefaultGraphName()
```

<a id="sym-941806"></a>

## UE::DerivedData::Private::FDerivedDataCache::IsFinished

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 862 · function

```
bool UE::DerivedData::Private::FDerivedDataCache::IsFinished() const
```

AST · строки 862–865

```
864 Возвращает Backend->GetMaintainer().IsIdle()
```

<a id="sym-941807"></a>

## UE::DerivedData::Private::FDerivedDataCache::WaitBetweenDeletes

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 867 · function

```
void UE::DerivedData::Private::FDerivedDataCache::WaitBetweenDeletes(bool bWait)
```

AST · строки 867–873

```
869 Если (!bWait)
871   Вызывает Backend->GetMaintainer().BoostPriority()
```

<a id="sym-941808"></a>

## UE::DerivedData::Private::FDerivedDataCache::GatherUsageStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 875 · function

```
void UE::DerivedData::Private::FDerivedDataCache::GatherUsageStats(TMap<FString,FDerivedDataCacheUsageStats> & UsageStats)
```

AST · строки 875–878

```
877 Вызывает GatherUsageStats()->GatherLegacyUsageStats(UsageStats, TEXT(" 0"))
```

<a id="sym-941809"></a>

## UE::DerivedData::Private::FDerivedDataCache::GatherUsageStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 881 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<FDerivedDataCacheStatsNode> UE::DerivedData::Private::FDerivedDataCache::GatherUsageStats() const
```

Возвращает результат Backend->GatherUsageStats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает Backend->GatherUsageStats()
```

<a id="sym-941810"></a>

## UE::DerivedData::Private::FDerivedDataCache::GatherResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 887 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::DerivedData::Private::FDerivedDataCache::GatherResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats) const
```

Передаёт управление Backend->GatherResourceStats с аргументами DDCResourceStats. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает Backend->GatherResourceStats(DDCResourceStats)
```

<a id="sym-941811"></a>

## UE::DerivedData::Private::FDerivedDataCache::GatherSummaryStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 892 · function

```
void UE::DerivedData::Private::FDerivedDataCache::GatherSummaryStats(FDerivedDataCacheSummaryStats & DDCSummaryStats) const
```

Передаёт управление GatherDerivedDataCacheSummaryStats с аргументами DDCSummaryStats. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает GatherDerivedDataCacheSummaryStats(DDCSummaryStats)
```

<a id="sym-941812"></a>

## UE::DerivedData::Private::FDerivedDataCache::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 897 · function

```
void UE::DerivedData::Private::FDerivedDataCache::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

Передаёт управление Backend->GatherVerificationStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает Backend->GatherVerificationStats(OutStats)
```

<a id="sym-941813"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetDDCNotificationEvent

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 904 · function

```
FOnDDCNotification & UE::DerivedData::Private::FDerivedDataCache::GetDDCNotificationEvent()
```

Границы Ctags · строки 904–907

```
906 Возвращает DDCNotificationEvent
```

<a id="sym-941814"></a>

## UE::DerivedData::Private::FDerivedDataCache::GetCache

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 910 · function

```
ICache * UE::DerivedData::Private::FDerivedDataCache::GetCache() const
```

AST · строки 910–913

```
912 Возвращает Backend
```

<a id="sym-941815"></a>

## UE::DerivedData::Private::FDerivedDataCache::NextHandle

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 916 · function

```
uint32 UE::DerivedData::Private::FDerivedDataCache::NextHandle()
```

AST · строки 916–919

```
918 Возвращает (uint32)CurrentHandle.Increment()
```

<a id="sym-941816"></a>

## UE::DerivedData::Private::FDerivedDataCache::BuildCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 929 · function

```
FString UE::DerivedData::Private::FDerivedDataCache::BuildCacheKey(FDerivedDataPluginInterface * DataDeriver)
```

AST · строки 929–933

```
931 Объявляет — FString Result = FDerivedDataCacheInterface::BuildCacheKey(DataDeriver->GetPluginName(), DataDeriver->GetVersionString(), *DataDeriver->GetPluginSpecificCacheKeySuffix());
932 Возвращает Result
```

<a id="sym-941817"></a>

## UE::DerivedData::Private::CreateCache

Source/Developer/DerivedDataCache/Private/DerivedDataCache.cpp, строка 949 · function

```
void UE::DerivedData::Private::CreateCache(ICache * & OutCache,FDerivedDataCacheInterface * & OutLegacyCache)
```

AST · строки 949–955

```
951 Вызывает LLM_SCOPE_BYTAG(DerivedDataCache)
952 Объявляет — FDerivedDataCache* Cache = new FDerivedDataCache;
953 Записывает в OutCache значение Cache->GetCache()
954 Записывает в OutLegacyCache значение Cache
```

<a id="sym-941818"></a>

## UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 27 · prototype

```
UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner(FUtf8StringView Bucket)
```

[Разбор связанной реализации](symbols-0942.md#sym-941825)

<a id="sym-941819"></a>

## UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 28 · prototype

```
UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner(FCacheBucketOwner && Bucket)
```

[Разбор связанной реализации](symbols-0942.md#sym-941826)

<a id="sym-941820"></a>

## UE::DerivedData::Private::FCacheBucketOwner::~FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 29 · prototype

```
UE::DerivedData::Private::FCacheBucketOwner::~FCacheBucketOwner()
```

[Разбор связанной реализации](symbols-0942.md#sym-941827)

<a id="sym-941821"></a>

## UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 31 · prototype

```
UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner(const FCacheBucketOwner &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-941822"></a>

## UE::DerivedData::Private::FCacheBucketOwner::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 32 · prototype

```
FCacheBucketOwner & UE::DerivedData::Private::FCacheBucketOwner::operator =(const FCacheBucketOwner &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-941823"></a>

## UE::DerivedData::Private::FCacheBucketOwner::operator ==

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 35 · function

```
bool UE::DerivedData::Private::FCacheBucketOwner::operator ==(const FCacheBucketOwner & Other) const
```

AST · строки 35–35

```
35 Возвращает FCacheBucket::operator==(Other)
```

<a id="sym-941824"></a>

## UE::DerivedData::Private::FCacheBucketOwner::operator ==

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 36 · function

```
bool UE::DerivedData::Private::FCacheBucketOwner::operator ==(FUtf8StringView Bucket) const
```

AST · строки 36–36

```
36 Возвращает ToString() == Bucket
```

<a id="sym-941825"></a>

## UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 39 · function

```
UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner(FUtf8StringView Bucket)
```

AST · строки 39–56

```
41 Вызывает checkf(FCacheBucket::IsValidName(Bucket), TEXT("A cache bucket name must be alphanumeric, non-empty, and contain at most %d code units. Name: '%s'"), FCacheBucket::MaxNameLen, *WriteToString<256>(Bucket))
45 Операция — static_assert(sizeof(ANSICHAR) == sizeof(UTF8CHAR));
46 Объявляет — const int32 BucketLen = Bucket.Len();
47 Объявляет — const int32 PrefixSize = FMath::DivideAndRoundUp<int32>(1, sizeof(ANSICHAR));
48 Объявляет — UTF8CHAR* Buffer = new UTF8CHAR[PrefixSize + BucketLen + 1];
49 Обновляет Buffer операцией += с PrefixSize
50 Записывает в Name значение reinterpret_cast<ANSICHAR*>(Buffer)
52 Записывает в reinterpret_cast<uint8*>(Buffer)[LengthOffset] значение static_cast<uint8>(BucketLen)
53 Вызывает Bucket.CopyString(Buffer, BucketLen)
54 Обновляет Buffer операцией += с BucketLen
55 Записывает в *Buffer значение UTF8CHAR('\0')
```

<a id="sym-941826"></a>

## UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 58 · function

```
UE::DerivedData::Private::FCacheBucketOwner::FCacheBucketOwner(FCacheBucketOwner && Bucket)
```

AST · строки 58–62

```
59 Инициализирует — : FCacheBucket(Bucket)
61 Вызывает Bucket.Reset()
```

<a id="sym-941827"></a>

## UE::DerivedData::Private::FCacheBucketOwner::~FCacheBucketOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 64 · function

```
UE::DerivedData::Private::FCacheBucketOwner::~FCacheBucketOwner()
```

AST с фрагментами · строки 64–71

```
66 Если (Name)
68   Объявляет — const int32 PrefixSize = FMath::DivideAndRoundUp<int32>(1, sizeof(ANSICHAR));
69   Фрагмент с неоднозначным синтаксисом — delete[] (Name - PrefixSize)
69   Операция — ;
```

<a id="sym-941828"></a>

## UE::DerivedData::Private::FCacheBucketOwnerKeyFuncs::GetKeyHash

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 75 · function

```
uint32 UE::DerivedData::Private::FCacheBucketOwnerKeyFuncs::GetKeyHash(const FUtf8StringView Key)
```

AST · строки 75–86

```
77 Объявляет — const int32 Len = Key.Len();
78 Вызывает check(Len <= FCacheBucket::MaxNameLen)
79 Объявляет — UTF8CHAR LowerKey[FCacheBucket::MaxNameLen];
80 Объявляет — UTF8CHAR* LowerKeyIt = LowerKey;
81 Перебор — for (const UTF8CHAR& Char : Key)
83   Записывает в *LowerKeyIt++ значение TChar<UTF8CHAR>::ToLower(Char)
85 Возвращает uint32(FXxHash64::HashBuffer(LowerKey, Len).Hash)
```

<a id="sym-941829"></a>

## UE::DerivedData::Private::FCacheBucketOwnerKeyFuncs::GetKeyHash

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 88 · function

```
uint32 UE::DerivedData::Private::FCacheBucketOwnerKeyFuncs::GetKeyHash(const FCacheBucketOwner & Key)
```

AST · строки 88–91

```
90 Возвращает GetKeyHash(Key.ToString())
```

<a id="sym-941830"></a>

## UE::DerivedData::Private::FCacheBuckets::FindOrAdd

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 98 · prototype

```
FCacheBucket UE::DerivedData::Private::FCacheBuckets::FindOrAdd(TStringView<CharType> Name)
```

[Разбор связанной реализации](symbols-0942.md#sym-941833)

<a id="sym-941831"></a>

## UE::DerivedData::Private::FCacheBuckets::GetDisplayName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 100 · prototype

```
void UE::DerivedData::Private::FCacheBuckets::GetDisplayName(FCacheBucket Bucket,FStringBuilderBase & OutDisplayName)
```

[Разбор связанной реализации](symbols-0942.md#sym-941834)

<a id="sym-941832"></a>

## UE::DerivedData::Private::FCacheBuckets::SetDisplayName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 101 · prototype

```
void UE::DerivedData::Private::FCacheBuckets::SetDisplayName(FCacheBucket Bucket,FStringView DisplayName)
```

[Разбор связанной реализации](symbols-0942.md#sym-941835)

<a id="sym-941833"></a>

## UE::DerivedData::Private::FCacheBuckets::FindOrAdd

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 110 · function

```
FCacheBucket UE::DerivedData::Private::FCacheBuckets::FindOrAdd(const TStringView<CharType> Name)
```

AST · строки 110–129

```
112 Объявляет — const auto NameCast = StringCast<UTF8CHAR, FCacheBucket::MaxNameLen + 1>(Name.GetData(), Name.Len());
113 Объявляет — const FUtf8StringView NameView = NameCast;
114 Объявляет — uint32 Hash = 0;
116 Если (NameView.Len() <= FCacheBucket::MaxNameLen)
118   Записывает в Hash значение FCacheBucketOwnerKeyFuncs::GetKeyHash(NameView)
119   Объявляет — TSharedLock ReadLock(Mutex);
120   Если (const FCacheBucketOwner* Bucket = Buckets.FindByHash(Hash, NameView))
122     Возвращает *Bucket
126 Объявляет — FCacheBucketOwner LocalBucket(NameView);
127 Объявляет — TUniqueLock WriteLock(Mutex);
128 Возвращает Buckets.FindOrAddByHash(Hash, MoveTemp(LocalBucket))
```

<a id="sym-941834"></a>

## UE::DerivedData::Private::FCacheBuckets::GetDisplayName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 131 · function

```
void UE::DerivedData::Private::FCacheBuckets::GetDisplayName(FCacheBucket Bucket,FStringBuilderBase & OutDisplayName)
```

AST · строки 131–144

```
133 Если (TSharedLock ReadLock(Mutex); const FString* DisplayName = DisplayNames.Find(Bucket))
135   Операция — OutDisplayName << *DisplayName
136   Завершает вызов без значения
138 Объявляет — FAnsiStringView BucketName = Bucket.ToString();
139 Если (BucketName.StartsWith(ANSITEXTVIEW("Legacy")))
141   Вызывает BucketName.RightChopInline(TEXTVIEW("Legacy").Len())
143 Операция — OutDisplayName << BucketName
```

<a id="sym-941835"></a>

## UE::DerivedData::Private::FCacheBuckets::SetDisplayName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 146 · function

```
void UE::DerivedData::Private::FCacheBuckets::SetDisplayName(FCacheBucket Bucket,FStringView DisplayName)
```

AST · строки 146–158

```
148 Если (TSharedLock ReadLock(Mutex); const FString* ExistingDisplayName = DisplayNames.Find(Bucket))
150   Если (*ExistingDisplayName == DisplayName)
152     Завершает вызов без значения
156 Объявляет — TUniqueLock WriteLock(Mutex);
157 Вызывает DisplayNames.Emplace(Bucket, DisplayName)
```

<a id="sym-941836"></a>

## UE::DerivedData::Private::GetCacheBuckets

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 160 · function

```
FCacheBuckets & UE::DerivedData::Private::GetCacheBuckets()
```

Границы Ctags · строки 160–164

```
162 Объявляет — static FCacheBuckets Buckets;
163 Возвращает Buckets
```

<a id="sym-941837"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 171 · function

```
UE::DerivedData::FCacheBucket::FCacheBucket(FUtf8StringView InName)
```

AST · строки 171–174

```
172 Инициализирует — : FCacheBucket(Private::GetCacheBuckets().FindOrAdd(InName))
173 Пустое тело функции.
```

<a id="sym-941838"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 176 · function

```
UE::DerivedData::FCacheBucket::FCacheBucket(FWideStringView InName)
```

AST · строки 176–179

```
177 Инициализирует — : FCacheBucket(Private::GetCacheBuckets().FindOrAdd(InName))
178 Пустое тело функции.
```

<a id="sym-941839"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 181 · function

```
UE::DerivedData::FCacheBucket::FCacheBucket(FUtf8StringView Name,FStringView DisplayName)
```

AST · строки 181–188

```
182 Инициализирует — : FCacheBucket(Name)
184 Если (!DisplayName.IsEmpty())
186   Вызывает Private::GetCacheBuckets().SetDisplayName(*this, DisplayName)
```

<a id="sym-941840"></a>

## UE::DerivedData::FCacheBucket::FCacheBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 190 · function

```
UE::DerivedData::FCacheBucket::FCacheBucket(FWideStringView Name,FStringView DisplayName)
```

AST · строки 190–197

```
191 Инициализирует — : FCacheBucket(Name)
193 Если (!DisplayName.IsEmpty())
195   Вызывает Private::GetCacheBuckets().SetDisplayName(*this, DisplayName)
```

<a id="sym-941841"></a>

## UE::DerivedData::FCacheBucket::ToDisplayName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 199 · function

```
void UE::DerivedData::FCacheBucket::ToDisplayName(FStringBuilderBase & OutDisplayName) const
```

AST · строки 199–202

```
201 Вызывает Private::GetCacheBuckets().GetDisplayName(*this, OutDisplayName)
```

<a id="sym-941842"></a>

## UE::DerivedData::TryLexKeyFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 205 · function

```
bool UE::DerivedData::TryLexKeyFromString(FCacheKey & OutKey,TStringView<CharType> String)
```

AST · строки 205–210

```
207 Объявляет — TStringView<CharType> Bucket, Hash;
208 Возвращает String::SplitFirstChar(String, '/', Bucket, Hash) && TryLexFromString(OutKey.Bucket, Bucket) && TryLexFromString(OutKey.Hash, Hash)
```

<a id="sym-941843"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 212 · function

```
bool UE::DerivedData::TryLexFromString(FCacheKey & OutKey,FAnsiStringView String)
```

Возвращает результат TryLexKeyFromString с аргументами OutKey, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает TryLexKeyFromString(OutKey, String)
```

<a id="sym-941844"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 217 · function

```
bool UE::DerivedData::TryLexFromString(FCacheKey & OutKey,FWideStringView String)
```

Возвращает результат TryLexKeyFromString с аргументами OutKey, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает TryLexKeyFromString(OutKey, String)
```

<a id="sym-941845"></a>

## UE::DerivedData::SerializeForLog

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 222 · function

```
void UE::DerivedData::SerializeForLog(FCbWriter & Writer,const FCacheKey & Key)
```

AST · строки 222–225

```
224 Вызывает Writer.AddString(WriteToString<96>(Key))
```

<a id="sym-941846"></a>

## UE::DerivedData::ConvertLegacyCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 227 · function

```
FCacheKey UE::DerivedData::ConvertLegacyCacheKey(const FStringView Key)
```

AST · строки 227–238

```
229 Объявляет — FTCHARToUTF8 Utf8Key(Key);
230 Объявляет — TUtf8StringBuilder<64> Utf8Bucket;
231 Операция — Utf8Bucket << ANSITEXTVIEW("Legacy")
232 Если (const int32 BucketEnd = String::FindFirstChar(Utf8Key, '_'); BucketEnd != INDEX_NONE)
234   Операция — Utf8Bucket << FUtf8StringView(Utf8Key).Left(BucketEnd)
236 Объявляет — const FCacheBucket Bucket(Utf8Bucket);
237 Возвращает {Bucket, FIoHash::HashBuffer(MakeMemoryView(Utf8Key))}
```

<a id="sym-941847"></a>

## UE::DerivedData::BuildLegacyCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 240 · function

```
FCacheKey UE::DerivedData::BuildLegacyCacheKey(FStringView PluginName,FStringView VersionString,FStringView PluginSpecificCacheKeySuffix)
```

AST · строки 240–269

```
242 Объявляет — const auto AppendSanitized = [](FStringBuilderBase& Out, FStringView In) { constexpr FAsciiSet ValidChars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_$"; for (;;) { FStringView ValidPrefix = FAsciiSet::FindPrefixWith(In, ValidChars); Out.Append(ValidPrefix); In.RemovePrefix(ValidPrefix.Len()); if (In.IsEmpty()) { break; } Out.Appendf(TEXT("$%x"), uint32(In.GetData()[0])); In.RemovePrefix(1); } };
261 Объявляет — TStringBuilder<1024> Out;
262 Вызывает Out.Reserve(PluginName.Len() + 1 + VersionString.Len() + 1 + PluginSpecificCacheKeySuffix.Len())
263 Вызывает AppendSanitized(Out, PluginName)
264 Вызывает Out.AppendChar(TEXT('_'))
265 Вызывает AppendSanitized(Out, VersionString)
266 Вызывает Out.AppendChar(TEXT('_'))
267 Вызывает AppendSanitized(Out, PluginSpecificCacheKeySuffix)
268 Возвращает ConvertLegacyCacheKey(Out)
```

<a id="sym-941848"></a>

## UE::DerivedData::BuildLegacyCacheKey::__anon9963f74f0102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKey.cpp, строка 243 · function

```
UE::DerivedData::BuildLegacyCacheKey::__anon9963f74f0102(FStringBuilderBase& Out, FStringView In)
```

Лямбда AST · строки 243–259

```
242 Захват лямбды — []
244 Объявляет — constexpr FAsciiSet ValidChars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_$";
245 Цикл — for (;;)
247   Объявляет — FStringView ValidPrefix = FAsciiSet::FindPrefixWith(In, ValidChars);
248   Вызывает Out.Append(ValidPrefix)
249   Вызывает In.RemovePrefix(ValidPrefix.Len())
251   Если (In.IsEmpty())
253     Выходит из ближайшего цикла или switch — break;
256   Вызывает Out.Appendf(TEXT("$%x"), uint32(In.GetData()[0]))
257   Вызывает In.RemovePrefix(1)
```

<a id="sym-941849"></a>

## UE::DerivedData::Private::FCacheKeyFilterState::ApplySalt

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 35 · function

```
uint32 UE::DerivedData::Private::FCacheKeyFilterState::ApplySalt(const uint32 Hash) const
```

AST · строки 35–38

```
37 Возвращает Hash * Salt
```

<a id="sym-941850"></a>

## UE::DerivedData::Private::FCacheKeyFilterState::ConvertMatchRate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 40 · function

```
uint32 UE::DerivedData::Private::FCacheKeyFilterState::ConvertMatchRate(const double Rate)
```

Возвращает результат uint32 с аргументами 0.01 * Rate * MAX_uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает uint32(0.01 * Rate * MAX_uint32)
```

<a id="sym-941851"></a>

## UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 45 · prototype

```
bool UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate(const FStringView TypeConfig,FTypeRate & OutTypeRate)
```

[Разбор связанной реализации](symbols-0942.md#sym-941852)

<a id="sym-941852"></a>

## UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 48 · function

```
bool UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate(const FStringView TypeConfig,FTypeRate & OutTypeRate)
```

Границы Ctags · строки 48–69

```
50 Объявляет — FStringView TypeView;
51 Объявляет — FStringView RateView = TEXTVIEW("100");
53 Вызывает String::ParseTokens(TypeConfig, TEXT('@'), [&TypeView, &RateView](const FStringView TypeOrRate) { (TypeView.IsEmpty() ? TypeView : RateView) = TypeOrRate; }, String::EParseTokensOptions::Trim)
58 Объявляет — double Rate;
59 Вызывает LexFromString(Rate, RateView)
60 Если (!FCacheBucket::IsValidName(TypeView) || Rate < 0.0 || Rate > 100.0)
62   Возвращает false
65 Записывает в OutTypeRate.Type значение FCacheBucket(WriteToAnsiString<64>(TypeView))
66 Записывает в OutTypeRate.LegacyType значение FCacheBucket(WriteToAnsiString<64>(ANSITEXTVIEW("Legacy"), TypeView))
67 Записывает в OutTypeRate.Rate значение ConvertMatchRate(Rate)
68 Возвращает true
```

<a id="sym-941853"></a>

## UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate::__anon9c06b5950102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 54 · function

```
UE::DerivedData::Private::FCacheKeyFilterState::TryParseTypeRate::__anon9c06b5950102(const FStringView TypeOrRate)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&TypeView, &RateView]
55 Записывает в (TypeView.IsEmpty() ? TypeView : RateView) значение TypeOrRate
```

<a id="sym-941854"></a>

## UE::DerivedData::FCacheKeyFilter::Parse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 71 · function

```
FCacheKeyFilter UE::DerivedData::FCacheKeyFilter::Parse(const TCHAR * const Config,const TCHAR * const BucketPrefix,const TCHAR * const KeyPrefix,const float DefaultRate)
```

AST · строки 71–130

```
77 Объявляет — using namespace UE::DerivedData::Private;
79 Объявляет — TArray<FCacheKeyFilterState::FTypeRate> Types;
80 Если (BucketPrefix)
82   Объявляет — FString TypeConfigArray;
83   Цикл — for (FStringView ConfigView(Config), PrefixView(BucketPrefix); FParse::Value(ConfigView.GetData(), BucketPrefix, TypeConfigArray, /*bShouldStopOnSeparator*/ false);)
85     Объявляет — const int32 PrefixIndex = String::FindFirst(ConfigView, PrefixView, ESearchCase::IgnoreCase);
86     Вызывает ConfigView.RightChopInline(PrefixIndex + PrefixView.Len() + TypeConfigArray.Len())
87     Вызывает String::ParseTokensMultiple(TypeConfigArray, {TEXT('+'), TEXT(',')}, [&Types](const FStringView TypeConfig) { FCacheKeyFilterState::FTypeRate TypeRate; if (FCacheKeyFilterState::TryParseTypeRate(TypeConfig, TypeRate)) { Types.Emplace(TypeRate); } }, String::EParseTokensOptions::SkipEmpty | String::EParseTokensOptions::Trim)
98 Объявляет — TArray<FCacheKey> Keys;
99 Если (KeyPrefix)
101   Объявляет — FString KeyArray;
102   Цикл — for (FStringView ConfigView(Config), PrefixView(KeyPrefix); FParse::Value(ConfigView.GetData(), KeyPrefix, KeyArray, /*bShouldStopOnSeparator*/ false);)
104     Объявляет — const int32 PrefixIndex = String::FindFirst(ConfigView, PrefixView, ESearchCase::IgnoreCase);
105     Вызывает ConfigView.RightChopInline(PrefixIndex + PrefixView.Len() + KeyArray.Len())
106     Вызывает String::ParseTokensMultiple(KeyArray, {TEXT('+'), TEXT(',')}, [&Keys](const FStringView KeyConfig) { FCacheKey Key; if (TryLexFromString(Key, KeyConfig)) { Keys.Emplace(Key); } }, String::EParseTokensOptions::SkipEmpty | String::EParseTokensOptions::Trim)
115   Вызывает Keys.Sort()
118 Если (Types.IsEmpty() && Keys.IsEmpty() && DefaultRate == 0.0f)
120   Возвращает {}
123 Объявляет — FCacheKeyFilter Filter;
124 Записывает в Filter.State значение MakePimpl<FCacheKeyFilterState, EPimplPtrMode::DeepCopy>()
125 Записывает в Filter.State->Types значение MoveTemp(Types)
126 Записывает в Filter.State->Keys значение MoveTemp(Keys)
127 Записывает в Filter.State->DefaultRate значение FCacheKeyFilterState::ConvertMatchRate(FMath::Clamp(DefaultRate, 0.0f, 100.0f))
128 Вызывает Filter.SetSalt(0)
129 Возвращает Filter
```

<a id="sym-941855"></a>

## UE::DerivedData::FCacheKeyFilter::Parse::__anon9c06b5950202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 88 · function

```
UE::DerivedData::FCacheKeyFilter::Parse::__anon9c06b5950202(const FStringView TypeConfig)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [&Types]
89 Объявляет — FCacheKeyFilterState::FTypeRate TypeRate;
90 Если (FCacheKeyFilterState::TryParseTypeRate(TypeConfig, TypeRate))
92   Вызывает Types.Emplace(TypeRate)
```

<a id="sym-941856"></a>

## UE::DerivedData::FCacheKeyFilter::Parse::__anon9c06b5950302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 107 · function

```
UE::DerivedData::FCacheKeyFilter::Parse::__anon9c06b5950302(const FStringView KeyConfig)
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [&Keys]
108 Объявляет — FCacheKey Key;
109 Если (TryLexFromString(Key, KeyConfig))
111   Вызывает Keys.Emplace(Key)
```

<a id="sym-941857"></a>

## UE::DerivedData::FCacheKeyFilter::SetSalt

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 132 · function

```
void UE::DerivedData::FCacheKeyFilter::SetSalt(uint32 Salt)
```

AST · строки 132–149

```
137 Обновляет Salt операцией &= с MAX_int32
138 Цикл с условием — while (Salt == 0)
142   Объявляет — const FGuid Guid = FGuid::NewGuid();
143   Записывает в Salt значение uint32(FXxHash64::HashBuffer(&Guid, sizeof(FGuid)).Hash & MAX_int32)
145 Если (State)
147   Записывает в State->Salt значение Salt
```

<a id="sym-941858"></a>

## UE::DerivedData::FCacheKeyFilter::GetSalt

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 151 · function

```
uint32 UE::DerivedData::FCacheKeyFilter::GetSalt() const
```

Выбирает возвращаемое выражение по условию State. При истинном условии вычисляется State->Salt, при ложном — 0.

AST · строки 151–154

```
153 Возвращает State ? State->Salt : 0
```

<a id="sym-941859"></a>

## UE::DerivedData::FCacheKeyFilter::RequiresSalt

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 156 · function

```
bool UE::DerivedData::FCacheKeyFilter::RequiresSalt() const
```

AST · строки 156–162

```
158 Объявляет — using namespace UE::DerivedData::Private;
159 Операция — using FTypeRate = FCacheKeyFilterState::FTypeRate;
160 Объявляет — const auto HasFractionalRate = [](uint32 Rate) { return Rate > 0 && Rate < MAX_uint32; };
161 Возвращает State && (HasFractionalRate(State->DefaultRate) || Algo::AnyOf(State->Types, Projection(&FTypeRate::Rate, HasFractionalRate)))
```

<a id="sym-941860"></a>

## UE::DerivedData::FCacheKeyFilter::RequiresSalt::__anon9c06b5950402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 160 · function

```
UE::DerivedData::FCacheKeyFilter::RequiresSalt::__anon9c06b5950402(uint32 Rate)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает Rate > 0 && Rate < MAX_uint32
```

<a id="sym-941861"></a>

## UE::DerivedData::FCacheKeyFilter::IsMatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 164 · function

```
bool UE::DerivedData::FCacheKeyFilter::IsMatch(const FCacheKey & Key) const
```

AST · строки 164–202

```
166 Объявляет — using namespace UE::DerivedData::Private;
168 Если (!State)
170   Возвращает false
173 Если (!State->Keys.IsEmpty() && Algo::BinarySearch(State->Keys, Key) != INDEX_NONE)
175   Возвращает true
178 Объявляет — uint32 TargetRate = State->DefaultRate;
180 Если (!State->Types.IsEmpty())
182   Операция — using FTypeRate = FCacheKeyFilterState::FTypeRate;
183   Объявляет — const auto MatchType = [Bucket = Key.Bucket](const FTypeRate& TypeRate) { return TypeRate.Type == Bucket || TypeRate.LegacyType == Bucket; };
187   Если (const FTypeRate* TypeRate = Algo::FindByPredicate(State->Types, MatchType))
189     Записывает в TargetRate значение TypeRate->Rate
193 Если (TargetRate == 0)
195   Возвращает false
197 Если (TargetRate == MAX_uint32)
199   Возвращает true
201 Возвращает State->ApplySalt(GetTypeHash(Key.Hash)) < TargetRate
```

<a id="sym-941862"></a>

## UE::DerivedData::FCacheKeyFilter::IsMatch::__anon9c06b5950502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheKeyFilter.cpp, строка 184 · function

```
UE::DerivedData::FCacheKeyFilter::IsMatch::__anon9c06b5950502(const FTypeRate& TypeRate)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [Bucket = Key.Bucket]
185 Возвращает TypeRate.Type == Bucket || TypeRate.LegacyType == Bucket
```

<a id="sym-941863"></a>

## UE::DerivedData::Private::MethodToString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 14 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::Private::MethodToString(TStringBuilderBase<CharType> & Builder,const ECacheMethod Method)
```

Границы Ctags · строки 14–25

```
16 Выбор ветви — switch (Method)
18   Ветка ECacheMethod::Put
18     Возвращает Builder << ANSITEXTVIEW("Put")
19   Ветка ECacheMethod::Get
19     Возвращает Builder << ANSITEXTVIEW("Get")
20   Ветка ECacheMethod::PutValue
20     Возвращает Builder << ANSITEXTVIEW("PutValue")
21   Ветка ECacheMethod::GetValue
21     Возвращает Builder << ANSITEXTVIEW("GetValue")
22   Ветка ECacheMethod::GetChunks
22     Возвращает Builder << ANSITEXTVIEW("GetChunks")
24 Возвращает Builder << ANSITEXTVIEW("Unknown")
```

<a id="sym-941864"></a>

## UE::DerivedData::Private::MethodFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 28 · function

```
bool UE::DerivedData::Private::MethodFromString(ECacheMethod & OutMethod,const TStringView<CharType> String)
```

AST · строки 28–56

```
30 Объявляет — const auto ConvertedString = StringCast<UTF8CHAR, 16>(String.GetData(), String.Len());
31 Если (ConvertedString == UTF8TEXTVIEW("Put"))
33   Записывает в OutMethod значение ECacheMethod::Put
35 Иначе
35   Если (ConvertedString == UTF8TEXTVIEW("Get"))
37     Записывает в OutMethod значение ECacheMethod::Get
39   Иначе
39     Если (ConvertedString == UTF8TEXTVIEW("PutValue"))
41       Записывает в OutMethod значение ECacheMethod::PutValue
43     Иначе
43       Если (ConvertedString == UTF8TEXTVIEW("GetValue"))
45         Записывает в OutMethod значение ECacheMethod::GetValue
47       Иначе
47         Если (ConvertedString == UTF8TEXTVIEW("GetChunks"))
49           Записывает в OutMethod значение ECacheMethod::GetChunks
51         Иначе
53           Возвращает false
55 Возвращает true
```

<a id="sym-941865"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 63 · function

```
FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,ECacheMethod Method)
```

Возвращает результат Private::MethodToString с аргументами Builder, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–63

```
63 Возвращает Private::MethodToString(Builder, Method)
```

<a id="sym-941866"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 64 · function

```
FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,ECacheMethod Method)
```

Возвращает результат Private::MethodToString с аргументами Builder, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает Private::MethodToString(Builder, Method)
```

<a id="sym-941867"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 65 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,ECacheMethod Method)
```

Возвращает результат Private::MethodToString с аргументами Builder, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает Private::MethodToString(Builder, Method)
```

<a id="sym-941868"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 67 · function

```
bool UE::DerivedData::TryLexFromString(ECacheMethod & OutMethod,FUtf8StringView String)
```

Возвращает результат Private::MethodFromString с аргументами OutMethod, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Private::MethodFromString(OutMethod, String)
```

<a id="sym-941869"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 68 · function

```
bool UE::DerivedData::TryLexFromString(ECacheMethod & OutMethod,FWideStringView String)
```

Возвращает результат Private::MethodFromString с аргументами OutMethod, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Private::MethodFromString(OutMethod, String)
```

<a id="sym-941870"></a>

## UE::DerivedData::FCacheMethodFilter::Parse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 70 · function

```
FCacheMethodFilter UE::DerivedData::FCacheMethodFilter::Parse(const FStringView MethodNames)
```

AST · строки 70–83

```
72 Объявляет — FCacheMethodFilter MethodFilter;
73 Записывает в MethodFilter.MethodMask значение ~uint32(0)
74 Вызывает String::ParseTokensMultiple(MethodNames, {TEXT('+'), TEXT(',')}, [&MethodFilter](FStringView MethodName) { ECacheMethod Method; if (TryLexFromString(Method, MethodName)) { MethodFilter.MethodMask &= ~(1 << uint32(Method)); } })
82 Возвращает MethodFilter
```

<a id="sym-941871"></a>

## UE::DerivedData::FCacheMethodFilter::Parse::__anonc09feb070102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheMethod.cpp, строка 75 · function

```
UE::DerivedData::FCacheMethodFilter::Parse::__anonc09feb070102(FStringView MethodName)
```

Лямбда AST · строки 75–81

```
74 Захват лямбды — [&MethodFilter]
76 Объявляет — ECacheMethod Method;
77 Если (TryLexFromString(Method, MethodName))
79   Обновляет MethodFilter.MethodMask операцией &= с ~(1 << uint32(Method))
```

<a id="sym-941872"></a>

## UE::DerivedData::Private::CreateCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 26 · prototype

```
void UE::DerivedData::Private::CreateCache(ICache * & OutCache,FDerivedDataCacheInterface * & OutLegacyCache)
```

[Разбор связанной реализации](symbols-0942.md#sym-941817)

Комментарий исходника

```
Implemented in DerivedDataCache.cpp
```

<a id="sym-941873"></a>

## UE::DerivedData::Private::TryCreateCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 29 · prototype

```
ICache * UE::DerivedData::Private::TryCreateCache(FStringView GraphNameOrConfig)
```

[Разбор связанной реализации](symbols-0942.md#sym-941202)

Комментарий исходника

```
Implemented in DerivedDataBackends.cpp
```

<a id="sym-941874"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::CreateOrGetCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 38 · function

```
FDerivedDataCacheInterface * const * UE::DerivedData::Private::FDerivedDataCacheModule::CreateOrGetCache()
```

AST · строки 38–43

```
40 Вызывает CreateCacheOnce()
41 Вызывает check(GDerivedDataLegacyCache)
42 Возвращает &GDerivedDataLegacyCache
```

<a id="sym-941875"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::GetCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 45 · function

```
FDerivedDataCacheInterface * const * UE::DerivedData::Private::FDerivedDataCacheModule::GetCache()
```

Применяет унарный оператор & к GDerivedDataLegacyCache и возвращает результат.

AST · строки 45–48

```
47 Возвращает &GDerivedDataLegacyCache
```

<a id="sym-941876"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::CreateThreadPoolOnce

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 50 · function

```
void UE::DerivedData::Private::FDerivedDataCacheModule::CreateThreadPoolOnce()
```

AST · строки 50–65

```
52 Объявляет — TUniqueLock Lock(CreateMutex);
53 Если (!GCacheThreadPool && FPlatformProcess::SupportsMultithreading())
55   Записывает в GCacheThreadPool значение FQueuedThreadPool::Allocate()
56   Объявляет — const int32 ThreadCount = FPlatformMisc::NumberOfIOWorkerThreadsToSpawn();
57   Ветка препроцессора — #if WITH_EDITOR
60     Вызывает verify(GCacheThreadPool->Create(ThreadCount, 96 * 1024, TPri_Normal, TEXT("DDC IO ThreadPool")))
61     Ветка препроцессора — #else
62       Вызывает verify(GCacheThreadPool->Create(ThreadCount, 96 * 1024, TPri_AboveNormal, TEXT("DDC IO ThreadPool")))
```

<a id="sym-941877"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::CreateCacheOnce

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 67 · function

```
void UE::DerivedData::Private::FDerivedDataCacheModule::CreateCacheOnce()
```

AST · строки 67–76

```
69 Объявляет — TUniqueLock Lock(CreateMutex);
70 Если (!GDerivedDataCache)
72   Вызывает CreateCache(GDerivedDataCache, GDerivedDataLegacyCache)
73   Вызывает check(GDerivedDataCache)
74   Вызывает check(GDerivedDataLegacyCache)
```

<a id="sym-941878"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::CreateBuildOnce

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 78 · function

```
void UE::DerivedData::Private::FDerivedDataCacheModule::CreateBuildOnce()
```

AST · строки 78–86

```
80 Объявляет — TUniqueLock Lock(CreateMutex);
81 Если (!GDerivedDataBuild)
83   Записывает в GDerivedDataBuild значение CreateBuild(GDerivedDataCache)
84   Вызывает check(GDerivedDataBuild)
```

<a id="sym-941879"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::StartupModule

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 88 · function

```
void UE::DerivedData::Private::FDerivedDataCacheModule::StartupModule()
```

AST · строки 88–100

```
90 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
94 Вызывает ModuleManager.LoadModuleChecked("SSL")
99 Вызывает ModuleManager.LoadModule("DesktopPlatform")
```

<a id="sym-941880"></a>

## UE::DerivedData::Private::FDerivedDataCacheModule::ShutdownModule

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 102 · function

```
void UE::DerivedData::Private::FDerivedDataCacheModule::ShutdownModule()
```

AST · строки 102–109

```
104 Операция — delete GDerivedDataBuild
105 Записывает в GDerivedDataBuild значение nullptr
106 Операция — delete GDerivedDataLegacyCache
107 Записывает в GDerivedDataCache значение nullptr
108 Записывает в GDerivedDataLegacyCache значение nullptr
```

<a id="sym-941881"></a>

## UE::DerivedData::Private::GetModule

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 115 · function

```
FDerivedDataCacheModule * UE::DerivedData::Private::GetModule()
```

AST · строки 115–125

```
117 Если (!FPlatformProperties::RequiresCookedData())
119   Если (IDerivedDataCacheModule* Module = FModuleManager::LoadModulePtr<IDerivedDataCacheModule>("DerivedDataCache"))
121     Возвращает static_cast<FDerivedDataCacheModule*>(Module)
124 Возвращает nullptr
```

<a id="sym-941882"></a>

## UE::DerivedData::Private::LaunchTaskInCacheThreadPool

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 127 · function

```
void UE::DerivedData::Private::LaunchTaskInCacheThreadPool(IRequestOwner & Owner,TUniqueFunction<void ()> && TaskBody)
```

AST · строки 127–130

```
129 Вызывает LaunchTaskInThreadPool(0, TEXT("LaunchTaskInCacheThreadPool"), Owner, GCacheThreadPool, MoveTemp(TaskBody))
```

<a id="sym-941883"></a>

## UE::DerivedData::LLM_DEFINE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 137 · prototype

```
UE::DerivedData::LLM_DEFINE_TAG(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-941884"></a>

## UE::DerivedData::GetCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 141 · function

```
ICache & UE::DerivedData::GetCache()
```

Границы Ctags · строки 141–156

```
143 Если (ICache* Cache = Private::GDerivedDataCache)
145   Возвращает *Cache
147 Вызывает check(IsInGameThread())
148 Если (Private::FDerivedDataCacheModule* Module = Private::GetModule())
150   Вызывает Module->CreateThreadPoolOnce()
151   Вызывает Module->CreateCacheOnce()
153 Объявляет — ICache* Cache = Private::GDerivedDataCache;
154 Вызывает checkf(Cache, TEXT("Failed to create derived data cache."))
155 Возвращает *Cache
```

<a id="sym-941885"></a>

## UE::DerivedData::TryGetCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 158 · function

```
ICache * UE::DerivedData::TryGetCache()
```

AST · строки 158–161

```
160 Возвращает Private::GDerivedDataCache
```

<a id="sym-941886"></a>

## UE::DerivedData::CreateCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 163 · function

```
ICache * UE::DerivedData::CreateCache(FStringView GraphNameOrConfig)
```

AST · строки 163–172

```
165 Вызывает check(IsInGameThread())
166 Если (Private::FDerivedDataCacheModule* Module = Private::GetModule())
168   Вызывает Module->CreateThreadPoolOnce()
169   Возвращает Private::TryCreateCache(GraphNameOrConfig)
171 Возвращает nullptr
```

<a id="sym-941887"></a>

## UE::DerivedData::GetBuild

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 174 · function

```
IBuild & UE::DerivedData::GetBuild()
```

Границы Ctags · строки 174–188

```
176 Если (IBuild* Build = Private::GDerivedDataBuild)
178   Возвращает *Build
180 Вызывает check(IsInGameThread())
181 Если (Private::FDerivedDataCacheModule* Module = Private::GetModule())
183   Вызывает Module->CreateBuildOnce()
185 Объявляет — IBuild* Build = Private::GDerivedDataBuild;
186 Вызывает checkf(Build, TEXT("Failed to create derived data build system."))
187 Возвращает *Build
```

<a id="sym-941888"></a>

## IMPLEMENT_MODULE

Source/Developer/DerivedDataCache/Private/DerivedDataCacheModule.cpp, строка 192 · prototype

```
IMPLEMENT_MODULE(UE::DerivedData::Private::FDerivedDataCacheModule,DerivedDataCache)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-941889"></a>

## UE::DerivedData::Private::CachePolicyToString

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 61 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::Private::CachePolicyToString(TStringBuilderBase<CharType> & Builder,ECachePolicy Policy)
```

Границы Ctags · строки 61–79

```
64 Обновляет Policy операцией &= с CachePolicyKnownFlags
65 Перебор — for (const FCachePolicyToText& Pair : CachePolicyToText)
67   Если (EnumHasAllFlags(Policy, Pair.Policy))
69     Вызывает EnumRemoveFlags(Policy, Pair.Policy)
70     Операция — Builder << Pair.Text << CachePolicyDelimiter
71     Если (Policy == ECachePolicy::None)
73       Выходит из ближайшего цикла или switch — break;
77 Вызывает Builder.RemoveSuffix(1)
78 Возвращает Builder
```

<a id="sym-941890"></a>

## UE::DerivedData::Private::CachePolicyFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 82 · function

```
bool UE::DerivedData::Private::CachePolicyFromString(ECachePolicy & OutPolicy,const TStringView<CharType> String)
```

AST · строки 82–115

```
84 Записывает в OutPolicy значение ECachePolicy::None
86 Если (String.IsEmpty())
88   Возвращает false
91 Вызывает String::ParseTokens(StringCast<UTF8CHAR, 128>(String.GetData(), String.Len()), UTF8CHAR(CachePolicyDelimiter), [&OutPolicy, Index = int32(0)](FUtf8StringView Token) mutable { const int32 EndIndex = Index; for (; Index < UE_ARRAY_COUNT(CachePolicyToText); ++Index) { if (CachePolicyToText[Index].Text == Token) { OutPolicy |= CachePolicyToText[Index].Policy; ++Index; return; } } for (Index = 0; Index < EndIndex; ++Index) { if (CachePolicyToText[Index].Text == Token) { OutPolicy |= CachePolicyToText[Index].Policy; ++Index; return; } } })
114 Возвращает true
```

<a id="sym-941891"></a>

## UE::DerivedData::Private::CachePolicyFromString::__anon2a05b9360102

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 93 · function

```
UE::DerivedData::Private::CachePolicyFromString::__anon2a05b9360102(FUtf8StringView Token)
```

Лямбда AST · строки 93–113

```
92 Захват лямбды — [&OutPolicy, Index = int32(0)]
94 Объявляет — const int32 EndIndex = Index;
95 Цикл — for (; Index < UE_ARRAY_COUNT(CachePolicyToText); ++Index)
97   Если (CachePolicyToText[Index].Text == Token)
99     Обновляет OutPolicy операцией |= с CachePolicyToText[Index].Policy
100     Операция — ++Index
101     Завершает вызов без значения
104 Цикл — for (Index = 0; Index < EndIndex; ++Index)
106   Если (CachePolicyToText[Index].Text == Token)
108     Обновляет OutPolicy операцией |= с CachePolicyToText[Index].Policy
109     Операция — ++Index
110     Завершает вызов без значения
```

<a id="sym-941892"></a>

## UE::DerivedData::Private::ParseCachePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 118 · function

```
ECachePolicy UE::DerivedData::Private::ParseCachePolicy(const TStringView<CharType> Text)
```

AST · строки 118–124

```
120 Вызывает checkf(!Text.IsEmpty(), TEXT("ParseCachePolicy requires a non-empty string."))
121 Объявляет — ECachePolicy Policy = ECachePolicy::None;
122 Вызывает CachePolicyFromString(Policy, Text)
123 Возвращает Policy
```

<a id="sym-941893"></a>

## UE::DerivedData::CombineCachePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 131 · function

```
ECachePolicy UE::DerivedData::CombineCachePolicy(const ECachePolicy A,const ECachePolicy B)
```

AST · строки 131–135

```
133 Объявляет — constexpr ECachePolicy NegativeFlags = ECachePolicy::SkipData | ECachePolicy::SkipMeta | ECachePolicy::NonDeterministic;
134 Возвращает ((A | B) & ~NegativeFlags) | ((A & B) & NegativeFlags)
```

<a id="sym-941894"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 137 · function

```
FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,ECachePolicy Policy)
```

Возвращает результат Private::CachePolicyToString с аргументами Builder, Policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–137

```
137 Возвращает Private::CachePolicyToString(Builder, Policy)
```

<a id="sym-941895"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 138 · function

```
FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,ECachePolicy Policy)
```

Возвращает результат Private::CachePolicyToString с аргументами Builder, Policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает Private::CachePolicyToString(Builder, Policy)
```

<a id="sym-941896"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 139 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,ECachePolicy Policy)
```

Возвращает результат Private::CachePolicyToString с аргументами Builder, Policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–139

```
139 Возвращает Private::CachePolicyToString(Builder, Policy)
```

<a id="sym-941897"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 141 · function

```
bool UE::DerivedData::TryLexFromString(ECachePolicy & OutPolicy,const FUtf8StringView String)
```

Возвращает результат Private::CachePolicyFromString с аргументами OutPolicy, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает Private::CachePolicyFromString(OutPolicy, String)
```

<a id="sym-941898"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 142 · function

```
bool UE::DerivedData::TryLexFromString(ECachePolicy & OutPolicy,const FWideStringView String)
```

Возвращает результат Private::CachePolicyFromString с аргументами OutPolicy, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Private::CachePolicyFromString(OutPolicy, String)
```

<a id="sym-941899"></a>

## UE::DerivedData::ParseCachePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 144 · function

```
ECachePolicy UE::DerivedData::ParseCachePolicy(FAnsiStringView Text)
```

Возвращает результат Private::ParseCachePolicy с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает Private::ParseCachePolicy(Text)
```

<a id="sym-941900"></a>

## UE::DerivedData::ParseCachePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 145 · function

```
ECachePolicy UE::DerivedData::ParseCachePolicy(FWideStringView Text)
```

Возвращает результат Private::ParseCachePolicy с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает Private::ParseCachePolicy(Text)
```

<a id="sym-941901"></a>

## UE::DerivedData::ParseCachePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 146 · function

```
ECachePolicy UE::DerivedData::ParseCachePolicy(FUtf8StringView Text)
```

Возвращает результат Private::ParseCachePolicy с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает Private::ParseCachePolicy(Text)
```

<a id="sym-941902"></a>

## UE::DerivedData::Private::FCacheRecordPolicyShared::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 151 · function

```
void UE::DerivedData::Private::FCacheRecordPolicyShared::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941903"></a>

## UE::DerivedData::Private::FCacheRecordPolicyShared::Release

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 156 · function

```
void UE::DerivedData::Private::FCacheRecordPolicyShared::Release() const
```

AST · строки 156–162

```
158 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
160   Операция — delete this
```

<a id="sym-941904"></a>

## UE::DerivedData::Private::FCacheRecordPolicyShared::AddValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 164 · function

```
void UE::DerivedData::Private::FCacheRecordPolicyShared::AddValuePolicy(const FCacheValuePolicy & Value)
```

AST · строки 164–173

```
166 Вызывает checkf(Value.Id.IsValid(), TEXT("Failed to add value policy because the ID is null."))
167 Объявляет — const int32 Index = Algo::LowerBoundBy(Values, Value.Id, &FCacheValuePolicy::Id);
168 Вызывает checkf(!(Values.IsValidIndex(Index) && Values[Index].Id == Value.Id), TEXT("Failed to add value policy with ID %s because it has an existing value policy with that ID. " "New: %s. Existing: %s."), *WriteToString<32>(Value.Id), *WriteToString<128>(Value.Policy), *WriteToString<128>(Values[Index].Policy))
172 Вызывает Values.Insert(Value, Index)
```

<a id="sym-941905"></a>

## UE::DerivedData::Private::FCacheRecordPolicyShared::GetValuePolicies

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 175 · function

```
TConstArrayView<FCacheValuePolicy> UE::DerivedData::Private::FCacheRecordPolicyShared::GetValuePolicies() const
```

AST · строки 175–178

```
177 Возвращает Values
```

<a id="sym-941906"></a>

## UE::DerivedData::FCacheRecordPolicy::GetValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 185 · function

```
ECachePolicy UE::DerivedData::FCacheRecordPolicy::GetValuePolicy(const FValueId & Id) const
```

AST · строки 185–196

```
187 Если (Shared)
189   Объявляет — const TConstArrayView<FCacheValuePolicy> Values = Shared->GetValuePolicies();
190   Если (const int32 Index = Algo::BinarySearchBy(Values, Id, &FCacheValuePolicy::Id); Index != INDEX_NONE)
192     Возвращает Values[Index].Policy
195 Возвращает DefaultValuePolicy
```

<a id="sym-941907"></a>

## UE::DerivedData::FCacheRecordPolicy::Transform

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 198 · function

```
FCacheRecordPolicy UE::DerivedData::FCacheRecordPolicy::Transform(const TFunctionRef<ECachePolicy (ECachePolicy)> Op) const
```

AST · строки 198–211

```
200 Если (IsUniform())
202   Возвращает Op(RecordPolicy)
205 Объявляет — FCacheRecordPolicyBuilder Builder(Op(GetBasePolicy()));
206 Перебор — for (const FCacheValuePolicy& Value : GetValuePolicies())
208   Вызывает Builder.AddValuePolicy({Value.Id, Op(Value.Policy) & FCacheValuePolicy::PolicyMask})
210 Возвращает Builder.Build()
```

<a id="sym-941908"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 213 · function

```
void UE::DerivedData::FCacheRecordPolicyBuilder::AddValuePolicy(const FCacheValuePolicy & Value)
```

AST · строки 213–227

```
215 Вызывает checkf(!EnumHasAnyFlags(Value.Policy, ~Value.PolicyMask), TEXT("Value policy contains flags that only make sense on the record policy. Policy: %s"), *WriteToString<128>(Value.Policy))
218 Если (Value.Policy == (BasePolicy & Value.PolicyMask))
220   Завершает вызов без значения
222 Если (!Shared)
224   Записывает в Shared значение new Private::FCacheRecordPolicyShared
226 Вызывает Shared->AddValuePolicy(Value)
```

<a id="sym-941909"></a>

## UE::DerivedData::FCacheRecordPolicyBuilder::Build

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 229 · function

```
FCacheRecordPolicy UE::DerivedData::FCacheRecordPolicyBuilder::Build()
```

AST · строки 229–239

```
231 Объявляет — FCacheRecordPolicy Policy(BasePolicy);
232 Если (Shared)
234   Объявляет — const TConstArrayView<FCacheValuePolicy> Values = Shared->GetValuePolicies();
235   Записывает в Policy.RecordPolicy значение Algo::TransformAccumulate(Values, &FCacheValuePolicy::Policy, BasePolicy, CombineCachePolicy)
236   Записывает в Policy.Shared значение MoveTemp(Shared)
238 Возвращает Policy
```

<a id="sym-941910"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 241 · function

```
FValue UE::DerivedData::ApplySkipPolicy(const FValue & Value,ECachePolicy Policy)
```

AST · строки 241–244

```
243 Возвращает EnumHasAnyFlags(Policy, ECachePolicy::SkipData) ? Value.RemoveData() : Value
```

<a id="sym-941911"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 246 · function

```
FValueWithId UE::DerivedData::ApplySkipPolicy(const FValueWithId & Value,ECachePolicy Policy)
```

AST · строки 246–249

```
248 Возвращает EnumHasAnyFlags(Policy, ECachePolicy::SkipData) ? Value.RemoveData() : Value
```

<a id="sym-941912"></a>

## UE::DerivedData::ApplySkipPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCachePolicy.cpp, строка 251 · function

```
FCacheRecord UE::DerivedData::ApplySkipPolicy(const FCacheRecord & Record,const FCacheRecordPolicy & Policy)
```

AST · строки 251–286

```
253 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
254 Объявляет — const bool bMightSkipMeta = EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta);
255 Объявляет — const bool bMightSkipData = EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipData) || !Policy.IsUniform();
257 Объявляет — const FCbObject& Meta = Record.GetMeta();
258 Объявляет — const TConstArrayView<FValueWithId> Values = Record.GetValues();
260 Объявляет — const bool bSkippedMeta = bMightSkipMeta && Meta;
261 Если (bSkippedMeta || (bMightSkipData && Algo::AnyOf(Values, &FValueWithId::HasData)))
263   Объявляет — FCbObject NewMeta;
264   Если (!bMightSkipMeta && Meta)
266     Записывает в NewMeta значение Meta
269   Объявляет — bool bSkippedData = false;
270   Объявляет — TArray<FValueWithId> NewValues;
271   Вызывает NewValues.Reserve(Values.Num())
272   Перебор — for (const FValueWithId& Value : Values)
274     Объявляет — const bool bSkipData = EnumHasAnyFlags(Policy.GetValuePolicy(Value.GetId()), ECachePolicy::SkipData);
275     Вызывает NewValues.Add(bSkipData ? Value.RemoveData() : Value)
276     Обновляет bSkippedData операцией |= с bSkipData && Value.HasData()
279   Если ((bSkippedMeta | bSkippedData))
281     Возвращает FCacheRecord::CreateByMove(Record.GetKey(), MoveTemp(NewMeta), MoveTemp(NewValues))
285 Возвращает Record
```

<a id="sym-941913"></a>

## UE::DerivedData::Private::LaunchTaskInCacheThreadPool

Source/Developer/DerivedDataCache/Private/DerivedDataCachePrivate.h, строка 16 · prototype

```
void UE::DerivedData::Private::LaunchTaskInCacheThreadPool(IRequestOwner & Owner,TUniqueFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0942.md#sym-941882)

Комментарий исходника

```
Implemented in DerivedDataCacheModule.cpp
```

<a id="sym-941914"></a>

## UE::DerivedData::Private::GetCacheRecordCompressedSize

Source/Developer/DerivedDataCache/Private/DerivedDataCachePrivate.h, строка 19 · prototype

```
uint64 UE::DerivedData::Private::GetCacheRecordCompressedSize(const FCacheRecord & Record)
```

[Разбор связанной реализации](symbols-0942.md#sym-941957)

Комментарий исходника

```
Implemented in DerivedDataCacheRecord.cpp
```

<a id="sym-941915"></a>

## UE::DerivedData::Private::GetCacheRecordTotalRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataCachePrivate.h, строка 20 · prototype

```
uint64 UE::DerivedData::Private::GetCacheRecordTotalRawSize(const FCacheRecord & Record)
```

[Разбор связанной реализации](symbols-0942.md#sym-941959)

<a id="sym-941916"></a>

## UE::DerivedData::Private::GetCacheRecordRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataCachePrivate.h, строка 21 · prototype

```
uint64 UE::DerivedData::Private::GetCacheRecordRawSize(const FCacheRecord & Record)
```

[Разбор связанной реализации](symbols-0942.md#sym-941960)

<a id="sym-941917"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::FCacheRecordBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 27 · prototype

```
UE::DerivedData::Private::FCacheRecordBuilderInternal::FCacheRecordBuilderInternal(const FCacheKey & Key)
```

[Разбор связанной реализации](symbols-0942.md#sym-941939)

<a id="sym-941918"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::~FCacheRecordBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 28 · prototype

```
UE::DerivedData::Private::FCacheRecordBuilderInternal::~FCacheRecordBuilderInternal()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941919"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::SetMeta

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 30 · prototype

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::SetMeta(FCbObject && Meta)
```

[Разбор связанной реализации](symbols-0942.md#sym-941940)

<a id="sym-941920"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 32 · prototype

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

[Разбор связанной реализации](symbols-0942.md#sym-941941)

<a id="sym-941921"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 34 · prototype

```
FCacheRecord UE::DerivedData::Private::FCacheRecordBuilderInternal::Build()
```

[Разбор связанной реализации](symbols-0942.md#sym-941942)

<a id="sym-941922"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::BuildAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 35 · prototype

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::BuildAsync(IRequestOwner & Owner,FOnCacheRecordComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941943)

<a id="sym-941923"></a>

## UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 47 · prototype

```
UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941924"></a>

## UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 48 · prototype

```
UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal(FCacheRecordBuilderInternal && RecordBuilder)
```

[Разбор связанной реализации](symbols-0942.md#sym-941933)

<a id="sym-941925"></a>

## UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 49 · prototype

```
UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal(const FCacheKey & Key,FCbObject && Meta,TArray<FValueWithId> && Values)
```

[Разбор связанной реализации](symbols-0942.md#sym-941934)

<a id="sym-941926"></a>

## UE::DerivedData::Private::FCacheRecordInternal::~FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 51 · prototype

```
UE::DerivedData::Private::FCacheRecordInternal::~FCacheRecordInternal()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-941927"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetKey

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 53 · prototype

```
const FCacheKey & UE::DerivedData::Private::FCacheRecordInternal::GetKey() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941935)

<a id="sym-941928"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetMeta

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 54 · prototype

```
const FCbObject & UE::DerivedData::Private::FCacheRecordInternal::GetMeta() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941936)

<a id="sym-941929"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 55 · prototype

```
const FValueWithId & UE::DerivedData::Private::FCacheRecordInternal::GetValue(const FValueId & Id) const
```

[Разбор связанной реализации](symbols-0942.md#sym-941937)

<a id="sym-941930"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetValues

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 56 · prototype

```
TConstArrayView<FValueWithId> UE::DerivedData::Private::FCacheRecordInternal::GetValues() const
```

[Разбор связанной реализации](symbols-0942.md#sym-941938)

<a id="sym-941931"></a>

## UE::DerivedData::Private::FCacheRecordInternal::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 58 · function

```
void UE::DerivedData::Private::FCacheRecordInternal::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-941932"></a>

## UE::DerivedData::Private::FCacheRecordInternal::Release

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 63 · function

```
void UE::DerivedData::Private::FCacheRecordInternal::Release() const
```

AST · строки 63–69

```
65 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
67   Операция — delete this
```

<a id="sym-941933"></a>

## UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 80 · function

```
UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal(FCacheRecordBuilderInternal && RecordBuilder)
```

AST · строки 80–85

```
81 Инициализирует — : Key(RecordBuilder.Key) , Meta(MoveTemp(RecordBuilder.Meta)) , Values(MoveTemp(RecordBuilder.Values))
84 Пустое тело функции.
```

<a id="sym-941934"></a>

## UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 87 · function

```
UE::DerivedData::Private::FCacheRecordInternal::FCacheRecordInternal(const FCacheKey & InKey,FCbObject && InMeta,TArray<FValueWithId> && InValues)
```

AST · строки 87–92

```
88 Инициализирует — : Key(InKey) , Meta(MoveTemp(InMeta)) , Values(MoveTemp(InValues))
91 Пустое тело функции.
```

<a id="sym-941935"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetKey

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 94 · function

```
const FCacheKey & UE::DerivedData::Private::FCacheRecordInternal::GetKey() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Key
```

<a id="sym-941936"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetMeta

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 99 · function

```
const FCbObject & UE::DerivedData::Private::FCacheRecordInternal::GetMeta() const
```

Границы Ctags · строки 99–102

```
101 Возвращает Meta
```

<a id="sym-941937"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 104 · function

```
const FValueWithId & UE::DerivedData::Private::FCacheRecordInternal::GetValue(const FValueId & Id) const
```

Границы Ctags · строки 104–108

```
106 Объявляет — const int32 Index = Algo::BinarySearchBy(Values, Id, &FValueWithId::GetId);
107 Возвращает Values.IsValidIndex(Index) ? Values[Index] : FValueWithId::Null
```

<a id="sym-941938"></a>

## UE::DerivedData::Private::FCacheRecordInternal::GetValues

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 110 · function

```
TConstArrayView<FValueWithId> UE::DerivedData::Private::FCacheRecordInternal::GetValues() const
```

AST · строки 110–113

```
112 Возвращает Values
```

<a id="sym-941939"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::FCacheRecordBuilderInternal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 117 · function

```
UE::DerivedData::Private::FCacheRecordBuilderInternal::FCacheRecordBuilderInternal(const FCacheKey & InKey)
```

AST · строки 117–120

```
118 Инициализирует — : Key(InKey)
119 Пустое тело функции.
```

<a id="sym-941940"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::SetMeta

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 122 · function

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::SetMeta(FCbObject && InMeta)
```

AST · строки 122–126

```
124 Записывает в Meta значение MoveTemp(InMeta)
125 Вызывает Meta.MakeOwned()
```

<a id="sym-941941"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 128 · function

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::AddValue(const FValueId & Id,const FValue & Value)
```

AST · строки 128–137

```
130 Вызывает checkf(Id.IsValid(), TEXT("Failed to add value on %s because the ID is null."), *WriteToString<96>(Key))
131 Вызывает checkf(!(Value == FValue::Null), TEXT("Failed to add value on %s because the value is null."), *WriteToString<96>(Key))
132 Объявляет — const int32 Index = Algo::LowerBoundBy(Values, Id, &FValueWithId::GetId);
133 Вызывает checkf(!(Values.IsValidIndex(Index) && Values[Index].GetId() == Id), TEXT("Failed to add value on %s with ID %s because it has an existing value with that ID."), *WriteToString<96>(Key), *WriteToString<32>(Id))
136 Вызывает Values.Insert(FValueWithId(Id, Value), Index)
```

<a id="sym-941942"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::Build

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 139 · function

```
FCacheRecord UE::DerivedData::Private::FCacheRecordBuilderInternal::Build()
```

AST · строки 139–145

```
141 Вызывает checkf(Algo::IsSortedBy(Values, &FValueWithId::GetId), TEXT("Values in the cache record %s are expected to be sorted when added."), *WriteToString<96>(Key))
144 Возвращает CreateCacheRecord(new FCacheRecordInternal(MoveTemp(*this)))
```

<a id="sym-941943"></a>

## UE::DerivedData::Private::FCacheRecordBuilderInternal::BuildAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 147 · function

```
void UE::DerivedData::Private::FCacheRecordBuilderInternal::BuildAsync(IRequestOwner & Owner,FOnCacheRecordComplete && OnComplete)
```

AST с фрагментами · строки 147–153

```
149 Операция — ON_SCOPE_EXIT { delete this; }
150 Вызывает checkf(OnComplete, TEXT("Failed to build cache record for %s because the completion callback is null."), *WriteToString<96>(Key))
152 Вызывает OnComplete(Build())
```

<a id="sym-941944"></a>

## UE::DerivedData::Private::CreateCacheRecord

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 157 · function

```
FCacheRecord UE::DerivedData::Private::CreateCacheRecord(ICacheRecordInternal * Record)
```

Возвращает результат FCacheRecord с аргументами Record. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FCacheRecord(Record)
```

<a id="sym-941945"></a>

## UE::DerivedData::FCacheRecord::FCacheRecord

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 169 · function

```
UE::DerivedData::FCacheRecord::FCacheRecord(const FCacheKey & Key)
```

AST · строки 169–172

```
170 Инициализирует — : Record(new Private::FCacheRecordInternal(Key, {}, {}))
171 Пустое тело функции.
```

<a id="sym-941946"></a>

## UE::DerivedData::FCacheRecord::Save

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 174 · function

```
FCbPackage UE::DerivedData::FCacheRecord::Save() const
```

AST · строки 174–181

```
176 Объявляет — FCbPackage Package;
177 Объявляет — FCbWriter Writer;
178 Вызывает Save(Package, Writer)
179 Вызывает Package.SetObject(Writer.Save().AsObject())
180 Возвращает Package
```

<a id="sym-941947"></a>

## UE::DerivedData::FCacheRecord::Save

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 183 · function

```
void UE::DerivedData::FCacheRecord::Save(FCbPackage & Attachments,FCbWriter & Writer) const
```

AST · строки 183–191

```
185 Вызывает Writer.BeginObject()
186 Вызывает SaveToCompactBinary(Writer, *this, EMetaSaveFormat::Object, [&Attachments](FCbAttachment&& Attachment) { Attachments.AddAttachment(MoveTemp(Attachment)); })
190 Вызывает Writer.EndObject()
```

<a id="sym-941948"></a>

## UE::DerivedData::FCacheRecord::Save::__anon464cc0e50102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 187 · function

```
UE::DerivedData::FCacheRecord::Save::__anon464cc0e50102(FCbAttachment&& Attachment)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [&Attachments]
188 Вызывает Attachments.AddAttachment(MoveTemp(Attachment))
```

<a id="sym-941949"></a>

## UE::DerivedData::FCacheRecord::Load

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 193 · function

```
FOptionalCacheRecord UE::DerivedData::FCacheRecord::Load(const FCbPackage & Attachments,const FCbObject & Object)
```

AST · строки 193–205

```
195 Объявляет — FOptionalCacheRecord OptionalRecord;
196 Вызывает LoadFromCompactBinary(Object.AsFieldView(), OptionalRecord, [&Attachments](const FIoHash& Hash) { if (const FCbAttachment* Attachment = Attachments.FindAttachment(Hash)) { return *Attachment; } return FCbAttachment(); })
204 Возвращает OptionalRecord
```

<a id="sym-941950"></a>

## UE::DerivedData::FCacheRecord::Load::__anon464cc0e50202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 197 · function

```
UE::DerivedData::FCacheRecord::Load::__anon464cc0e50202(const FIoHash& Hash)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — [&Attachments]
198 Если (const FCbAttachment* Attachment = Attachments.FindAttachment(Hash))
200   Возвращает *Attachment
202 Возвращает FCbAttachment()
```

<a id="sym-941951"></a>

## UE::DerivedData::FCacheRecord::Load

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 207 · function

```
FOptionalCacheRecord UE::DerivedData::FCacheRecord::Load(const FCbPackage & Package)
```

AST · строки 207–210

```
209 Возвращает Load(Package, Package.GetObject())
```

<a id="sym-941952"></a>

## UE::DerivedData::FCacheRecord::CreateByMove

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 212 · function

```
FCacheRecord UE::DerivedData::FCacheRecord::CreateByMove(const FCacheKey & Key,FCbObject && Meta,TArray<FValueWithId> && Values)
```

AST · строки 212–215

```
214 Возвращает FCacheRecord(new Private::FCacheRecordInternal(Key, MoveTemp(Meta), MoveTemp(Values)))
```

<a id="sym-941953"></a>

## UE::DerivedData::FCacheRecordBuilder::FCacheRecordBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 217 · function

```
UE::DerivedData::FCacheRecordBuilder::FCacheRecordBuilder(const FCacheKey & Key)
```

AST · строки 217–220

```
218 Инициализирует — : RecordBuilder(new Private::FCacheRecordBuilderInternal(Key))
219 Пустое тело функции.
```

<a id="sym-941954"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 222 · function

```
void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueId & Id,const FCompositeBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 222–225

```
224 Возвращает RecordBuilder->AddValue(Id, FValue::Compress(Buffer, BlockSize))
```

<a id="sym-941955"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 227 · function

```
void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueId & Id,const FSharedBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 227–230

```
229 Возвращает RecordBuilder->AddValue(Id, FValue::Compress(Buffer, BlockSize))
```

<a id="sym-941956"></a>

## UE::DerivedData::FCacheRecordBuilder::AddValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 232 · function

```
void UE::DerivedData::FCacheRecordBuilder::AddValue(const FValueWithId & Value)
```

AST · строки 232–235

```
234 Возвращает RecordBuilder->AddValue(Value.GetId(), Value)
```

<a id="sym-941957"></a>

## UE::DerivedData::Private::GetCacheRecordCompressedSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 244 · function

```
uint64 UE::DerivedData::Private::GetCacheRecordCompressedSize(const FCacheRecord & Record)
```

AST · строки 244–249

```
246 Объявляет — const uint64 MetaSize = Record.GetMeta().GetSize();
247 Возвращает int64(Algo::TransformAccumulate(Record.GetValues(), [](const FValueWithId& Value) { return Value.GetData().GetCompressedSize(); }, MetaSize))
```

<a id="sym-941958"></a>

## UE::DerivedData::Private::GetCacheRecordCompressedSize::__anon464cc0e50302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 248 · function

```
UE::DerivedData::Private::GetCacheRecordCompressedSize::__anon464cc0e50302(const FValueWithId& Value)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает Value.GetData().GetCompressedSize()
```

<a id="sym-941959"></a>

## UE::DerivedData::Private::GetCacheRecordTotalRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 251 · function

```
uint64 UE::DerivedData::Private::GetCacheRecordTotalRawSize(const FCacheRecord & Record)
```

AST · строки 251–255

```
253 Объявляет — const uint64 MetaSize = Record.GetMeta().GetSize();
254 Возвращает int64(Algo::TransformAccumulate(Record.GetValues(), &FValueWithId::GetRawSize, MetaSize))
```

<a id="sym-941960"></a>

## UE::DerivedData::Private::GetCacheRecordRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 257 · function

```
uint64 UE::DerivedData::Private::GetCacheRecordRawSize(const FCacheRecord & Record)
```

AST · строки 257–262

```
259 Объявляет — const uint64 MetaSize = Record.GetMeta().GetSize();
260 Возвращает int64(Algo::TransformAccumulate(Record.GetValues(), [](const FValueWithId& Value) { return Value.GetData().GetRawSize(); }, MetaSize))
```

<a id="sym-941961"></a>

## UE::DerivedData::Private::GetCacheRecordRawSize::__anon464cc0e50402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheRecord.cpp, строка 261 · function

```
UE::DerivedData::Private::GetCacheRecordRawSize::__anon464cc0e50402(const FValueWithId& Value)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — []
261 Возвращает Value.GetData().GetRawSize()
```

<a id="sym-941962"></a>

## UE::DerivedData::FCacheStoreReplayWriter::FCacheStoreReplayWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 46 · function

```
UE::DerivedData::FCacheStoreReplayWriter::FCacheStoreReplayWriter(const TCHAR * Path,uint64 CompressionBlockSize)
```

AST · строки 46–50

```
48 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(Path, FILEWRITE_NoFail));
49 Записывает в Writer значение CreateReplayArchiveWriter(MoveTemp(Ar), CompressionBlockSize)
```

<a id="sym-941963"></a>

## UE::DerivedData::FCacheStoreReplayWriter::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 53 · function

```
void UE::DerivedData::FCacheStoreReplayWriter::SerializeBatch(const FCbWriter & Batch)
```

AST · строки 53–63

```
55 Если (UE_LOG_ACTIVE(LogDerivedDataCache, Verbose))
57   Объявляет — TStringBuilder<1024> Json;
58   Вызывает CompactBinaryToCompactJson(Batch.Save().AsObject(), Json)
59   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Replay: %ls", *Json)
62 Вызывает Writer->SerializeBatch(Batch)
```

<a id="sym-941964"></a>

## UE::DerivedData::FCacheStoreReplay::FCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 73 · prototype

```
UE::DerivedData::FCacheStoreReplay::FCacheStoreReplay(ILegacyCacheStore * InnerCache,FCacheKeyFilter KeyFilter,FCacheMethodFilter MethodFilter,FString && ReplayPath,uint64 CompressionBlockSize=0)
```

[Разбор связанной реализации](symbols-0942.md#sym-941983)

<a id="sym-941965"></a>

## UE::DerivedData::FCacheStoreReplay::~FCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 80 · prototype

```
UE::DerivedData::FCacheStoreReplay::~FCacheStoreReplay()
```

[Разбор связанной реализации](symbols-0942.md#sym-941984)

<a id="sym-941966"></a>

## UE::DerivedData::FCacheStoreReplay::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 82 · prototype

```
void UE::DerivedData::FCacheStoreReplay::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941985)

<a id="sym-941967"></a>

## UE::DerivedData::FCacheStoreReplay::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 86 · prototype

```
void UE::DerivedData::FCacheStoreReplay::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941987)

<a id="sym-941968"></a>

## UE::DerivedData::FCacheStoreReplay::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 90 · prototype

```
void UE::DerivedData::FCacheStoreReplay::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941989)

<a id="sym-941969"></a>

## UE::DerivedData::FCacheStoreReplay::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 94 · prototype

```
void UE::DerivedData::FCacheStoreReplay::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941991)

<a id="sym-941970"></a>

## UE::DerivedData::FCacheStoreReplay::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 98 · prototype

```
void UE::DerivedData::FCacheStoreReplay::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0942.md#sym-941993)

<a id="sym-941971"></a>

## UE::DerivedData::FCacheStoreReplay::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 103 · function

```
void UE::DerivedData::FCacheStoreReplay::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление InnerCache->LegacyStats с аргументами OutNode. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает InnerCache->LegacyStats(OutNode)
```

<a id="sym-941972"></a>

## UE::DerivedData::FCacheStoreReplay::SetReader

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 108 · function

```
void UE::DerivedData::FCacheStoreReplay::SetReader(FCacheReplayReader && Reader)
```

AST · строки 108–111

```
110 Записывает в ReplayReader значение MoveTemp(Reader)
```

<a id="sym-941973"></a>

## UE::DerivedData::FCacheStoreReplay::GetInnerCache

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 113 · function

```
ICacheStore * UE::DerivedData::FCacheStoreReplay::GetInnerCache() const
```

AST · строки 113–116

```
115 Возвращает InnerCache
```

<a id="sym-941974"></a>

## UE::DerivedData::FCacheStoreReplay::SerializeRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 119 · prototype

```
void UE::DerivedData::FCacheStoreReplay::SerializeRequests(TConstArrayView<RequestType> Requests,TConstArrayView<TCacheResponseFor<RequestType>> Responses,ECacheMethod Method,EPriority Priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-941975"></a>

## UE::DerivedData::FCacheStoreReplay::WriteBinaryToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 126 · prototype

```
void UE::DerivedData::FCacheStoreReplay::WriteBinaryToArchive(const FCompositeBuffer & RawBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-941976"></a>

## UE::DerivedData::FCacheStoreReplay::WriteToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 127 · prototype

```
void UE::DerivedData::FCacheStoreReplay::WriteToArchive(FCbWriter & Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-941977"></a>

## UE::DerivedData::FCacheStoreReplay::FlushToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 128 · prototype

```
void UE::DerivedData::FCacheStoreReplay::FlushToArchive()
```

Реализация для этой записи пока не установлена.

<a id="sym-941978"></a>

## UE::DerivedData::FCacheStoreReplay::WorkerCreated

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 141 · prototype

```
void UE::DerivedData::FCacheStoreReplay::WorkerCreated(const FMultiprocessCreatedContext & Context)
```

[Разбор связанной реализации](symbols-0942.md#sym-941995)

<a id="sym-941979"></a>

## UE::DerivedData::FCacheStoreReplay::WorkerDetached

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 142 · prototype

```
void UE::DerivedData::FCacheStoreReplay::WorkerDetached(const FMultiprocessDetachedContext & Context)
```

[Разбор связанной реализации](symbols-0942.md#sym-941996)

<a id="sym-941980"></a>

## UE::DerivedData::FCacheStoreReplay::MergeWorkerReplays

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 143 · prototype

```
void UE::DerivedData::FCacheStoreReplay::MergeWorkerReplays()
```

[Разбор связанной реализации](symbols-0942.md#sym-941997)

<a id="sym-941981"></a>

## UE::DerivedData::TCacheStoreReplayBatch::TCacheStoreReplayBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 169 · function

```
UE::DerivedData::TCacheStoreReplayBatch::TCacheStoreReplayBatch(ICacheStore & InCacheStore,ICacheReplayWriter & InReplayWriter,const FCacheKeyFilter & InKeyFilter,TConstArrayView<FRequest> InRequests,IRequestOwner & Owner,FOnComplete && InOnComplete)
```

AST · строки 169–216

```
176 Инициализирует — : ReplayWriter(InReplayWriter) , KeyFilter(InKeyFilter) , Requests(InRequests) , OnComplete(MoveTemp(InOnComplete)) , ActiveRequests(Requests.Num()) , Priority(Owner.GetPriority())
183 Вызывает Responses.SetNumUninitialized(ActiveRequests)
185 Объявляет — TArray<FRequest, TInlineAllocator<16>> ModifiedRequests(Requests);
186 Объявляет — int32 Index = 0;
187 Перебор — for (FRequest& Request : ModifiedRequests)
189   Записывает в Request.UserData значение Index++
192 Вызывает (InCacheStore.*CacheStoreFunctionFor<FRequest>)(ModifiedRequests, Owner, [this](FResponse&& Response) { const int32 Index = int32(Response.UserData); Response.UserData = Requests[Index].UserData; new(&Responses[Index]) FResponse(Response); OnComplete(MoveTemp(Response)); if (ActiveRequests.fetch_sub(1, std::memory_order_acq_rel) == 1) { TArray<FRequest, TInlineAllocator<16>> ReplayRequests; TArray<FResponse, TInlineAllocator<16>> ReplayResponses; for (const auto& Pair : Zip(Requests, Responses)) { if (KeyFilter.IsMatch(GetCacheKey(Pair.template Get<0>()))) { ReplayRequests.Add(Pair.template Get<0>()); ReplayResponses.Add(Pair.template Get<1>()); } } ReplayWriter.Write(ReplayRequests, ReplayResponses, Priority); delete this; } })
```

<a id="sym-941982"></a>

## UE::DerivedData::TCacheStoreReplayBatch::TCacheStoreReplayBatch::__anon388a29f30102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 193 · function

```
UE::DerivedData::TCacheStoreReplayBatch::TCacheStoreReplayBatch::__anon388a29f30102(FResponse&& Response)
```

Лямбда AST · строки 193–215

```
192 Захват лямбды — [this]
194 Объявляет — const int32 Index = int32(Response.UserData);
195 Записывает в Response.UserData значение Requests[Index].UserData
196 Операция — new(&Responses[Index]) FResponse(Response)
198 Вызывает OnComplete(MoveTemp(Response))
200 Если (ActiveRequests.fetch_sub(1, std::memory_order_acq_rel) == 1)
202   Объявляет — TArray<FRequest, TInlineAllocator<16>> ReplayRequests;
203   Объявляет — TArray<FResponse, TInlineAllocator<16>> ReplayResponses;
204   Перебор — for (const auto& Pair : Zip(Requests, Responses))
206     Если (KeyFilter.IsMatch(GetCacheKey(Pair.template Get<0>())))
208       Вызывает ReplayRequests.Add(Pair.template Get<0>())
209       Вызывает ReplayResponses.Add(Pair.template Get<1>())
212   Вызывает ReplayWriter.Write(ReplayRequests, ReplayResponses, Priority)
213   Операция — delete this
```

<a id="sym-941983"></a>

## UE::DerivedData::FCacheStoreReplay::FCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 221 · function

```
UE::DerivedData::FCacheStoreReplay::FCacheStoreReplay(ILegacyCacheStore * InInnerCache,FCacheKeyFilter InKeyFilter,FCacheMethodFilter InMethodFilter,FString && InReplayPath,uint64 CompressionBlockSize)
```

AST · строки 221–248

```
227 Инициализирует — : InnerCache(InInnerCache) , KeyFilter(MoveTemp(InKeyFilter)) , MethodFilter(MoveTemp(InMethodFilter)) , ReplayPath(MoveTemp(InReplayPath))
232 Если (!ReplayPath.IsEmpty())
234   Ветка препроцессора — #if WITH_EDITOR
235     Если (const int32 WorkerId = UE::GetMultiprocessId())
237       Вызывает ReplayPath.Appendf(TEXT(".worker%d.tmp"), WorkerId)
239     Иначе
241       Вызывает FCoreDelegates::OnMultiprocessWorkerCreated.AddRaw(this, &FCacheStoreReplay::WorkerCreated)
242       Вызывает FCoreDelegates::OnMultiprocessWorkerDetached.AddRaw(this, &FCacheStoreReplay::WorkerDetached)
245   Записывает в ReplayWriter значение MakeUnique<FCacheStoreReplayWriter>(*ReplayPath, CompressionBlockSize)
246   Вызывает UE_LOGFMT(LogDerivedDataCache, Display, "Replay: Saving cache replay to '{ReplayPath}'", ReplayPath)
```

<a id="sym-941984"></a>

## UE::DerivedData::FCacheStoreReplay::~FCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 250 · function

```
UE::DerivedData::FCacheStoreReplay::~FCacheStoreReplay()
```

AST · строки 250–262

```
252 Операция — delete InnerCache
254 Ветка препроцессора — #if WITH_EDITOR
255   Если (!UE::GetMultiprocessId())
257     Вызывает FCoreDelegates::OnMultiprocessWorkerDetached.Remove(WorkerDetachedHandle)
258     Вызывает FCoreDelegates::OnMultiprocessWorkerCreated.Remove(WorkerCreatedHandle)
259     Вызывает MergeWorkerReplays()
```

<a id="sym-941985"></a>

## UE::DerivedData::FCacheStoreReplay::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 264 · function

```
void UE::DerivedData::FCacheStoreReplay::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 264–278

```
269 Объявляет — const auto IsKeyMatch = [this](const FCachePutRequest& Request) { return KeyFilter.IsMatch(Request.Record.GetKey()); };
270 Если (ReplayWriter && MethodFilter.IsMatch(ECacheMethod::Put) && Algo::AnyOf(Requests, IsKeyMatch))
272   Операция — new TCacheStoreReplayBatch(*InnerCache, *ReplayWriter, KeyFilter, Requests, Owner, MoveTemp(OnComplete))
274 Иначе
276   Вызывает InnerCache->Put(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-941986"></a>

## UE::DerivedData::FCacheStoreReplay::Put::__anon388a29f30202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 269 · function

```
UE::DerivedData::FCacheStoreReplay::Put::__anon388a29f30202(const FCachePutRequest& Request)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает KeyFilter.IsMatch(Request.Record.GetKey())
```

<a id="sym-941987"></a>

## UE::DerivedData::FCacheStoreReplay::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 280 · function

```
void UE::DerivedData::FCacheStoreReplay::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 280–294

```
285 Объявляет — const auto IsKeyMatch = [this](const FCacheGetRequest& Request) { return KeyFilter.IsMatch(Request.Key); };
286 Если (ReplayWriter && MethodFilter.IsMatch(ECacheMethod::Get) && Algo::AnyOf(Requests, IsKeyMatch))
288   Операция — new TCacheStoreReplayBatch(*InnerCache, *ReplayWriter, KeyFilter, Requests, Owner, MoveTemp(OnComplete))
290 Иначе
292   Вызывает InnerCache->Get(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-941988"></a>

## UE::DerivedData::FCacheStoreReplay::Get::__anon388a29f30302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 285 · function

```
UE::DerivedData::FCacheStoreReplay::Get::__anon388a29f30302(const FCacheGetRequest& Request)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [this]
285 Возвращает KeyFilter.IsMatch(Request.Key)
```

<a id="sym-941989"></a>

## UE::DerivedData::FCacheStoreReplay::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 296 · function

```
void UE::DerivedData::FCacheStoreReplay::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 296–310

```
301 Объявляет — const auto IsKeyMatch = [this](const FCachePutValueRequest& Request) { return KeyFilter.IsMatch(Request.Key); };
302 Если (ReplayWriter && MethodFilter.IsMatch(ECacheMethod::PutValue) && Algo::AnyOf(Requests, IsKeyMatch))
304   Операция — new TCacheStoreReplayBatch(*InnerCache, *ReplayWriter, KeyFilter, Requests, Owner, MoveTemp(OnComplete))
306 Иначе
308   Вызывает InnerCache->PutValue(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-941990"></a>

## UE::DerivedData::FCacheStoreReplay::PutValue::__anon388a29f30402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 301 · function

```
UE::DerivedData::FCacheStoreReplay::PutValue::__anon388a29f30402(const FCachePutValueRequest& Request)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает KeyFilter.IsMatch(Request.Key)
```

<a id="sym-941991"></a>

## UE::DerivedData::FCacheStoreReplay::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 312 · function

```
void UE::DerivedData::FCacheStoreReplay::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 312–326

```
317 Объявляет — const auto IsKeyMatch = [this](const FCacheGetValueRequest& Request) { return KeyFilter.IsMatch(Request.Key); };
318 Если (ReplayWriter && MethodFilter.IsMatch(ECacheMethod::GetValue) && Algo::AnyOf(Requests, IsKeyMatch))
320   Операция — new TCacheStoreReplayBatch(*InnerCache, *ReplayWriter, KeyFilter, Requests, Owner, MoveTemp(OnComplete))
322 Иначе
324   Вызывает InnerCache->GetValue(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-941992"></a>

## UE::DerivedData::FCacheStoreReplay::GetValue::__anon388a29f30502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 317 · function

```
UE::DerivedData::FCacheStoreReplay::GetValue::__anon388a29f30502(const FCacheGetValueRequest& Request)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Возвращает KeyFilter.IsMatch(Request.Key)
```

<a id="sym-941993"></a>

## UE::DerivedData::FCacheStoreReplay::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 328 · function

```
void UE::DerivedData::FCacheStoreReplay::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 328–342

```
333 Объявляет — const auto IsKeyMatch = [this](const FCacheGetChunkRequest& Request) { return KeyFilter.IsMatch(Request.Key); };
334 Если (ReplayWriter && MethodFilter.IsMatch(ECacheMethod::GetChunks) && Algo::AnyOf(Requests, IsKeyMatch))
336   Операция — new TCacheStoreReplayBatch(*InnerCache, *ReplayWriter, KeyFilter, Requests, Owner, MoveTemp(OnComplete))
338 Иначе
340   Вызывает InnerCache->GetChunks(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-941994"></a>

## UE::DerivedData::FCacheStoreReplay::GetChunks::__anon388a29f30602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 333 · function

```
UE::DerivedData::FCacheStoreReplay::GetChunks::__anon388a29f30602(const FCacheGetChunkRequest& Request)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [this]
333 Возвращает KeyFilter.IsMatch(Request.Key)
```

<a id="sym-941995"></a>

## UE::DerivedData::FCacheStoreReplay::WorkerCreated

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 345 · function

```
void UE::DerivedData::FCacheStoreReplay::WorkerCreated(const FMultiprocessCreatedContext & Context)
```

AST · строки 345–348

```
347 Записывает в WorkerIdToState.FindOrAdd(Context.Id) значение true
```

<a id="sym-941996"></a>

## UE::DerivedData::FCacheStoreReplay::WorkerDetached

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 350 · function

```
void UE::DerivedData::FCacheStoreReplay::WorkerDetached(const FMultiprocessDetachedContext & Context)
```

AST · строки 350–356

```
352 Если (!Context.bAbnormalDetach)
354   Записывает в WorkerIdToState.FindOrAdd(Context.Id) значение false
```

<a id="sym-941997"></a>

## UE::DerivedData::FCacheStoreReplay::MergeWorkerReplays

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 358 · function

```
void UE::DerivedData::FCacheStoreReplay::MergeWorkerReplays()
```

AST · строки 358–383

```
360 Если (WorkerIdToState.IsEmpty())
362   Завершает вызов без значения
364 Объявляет — FCacheReplayForwardingReader ForwardReplay(*ReplayWriter);
365 Перебор — for (const TPair<int32, bool> Worker : WorkerIdToState)
367   Объявляет — const int32 WorkerId = Worker.Key;
368   Объявляет — FString WorkerReplayPath = ReplayPath;
369   Вызывает WorkerReplayPath.Appendf(TEXT(".worker%d.tmp"), WorkerId)
370   Если (Worker.Value)
372     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Replay: Skipped replay file '%ls' because its worker has not detached.", *WorkerReplayPath)
374     Переходит к следующей итерации — continue;
376   Если (ReadReplayFromFile(ForwardReplay, *WorkerReplayPath))
378     Вызывает IFileManager::Get().Delete(*WorkerReplayPath)
379     Вызывает UE_LOGF(LogDerivedDataCache, Display, "Replay: Merged replay file '%ls' from a worker process.", *WorkerReplayPath)
```

<a id="sym-941998"></a>

## UE::DerivedData::SaveBatchToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 389 · function

```
void UE::DerivedData::SaveBatchToCompactBinary(FCbWriter & Writer,const TConstArrayView<RequestType> Requests,const TConstArrayView<TCacheResponseFor<RequestType>> Responses,const ECacheMethod Method,const EPriority Priority)
```

AST · строки 389–412

```
396 Вызывает check(Requests.Num() == Responses.Num())
397 Вызывает Writer.BeginObject()
398 Операция — Writer << ANSITEXTVIEW("Method") << Method
399 Если (Priority != EPriority::Normal)
401   Операция — Writer << ANSITEXTVIEW("Priority") << Priority
403 Вызывает Writer.BeginArray(ANSITEXTVIEW("Requests"))
404 Объявляет — int32 Index = -1;
405 Перебор — for (const RequestType& Request : Requests)
407   Операция — ++Index
408   Вызывает SaveToCompactBinary(Writer, Request, &Responses.GetData()[Index])
410 Вызывает Writer.EndArray()
411 Вызывает Writer.EndObject()
```

<a id="sym-941999"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 414 · function

```
void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCachePutRequest> Requests,TConstArrayView<FCachePutResponse> Responses,EPriority Priority)
```

AST · строки 414–419

```
416 Объявляет — TCbWriter<512> Writer;
417 Вызывает SaveBatchToCompactBinary(Writer, Requests, Responses, ECacheMethod::Put, Priority)
418 Вызывает SerializeBatch(Writer)
```

<a id="sym-942000"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 421 · function

```
void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetRequest> Requests,TConstArrayView<FCacheGetResponse> Responses,EPriority Priority)
```

AST · строки 421–426

```
423 Объявляет — TCbWriter<512> Writer;
424 Вызывает SaveBatchToCompactBinary(Writer, Requests, Responses, ECacheMethod::Get, Priority)
425 Вызывает SerializeBatch(Writer)
```

