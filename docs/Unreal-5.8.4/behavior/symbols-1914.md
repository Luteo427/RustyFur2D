# Записи 1913001–1914000

[По модулям](README.md) · [Предыдущий том](symbols-1913.md) · [Следующий том](symbols-1915.md)

<a id="sym-1913001"></a>

## llvm::BitVector::clearBitsInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 487 · function

```
void llvm::BitVector::clearBitsInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 487–489

```
488 Вызывает applyMask<false, false>(Mask, MaskWords)
```

<a id="sym-1913002"></a>

## llvm::BitVector::setBitsNotInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 493 · function

```
void llvm::BitVector::setBitsNotInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 493–495

```
494 Вызывает applyMask<true, true>(Mask, MaskWords)
```

<a id="sym-1913003"></a>

## llvm::BitVector::clearBitsNotInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 499 · function

```
void llvm::BitVector::clearBitsNotInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 499–501

```
500 Вызывает applyMask<false, true>(Mask, MaskWords)
```

<a id="sym-1913004"></a>

## llvm::BitVector::NumBitWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 504 · function

```
unsigned llvm::BitVector::NumBitWords(unsigned S) const
```

AST · строки 504–506

```
505 Возвращает (S + BITWORD_SIZE-1) / BITWORD_SIZE
```

<a id="sym-1913005"></a>

## llvm::BitVector::set_unused_bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 509 · function

```
void llvm::BitVector::set_unused_bits(bool t=true)
```

AST · строки 509–524

```
511 Объявляет — unsigned UsedWords = NumBitWords(Size);
512 Если (Capacity > UsedWords)
513   Вызывает init_words(&Bits[UsedWords], (Capacity-UsedWords), t)
516 Объявляет — unsigned ExtraBits = Size % BITWORD_SIZE;
517 Если (ExtraBits)
518   Объявляет — BitWord ExtraBitMask = ~0UL << ExtraBits;
519   Если (t)
520     Обновляет Bits[UsedWords-1] операцией |= с ExtraBitMask
521   Иначе
522     Обновляет Bits[UsedWords-1] операцией &= с ~ExtraBitMask
```

<a id="sym-1913006"></a>

## llvm::BitVector::clear_unused_bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 527 · function

```
void llvm::BitVector::clear_unused_bits()
```

Передаёт управление set_unused_bits с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 527–529

```
528 Вызывает set_unused_bits(false)
```

<a id="sym-1913007"></a>

## llvm::BitVector::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 531 · function

```
void llvm::BitVector::grow(unsigned NewSize)
```

AST · строки 531–545

```
532 Записывает в Capacity значение std::max(NumBitWords(NewSize), Capacity * 2)
533 Вызывает assert(Capacity > 0 && "realloc-ing zero space")
536 Объявляет — BitWord *newBits = new BitWord[Capacity];
537 Если (Bits != nullptr)
538   Вызывает std::memcpy(newBits, Bits, NumBitWords(Size) * sizeof(BitWord))
539   Операция — delete[] Bits
541 Записывает в Bits значение newBits
544 Вызывает clear_unused_bits()
```

<a id="sym-1913008"></a>

## llvm::BitVector::init_words

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 547 · function

```
void llvm::BitVector::init_words(BitWord * B,unsigned NumWords,bool t)
```

AST · строки 547–549

```
548 Вызывает memset(B, 0 - (int)t, NumWords*sizeof(BitWord))
```

<a id="sym-1913009"></a>

## llvm::BitVector::applyMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 552 · function

```
void llvm::BitVector::applyMask(const uint32_t * Mask,unsigned MaskWords)
```

AST · строки 552–576

```
553 Операция — static_assert(BITWORD_SIZE % 32 == 0, "Unsupported BitWord size.");
554 Записывает в MaskWords значение std::min(MaskWords, (size() + 31) / 32)
555 Объявляет — const unsigned Scale = BITWORD_SIZE / 32;
556 Объявляет — unsigned i;
557 Цикл — for (i = 0; MaskWords >= Scale; ++i, MaskWords -= Scale)
558   Объявляет — BitWord BW = Bits[i];
560   Цикл — for (unsigned b = 0; b != BITWORD_SIZE; b += 32)
561     Объявляет — uint32_t M = *Mask++;
562     Если (InvertMask)
562       Записывает в M значение ~M
563     Если (AddBits)
563       Обновляет BW операцией |= с BitWord(M) << b
564     Иначе
564       Обновляет BW операцией &= с ~(BitWord(M) << b)
566   Записывает в Bits[i] значение BW
568 Цикл — for (unsigned b = 0; MaskWords; b += 32, --MaskWords)
569   Объявляет — uint32_t M = *Mask++;
570   Если (InvertMask)
570     Записывает в M значение ~M
571   Если (AddBits)
571     Обновляет Bits[i] операцией |= с BitWord(M) << b
572   Иначе
572     Обновляет Bits[i] операцией &= с ~(BitWord(M) << b)
574 Если (AddBits)
575   Вызывает clear_unused_bits()
```

<a id="sym-1913010"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/BitVector.h, строка 584 · function

```
void std::swap(llvm::BitVector & LHS,llvm::BitVector & RHS)
```

Передаёт управление LHS.swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 584–586

```
585 Вызывает LHS.swap(RHS)
```

<a id="sym-1913011"></a>

## llvm::DAGDeltaAlgorithm::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DAGDeltaAlgorithm.h, строка 39 · prototype

```
void llvm::DAGDeltaAlgorithm::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913012"></a>

## llvm::DAGDeltaAlgorithm::~DAGDeltaAlgorithm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DAGDeltaAlgorithm.h, строка 49 · function

```
llvm::DAGDeltaAlgorithm::~DAGDeltaAlgorithm()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1913013"></a>

## llvm::DAGDeltaAlgorithm::Run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DAGDeltaAlgorithm.h, строка 63 · prototype

```
changeset_ty llvm::DAGDeltaAlgorithm::Run(const changeset_ty & Changes,const std::vector<edge_ty> & Dependencies)
```

Комментарий исходника

```
Run - Minimize the DAG formed by the \p Changes vertices and the
\p Dependencies edges by executing \see ExecuteOneTest() on subsets of
changes and returning the smallest set which still satisfies the test
predicate and the input \p Dependencies.

\param Changes The list of changes.

\param Dependencies The list of dependencies amongst changes. For each
(x,y) in \p Dependencies, both x and y must be in \p Changes. The
minimization algorithm guarantees that for each tested changed set S,
\f$ x \in S \f$ implies \f$ y \in S \f$. It is an error to have cyclic
dependencies.
```

<a id="sym-1913014"></a>

## llvm::DAGDeltaAlgorithm::UpdatedSearchState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DAGDeltaAlgorithm.h, строка 67 · function

```
void llvm::DAGDeltaAlgorithm::UpdatedSearchState(const changeset_ty & Changes,const changesetlist_ty & Sets,const changeset_ty & Required)
```

AST · строки 67–69

```
69 Пустое тело функции.
```

<a id="sym-1913015"></a>

## llvm::DAGDeltaAlgorithm::ExecuteOneTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DAGDeltaAlgorithm.h, строка 72 · prototype

```
bool llvm::DAGDeltaAlgorithm::ExecuteOneTest(const changeset_ty & S)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1913016"></a>

## llvm::DeltaAlgorithm::GetTestResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 53 · prototype

```
bool llvm::DeltaAlgorithm::GetTestResult(const changeset_ty & Changes)
```

Комментарий исходника

```
GetTestResult - Get the test result for the \p Changes from the
cache, executing the test if necessary.

\param Changes - The change set to test.
\return - The test result.
```

<a id="sym-1913017"></a>

## llvm::DeltaAlgorithm::Split

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 56 · prototype

```
void llvm::DeltaAlgorithm::Split(const changeset_ty & S,changesetlist_ty & Res)
```

Комментарий исходника

```
Split - Partition a set of changes \p S into one or two subsets.
```

<a id="sym-1913018"></a>

## llvm::DeltaAlgorithm::Delta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 60 · prototype

```
changeset_ty llvm::DeltaAlgorithm::Delta(const changeset_ty & Changes,const changesetlist_ty & Sets)
```

Комментарий исходника

```
Delta - Minimize a set of \p Changes which has been partioned into
smaller sets, by attempting to remove individual subsets.
```

<a id="sym-1913019"></a>

## llvm::DeltaAlgorithm::Search

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 69 · prototype

```
bool llvm::DeltaAlgorithm::Search(const changeset_ty & Changes,const changesetlist_ty & Sets,changeset_ty & Res)
```

Комментарий исходника

```
Search - Search for a subset (or subsets) in \p Sets which can be
removed from \p Changes while still satisfying the predicate.

\param Res - On success, a subset of Changes which satisfies the
predicate.
\return - True on success.
```

<a id="sym-1913020"></a>

## llvm::DeltaAlgorithm::UpdatedSearchState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 74 · function

```
void llvm::DeltaAlgorithm::UpdatedSearchState(const changeset_ty & Changes,const changesetlist_ty & Sets)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1913021"></a>

## llvm::DeltaAlgorithm::ExecuteOneTest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 78 · prototype

```
bool llvm::DeltaAlgorithm::ExecuteOneTest(const changeset_ty & S)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1913022"></a>

## llvm::DeltaAlgorithm::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 80 · prototype

```
DeltaAlgorithm & llvm::DeltaAlgorithm::operator =(const DeltaAlgorithm &)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1913023"></a>

## llvm::DeltaAlgorithm::~DeltaAlgorithm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 83 · prototype

```
llvm::DeltaAlgorithm::~DeltaAlgorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913024"></a>

## llvm::DeltaAlgorithm::Run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DeltaAlgorithm.h, строка 88 · prototype

```
changeset_ty llvm::DeltaAlgorithm::Run(const changeset_ty & Changes)
```

Комментарий исходника

```
Run - Minimize the set \p Changes by executing \see ExecuteOneTest() on
subsets of changes and returning the smallest set which still satisfies
the test predicate.
```

<a id="sym-1913025"></a>

## llvm::detail::DenseMapPair::getFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 43 · function

```
KeyT & llvm::detail::DenseMapPair::getFirst()
```

Границы Ctags · строки 43–43

```
43 Возвращает std::pair<KeyT, ValueT>::first
```

<a id="sym-1913026"></a>

## llvm::detail::DenseMapPair::getFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 44 · function

```
const KeyT & llvm::detail::DenseMapPair::getFirst() const
```

Границы Ctags · строки 44–44

```
44 Возвращает std::pair<KeyT, ValueT>::first
```

<a id="sym-1913027"></a>

## llvm::detail::DenseMapPair::getSecond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 45 · function

```
ValueT & llvm::detail::DenseMapPair::getSecond()
```

Границы Ctags · строки 45–45

```
45 Возвращает std::pair<KeyT, ValueT>::second
```

<a id="sym-1913028"></a>

## llvm::detail::DenseMapPair::getSecond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 46 · function

```
const ValueT & llvm::detail::DenseMapPair::getSecond() const
```

Границы Ctags · строки 46–46

```
46 Возвращает std::pair<KeyT, ValueT>::second
```

<a id="sym-1913029"></a>

## llvm::DenseMapBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 70 · function

```
iterator llvm::DenseMapBase::begin()
```

AST · строки 70–76

```
73 Если (empty())
74   Возвращает end()
75 Возвращает makeIterator(getBuckets(), getBucketsEnd(), *this)
```

<a id="sym-1913030"></a>

## llvm::DenseMapBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 77 · function

```
iterator llvm::DenseMapBase::end()
```

AST · строки 77–79

```
78 Возвращает makeIterator(getBucketsEnd(), getBucketsEnd(), *this, true)
```

<a id="sym-1913031"></a>

## llvm::DenseMapBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 80 · function

```
const_iterator llvm::DenseMapBase::begin() const
```

AST · строки 80–84

```
81 Если (empty())
82   Возвращает end()
83 Возвращает makeConstIterator(getBuckets(), getBucketsEnd(), *this)
```

<a id="sym-1913032"></a>

## llvm::DenseMapBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 85 · function

```
const_iterator llvm::DenseMapBase::end() const
```

AST · строки 85–87

```
86 Возвращает makeConstIterator(getBucketsEnd(), getBucketsEnd(), *this, true)
```

<a id="sym-1913033"></a>

## llvm::DenseMapBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 89 · function

```
bool llvm::DenseMapBase::empty() const
```

AST · строки 89–89

```
89 Возвращает getNumEntries() == 0
```

<a id="sym-1913034"></a>

## llvm::DenseMapBase::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 90 · function

```
unsigned llvm::DenseMapBase::size() const
```

Возвращает результат getNumEntries без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает getNumEntries()
```

<a id="sym-1913035"></a>

## llvm::DenseMapBase::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 94 · function

```
void llvm::DenseMapBase::reserve(size_type NumEntries)
```

AST · строки 94–99

```
95 Объявляет — auto NumBuckets = getMinBucketToReserveForEntries(NumEntries);
96 Вызывает incrementEpoch()
97 Если (NumBuckets > getNumBuckets())
98   Вызывает grow(NumBuckets)
```

<a id="sym-1913036"></a>

## llvm::DenseMapBase::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 101 · function

```
void llvm::DenseMapBase::resize(size_type NumEntries)
```

Передаёт управление reserve с аргументами NumEntries. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает reserve(NumEntries)
```

<a id="sym-1913037"></a>

## llvm::DenseMapBase::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 103 · function

```
void llvm::DenseMapBase::clear()
```

AST · строки 103–137

```
104 Вызывает incrementEpoch()
105 Если (getNumEntries() == 0 && getNumTombstones() == 0)
106   Завершает вызов без значения
110 Если (getNumEntries() * 4 < getNumBuckets() && getNumBuckets() > 64)
111   Вызывает shrink_and_clear()
112   Завершает вызов без значения
115 Объявляет — const KeyT EmptyKey = getEmptyKey();
116 Если (std::is_trivially_destructible_v<ValueT>)
118   Цикл — for (BucketT *P = getBuckets(), *E = getBucketsEnd(); P != E; ++P)
119     Записывает в P->getFirst() значение EmptyKey
120 Иначе
121   Объявляет — const KeyT TombstoneKey = getTombstoneKey();
122   Объявляет — unsigned NumEntries = getNumEntries();
123   Цикл — for (BucketT *P = getBuckets(), *E = getBucketsEnd(); P != E; ++P)
124     Если (!KeyInfoT::isEqual(P->getFirst(), EmptyKey))
125       Если (!KeyInfoT::isEqual(P->getFirst(), TombstoneKey))
126         Вызывает P->getSecond().~ValueT()
127         Операция — --NumEntries
129       Записывает в P->getFirst() значение EmptyKey
132   Вызывает assert(NumEntries == 0 && "Node count imbalance!")
133   Операция — (void)NumEntries
135 Вызывает setNumEntries(0)
136 Вызывает setNumTombstones(0)
```

<a id="sym-1913038"></a>

## llvm::DenseMapBase::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 140 · function

```
bool llvm::DenseMapBase::contains(KeyT Val) const
```

AST · строки 140–142

```
141 Возвращает doFind(Val) != nullptr
```

<a id="sym-1913039"></a>

## llvm::DenseMapBase::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 145 · function

```
size_type llvm::DenseMapBase::count(KeyT Val) const
```

AST · строки 145–147

```
146 Возвращает contains(Val) ? 1 : 0
```

<a id="sym-1913040"></a>

## llvm::DenseMapBase::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 149 · function

```
iterator llvm::DenseMapBase::find(KeyT Val)
```

AST · строки 149–155

```
150 Если (BucketT *Bucket = doFind(Val))
151   Возвращает makeIterator( Bucket, getBucketsEnd(), *this, true)
154 Возвращает end()
```

<a id="sym-1913041"></a>

## llvm::DenseMapBase::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 156 · function

```
const_iterator llvm::DenseMapBase::find(KeyT Val) const
```

AST · строки 156–162

```
157 Если (const BucketT *Bucket = doFind(Val))
158   Возвращает makeConstIterator( Bucket, getBucketsEnd(), *this, true)
161 Возвращает end()
```

<a id="sym-1913042"></a>

## llvm::DenseMapBase::find_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 169 · function

```
iterator llvm::DenseMapBase::find_as(const LookupKeyT & Val)
```

AST · строки 169–175

```
170 Если (BucketT *Bucket = doFind(Val))
171   Возвращает makeIterator( Bucket, getBucketsEnd(), *this, true)
174 Возвращает end()
```

<a id="sym-1913043"></a>

## llvm::DenseMapBase::find_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 177 · function

```
const_iterator llvm::DenseMapBase::find_as(const LookupKeyT & Val) const
```

AST · строки 177–183

```
178 Если (const BucketT *Bucket = doFind(Val))
179   Возвращает makeConstIterator( Bucket, getBucketsEnd(), *this, true)
182 Возвращает end()
```

<a id="sym-1913044"></a>

## llvm::DenseMapBase::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 187 · function

```
ValueT llvm::DenseMapBase::lookup(KeyT Val) const
```

AST · строки 187–191

```
188 Если (const BucketT *Bucket = doFind(Val))
189   Возвращает Bucket->getSecond()
190 Возвращает ValueT()
```

<a id="sym-1913045"></a>

## llvm::DenseMapBase::at

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 195 · function

```
const ValueT & llvm::DenseMapBase::at(KeyT Val) const
```

Границы Ctags · строки 195–199

```
196 Объявляет — auto Iter = this->find(std::move(Val));
197 Вызывает assert(Iter != this->end() && "DenseMap::at failed due to a missing key")
198 Возвращает Iter->second
```

<a id="sym-1913046"></a>

## llvm::DenseMapBase::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 204 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::insert(const std::pair<KeyT,ValueT> & KV)
```

Возвращает результат try_emplace с аргументами KV.first, KV.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–206

```
205 Возвращает try_emplace(KV.first, KV.second)
```

<a id="sym-1913047"></a>

## llvm::DenseMapBase::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 211 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::insert(std::pair<KeyT,ValueT> && KV)
```

AST · строки 211–213

```
212 Возвращает try_emplace(std::move(KV.first), std::move(KV.second))
```

<a id="sym-1913048"></a>

## llvm::DenseMapBase::try_emplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 219 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::try_emplace(KeyT && Key,Ts &&...Args)
```

AST · строки 219–234

```
220 Объявляет — BucketT *TheBucket;
221 Если (LookupBucketFor(Key, TheBucket))
222   Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), false)
228 Записывает в TheBucket значение InsertIntoBucket(TheBucket, std::move(Key), std::forward<Ts>(Args)...)
230 Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), true)
```

<a id="sym-1913049"></a>

## llvm::DenseMapBase::try_emplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 240 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::try_emplace(const KeyT & Key,Ts &&...Args)
```

AST · строки 240–254

```
241 Объявляет — BucketT *TheBucket;
242 Если (LookupBucketFor(Key, TheBucket))
243   Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), false)
249 Записывает в TheBucket значение InsertIntoBucket(TheBucket, Key, std::forward<Ts>(Args)...)
250 Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), true)
```

<a id="sym-1913050"></a>

## llvm::DenseMapBase::insert_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 262 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::insert_as(std::pair<KeyT,ValueT> && KV,const LookupKeyT & Val)
```

AST · строки 262–278

```
264 Объявляет — BucketT *TheBucket;
265 Если (LookupBucketFor(Val, TheBucket))
266   Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), false)
272 Записывает в TheBucket значение InsertIntoBucketWithLookup(TheBucket, std::move(KV.first), std::move(KV.second), Val)
274 Возвращает std::make_pair(makeIterator(TheBucket, getBucketsEnd(), *this, true), true)
```

<a id="sym-1913051"></a>

## llvm::DenseMapBase::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 281 · function

```
void llvm::DenseMapBase::insert(InputIt I,InputIt E)
```

AST · строки 281–284

```
282 Цикл — for (; I != E; ++I)
283   Вызывает insert(*I)
```

<a id="sym-1913052"></a>

## llvm::DenseMapBase::insert_or_assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 287 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::insert_or_assign(const KeyT & Key,V && Val)
```

AST · строки 287–292

```
288 Объявляет — auto Ret = try_emplace(Key, std::forward<V>(Val));
289 Если (!Ret.second)
290   Записывает в Ret.first->second значение std::forward<V>(Val)
291 Возвращает Ret
```

<a id="sym-1913053"></a>

## llvm::DenseMapBase::insert_or_assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 295 · function

```
std::pair<iterator,bool> llvm::DenseMapBase::insert_or_assign(KeyT && Key,V && Val)
```

AST · строки 295–300

```
296 Объявляет — auto Ret = try_emplace(std::move(Key), std::forward<V>(Val));
297 Если (!Ret.second)
298   Записывает в Ret.first->second значение std::forward<V>(Val)
299 Возвращает Ret
```

<a id="sym-1913054"></a>

## llvm::DenseMapBase::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 302 · function

```
bool llvm::DenseMapBase::erase(const KeyT & Val)
```

AST · строки 302–312

```
303 Объявляет — BucketT *TheBucket = doFind(Val);
304 Если (!TheBucket)
305   Возвращает false
307 Вызывает TheBucket->getSecond().~ValueT()
308 Записывает в TheBucket->getFirst() значение getTombstoneKey()
309 Вызывает decrementNumEntries()
310 Вызывает incrementNumTombstones()
311 Возвращает true
```

<a id="sym-1913055"></a>

## llvm::DenseMapBase::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 313 · function

```
void llvm::DenseMapBase::erase(iterator I)
```

AST · строки 313–319

```
314 Объявляет — BucketT *TheBucket = &*I;
315 Вызывает TheBucket->getSecond().~ValueT()
316 Записывает в TheBucket->getFirst() значение getTombstoneKey()
317 Вызывает decrementNumEntries()
318 Вызывает incrementNumTombstones()
```

<a id="sym-1913056"></a>

## llvm::DenseMapBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 321 · function

```
ValueT & llvm::DenseMapBase::operator [](const KeyT & Key)
```

Границы Ctags · строки 321–327

```
322 Объявляет — BucketT *TheBucket;
323 Если (LookupBucketFor(Key, TheBucket))
324   Возвращает TheBucket->second
326 Возвращает InsertIntoBucket(TheBucket, Key)->second
```

<a id="sym-1913057"></a>

## llvm::DenseMapBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 329 · function

```
ValueT & llvm::DenseMapBase::operator [](KeyT && Key)
```

Границы Ctags · строки 329–335

```
330 Объявляет — BucketT *TheBucket;
331 Если (LookupBucketFor(Key, TheBucket))
332   Возвращает TheBucket->second
334 Возвращает InsertIntoBucket(TheBucket, std::move(Key))->second
```

<a id="sym-1913058"></a>

## llvm::DenseMapBase::isPointerIntoBucketsArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 340 · function

```
bool llvm::DenseMapBase::isPointerIntoBucketsArray(const void * Ptr) const
```

AST · строки 340–342

```
341 Возвращает Ptr >= getBuckets() && Ptr < getBucketsEnd()
```

<a id="sym-1913059"></a>

## llvm::DenseMapBase::getPointerIntoBucketsArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 347 · function

```
const void * llvm::DenseMapBase::getPointerIntoBucketsArray() const
```

Возвращает результат getBuckets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает getBuckets()
```

<a id="sym-1913060"></a>

## llvm::DenseMapBase::DenseMapBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 350 · prototype

```
llvm::DenseMapBase::DenseMapBase()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913061"></a>

## llvm::DenseMapBase::destroyAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 352 · function

```
void llvm::DenseMapBase::destroyAll()
```

AST · строки 352–363

```
353 Если (getNumBuckets() == 0)
354   Завершает вызов без значения
356 Объявляет — const KeyT EmptyKey = getEmptyKey(), TombstoneKey = getTombstoneKey();
357 Цикл — for (BucketT *P = getBuckets(), *E = getBucketsEnd(); P != E; ++P)
358   Если (!KeyInfoT::isEqual(P->getFirst(), EmptyKey) && !KeyInfoT::isEqual(P->getFirst(), TombstoneKey))
360     Вызывает P->getSecond().~ValueT()
361   Вызывает P->getFirst().~KeyT()
```

<a id="sym-1913062"></a>

## llvm::DenseMapBase::initEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 365 · function

```
void llvm::DenseMapBase::initEmpty()
```

AST · строки 365–374

```
366 Вызывает setNumEntries(0)
367 Вызывает setNumTombstones(0)
369 Вызывает assert((getNumBuckets() & (getNumBuckets() - 1)) == 0 && "# initial buckets must be a power of two!")
371 Объявляет — const KeyT EmptyKey = getEmptyKey();
372 Цикл — for (BucketT *B = getBuckets(), *E = getBucketsEnd(); B != E; ++B)
373   Операция — ::new (&B->getFirst()) KeyT(EmptyKey)
```

<a id="sym-1913063"></a>

## llvm::DenseMapBase::getMinBucketToReserveForEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 378 · function

```
unsigned llvm::DenseMapBase::getMinBucketToReserveForEntries(unsigned NumEntries)
```

AST · строки 378–385

```
380 Если (NumEntries == 0)
381   Возвращает 0
384 Возвращает NextPowerOf2(NumEntries * 4 / 3 + 1)
```

<a id="sym-1913064"></a>

## llvm::DenseMapBase::moveFromOldBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 387 · function

```
void llvm::DenseMapBase::moveFromOldBuckets(BucketT * OldBucketsBegin,BucketT * OldBucketsEnd)
```

AST · строки 387–410

```
388 Вызывает initEmpty()
391 Объявляет — const KeyT EmptyKey = getEmptyKey();
392 Объявляет — const KeyT TombstoneKey = getTombstoneKey();
393 Цикл — for (BucketT *B = OldBucketsBegin, *E = OldBucketsEnd; B != E; ++B)
394   Если (!KeyInfoT::isEqual(B->getFirst(), EmptyKey) && !KeyInfoT::isEqual(B->getFirst(), TombstoneKey))
397     Объявляет — BucketT *DestBucket;
398     Объявляет — bool FoundVal = LookupBucketFor(B->getFirst(), DestBucket);
399     Операция — (void)FoundVal
400     Вызывает assert(!FoundVal && "Key already in new map?")
401     Записывает в DestBucket->getFirst() значение std::move(B->getFirst())
402     Операция — ::new (&DestBucket->getSecond()) ValueT(std::move(B->getSecond()))
403     Вызывает incrementNumEntries()
406     Вызывает B->getSecond().~ValueT()
408   Вызывает B->getFirst().~KeyT()
```

<a id="sym-1913065"></a>

## llvm::DenseMapBase::copyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 413 · function

```
void llvm::DenseMapBase::copyFrom(const DenseMapBase<OtherBaseT,KeyT,ValueT,KeyInfoT,BucketT> & other)
```

AST · строки 413–438

```
415 Вызывает assert(&other != this)
416 Вызывает assert(getNumBuckets() == other.getNumBuckets())
418 Вызывает setNumEntries(other.getNumEntries())
419 Вызывает setNumTombstones(other.getNumTombstones())
421 Объявляет — BucketT *Buckets = getBuckets();
422 Объявляет — const BucketT *OtherBuckets = other.getBuckets();
423 Объявляет — const size_t NumBuckets = getNumBuckets();
424 Если (std::is_trivially_copyable_v<KeyT> && std::is_trivially_copyable_v<ValueT>)
426   Вызывает memcpy(reinterpret_cast<void *>(Buckets), OtherBuckets, NumBuckets * sizeof(BucketT))
428 Иначе
429   Объявляет — const KeyT EmptyKey = getEmptyKey();
430   Объявляет — const KeyT TombstoneKey = getTombstoneKey();
431   Цикл — for (size_t I = 0; I < NumBuckets; ++I)
432     Операция — ::new (&Buckets[I].getFirst()) KeyT(OtherBuckets[I].getFirst())
433     Если (!KeyInfoT::isEqual(Buckets[I].getFirst(), EmptyKey) && !KeyInfoT::isEqual(Buckets[I].getFirst(), TombstoneKey))
435       Операция — ::new (&Buckets[I].getSecond()) ValueT(OtherBuckets[I].getSecond())
```

<a id="sym-1913066"></a>

## llvm::DenseMapBase::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 440 · function

```
unsigned llvm::DenseMapBase::getHashValue(const KeyT & Val)
```

Возвращает результат KeyInfoT::getHashValue с аргументами Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–442

```
441 Возвращает KeyInfoT::getHashValue(Val)
```

<a id="sym-1913067"></a>

## llvm::DenseMapBase::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 445 · function

```
unsigned llvm::DenseMapBase::getHashValue(const LookupKeyT & Val)
```

Возвращает результат KeyInfoT::getHashValue с аргументами Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–447

```
446 Возвращает KeyInfoT::getHashValue(Val)
```

<a id="sym-1913068"></a>

## llvm::DenseMapBase::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 449 · function

```
const KeyT llvm::DenseMapBase::getEmptyKey()
```

AST · строки 449–453

```
450 Операция — static_assert(std::is_base_of_v<DenseMapBase, DerivedT>, "Must pass the derived type to this template!");
452 Возвращает KeyInfoT::getEmptyKey()
```

<a id="sym-1913069"></a>

## llvm::DenseMapBase::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 455 · function

```
const KeyT llvm::DenseMapBase::getTombstoneKey()
```

Возвращает результат KeyInfoT::getTombstoneKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–455

```
455 Возвращает KeyInfoT::getTombstoneKey()
```

<a id="sym-1913070"></a>

## llvm::DenseMapBase::makeIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 458 · function

```
iterator llvm::DenseMapBase::makeIterator(BucketT * P,BucketT * E,DebugEpochBase & Epoch,bool NoAdvance=false)
```

Возвращает результат iterator с аргументами P, E, Epoch, NoAdvance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает iterator(P, E, Epoch, NoAdvance)
```

<a id="sym-1913071"></a>

## llvm::DenseMapBase::makeConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 463 · function

```
const_iterator llvm::DenseMapBase::makeConstIterator(const BucketT * P,const BucketT * E,const DebugEpochBase & Epoch,const bool NoAdvance=false) const
```

Возвращает результат const_iterator с аргументами P, E, Epoch, NoAdvance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–467

```
466 Возвращает const_iterator(P, E, Epoch, NoAdvance)
```

<a id="sym-1913072"></a>

## llvm::DenseMapBase::getNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 469 · function

```
unsigned llvm::DenseMapBase::getNumEntries() const
```

AST · строки 469–471

```
470 Возвращает static_cast<const DerivedT *>(this)->getNumEntries()
```

<a id="sym-1913073"></a>

## llvm::DenseMapBase::setNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 473 · function

```
void llvm::DenseMapBase::setNumEntries(unsigned Num)
```

AST · строки 473–475

```
474 Вызывает static_cast<DerivedT *>(this)->setNumEntries(Num)
```

<a id="sym-1913074"></a>

## llvm::DenseMapBase::incrementNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 477 · function

```
void llvm::DenseMapBase::incrementNumEntries()
```

AST · строки 477–477

```
477 Вызывает setNumEntries(getNumEntries() + 1)
```

<a id="sym-1913075"></a>

## llvm::DenseMapBase::decrementNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 479 · function

```
void llvm::DenseMapBase::decrementNumEntries()
```

AST · строки 479–479

```
479 Вызывает setNumEntries(getNumEntries() - 1)
```

<a id="sym-1913076"></a>

## llvm::DenseMapBase::getNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 481 · function

```
unsigned llvm::DenseMapBase::getNumTombstones() const
```

AST · строки 481–483

```
482 Возвращает static_cast<const DerivedT *>(this)->getNumTombstones()
```

<a id="sym-1913077"></a>

## llvm::DenseMapBase::setNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 485 · function

```
void llvm::DenseMapBase::setNumTombstones(unsigned Num)
```

AST · строки 485–487

```
486 Вызывает static_cast<DerivedT *>(this)->setNumTombstones(Num)
```

<a id="sym-1913078"></a>

## llvm::DenseMapBase::incrementNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 489 · function

```
void llvm::DenseMapBase::incrementNumTombstones()
```

AST · строки 489–489

```
489 Вызывает setNumTombstones(getNumTombstones() + 1)
```

<a id="sym-1913079"></a>

## llvm::DenseMapBase::decrementNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 491 · function

```
void llvm::DenseMapBase::decrementNumTombstones()
```

AST · строки 491–491

```
491 Вызывает setNumTombstones(getNumTombstones() - 1)
```

<a id="sym-1913080"></a>

## llvm::DenseMapBase::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 493 · function

```
const BucketT * llvm::DenseMapBase::getBuckets() const
```

AST · строки 493–495

```
494 Возвращает static_cast<const DerivedT *>(this)->getBuckets()
```

<a id="sym-1913081"></a>

## llvm::DenseMapBase::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 497 · function

```
BucketT * llvm::DenseMapBase::getBuckets()
```

AST · строки 497–497

```
497 Возвращает static_cast<DerivedT *>(this)->getBuckets()
```

<a id="sym-1913082"></a>

## llvm::DenseMapBase::getNumBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 499 · function

```
unsigned llvm::DenseMapBase::getNumBuckets() const
```

AST · строки 499–501

```
500 Возвращает static_cast<const DerivedT *>(this)->getNumBuckets()
```

<a id="sym-1913083"></a>

## llvm::DenseMapBase::getBucketsEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 503 · function

```
BucketT * llvm::DenseMapBase::getBucketsEnd()
```

AST · строки 503–503

```
503 Возвращает getBuckets() + getNumBuckets()
```

<a id="sym-1913084"></a>

## llvm::DenseMapBase::getBucketsEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 505 · function

```
const BucketT * llvm::DenseMapBase::getBucketsEnd() const
```

AST · строки 505–507

```
506 Возвращает getBuckets() + getNumBuckets()
```

<a id="sym-1913085"></a>

## llvm::DenseMapBase::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 509 · function

```
void llvm::DenseMapBase::grow(unsigned AtLeast)
```

AST · строки 509–509

```
509 Вызывает static_cast<DerivedT *>(this)->grow(AtLeast)
```

<a id="sym-1913086"></a>

## llvm::DenseMapBase::shrink_and_clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 511 · function

```
void llvm::DenseMapBase::shrink_and_clear()
```

AST · строки 511–511

```
511 Вызывает static_cast<DerivedT *>(this)->shrink_and_clear()
```

<a id="sym-1913087"></a>

## llvm::DenseMapBase::InsertIntoBucket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 514 · function

```
BucketT * llvm::DenseMapBase::InsertIntoBucket(BucketT * TheBucket,KeyArg && Key,ValueArgs &&...Values)
```

AST · строки 514–521

```
516 Записывает в TheBucket значение InsertIntoBucketImpl(Key, TheBucket)
518 Записывает в TheBucket->getFirst() значение std::forward<KeyArg>(Key)
519 Операция — ::new (&TheBucket->getSecond()) ValueT(std::forward<ValueArgs>(Values)...)
520 Возвращает TheBucket
```

<a id="sym-1913088"></a>

## llvm::DenseMapBase::InsertIntoBucketWithLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 524 · function

```
BucketT * llvm::DenseMapBase::InsertIntoBucketWithLookup(BucketT * TheBucket,KeyT && Key,ValueT && Value,LookupKeyT & Lookup)
```

AST · строки 524–531

```
526 Записывает в TheBucket значение InsertIntoBucketImpl(Lookup, TheBucket)
528 Записывает в TheBucket->getFirst() значение std::move(Key)
529 Операция — ::new (&TheBucket->getSecond()) ValueT(std::move(Value))
530 Возвращает TheBucket
```

<a id="sym-1913089"></a>

## llvm::DenseMapBase::InsertIntoBucketImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 534 · function

```
BucketT * llvm::DenseMapBase::InsertIntoBucketImpl(const LookupKeyT & Lookup,BucketT * TheBucket)
```

AST · строки 534–570

```
535 Вызывает incrementEpoch()
546 Объявляет — unsigned NewNumEntries = getNumEntries() + 1;
547 Объявляет — unsigned NumBuckets = getNumBuckets();
548 Если (LLVM_UNLIKELY(NewNumEntries * 4 >= NumBuckets * 3))
549   Вызывает this->grow(NumBuckets * 2)
550   Вызывает LookupBucketFor(Lookup, TheBucket)
551   Записывает в NumBuckets значение getNumBuckets()
552 Иначе
552   Если (LLVM_UNLIKELY(NumBuckets - (NewNumEntries + getNumTombstones()) <= NumBuckets / 8))
555     Вызывает this->grow(NumBuckets)
556     Вызывает LookupBucketFor(Lookup, TheBucket)
558 Вызывает assert(TheBucket)
562 Вызывает incrementNumEntries()
565 Объявляет — const KeyT EmptyKey = getEmptyKey();
566 Если (!KeyInfoT::isEqual(TheBucket->getFirst(), EmptyKey))
567   Вызывает decrementNumTombstones()
569 Возвращает TheBucket
```

<a id="sym-1913090"></a>

## llvm::DenseMapBase::doFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 572 · function

```
BucketT * llvm::DenseMapBase::doFind(const LookupKeyT & Val)
```

AST · строки 572–593

```
573 Объявляет — BucketT *BucketsPtr = getBuckets();
574 Объявляет — const unsigned NumBuckets = getNumBuckets();
575 Если (NumBuckets == 0)
576   Возвращает nullptr
578 Объявляет — const KeyT EmptyKey = getEmptyKey();
579 Объявляет — unsigned BucketNo = getHashValue(Val) & (NumBuckets - 1);
580 Объявляет — unsigned ProbeAmt = 1;
581 Цикл с условием — while (true)
582   Объявляет — BucketT *Bucket = BucketsPtr + BucketNo;
583   Если (LLVM_LIKELY(KeyInfoT::isEqual(Val, Bucket->getFirst())))
584     Возвращает Bucket
585   Если (LLVM_LIKELY(KeyInfoT::isEqual(Bucket->getFirst(), EmptyKey)))
586     Возвращает nullptr
590   Обновляет BucketNo операцией += с ProbeAmt++
591   Обновляет BucketNo операцией &= с NumBuckets - 1
```

<a id="sym-1913091"></a>

## llvm::DenseMapBase::doFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 596 · function

```
const BucketT * llvm::DenseMapBase::doFind(const LookupKeyT & Val) const
```

AST · строки 596–598

```
597 Возвращает const_cast<DenseMapBase *>(this)->doFind(Val)
```

<a id="sym-1913092"></a>

## llvm::DenseMapBase::LookupBucketFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 605 · function

```
bool llvm::DenseMapBase::LookupBucketFor(const LookupKeyT & Val,BucketT * & FoundBucket)
```

AST · строки 605–652

```
606 Объявляет — BucketT *BucketsPtr = getBuckets();
607 Объявляет — const unsigned NumBuckets = getNumBuckets();
609 Если (NumBuckets == 0)
610   Записывает в FoundBucket значение nullptr
611   Возвращает false
615 Объявляет — BucketT *FoundTombstone = nullptr;
616 Объявляет — const KeyT EmptyKey = getEmptyKey();
617 Объявляет — const KeyT TombstoneKey = getTombstoneKey();
618 Вызывает assert(!KeyInfoT::isEqual(Val, EmptyKey) && !KeyInfoT::isEqual(Val, TombstoneKey) && "Empty/Tombstone value shouldn't be inserted into map!")
622 Объявляет — unsigned BucketNo = getHashValue(Val) & (NumBuckets - 1);
623 Объявляет — unsigned ProbeAmt = 1;
624 Цикл с условием — while (true)
625   Объявляет — BucketT *ThisBucket = BucketsPtr + BucketNo;
627   Если (LLVM_LIKELY(KeyInfoT::isEqual(Val, ThisBucket->getFirst())))
628     Записывает в FoundBucket значение ThisBucket
629     Возвращает true
634   Если (LLVM_LIKELY(KeyInfoT::isEqual(ThisBucket->getFirst(), EmptyKey)))
637     Записывает в FoundBucket значение FoundTombstone ? FoundTombstone : ThisBucket
638     Возвращает false
643   Если (KeyInfoT::isEqual(ThisBucket->getFirst(), TombstoneKey) && !FoundTombstone)
645     Записывает в FoundTombstone значение ThisBucket
649   Обновляет BucketNo операцией += с ProbeAmt++
650   Обновляет BucketNo операцией &= с (NumBuckets - 1)
```

<a id="sym-1913093"></a>

## llvm::DenseMapBase::getMemorySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 659 · function

```
size_t llvm::DenseMapBase::getMemorySize() const
```

AST · строки 659–659

```
659 Возвращает getNumBuckets() * sizeof(BucketT)
```

<a id="sym-1913094"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 670 · function

```
bool llvm::operator ==(const DenseMapBase<DerivedT,KeyT,ValueT,KeyInfoT,BucketT> & LHS,const DenseMapBase<DerivedT,KeyT,ValueT,KeyInfoT,BucketT> & RHS)
```

AST · строки 670–683

```
673 Если (LHS.size() != RHS.size())
674   Возвращает false
676 Перебор — for (auto &KV : LHS)
677   Объявляет — auto I = RHS.find(KV.first);
678   Если (I == RHS.end() || I->second != KV.second)
679     Возвращает false
682 Возвращает true
```

<a id="sym-1913095"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 690 · function

```
bool llvm::operator !=(const DenseMapBase<DerivedT,KeyT,ValueT,KeyInfoT,BucketT> & LHS,const DenseMapBase<DerivedT,KeyT,ValueT,KeyInfoT,BucketT> & RHS)
```

AST · строки 690–694

```
693 Возвращает !(LHS == RHS)
```

<a id="sym-1913096"></a>

## llvm::DenseMap::DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 715 · function

```
llvm::DenseMap::DenseMap(unsigned InitialReserve=0)
```

Передаёт управление init с аргументами InitialReserve. Сам вызов записан как отдельная инструкция.

AST · строки 715–715

```
715 Вызывает init(InitialReserve)
```

<a id="sym-1913097"></a>

## llvm::DenseMap::DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 717 · function

```
llvm::DenseMap::DenseMap(const DenseMap & other)
```

AST · строки 717–720

```
717 Инициализирует — : BaseT()
718 Вызывает init(0)
719 Вызывает copyFrom(other)
```

<a id="sym-1913098"></a>

## llvm::DenseMap::DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 722 · function

```
llvm::DenseMap::DenseMap(DenseMap && other)
```

AST · строки 722–725

```
722 Инициализирует — : BaseT()
723 Вызывает init(0)
724 Вызывает swap(other)
```

<a id="sym-1913099"></a>

## llvm::DenseMap::DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 727 · function

```
llvm::DenseMap::DenseMap(const InputIt & I,const InputIt & E)
```

AST · строки 727–730

```
728 Вызывает init(std::distance(I, E))
729 Вызывает this->insert(I, E)
```

<a id="sym-1913100"></a>

## llvm::DenseMap::DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 732 · function

```
llvm::DenseMap::DenseMap(std::initializer_list<typename BaseT::value_type> Vals)
```

AST · строки 732–735

```
733 Вызывает init(Vals.size())
734 Вызывает this->insert(Vals.begin(), Vals.end())
```

<a id="sym-1913101"></a>

## llvm::DenseMap::~DenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 737 · function

```
llvm::DenseMap::~DenseMap()
```

AST с фрагментами · строки 737–740

```
738 Вызывает this->destroyAll()
739 Фрагмент с неоднозначным синтаксисом — operator delete(Buckets)
739 Операция — ;
```

<a id="sym-1913102"></a>

## llvm::DenseMap::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 742 · function

```
void llvm::DenseMap::swap(DenseMap & RHS)
```

AST · строки 742–749

```
743 Вызывает this->incrementEpoch()
744 Вызывает RHS.incrementEpoch()
745 Вызывает std::swap(Buckets, RHS.Buckets)
746 Вызывает std::swap(NumEntries, RHS.NumEntries)
747 Вызывает std::swap(NumTombstones, RHS.NumTombstones)
748 Вызывает std::swap(NumBuckets, RHS.NumBuckets)
```

<a id="sym-1913103"></a>

## llvm::DenseMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 751 · function

```
DenseMap & llvm::DenseMap::operator =(const DenseMap & other)
```

Границы Ctags · строки 751–755

```
752 Если (&other != this)
753   Вызывает copyFrom(other)
754 Возвращает *this
```

<a id="sym-1913104"></a>

## llvm::DenseMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 757 · function

```
DenseMap & llvm::DenseMap::operator =(DenseMap && other)
```

Границы Ctags с фрагментами · строки 757–763

```
758 Вызывает this->destroyAll()
759 Фрагмент с неоднозначным синтаксисом — operator delete(Buckets)
759 Операция — ;
760 Вызывает init(0)
761 Вызывает swap(other)
762 Возвращает *this
```

<a id="sym-1913105"></a>

## llvm::DenseMap::copyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 765 · function

```
void llvm::DenseMap::copyFrom(const DenseMap & other)
```

AST с фрагментами · строки 765–774

```
766 Вызывает this->destroyAll()
767 Фрагмент с неоднозначным синтаксисом — operator delete(Buckets)
767 Операция — ;
768 Если (allocateBuckets(other.NumBuckets))
769   Вызывает this->BaseT::copyFrom(other)
770 Иначе
771   Записывает в NumEntries значение 0
772   Записывает в NumTombstones значение 0
```

<a id="sym-1913106"></a>

## llvm::DenseMap::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 776 · function

```
void llvm::DenseMap::init(unsigned InitNumEntries)
```

AST · строки 776–784

```
777 Объявляет — auto InitBuckets = BaseT::getMinBucketToReserveForEntries(InitNumEntries);
778 Если (allocateBuckets(InitBuckets))
779   Вызывает this->BaseT::initEmpty()
780 Иначе
781   Записывает в NumEntries значение 0
782   Записывает в NumTombstones значение 0
```

<a id="sym-1913107"></a>

## llvm::DenseMap::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 786 · function

```
void llvm::DenseMap::grow(unsigned AtLeast)
```

AST с фрагментами · строки 786–802

```
787 Объявляет — unsigned OldNumBuckets = NumBuckets;
788 Объявляет — BucketT *OldBuckets = Buckets;
790 Вызывает allocateBuckets(std::max<unsigned>( 64, static_cast<unsigned>(NextPowerOf2(AtLeast - 1))))
792 Вызывает assert(Buckets)
793 Если (!OldBuckets)
794   Вызывает this->BaseT::initEmpty()
795   Завершает вызов без значения
798 Вызывает this->moveFromOldBuckets(OldBuckets, OldBuckets + OldNumBuckets)
801 Фрагмент с неоднозначным синтаксисом — operator delete(OldBuckets)
801 Операция — ;
```

<a id="sym-1913108"></a>

## llvm::DenseMap::shrink_and_clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 804 · function

```
void llvm::DenseMap::shrink_and_clear()
```

AST с фрагментами · строки 804–819

```
805 Объявляет — unsigned OldNumEntries = NumEntries;
806 Вызывает this->destroyAll()
809 Объявляет — unsigned NewNumBuckets = 0;
810 Если (OldNumEntries)
811   Записывает в NewNumBuckets значение std::max(64, 1 << (Log2_32_Ceil(OldNumEntries) + 1))
812 Если (NewNumBuckets == NumBuckets)
813   Вызывает this->BaseT::initEmpty()
814   Завершает вызов без значения
817 Фрагмент с неоднозначным синтаксисом — operator delete(Buckets)
817 Операция — ;
818 Вызывает init(NewNumBuckets)
```

<a id="sym-1913109"></a>

## llvm::DenseMap::getNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 822 · function

```
unsigned llvm::DenseMap::getNumEntries() const
```

AST · строки 822–822

```
822 Возвращает NumEntries
```

<a id="sym-1913110"></a>

## llvm::DenseMap::setNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 824 · function

```
void llvm::DenseMap::setNumEntries(unsigned Num)
```

Выполняет присваивание NumEntries из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 824–824

```
824 Записывает в NumEntries значение Num
```

<a id="sym-1913111"></a>

## llvm::DenseMap::getNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 826 · function

```
unsigned llvm::DenseMap::getNumTombstones() const
```

AST · строки 826–826

```
826 Возвращает NumTombstones
```

<a id="sym-1913112"></a>

## llvm::DenseMap::setNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 828 · function

```
void llvm::DenseMap::setNumTombstones(unsigned Num)
```

Выполняет присваивание NumTombstones из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 828–828

```
828 Записывает в NumTombstones значение Num
```

<a id="sym-1913113"></a>

## llvm::DenseMap::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 830 · function

```
BucketT * llvm::DenseMap::getBuckets() const
```

AST · строки 830–830

```
830 Возвращает Buckets
```

<a id="sym-1913114"></a>

## llvm::DenseMap::getNumBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 832 · function

```
unsigned llvm::DenseMap::getNumBuckets() const
```

AST · строки 832–832

```
832 Возвращает NumBuckets
```

<a id="sym-1913115"></a>

## llvm::DenseMap::allocateBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 834 · function

```
bool llvm::DenseMap::allocateBuckets(unsigned Num)
```

AST с фрагментами · строки 834–843

```
835 Записывает в NumBuckets значение Num
836 Если (NumBuckets == 0)
837   Записывает в Buckets значение nullptr
838   Возвращает false
841 Записывает в Buckets значение static_cast<BucketT *>(operator new(sizeof(BucketT) * Num))
842 Возвращает true
```

<a id="sym-1913116"></a>

## llvm::SmallDenseMap::bit_ceil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 873 · function

```
uint64_t llvm::SmallDenseMap::bit_ceil(uint64_t Val)
```

AST · строки 873–881

```
874 Обновляет Val операцией |= с (Val >> 1)
875 Обновляет Val операцией |= с (Val >> 2)
876 Обновляет Val операцией |= с (Val >> 4)
877 Обновляет Val операцией |= с (Val >> 8)
878 Обновляет Val операцией |= с (Val >> 16)
879 Обновляет Val операцией |= с (Val >> 32)
880 Возвращает Val + 1
```

<a id="sym-1913117"></a>

## llvm::SmallDenseMap::SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 883 · function

```
llvm::SmallDenseMap::SmallDenseMap(unsigned NumInitBuckets=0)
```

AST · строки 883–887

```
884 Если (NumInitBuckets > InlineBuckets)
885   Записывает в NumInitBuckets значение bit_ceil(NumInitBuckets)
886 Вызывает init(NumInitBuckets)
```

<a id="sym-1913118"></a>

## llvm::SmallDenseMap::SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 889 · function

```
llvm::SmallDenseMap::SmallDenseMap(const SmallDenseMap & other)
```

AST · строки 889–892

```
889 Инициализирует — : BaseT()
890 Вызывает init(0)
891 Вызывает copyFrom(other)
```

<a id="sym-1913119"></a>

## llvm::SmallDenseMap::SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 894 · function

```
llvm::SmallDenseMap::SmallDenseMap(SmallDenseMap && other)
```

AST · строки 894–897

```
894 Инициализирует — : BaseT()
895 Вызывает init(0)
896 Вызывает swap(other)
```

<a id="sym-1913120"></a>

## llvm::SmallDenseMap::SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 900 · function

```
llvm::SmallDenseMap::SmallDenseMap(const InputIt & I,const InputIt & E)
```

AST · строки 900–903

```
901 Вызывает init(NextPowerOf2(std::distance(I, E)))
902 Вызывает this->insert(I, E)
```

<a id="sym-1913121"></a>

## llvm::SmallDenseMap::SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 905 · function

```
llvm::SmallDenseMap::SmallDenseMap(std::initializer_list<typename BaseT::value_type> Vals)
```

AST · строки 905–906

```
906 Инициализирует — : SmallDenseMap(Vals.begin(), Vals.end())
906 Пустое тело функции.
```

<a id="sym-1913122"></a>

## llvm::SmallDenseMap::~SmallDenseMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 908 · function

```
llvm::SmallDenseMap::~SmallDenseMap()
```

AST · строки 908–911

```
909 Вызывает this->destroyAll()
910 Вызывает deallocateBuckets()
```

<a id="sym-1913123"></a>

## llvm::SmallDenseMap::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 913 · function

```
void llvm::SmallDenseMap::swap(SmallDenseMap & RHS)
```

AST · строки 913–983

```
914 Объявляет — unsigned TmpNumEntries = RHS.NumEntries;
915 Записывает в RHS.NumEntries значение NumEntries
916 Записывает в NumEntries значение TmpNumEntries
917 Вызывает std::swap(NumTombstones, RHS.NumTombstones)
919 Объявляет — const KeyT EmptyKey = this->getEmptyKey();
920 Объявляет — const KeyT TombstoneKey = this->getTombstoneKey();
921 Если (Small && RHS.Small)
926   Цикл — for (unsigned i = 0, e = InlineBuckets; i != e; ++i)
927     Объявляет — BucketT *LHSB = &getInlineBuckets()[i], *RHSB = &RHS.getInlineBuckets()[i];
929     Объявляет — bool hasLHSValue = (!KeyInfoT::isEqual(LHSB->getFirst(), EmptyKey) && !KeyInfoT::isEqual(LHSB->getFirst(), TombstoneKey));
931     Объявляет — bool hasRHSValue = (!KeyInfoT::isEqual(RHSB->getFirst(), EmptyKey) && !KeyInfoT::isEqual(RHSB->getFirst(), TombstoneKey));
933     Если (hasLHSValue && hasRHSValue)
935       Вызывает std::swap(*LHSB, *RHSB)
936       Переходит к следующей итерации — continue;
939     Вызывает std::swap(LHSB->getFirst(), RHSB->getFirst())
940     Если (hasLHSValue)
941       Операция — ::new (&RHSB->getSecond()) ValueT(std::move(LHSB->getSecond()))
942       Вызывает LHSB->getSecond().~ValueT()
943     Иначе
943       Если (hasRHSValue)
944         Операция — ::new (&LHSB->getSecond()) ValueT(std::move(RHSB->getSecond()))
945         Вызывает RHSB->getSecond().~ValueT()
948   Завершает вызов без значения
950 Если (!Small && !RHS.Small)
951   Вызывает std::swap(getLargeRep()->Buckets, RHS.getLargeRep()->Buckets)
952   Вызывает std::swap(getLargeRep()->NumBuckets, RHS.getLargeRep()->NumBuckets)
953   Завершает вызов без значения
956 Объявляет — SmallDenseMap &SmallSide = Small ? *this : RHS;
957 Объявляет — SmallDenseMap &LargeSide = Small ? RHS : *this;
960 Объявляет — LargeRep TmpRep = std::move(*LargeSide.getLargeRep());
961 Вызывает LargeSide.getLargeRep()->~LargeRep()
962 Записывает в LargeSide.Small значение true
967 Цикл — for (unsigned i = 0, e = InlineBuckets; i != e; ++i)
968   Объявляет — BucketT *NewB = &LargeSide.getInlineBuckets()[i], *OldB = &SmallSide.getInlineBuckets()[i];
970   Операция — ::new (&NewB->getFirst()) KeyT(std::move(OldB->getFirst()))
971   Вызывает OldB->getFirst().~KeyT()
972   Если (!KeyInfoT::isEqual(NewB->getFirst(), EmptyKey) && !KeyInfoT::isEqual(NewB->getFirst(), TombstoneKey))
974     Операция — ::new (&NewB->getSecond()) ValueT(std::move(OldB->getSecond()))
975     Вызывает OldB->getSecond().~ValueT()
981 Записывает в SmallSide.Small значение false
982 Операция — new (SmallSide.getLargeRep()) LargeRep(std::move(TmpRep))
```

<a id="sym-1913124"></a>

## llvm::SmallDenseMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 985 · function

```
SmallDenseMap & llvm::SmallDenseMap::operator =(const SmallDenseMap & other)
```

Границы Ctags · строки 985–989

```
986 Если (&other != this)
987   Вызывает copyFrom(other)
988 Возвращает *this
```

<a id="sym-1913125"></a>

## llvm::SmallDenseMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 991 · function

```
SmallDenseMap & llvm::SmallDenseMap::operator =(SmallDenseMap && other)
```

Границы Ctags · строки 991–997

```
992 Вызывает this->destroyAll()
993 Вызывает deallocateBuckets()
994 Вызывает init(0)
995 Вызывает swap(other)
996 Возвращает *this
```

<a id="sym-1913126"></a>

## llvm::SmallDenseMap::copyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 999 · function

```
void llvm::SmallDenseMap::copyFrom(const SmallDenseMap & other)
```

AST · строки 999–1008

```
1000 Вызывает this->destroyAll()
1001 Вызывает deallocateBuckets()
1002 Записывает в Small значение true
1003 Если (other.getNumBuckets() > InlineBuckets)
1004   Записывает в Small значение false
1005   Операция — new (getLargeRep()) LargeRep(allocateBuckets(other.getNumBuckets()))
1007 Вызывает this->BaseT::copyFrom(other)
```

<a id="sym-1913127"></a>

## llvm::SmallDenseMap::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1010 · function

```
void llvm::SmallDenseMap::init(unsigned InitBuckets)
```

AST · строки 1010–1017

```
1011 Записывает в Small значение true
1012 Если (InitBuckets > InlineBuckets)
1013   Записывает в Small значение false
1014   Операция — new (getLargeRep()) LargeRep(allocateBuckets(InitBuckets))
1016 Вызывает this->BaseT::initEmpty()
```

<a id="sym-1913128"></a>

## llvm::SmallDenseMap::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1019 · function

```
void llvm::SmallDenseMap::grow(unsigned AtLeast)
```

AST с фрагментами · строки 1019–1070

```
1020 Если (AtLeast > InlineBuckets)
1021   Записывает в AtLeast значение std::max<unsigned>(64, NextPowerOf2(AtLeast - 1))
1023 Если (Small)
1025   Объявляет — AlignedCharArrayUnion<BucketT[InlineBuckets]> TmpStorage;
1026   Объявляет — BucketT *TmpBegin = reinterpret_cast<BucketT *>(&TmpStorage);
1027   Объявляет — BucketT *TmpEnd = TmpBegin;
1031   Объявляет — const KeyT EmptyKey = this->getEmptyKey();
1032   Объявляет — const KeyT TombstoneKey = this->getTombstoneKey();
1033   Цикл — for (BucketT *P = getBuckets(), *E = P + InlineBuckets; P != E; ++P)
1034     Если (!KeyInfoT::isEqual(P->getFirst(), EmptyKey) && !KeyInfoT::isEqual(P->getFirst(), TombstoneKey))
1036       Вызывает assert(size_t(TmpEnd - TmpBegin) < InlineBuckets && "Too many inline buckets!")
1038       Операция — ::new (&TmpEnd->getFirst()) KeyT(std::move(P->getFirst()))
1039       Операция — ::new (&TmpEnd->getSecond()) ValueT(std::move(P->getSecond()))
1040       Операция — ++TmpEnd
1041       Вызывает P->getSecond().~ValueT()
1043     Вызывает P->getFirst().~KeyT()
1049   Если (AtLeast > InlineBuckets)
1050     Записывает в Small значение false
1051     Операция — new (getLargeRep()) LargeRep(allocateBuckets(AtLeast))
1053   Вызывает this->moveFromOldBuckets(TmpBegin, TmpEnd)
1054   Завершает вызов без значения
1057 Объявляет — LargeRep OldRep = std::move(*getLargeRep());
1058 Вызывает getLargeRep()->~LargeRep()
1059 Если (AtLeast <= InlineBuckets)
1060   Записывает в Small значение true
1061 Иначе
1062   Операция — new (getLargeRep()) LargeRep(allocateBuckets(AtLeast))
1065 Вызывает this->moveFromOldBuckets(OldRep.Buckets, OldRep.Buckets + OldRep.NumBuckets)
1069 Фрагмент с неоднозначным синтаксисом — operator delete(OldRep.Buckets)
1069 Операция — ;
```

<a id="sym-1913129"></a>

## llvm::SmallDenseMap::shrink_and_clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1072 · function

```
void llvm::SmallDenseMap::shrink_and_clear()
```

AST · строки 1072–1091

```
1073 Объявляет — unsigned OldSize = this->size();
1074 Вызывает this->destroyAll()
1077 Объявляет — unsigned NewNumBuckets = 0;
1078 Если (OldSize)
1079   Записывает в NewNumBuckets значение 1 << (Log2_32_Ceil(OldSize) + 1)
1080   Если (NewNumBuckets > InlineBuckets && NewNumBuckets < 64u)
1081     Записывает в NewNumBuckets значение 64
1083 Если ((Small && NewNumBuckets <= InlineBuckets) || (!Small && NewNumBuckets == getLargeRep()->NumBuckets))
1085   Вызывает this->BaseT::initEmpty()
1086   Завершает вызов без значения
1089 Вызывает deallocateBuckets()
1090 Вызывает init(NewNumBuckets)
```

<a id="sym-1913130"></a>

## llvm::SmallDenseMap::getNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1094 · function

```
unsigned llvm::SmallDenseMap::getNumEntries() const
```

AST · строки 1094–1094

```
1094 Возвращает NumEntries
```

<a id="sym-1913131"></a>

## llvm::SmallDenseMap::setNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1096 · function

```
void llvm::SmallDenseMap::setNumEntries(unsigned Num)
```

AST · строки 1096–1100

```
1098 Вызывает assert(Num < (1U << 31) && "Cannot support more than 1<<31 entries")
1099 Записывает в NumEntries значение Num
```

<a id="sym-1913132"></a>

## llvm::SmallDenseMap::getNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1102 · function

```
unsigned llvm::SmallDenseMap::getNumTombstones() const
```

AST · строки 1102–1102

```
1102 Возвращает NumTombstones
```

<a id="sym-1913133"></a>

## llvm::SmallDenseMap::setNumTombstones

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1104 · function

```
void llvm::SmallDenseMap::setNumTombstones(unsigned Num)
```

Выполняет присваивание NumTombstones из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1104–1104

```
1104 Записывает в NumTombstones значение Num
```

<a id="sym-1913134"></a>

## llvm::SmallDenseMap::getInlineBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1106 · function

```
const BucketT * llvm::SmallDenseMap::getInlineBuckets() const
```

AST · строки 1106–1112

```
1107 Вызывает assert(Small)
1111 Возвращает reinterpret_cast<const BucketT *>(&storage)
```

<a id="sym-1913135"></a>

## llvm::SmallDenseMap::getInlineBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1114 · function

```
BucketT * llvm::SmallDenseMap::getInlineBuckets()
```

AST · строки 1114–1117

```
1115 Возвращает const_cast<BucketT *>( const_cast<const SmallDenseMap *>(this)->getInlineBuckets())
```

<a id="sym-1913136"></a>

## llvm::SmallDenseMap::getLargeRep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1119 · function

```
const LargeRep * llvm::SmallDenseMap::getLargeRep() const
```

AST · строки 1119–1123

```
1120 Вызывает assert(!Small)
1122 Возвращает reinterpret_cast<const LargeRep *>(&storage)
```

<a id="sym-1913137"></a>

## llvm::SmallDenseMap::getLargeRep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1125 · function

```
LargeRep * llvm::SmallDenseMap::getLargeRep()
```

AST · строки 1125–1128

```
1126 Возвращает const_cast<LargeRep *>( const_cast<const SmallDenseMap *>(this)->getLargeRep())
```

<a id="sym-1913138"></a>

## llvm::SmallDenseMap::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1130 · function

```
const BucketT * llvm::SmallDenseMap::getBuckets() const
```

AST · строки 1130–1132

```
1131 Возвращает Small ? getInlineBuckets() : getLargeRep()->Buckets
```

<a id="sym-1913139"></a>

## llvm::SmallDenseMap::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1134 · function

```
BucketT * llvm::SmallDenseMap::getBuckets()
```

AST · строки 1134–1137

```
1135 Возвращает const_cast<BucketT *>( const_cast<const SmallDenseMap *>(this)->getBuckets())
```

<a id="sym-1913140"></a>

## llvm::SmallDenseMap::getNumBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1139 · function

```
unsigned llvm::SmallDenseMap::getNumBuckets() const
```

AST · строки 1139–1141

```
1140 Возвращает Small ? InlineBuckets : getLargeRep()->NumBuckets
```

<a id="sym-1913141"></a>

## llvm::SmallDenseMap::deallocateBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1143 · function

```
void llvm::SmallDenseMap::deallocateBuckets()
```

AST с фрагментами · строки 1143–1149

```
1144 Если (Small)
1145   Завершает вызов без значения
1147 Фрагмент с неоднозначным синтаксисом — operator delete(getLargeRep()->Buckets)
1147 Операция — ;
1148 Вызывает getLargeRep()->~LargeRep()
```

<a id="sym-1913142"></a>

## llvm::SmallDenseMap::allocateBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1151 · function

```
LargeRep llvm::SmallDenseMap::allocateBuckets(unsigned Num)
```

AST с фрагментами · строки 1151–1156

```
1152 Вызывает assert(Num > InlineBuckets && "Must allocate more buckets than are inline")
1153 Объявляет — LargeRep Rep = {static_cast<BucketT *>(operator new(sizeof(BucketT) * Num)), Num};
1155 Возвращает Rep
```

<a id="sym-1913143"></a>

## llvm::DenseMapIterator::DenseMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1177 · prototype

```
llvm::DenseMapIterator::DenseMapIterator()
```

Явное объявление · строки 1177–1177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913144"></a>

## llvm::DenseMapIterator::DenseMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1179 · function

```
llvm::DenseMapIterator::DenseMapIterator(pointer Pos,pointer E,const DebugEpochBase & Epoch,bool NoAdvance=false)
```

AST · строки 1179–1187

```
1181 Инициализирует — : DebugEpochBase::HandleBase(&Epoch), Ptr(Pos), End(E)
1182 Вызывает assert(isHandleInSync() && "invalid construction!")
1184 Если (NoAdvance)
1185   Завершает вызов без значения
1186 Вызывает AdvancePastEmptyBuckets()
```

<a id="sym-1913145"></a>

## llvm::DenseMapIterator::DenseMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1194 · function

```
llvm::DenseMapIterator::DenseMapIterator(const DenseMapIterator<KeyT,ValueT,KeyInfoT,Bucket,IsConstSrc> & I)
```

AST · строки 1194–1196

```
1196 Инициализирует — : DebugEpochBase::HandleBase(I), Ptr(I.Ptr), End(I.End)
1196 Пустое тело функции.
```

<a id="sym-1913146"></a>

## llvm::DenseMapIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1198 · function

```
reference llvm::DenseMapIterator::operator *() const
```

AST · строки 1198–1202

```
1199 Вызывает assert(isHandleInSync() && "invalid iterator access!")
1200 Вызывает assert(Ptr != End && "dereferencing end() iterator")
1201 Возвращает *Ptr
```

<a id="sym-1913147"></a>

## llvm::DenseMapIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1203 · function

```
pointer llvm::DenseMapIterator::operator ->() const
```

AST · строки 1203–1207

```
1204 Вызывает assert(isHandleInSync() && "invalid iterator access!")
1205 Вызывает assert(Ptr != End && "dereferencing end() iterator")
1206 Возвращает Ptr
```

<a id="sym-1913148"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1209 · function

```
bool llvm::operator ==(const DenseMapIterator & LHS,const DenseMapIterator & RHS)
```

AST · строки 1209–1216

```
1211 Вызывает assert((!LHS.Ptr || LHS.isHandleInSync()) && "handle not in sync!")
1212 Вызывает assert((!RHS.Ptr || RHS.isHandleInSync()) && "handle not in sync!")
1213 Вызывает assert(LHS.getEpochAddress() == RHS.getEpochAddress() && "comparing incomparable iterators!")
1215 Возвращает LHS.Ptr == RHS.Ptr
```

<a id="sym-1913149"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1218 · function

```
bool llvm::operator !=(const DenseMapIterator & LHS,const DenseMapIterator & RHS)
```

AST · строки 1218–1221

```
1220 Возвращает !(LHS == RHS)
```

<a id="sym-1913150"></a>

## llvm::DenseMapIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1223 · function

```
DenseMapIterator & llvm::DenseMapIterator::operator ++()
```

Границы Ctags · строки 1223–1229

```
1224 Вызывает assert(isHandleInSync() && "invalid iterator access!")
1225 Вызывает assert(Ptr != End && "incrementing end() iterator")
1226 Операция — ++Ptr
1227 Вызывает AdvancePastEmptyBuckets()
1228 Возвращает *this
```

<a id="sym-1913151"></a>

## llvm::DenseMapIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1230 · function

```
DenseMapIterator llvm::DenseMapIterator::operator ++(int)
```

AST · строки 1230–1235

```
1231 Вызывает assert(isHandleInSync() && "invalid iterator access!")
1232 Объявляет — DenseMapIterator tmp = *this;
1233 Операция — ++*this
1234 Возвращает tmp
```

<a id="sym-1913152"></a>

## llvm::DenseMapIterator::AdvancePastEmptyBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1238 · function

```
void llvm::DenseMapIterator::AdvancePastEmptyBuckets()
```

AST · строки 1238–1246

```
1239 Вызывает assert(Ptr <= End)
1240 Объявляет — const KeyT Empty = KeyInfoT::getEmptyKey();
1241 Объявляет — const KeyT Tombstone = KeyInfoT::getTombstoneKey();
1243 Цикл с условием — while (Ptr != End && (KeyInfoT::isEqual(Ptr->getFirst(), Empty) || KeyInfoT::isEqual(Ptr->getFirst(), Tombstone)))
1245   Операция — ++Ptr
```

<a id="sym-1913153"></a>

## llvm::DenseMapIterator::RetreatPastEmptyBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1248 · function

```
void llvm::DenseMapIterator::RetreatPastEmptyBuckets()
```

AST · строки 1248–1256

```
1249 Вызывает assert(Ptr >= End)
1250 Объявляет — const KeyT Empty = KeyInfoT::getEmptyKey();
1251 Объявляет — const KeyT Tombstone = KeyInfoT::getTombstoneKey();
1253 Цикл с условием — while (Ptr != End && (KeyInfoT::isEqual(Ptr[-1].getFirst(), Empty) || KeyInfoT::isEqual(Ptr[-1].getFirst(), Tombstone)))
1255   Операция — --Ptr
```

<a id="sym-1913154"></a>

## llvm::capacity_in_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMap.h, строка 1260 · function

```
size_t llvm::capacity_in_bytes(const DenseMap<KeyT,ValueT,KeyInfoT> & X)
```

Возвращает результат X.getMemorySize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1260–1262

```
1261 Возвращает X.getMemorySize()
```

<a id="sym-1913155"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 35 · function

```
T * llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 35–39

```
36 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-1);
37 Обновляет Val операцией <<= с PointerLikeTypeTraits<T*>::NumLowBitsAvailable
38 Возвращает reinterpret_cast<T*>(Val)
```

<a id="sym-1913156"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 40 · function

```
T * llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 40–44

```
41 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-2);
42 Обновляет Val операцией <<= с PointerLikeTypeTraits<T*>::NumLowBitsAvailable
43 Возвращает reinterpret_cast<T*>(Val)
```

<a id="sym-1913157"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 45 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const T * PtrVal)
```

AST с фрагментами · строки 45–48

```
46 Возвращает (unsigned((uintptr_t)PtrVal) >> 4) ^ (unsigned((uintptr_t)PtrVal) >> 9)
```

<a id="sym-1913158"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 49 · function

```
bool llvm::DenseMapInfo::isEqual(const T * LHS,const T * RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 49–49

```
49 Возвращает LHS == RHS
```

<a id="sym-1913159"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 54 · function

```
char llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 54–54

```
54 Возвращает ~0
```

<a id="sym-1913160"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 55 · function

```
char llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 55–55

```
55 Возвращает ~0 - 1
```

<a id="sym-1913161"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 56 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const char & Val)
```

AST · строки 56–56

```
56 Возвращает Val * 37U
```

<a id="sym-1913162"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 57 · function

```
bool llvm::DenseMapInfo::isEqual(const char & LHS,const char & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 57–59

```
58 Возвращает LHS == RHS
```

<a id="sym-1913163"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 64 · function

```
unsigned llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 64–64

```
64 Возвращает ~0U
```

<a id="sym-1913164"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 65 · function

```
unsigned llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 65–65

```
65 Возвращает ~0U - 1
```

<a id="sym-1913165"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 66 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const unsigned & Val)
```

AST · строки 66–66

```
66 Возвращает Val * 37U
```

<a id="sym-1913166"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 67 · function

```
bool llvm::DenseMapInfo::isEqual(const unsigned & LHS,const unsigned & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 67–69

```
68 Возвращает LHS == RHS
```

<a id="sym-1913167"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 74 · function

```
unsigned long llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 74–74

```
74 Возвращает ~0UL
```

<a id="sym-1913168"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 75 · function

```
unsigned long llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 75–75

```
75 Возвращает ~0UL - 1L
```

<a id="sym-1913169"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 76 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const unsigned long & Val)
```

AST · строки 76–78

```
77 Возвращает (unsigned)(Val * 37UL)
```

<a id="sym-1913170"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 79 · function

```
bool llvm::DenseMapInfo::isEqual(const unsigned long & LHS,const unsigned long & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 79–81

```
80 Возвращает LHS == RHS
```

<a id="sym-1913171"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 86 · function

```
unsigned long long llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 86–86

```
86 Возвращает ~0ULL
```

<a id="sym-1913172"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 87 · function

```
unsigned long long llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 87–87

```
87 Возвращает ~0ULL - 1ULL
```

<a id="sym-1913173"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 88 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const unsigned long long & Val)
```

AST · строки 88–90

```
89 Возвращает (unsigned)(Val * 37ULL)
```

<a id="sym-1913174"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 91 · function

```
bool llvm::DenseMapInfo::isEqual(const unsigned long long & LHS,const unsigned long long & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 91–94

```
93 Возвращает LHS == RHS
```

<a id="sym-1913175"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 99 · function

```
int llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 99–99

```
99 Возвращает 0x7fffffff
```

<a id="sym-1913176"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 100 · function

```
int llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 100–100

```
100 Возвращает -0x7fffffff - 1
```

<a id="sym-1913177"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 101 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const int & Val)
```

AST · строки 101–101

```
101 Возвращает (unsigned)(Val * 37U)
```

<a id="sym-1913178"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 102 · function

```
bool llvm::DenseMapInfo::isEqual(const int & LHS,const int & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 102–104

```
103 Возвращает LHS == RHS
```

<a id="sym-1913179"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 109 · function

```
long llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 109–111

```
110 Возвращает (1UL << (sizeof(long) * 8 - 1)) - 1UL
```

<a id="sym-1913180"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 112 · function

```
long llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 112–112

```
112 Возвращает getEmptyKey() - 1L
```

<a id="sym-1913181"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 113 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const long & Val)
```

AST · строки 113–115

```
114 Возвращает (unsigned)(Val * 37UL)
```

<a id="sym-1913182"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 116 · function

```
bool llvm::DenseMapInfo::isEqual(const long & LHS,const long & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 116–118

```
117 Возвращает LHS == RHS
```

<a id="sym-1913183"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 123 · function

```
long long llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 123–123

```
123 Возвращает 0x7fffffffffffffffLL
```

<a id="sym-1913184"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 124 · function

```
long long llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 124–124

```
124 Возвращает -0x7fffffffffffffffLL-1
```

<a id="sym-1913185"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 125 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const long long & Val)
```

AST · строки 125–127

```
126 Возвращает (unsigned)(Val * 37ULL)
```

<a id="sym-1913186"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 128 · function

```
bool llvm::DenseMapInfo::isEqual(const long long & LHS,const long long & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 128–131

```
130 Возвращает LHS == RHS
```

<a id="sym-1913187"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 141 · function

```
Pair llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 141–144

```
142 Возвращает std::make_pair(FirstInfo::getEmptyKey(), SecondInfo::getEmptyKey())
```

<a id="sym-1913188"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 145 · function

```
Pair llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 145–148

```
146 Возвращает std::make_pair(FirstInfo::getTombstoneKey(), SecondInfo::getTombstoneKey())
```

<a id="sym-1913189"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 149 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const Pair & PairVal)
```

AST · строки 149–161

```
150 Объявляет — uint64_t key = (uint64_t)FirstInfo::getHashValue(PairVal.first) << 32 | (uint64_t)SecondInfo::getHashValue(PairVal.second);
152 Обновляет key операцией += с ~(key << 32)
153 Обновляет key операцией ^= с (key >> 22)
154 Обновляет key операцией += с ~(key << 13)
155 Обновляет key операцией ^= с (key >> 8)
156 Обновляет key операцией += с (key << 3)
157 Обновляет key операцией ^= с (key >> 15)
158 Обновляет key операцией += с ~(key << 27)
159 Обновляет key операцией ^= с (key >> 31)
160 Возвращает (unsigned)key
```

<a id="sym-1913190"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 162 · function

```
bool llvm::DenseMapInfo::isEqual(const Pair & LHS,const Pair & RHS)
```

AST · строки 162–165

```
163 Возвращает FirstInfo::isEqual(LHS.first, RHS.first) && SecondInfo::isEqual(LHS.second, RHS.second)
```

<a id="sym-1913191"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 170 · function

```
StringRef llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 170–173

```
171 Возвращает StringRef(reinterpret_cast<const char *>(~static_cast<uintptr_t>(0)), 0)
```

<a id="sym-1913192"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 174 · function

```
StringRef llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 174–177

```
175 Возвращает StringRef(reinterpret_cast<const char *>(~static_cast<uintptr_t>(1)), 0)
```

<a id="sym-1913193"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 178 · function

```
unsigned llvm::DenseMapInfo::getHashValue(StringRef Val)
```

AST · строки 178–183

```
179 Вызывает assert(Val.data() != getEmptyKey().data() && "Cannot hash the empty key!")
180 Вызывает assert(Val.data() != getTombstoneKey().data() && "Cannot hash the tombstone key!")
182 Возвращает (unsigned)(hash_value(Val))
```

<a id="sym-1913194"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseMapInfo.h, строка 184 · function

```
bool llvm::DenseMapInfo::isEqual(StringRef LHS,StringRef RHS)
```

AST · строки 184–190

```
185 Если (RHS.data() == getEmptyKey().data())
186   Возвращает LHS.data() == getEmptyKey().data()
187 Если (RHS.data() == getTombstoneKey().data())
188   Возвращает LHS.data() == getTombstoneKey().data()
189 Возвращает LHS == RHS
```

<a id="sym-1913195"></a>

## llvm::detail::DenseSetPair::getFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 30 · function

```
KeyT & llvm::detail::DenseSetPair::getFirst()
```

Границы Ctags · строки 30–30

```
30 Возвращает key
```

<a id="sym-1913196"></a>

## llvm::detail::DenseSetPair::getFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 31 · function

```
const KeyT & llvm::detail::DenseSetPair::getFirst() const
```

Границы Ctags · строки 31–31

```
31 Возвращает key
```

<a id="sym-1913197"></a>

## llvm::detail::DenseSetPair::getSecond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 32 · function

```
DenseSetEmpty & llvm::detail::DenseSetPair::getSecond()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 32–32

```
32 Возвращает *this
```

<a id="sym-1913198"></a>

## llvm::detail::DenseSetPair::getSecond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 33 · function

```
const DenseSetEmpty & llvm::detail::DenseSetPair::getSecond() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 33–33

```
33 Возвращает *this
```

<a id="sym-1913199"></a>

## llvm::DenseSet::DenseSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 50 · function

```
llvm::DenseSet::DenseSet(unsigned NumInitBuckets=0)
```

AST · строки 50–50

```
50 Инициализирует — : TheMap(NumInitBuckets)
50 Пустое тело функции.
```

<a id="sym-1913200"></a>

## llvm::DenseSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 52 · function

```
bool llvm::DenseSet::empty() const
```

Возвращает результат TheMap.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TheMap.empty()
```

<a id="sym-1913201"></a>

## llvm::DenseSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 53 · function

```
size_type llvm::DenseSet::size() const
```

Возвращает результат TheMap.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TheMap.size()
```

<a id="sym-1913202"></a>

## llvm::DenseSet::getMemorySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 54 · function

```
size_t llvm::DenseSet::getMemorySize() const
```

Возвращает результат TheMap.getMemorySize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает TheMap.getMemorySize()
```

<a id="sym-1913203"></a>

## llvm::DenseSet::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 58 · function

```
void llvm::DenseSet::resize(size_t Size)
```

Передаёт управление TheMap.resize с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает TheMap.resize(Size)
```

<a id="sym-1913204"></a>

## llvm::DenseSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 60 · function

```
void llvm::DenseSet::clear()
```

Передаёт управление TheMap.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает TheMap.clear()
```

<a id="sym-1913205"></a>

## llvm::DenseSet::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 65 · function

```
size_type llvm::DenseSet::count(const ValueT & V) const
```

Возвращает результат TheMap.count с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает TheMap.count(V)
```

<a id="sym-1913206"></a>

## llvm::DenseSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 69 · function

```
bool llvm::DenseSet::erase(const ValueT & V)
```

Возвращает результат TheMap.erase с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает TheMap.erase(V)
```

<a id="sym-1913207"></a>

## llvm::DenseSet::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 73 · function

```
void llvm::DenseSet::swap(DenseSet & RHS)
```

Передаёт управление TheMap.swap с аргументами RHS.TheMap. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает TheMap.swap(RHS.TheMap)
```

<a id="sym-1913208"></a>

## llvm::DenseSet::Iterator::Iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 89 · function

```
llvm::DenseSet::Iterator::Iterator(const typename MapTy::iterator & i)
```

AST · строки 89–89

```
89 Инициализирует — : I(i)
89 Пустое тело функции.
```

<a id="sym-1913209"></a>

## llvm::DenseSet::Iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 91 · function

```
ValueT & llvm::DenseSet::Iterator::operator *()
```

Возвращает результат I->getFirst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает I->getFirst()
```

<a id="sym-1913210"></a>

## llvm::DenseSet::Iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 92 · function

```
ValueT * llvm::DenseSet::Iterator::operator ->()
```

AST · строки 92–92

```
92 Возвращает &I->getFirst()
```

<a id="sym-1913211"></a>

## llvm::DenseSet::Iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 94 · function

```
Iterator & llvm::DenseSet::Iterator::operator ++()
```

Границы Ctags · строки 94–94

```
94 Операция — ++I
94 Возвращает *this
```

<a id="sym-1913212"></a>

## llvm::DenseSet::Iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 95 · function

```
bool llvm::DenseSet::Iterator::operator ==(const Iterator & X) const
```

Результат определяет оператор == для левого операнда I и правого операнда X.I.

AST · строки 95–95

```
95 Возвращает I == X.I
```

<a id="sym-1913213"></a>

## llvm::DenseSet::Iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 96 · function

```
bool llvm::DenseSet::Iterator::operator !=(const Iterator & X) const
```

Результат определяет оператор != для левого операнда I и правого операнда X.I.

AST · строки 96–96

```
96 Возвращает I != X.I
```

<a id="sym-1913214"></a>

## llvm::DenseSet::ConstIterator::ConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 109 · function

```
llvm::DenseSet::ConstIterator::ConstIterator(const typename MapTy::const_iterator & i)
```

AST · строки 109–109

```
109 Инициализирует — : I(i)
109 Пустое тело функции.
```

<a id="sym-1913215"></a>

## llvm::DenseSet::ConstIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 111 · function

```
const ValueT & llvm::DenseSet::ConstIterator::operator *()
```

Возвращает результат I->getFirst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–111

```
111 Возвращает I->getFirst()
```

<a id="sym-1913216"></a>

## llvm::DenseSet::ConstIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 112 · function

```
const ValueT * llvm::DenseSet::ConstIterator::operator ->()
```

AST · строки 112–112

```
112 Возвращает &I->getFirst()
```

<a id="sym-1913217"></a>

## llvm::DenseSet::ConstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 114 · function

```
ConstIterator & llvm::DenseSet::ConstIterator::operator ++()
```

Границы Ctags · строки 114–114

```
114 Операция — ++I
114 Возвращает *this
```

<a id="sym-1913218"></a>

## llvm::DenseSet::ConstIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 115 · function

```
bool llvm::DenseSet::ConstIterator::operator ==(const ConstIterator & X) const
```

Результат определяет оператор == для левого операнда I и правого операнда X.I.

AST · строки 115–115

```
115 Возвращает I == X.I
```

<a id="sym-1913219"></a>

## llvm::DenseSet::ConstIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 116 · function

```
bool llvm::DenseSet::ConstIterator::operator !=(const ConstIterator & X) const
```

Результат определяет оператор != для левого операнда I и правого операнда X.I.

AST · строки 116–116

```
116 Возвращает I != X.I
```

<a id="sym-1913220"></a>

## llvm::DenseSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 122 · function

```
iterator llvm::DenseSet::begin()
```

AST · строки 122–122

```
122 Возвращает Iterator(TheMap.begin())
```

<a id="sym-1913221"></a>

## llvm::DenseSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 123 · function

```
iterator llvm::DenseSet::end()
```

AST · строки 123–123

```
123 Возвращает Iterator(TheMap.end())
```

<a id="sym-1913222"></a>

## llvm::DenseSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 125 · function

```
const_iterator llvm::DenseSet::begin() const
```

AST · строки 125–125

```
125 Возвращает ConstIterator(TheMap.begin())
```

<a id="sym-1913223"></a>

## llvm::DenseSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 126 · function

```
const_iterator llvm::DenseSet::end() const
```

AST · строки 126–126

```
126 Возвращает ConstIterator(TheMap.end())
```

<a id="sym-1913224"></a>

## llvm::DenseSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 128 · function

```
iterator llvm::DenseSet::find(const ValueT & V)
```

AST · строки 128–128

```
128 Возвращает Iterator(TheMap.find(V))
```

<a id="sym-1913225"></a>

## llvm::DenseSet::find_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 136 · function

```
iterator llvm::DenseSet::find_as(const LookupKeyT & Val)
```

AST · строки 136–138

```
137 Возвращает Iterator(TheMap.find_as(Val))
```

<a id="sym-1913226"></a>

## llvm::DenseSet::find_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 140 · function

```
const_iterator llvm::DenseSet::find_as(const LookupKeyT & Val) const
```

AST · строки 140–142

```
141 Возвращает ConstIterator(TheMap.find_as(Val))
```

<a id="sym-1913227"></a>

## llvm::DenseSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 144 · function

```
void llvm::DenseSet::erase(Iterator I)
```

Возвращает результат TheMap.erase с аргументами I.I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает TheMap.erase(I.I)
```

<a id="sym-1913228"></a>

## llvm::DenseSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 145 · function

```
void llvm::DenseSet::erase(ConstIterator CI)
```

Возвращает результат TheMap.erase с аргументами CI.I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает TheMap.erase(CI.I)
```

<a id="sym-1913229"></a>

## llvm::DenseSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 147 · function

```
std::pair<iterator,bool> llvm::DenseSet::insert(const ValueT & V)
```

AST · строки 147–150

```
148 Объявляет — detail::DenseSetEmpty Empty;
149 Возвращает TheMap.insert(std::make_pair(V, Empty))
```

<a id="sym-1913230"></a>

## llvm::DenseSet::find_or_default_as

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 156 · function

```
std::pair<iterator,bool> llvm::DenseSet::find_or_default_as(const LookupKeyT & LookupKey)
```

AST · строки 156–164

```
157 Возвращает TheMap.insert_as( std::make_pair<ValueT, detail::DenseSetEmpty>( ValueT{}, detail::DenseSetEmpty{} ), LookupKey )
```

<a id="sym-1913231"></a>

## llvm::DenseSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DenseSet.h, строка 169 · function

```
void llvm::DenseSet::insert(InputIt I,InputIt E)
```

AST · строки 169–172

```
170 Цикл — for (; I != E; ++I)
171   Вызывает insert(*I)
```

<a id="sym-1913232"></a>

## llvm::df_iterator_storage::df_iterator_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 56 · function

```
llvm::df_iterator_storage::df_iterator_storage(SetType & VSet)
```

AST · строки 56–56

```
56 Инициализирует — : Visited(VSet)
56 Пустое тело функции.
```

<a id="sym-1913233"></a>

## llvm::df_iterator_storage::df_iterator_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 57 · function

```
llvm::df_iterator_storage::df_iterator_storage(const df_iterator_storage & S)
```

AST · строки 57–57

```
57 Инициализирует — : Visited(S.Visited)
57 Пустое тело функции.
```

<a id="sym-1913234"></a>

## llvm::df_iterator::df_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 85 · function

```
llvm::df_iterator::df_iterator(NodeType * Node)
```

AST · строки 85–89

```
86 Вызывает this->Visited.insert(Node)
87 Вызывает VisitStack.push_back(std::make_pair(PointerIntTy(Node, 0), GT::child_begin(Node)))
```

<a id="sym-1913235"></a>

## llvm::df_iterator::df_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 90 · function

```
llvm::df_iterator::df_iterator()
```

AST · строки 90–92

```
90 Пустое тело функции.
```

<a id="sym-1913236"></a>

## llvm::df_iterator::df_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 93 · function

```
llvm::df_iterator::df_iterator(NodeType * Node,SetType & S)
```

AST · строки 93–100

```
94 Инициализирует — : df_iterator_storage<SetType, ExtStorage>(S)
95 Если (!S.count(Node))
96   Вызывает VisitStack.push_back(std::make_pair(PointerIntTy(Node, 0), GT::child_begin(Node)))
98   Вызывает this->Visited.insert(Node)
```

<a id="sym-1913237"></a>

## llvm::df_iterator::df_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 101 · function

```
llvm::df_iterator::df_iterator(SetType & S)
```

AST · строки 101–104

```
102 Инициализирует — : df_iterator_storage<SetType, ExtStorage>(S)
102 Пустое тело функции.
```

<a id="sym-1913238"></a>

## llvm::df_iterator::toNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 106 · function

```
void llvm::df_iterator::toNext()
```

AST · строки 106–131

```
107 Тело цикла — do
108   Объявляет — std::pair<PointerIntTy, ChildItTy> &Top = VisitStack.back();
109   Объявляет — NodeType *Node = Top.first.getPointer();
110   Объявляет — ChildItTy &It = Top.second;
111   Если (!Top.first.getInt())
113     Записывает в It значение GT::child_begin(Node)
114     Вызывает Top.first.setInt(1)
117   Цикл с условием — while (It != GT::child_end(Node))
118     Объявляет — NodeType *Next = *It++;
120     Если (Next && this->Visited.insert(Next).second)
122       Вызывает VisitStack.push_back(std::make_pair(PointerIntTy(Next, 0), GT::child_begin(Next)))
124       Завершает вызов без значения
129   Вызывает VisitStack.pop_back()
107 Условие продолжения — (!VisitStack.empty())
```

<a id="sym-1913239"></a>

## llvm::df_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 135 · function

```
df_iterator llvm::df_iterator::begin(const GraphT & G)
```

AST · строки 135–137

```
136 Возвращает df_iterator(GT::getEntryNode(G))
```

<a id="sym-1913240"></a>

## llvm::df_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 138 · function

```
df_iterator llvm::df_iterator::end(const GraphT & G)
```

Возвращает результат df_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает df_iterator()
```

<a id="sym-1913241"></a>

## llvm::df_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 141 · function

```
df_iterator llvm::df_iterator::begin(const GraphT & G,SetType & S)
```

AST · строки 141–143

```
142 Возвращает df_iterator(GT::getEntryNode(G), S)
```

<a id="sym-1913242"></a>

## llvm::df_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 144 · function

```
df_iterator llvm::df_iterator::end(const GraphT & G,SetType & S)
```

Возвращает результат df_iterator с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает df_iterator(S)
```

<a id="sym-1913243"></a>

## llvm::df_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 146 · function

```
bool llvm::df_iterator::operator ==(const df_iterator & x) const
```

Результат определяет оператор == для левого операнда VisitStack и правого операнда x.VisitStack.

AST · строки 146–148

```
147 Возвращает VisitStack == x.VisitStack
```

<a id="sym-1913244"></a>

## llvm::df_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 149 · function

```
bool llvm::df_iterator::operator !=(const df_iterator & x) const
```

AST · строки 149–149

```
149 Возвращает !(*this == x)
```

<a id="sym-1913245"></a>

## llvm::df_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 151 · function

```
pointer llvm::df_iterator::operator *() const
```

AST · строки 151–151

```
151 Возвращает VisitStack.back().first.getPointer()
```

<a id="sym-1913246"></a>

## llvm::df_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 157 · function

```
NodeType * llvm::df_iterator::operator ->() const
```

AST · строки 157–157

```
157 Возвращает **this
```

<a id="sym-1913247"></a>

## llvm::df_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 159 · function

```
df_iterator & llvm::df_iterator::operator ++()
```

Границы Ctags · строки 159–162

```
160 Вызывает toNext()
161 Возвращает *this
```

<a id="sym-1913248"></a>

## llvm::df_iterator::skipChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 168 · function

```
df_iterator & llvm::df_iterator::skipChildren()
```

Границы Ctags · строки 168–173

```
169 Вызывает VisitStack.pop_back()
170 Если (!VisitStack.empty())
171   Вызывает toNext()
172 Возвращает *this
```

<a id="sym-1913249"></a>

## llvm::df_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 175 · function

```
df_iterator llvm::df_iterator::operator ++(int)
```

AST · строки 175–179

```
176 Объявляет — df_iterator tmp = *this;
177 Операция — ++*this
178 Возвращает tmp
```

<a id="sym-1913250"></a>

## llvm::df_iterator::nodeVisited

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 185 · function

```
bool llvm::df_iterator::nodeVisited(NodeType * Node) const
```

AST · строки 185–187

```
186 Возвращает this->Visited.count(Node) != 0
```

<a id="sym-1913251"></a>

## llvm::df_iterator::getPathLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 191 · function

```
unsigned llvm::df_iterator::getPathLength() const
```

Возвращает результат VisitStack.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает VisitStack.size()
```

<a id="sym-1913252"></a>

## llvm::df_iterator::getPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 195 · function

```
NodeType * llvm::df_iterator::getPath(unsigned n) const
```

AST · строки 195–197

```
196 Возвращает VisitStack[n].first.getPointer()
```

<a id="sym-1913253"></a>

## llvm::df_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 204 · function

```
df_iterator<T> llvm::df_begin(const T & G)
```

AST · строки 204–206

```
205 Возвращает df_iterator<T>::begin(G)
```

<a id="sym-1913254"></a>

## llvm::df_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 209 · function

```
df_iterator<T> llvm::df_end(const T & G)
```

AST · строки 209–211

```
210 Возвращает df_iterator<T>::end(G)
```

<a id="sym-1913255"></a>

## llvm::depth_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 215 · function

```
iterator_range<df_iterator<T>> llvm::depth_first(const T & G)
```

AST · строки 215–217

```
216 Возвращает make_range(df_begin(G), df_end(G))
```

<a id="sym-1913256"></a>

## llvm::df_ext_iterator::df_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 222 · function

```
llvm::df_ext_iterator::df_ext_iterator(const df_iterator<T,SetTy,true> & V)
```

AST · строки 222–223

```
223 Инициализирует — : df_iterator<T, SetTy, true>(V)
223 Пустое тело функции.
```

<a id="sym-1913257"></a>

## llvm::df_ext_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 227 · function

```
df_ext_iterator<T,SetTy> llvm::df_ext_begin(const T & G,SetTy & S)
```

AST · строки 227–229

```
228 Возвращает df_ext_iterator<T, SetTy>::begin(G, S)
```

<a id="sym-1913258"></a>

## llvm::df_ext_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 232 · function

```
df_ext_iterator<T,SetTy> llvm::df_ext_end(const T & G,SetTy & S)
```

AST · строки 232–234

```
233 Возвращает df_ext_iterator<T, SetTy>::end(G, S)
```

<a id="sym-1913259"></a>

## llvm::depth_first_ext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 237 · function

```
iterator_range<df_ext_iterator<T,SetTy>> llvm::depth_first_ext(const T & G,SetTy & S)
```

AST · строки 237–240

```
239 Возвращает make_range(df_ext_begin(G, S), df_ext_end(G, S))
```

<a id="sym-1913260"></a>

## llvm::idf_iterator::idf_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 248 · function

```
llvm::idf_iterator::idf_iterator(const df_iterator<Inverse<T>,SetTy,External> & V)
```

AST · строки 248–249

```
249 Инициализирует — : df_iterator<Inverse<T>, SetTy, External>(V)
249 Пустое тело функции.
```

<a id="sym-1913261"></a>

## llvm::idf_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 253 · function

```
idf_iterator<T> llvm::idf_begin(const T & G)
```

AST · строки 253–255

```
254 Возвращает idf_iterator<T>::begin(Inverse<T>(G))
```

<a id="sym-1913262"></a>

## llvm::idf_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 258 · function

```
idf_iterator<T> llvm::idf_end(const T & G)
```

AST · строки 258–260

```
259 Возвращает idf_iterator<T>::end(Inverse<T>(G))
```

<a id="sym-1913263"></a>

## llvm::inverse_depth_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 264 · function

```
iterator_range<idf_iterator<T>> llvm::inverse_depth_first(const T & G)
```

AST · строки 264–266

```
265 Возвращает make_range(idf_begin(G), idf_end(G))
```

<a id="sym-1913264"></a>

## llvm::idf_ext_iterator::idf_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 271 · function

```
llvm::idf_ext_iterator::idf_ext_iterator(const idf_iterator<T,SetTy,true> & V)
```

AST · строки 271–272

```
272 Инициализирует — : idf_iterator<T, SetTy, true>(V)
272 Пустое тело функции.
```

<a id="sym-1913265"></a>

## llvm::idf_ext_iterator::idf_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 273 · function

```
llvm::idf_ext_iterator::idf_ext_iterator(const df_iterator<Inverse<T>,SetTy,true> & V)
```

AST · строки 273–274

```
274 Инициализирует — : idf_iterator<T, SetTy, true>(V)
274 Пустое тело функции.
```

<a id="sym-1913266"></a>

## llvm::idf_ext_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 278 · function

```
idf_ext_iterator<T,SetTy> llvm::idf_ext_begin(const T & G,SetTy & S)
```

AST · строки 278–280

```
279 Возвращает idf_ext_iterator<T, SetTy>::begin(Inverse<T>(G), S)
```

<a id="sym-1913267"></a>

## llvm::idf_ext_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 283 · function

```
idf_ext_iterator<T,SetTy> llvm::idf_ext_end(const T & G,SetTy & S)
```

AST · строки 283–285

```
284 Возвращает idf_ext_iterator<T, SetTy>::end(Inverse<T>(G), S)
```

<a id="sym-1913268"></a>

## llvm::inverse_depth_first_ext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/DepthFirstIterator.h, строка 288 · function

```
iterator_range<idf_ext_iterator<T,SetTy>> llvm::inverse_depth_first_ext(const T & G,SetTy & S)
```

AST · строки 288–291

```
290 Возвращает make_range(idf_ext_begin(G, S), idf_ext_end(G, S))
```

<a id="sym-1913269"></a>

## llvm::DebugEpochBase::incrementEpoch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EpochTracker.h, строка 30 · function

```
void llvm::DebugEpochBase::incrementEpoch()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1913270"></a>

## llvm::DebugEpochBase::HandleBase::HandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EpochTracker.h, строка 34 · prototype

```
llvm::DebugEpochBase::HandleBase::HandleBase()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913271"></a>

## llvm::DebugEpochBase::HandleBase::HandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EpochTracker.h, строка 35 · function

```
llvm::DebugEpochBase::HandleBase::HandleBase(const DebugEpochBase *)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1913272"></a>

## llvm::DebugEpochBase::HandleBase::isHandleInSync

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EpochTracker.h, строка 36 · function

```
bool llvm::DebugEpochBase::HandleBase::isHandleInSync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1913273"></a>

## llvm::DebugEpochBase::HandleBase::getEpochAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EpochTracker.h, строка 37 · function

```
const void * llvm::DebugEpochBase::HandleBase::getEpochAddress() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1913274"></a>

## llvm::EquivalenceClasses::ECValue::ECValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 75 · function

```
llvm::EquivalenceClasses::ECValue::ECValue(const ElemTy & Elt)
```

AST · строки 75–76

```
76 Инициализирует — : Leader(this), Next((ECValue*)(intptr_t)1), Data(Elt)
76 Пустое тело функции.
```

<a id="sym-1913275"></a>

## llvm::EquivalenceClasses::ECValue::getLeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 78 · function

```
const ECValue * llvm::EquivalenceClasses::ECValue::getLeader() const
```

AST · строки 78–83

```
79 Если (isLeader())
79   Возвращает this
80 Если (Leader->isLeader())
80   Возвращает Leader
82 Возвращает Leader = Leader->getLeader()
```

<a id="sym-1913276"></a>

## llvm::EquivalenceClasses::ECValue::getEndOfList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 84 · function

```
const ECValue * llvm::EquivalenceClasses::ECValue::getEndOfList() const
```

AST · строки 84–87

```
85 Вызывает assert(isLeader() && "Cannot get the end of a list for a non-leader!")
86 Возвращает Leader
```

<a id="sym-1913277"></a>

## llvm::EquivalenceClasses::ECValue::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 89 · function

```
void llvm::EquivalenceClasses::ECValue::setNext(const ECValue * NewNext) const
```

AST · строки 89–92

```
90 Вызывает assert(getNext() == nullptr && "Already has a next pointer!")
91 Записывает в Next значение (const ECValue*)((intptr_t)NewNext | (intptr_t)isLeader())
```

<a id="sym-1913278"></a>

## llvm::EquivalenceClasses::ECValue::ECValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 94 · function

```
llvm::EquivalenceClasses::ECValue::ECValue(const ECValue & RHS)
```

AST · строки 94–98

```
94 Инициализирует — : Leader(this), Next((ECValue*)(intptr_t)1), Data(RHS.Data)
97 Вызывает assert(RHS.isLeader() && RHS.getNext() == nullptr && "Not a singleton!")
```

<a id="sym-1913279"></a>

## llvm::EquivalenceClasses::ECValue::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 100 · function

```
bool llvm::EquivalenceClasses::ECValue::operator <(const ECValue & UFN) const
```

Результат определяет оператор < для левого операнда Data и правого операнда UFN.Data.

AST · строки 100–100

```
100 Возвращает Data < UFN.Data
```

<a id="sym-1913280"></a>

## llvm::EquivalenceClasses::ECValue::isLeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 102 · function

```
bool llvm::EquivalenceClasses::ECValue::isLeader() const
```

AST · строки 102–102

```
102 Возвращает (intptr_t)Next & 1
```

<a id="sym-1913281"></a>

## llvm::EquivalenceClasses::ECValue::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 103 · function

```
const ElemTy & llvm::EquivalenceClasses::ECValue::getData() const
```

Границы Ctags · строки 103–103

```
103 Возвращает Data
```

<a id="sym-1913282"></a>

## llvm::EquivalenceClasses::ECValue::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 105 · function

```
const ECValue * llvm::EquivalenceClasses::ECValue::getNext() const
```

AST · строки 105–107

```
106 Возвращает (ECValue*)((intptr_t)Next & ~(intptr_t)1)
```

<a id="sym-1913283"></a>

## llvm::EquivalenceClasses::ECValue::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 110 · function

```
bool llvm::EquivalenceClasses::ECValue::operator <(const T & Val) const
```

Результат определяет оператор < для левого операнда Data и правого операнда Val.

AST · строки 110–110

```
110 Возвращает Data < Val
```

<a id="sym-1913284"></a>

## llvm::EquivalenceClasses::EquivalenceClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 118 · function

```
llvm::EquivalenceClasses::EquivalenceClasses()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1913285"></a>

## llvm::EquivalenceClasses::EquivalenceClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 119 · function

```
llvm::EquivalenceClasses::EquivalenceClasses(const EquivalenceClasses & RHS)
```

AST с фрагментами · строки 119–121

```
120 Фрагмент с неоднозначным синтаксисом — operator=(RHS)
120 Операция — ;
```

<a id="sym-1913286"></a>

## llvm::EquivalenceClasses::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 123 · function

```
const EquivalenceClasses & llvm::EquivalenceClasses::operator =(const EquivalenceClasses & RHS)
```

Границы Ctags · строки 123–133

```
124 Вызывает TheMapping.clear()
125 Цикл — for (iterator I = RHS.begin(), E = RHS.end(); I != E; ++I)
126   Если (I->isLeader())
127     Объявляет — member_iterator MI = RHS.member_begin(I);
128     Объявляет — member_iterator LeaderIt = member_begin(insert(*MI));
129     Цикл — for (++MI; MI != member_end(); ++MI)
130       Вызывает unionSets(LeaderIt, member_begin(insert(*MI)))
132 Возвращает *this
```

<a id="sym-1913287"></a>

## llvm::EquivalenceClasses::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 141 · function

```
iterator llvm::EquivalenceClasses::begin() const
```

Возвращает результат TheMapping.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает TheMapping.begin()
```

<a id="sym-1913288"></a>

## llvm::EquivalenceClasses::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 142 · function

```
iterator llvm::EquivalenceClasses::end() const
```

Возвращает результат TheMapping.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает TheMapping.end()
```

<a id="sym-1913289"></a>

## llvm::EquivalenceClasses::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 144 · function

```
bool llvm::EquivalenceClasses::empty() const
```

Возвращает результат TheMapping.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает TheMapping.empty()
```

<a id="sym-1913290"></a>

## llvm::EquivalenceClasses::member_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 149 · function

```
member_iterator llvm::EquivalenceClasses::member_begin(iterator I) const
```

AST · строки 149–152

```
151 Возвращает member_iterator(I->isLeader() ? &*I : nullptr)
```

<a id="sym-1913291"></a>

## llvm::EquivalenceClasses::member_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 153 · function

```
member_iterator llvm::EquivalenceClasses::member_end() const
```

Возвращает результат member_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает member_iterator(nullptr)
```

<a id="sym-1913292"></a>

## llvm::EquivalenceClasses::findValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 159 · function

```
iterator llvm::EquivalenceClasses::findValue(const ElemTy & V) const
```

Возвращает результат TheMapping.find с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает TheMapping.find(V)
```

<a id="sym-1913293"></a>

## llvm::EquivalenceClasses::getLeaderValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 166 · function

```
const ElemTy & llvm::EquivalenceClasses::getLeaderValue(const ElemTy & V) const
```

Границы Ctags · строки 166–170

```
167 Объявляет — member_iterator MI = findLeader(V);
168 Вызывает assert(MI != member_end() && "Value is not in the set!")
169 Возвращает *MI
```

<a id="sym-1913294"></a>

## llvm::EquivalenceClasses::getOrInsertLeaderValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 175 · function

```
const ElemTy & llvm::EquivalenceClasses::getOrInsertLeaderValue(const ElemTy & V)
```

Границы Ctags · строки 175–179

```
176 Объявляет — member_iterator MI = findLeader(insert(V));
177 Вызывает assert(MI != member_end() && "Value is not in the set!")
178 Возвращает *MI
```

<a id="sym-1913295"></a>

## llvm::EquivalenceClasses::getNumClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 183 · function

```
unsigned llvm::EquivalenceClasses::getNumClasses() const
```

AST · строки 183–188

```
184 Объявляет — unsigned NC = 0;
185 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
186   Если (I->isLeader())
186     Операция — ++NC
187 Возвращает NC
```

<a id="sym-1913296"></a>

## llvm::EquivalenceClasses::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 196 · function

```
iterator llvm::EquivalenceClasses::insert(const ElemTy & Data)
```

AST · строки 196–198

```
197 Возвращает TheMapping.insert(ECValue(Data)).first
```

<a id="sym-1913297"></a>

## llvm::EquivalenceClasses::findLeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 205 · function

```
member_iterator llvm::EquivalenceClasses::findLeader(iterator I) const
```

AST · строки 205–208

```
206 Если (I == TheMapping.end())
206   Возвращает member_end()
207 Возвращает member_iterator(I->getLeader())
```

<a id="sym-1913298"></a>

## llvm::EquivalenceClasses::findLeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 209 · function

```
member_iterator llvm::EquivalenceClasses::findLeader(const ElemTy & V) const
```

AST · строки 209–211

```
210 Возвращает findLeader(TheMapping.find(V))
```

<a id="sym-1913299"></a>

## llvm::EquivalenceClasses::unionSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 216 · function

```
member_iterator llvm::EquivalenceClasses::unionSets(const ElemTy & V1,const ElemTy & V2)
```

AST · строки 216–219

```
217 Объявляет — iterator V1I = insert(V1), V2I = insert(V2);
218 Возвращает unionSets(findLeader(V1I), findLeader(V2I))
```

<a id="sym-1913300"></a>

## llvm::EquivalenceClasses::unionSets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 220 · function

```
member_iterator llvm::EquivalenceClasses::unionSets(member_iterator L1,member_iterator L2)
```

AST · строки 220–238

```
221 Вызывает assert(L1 != member_end() && L2 != member_end() && "Illegal inputs!")
222 Если (L1 == L2)
222   Возвращает L1
226 Объявляет — const ECValue &L1LV = *L1.Node, &L2LV = *L2.Node;
227 Вызывает L1LV.getEndOfList()->setNext(&L2LV)
230 Записывает в L1LV.Leader значение L2LV.getEndOfList()
233 Записывает в L2LV.Next значение L2LV.getNext()
236 Записывает в L2LV.Leader значение &L1LV
237 Возвращает L1
```

<a id="sym-1913301"></a>

## llvm::EquivalenceClasses::member_iterator::member_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 251 · function

```
llvm::EquivalenceClasses::member_iterator::member_iterator()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-1913302"></a>

## llvm::EquivalenceClasses::member_iterator::member_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 252 · function

```
llvm::EquivalenceClasses::member_iterator::member_iterator(const ECValue * N)
```

AST · строки 252–252

```
252 Инициализирует — : Node(N)
252 Пустое тело функции.
```

<a id="sym-1913303"></a>

## llvm::EquivalenceClasses::member_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 254 · function

```
reference llvm::EquivalenceClasses::member_iterator::operator *() const
```

AST · строки 254–257

```
255 Вызывает assert(Node != nullptr && "Dereferencing end()!")
256 Возвращает Node->getData()
```

<a id="sym-1913304"></a>

## llvm::EquivalenceClasses::member_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 258 · function

```
pointer llvm::EquivalenceClasses::member_iterator::operator ->() const
```

AST с фрагментами · строки 258–258

```
258 Возвращает &operator*()
```

<a id="sym-1913305"></a>

## llvm::EquivalenceClasses::member_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 260 · function

```
member_iterator & llvm::EquivalenceClasses::member_iterator::operator ++()
```

Границы Ctags · строки 260–264

```
261 Вызывает assert(Node != nullptr && "++'d off the end of the list!")
262 Записывает в Node значение Node->getNext()
263 Возвращает *this
```

<a id="sym-1913306"></a>

## llvm::EquivalenceClasses::member_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 266 · function

```
member_iterator llvm::EquivalenceClasses::member_iterator::operator ++(int)
```

AST · строки 266–270

```
267 Объявляет — member_iterator tmp = *this;
268 Операция — ++*this
269 Возвращает tmp
```

<a id="sym-1913307"></a>

## llvm::EquivalenceClasses::member_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 272 · function

```
bool llvm::EquivalenceClasses::member_iterator::operator ==(const member_iterator & RHS) const
```

Результат определяет оператор == для левого операнда Node и правого операнда RHS.Node.

AST · строки 272–274

```
273 Возвращает Node == RHS.Node
```

<a id="sym-1913308"></a>

## llvm::EquivalenceClasses::member_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/EquivalenceClasses.h, строка 275 · function

```
bool llvm::EquivalenceClasses::member_iterator::operator !=(const member_iterator & RHS) const
```

Результат определяет оператор != для левого операнда Node и правого операнда RHS.Node.

AST · строки 275–277

```
276 Возвращает Node != RHS.Node
```

<a id="sym-1913309"></a>

## llvm::FoldingSetImpl::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 110 · prototype

```
void llvm::FoldingSetImpl::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913310"></a>

## llvm::FoldingSetImpl::~FoldingSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 125 · prototype

```
llvm::FoldingSetImpl::~FoldingSetImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913311"></a>

## llvm::FoldingSetImpl::FoldingSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 127 · prototype

```
llvm::FoldingSetImpl::FoldingSetImpl(unsigned Log2InitSize=6)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913312"></a>

## llvm::FoldingSetImpl::Node::Node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 141 · function

```
llvm::FoldingSetImpl::Node::Node()
```

AST · строки 141–141

```
141 Инициализирует — : NextInFoldingSetBucket(nullptr)
141 Пустое тело функции.
```

<a id="sym-1913313"></a>

## llvm::FoldingSetImpl::Node::getNextInBucket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 144 · function

```
void * llvm::FoldingSetImpl::Node::getNextInBucket() const
```

AST · строки 144–144

```
144 Возвращает NextInFoldingSetBucket
```

<a id="sym-1913314"></a>

## llvm::FoldingSetImpl::Node::SetNextInBucket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 145 · function

```
void llvm::FoldingSetImpl::Node::SetNextInBucket(void * N)
```

Выполняет присваивание NextInFoldingSetBucket из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в NextInFoldingSetBucket значение N
```

<a id="sym-1913315"></a>

## llvm::FoldingSetImpl::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 149 · prototype

```
void llvm::FoldingSetImpl::clear()
```

Комментарий исходника

```
clear - Remove all nodes from the folding set.
```

<a id="sym-1913316"></a>

## llvm::FoldingSetImpl::RemoveNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 153 · prototype

```
bool llvm::FoldingSetImpl::RemoveNode(Node * N)
```

Комментарий исходника

```
RemoveNode - Remove a node from the folding set, returning true if one
was removed or false if the node was not in the folding set.
```

<a id="sym-1913317"></a>

## llvm::FoldingSetImpl::GetOrInsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 158 · prototype

```
Node * llvm::FoldingSetImpl::GetOrInsertNode(Node * N)
```

Комментарий исходника

```
GetOrInsertNode - If there is an existing simple Node exactly
equal to the specified node, return it.  Otherwise, insert 'N' and return
it instead.
```

<a id="sym-1913318"></a>

## llvm::FoldingSetImpl::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 163 · prototype

```
Node * llvm::FoldingSetImpl::FindNodeOrInsertPos(const FoldingSetNodeID & ID,void * & InsertPos)
```

Комментарий исходника

```
FindNodeOrInsertPos - Look up the node specified by ID.  If it exists,
return it.  If not, return the insertion token that will make insertion
faster.
```

<a id="sym-1913319"></a>

## llvm::FoldingSetImpl::InsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 168 · prototype

```
void llvm::FoldingSetImpl::InsertNode(Node * N,void * InsertPos)
```

Комментарий исходника

```
InsertNode - Insert the specified node into the folding set, knowing that
it is not already in the folding set.  InsertPos must be obtained from
FindNodeOrInsertPos.
```

<a id="sym-1913320"></a>

## llvm::FoldingSetImpl::InsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 172 · function

```
void llvm::FoldingSetImpl::InsertNode(Node * N)
```

AST · строки 172–176

```
173 Объявляет — Node *Inserted = GetOrInsertNode(N);
174 Операция — (void)Inserted
175 Вызывает assert(Inserted == N && "Node already inserted!")
```

<a id="sym-1913321"></a>

## llvm::FoldingSetImpl::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 179 · function

```
unsigned llvm::FoldingSetImpl::size() const
```

AST · строки 179–179

```
179 Возвращает NumNodes
```

<a id="sym-1913322"></a>

## llvm::FoldingSetImpl::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 182 · function

```
bool llvm::FoldingSetImpl::empty() const
```

Результат определяет оператор == для левого операнда NumNodes и правого операнда 0.

AST · строки 182–182

```
182 Возвращает NumNodes == 0
```

<a id="sym-1913323"></a>

## llvm::FoldingSetImpl::GrowHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 188 · prototype

```
void llvm::FoldingSetImpl::GrowHashTable()
```

Комментарий исходника

```
GrowHashTable - Double the size of the hash table and rehash everything.
```

<a id="sym-1913324"></a>

## llvm::FoldingSetImpl::GetNodeProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 194 · prototype

```
void llvm::FoldingSetImpl::GetNodeProfile(Node * N,FoldingSetNodeID & ID) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1913325"></a>

## llvm::FoldingSetImpl::NodeEquals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 197 · prototype

```
bool llvm::FoldingSetImpl::NodeEquals(Node * N,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1913326"></a>

## llvm::FoldingSetImpl::ComputeNodeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 201 · prototype

```
unsigned llvm::FoldingSetImpl::ComputeNodeHash(Node * N,FoldingSetNodeID & TempID) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1913327"></a>

## llvm::DefaultFoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 212 · function

```
void llvm::DefaultFoldingSetTrait::Profile(const T & X,FoldingSetNodeID & ID)
```

Передаёт управление X.Profile с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 212–214

```
213 Вызывает X.Profile(ID)
```

<a id="sym-1913328"></a>

## llvm::DefaultFoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 215 · function

```
void llvm::DefaultFoldingSetTrait::Profile(T & X,FoldingSetNodeID & ID)
```

Передаёт управление X.Profile с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 215–217

```
216 Вызывает X.Profile(ID)
```

<a id="sym-1913329"></a>

## llvm::DefaultFoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 223 · prototype

```
bool llvm::DefaultFoldingSetTrait::Equals(T & X,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID)
```

Комментарий исходника

```
Equals - Test if the profile for X would match ID, using TempID
to compute a temporary ID if necessary. The default implementation
just calls Profile and does a regular comparison. Implementations
can override this to provide more efficient implementations.
```

<a id="sym-1913330"></a>

## llvm::DefaultFoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 231 · prototype

```
unsigned llvm::DefaultFoldingSetTrait::ComputeHash(T & X,FoldingSetNodeID & TempID)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913365)

Комментарий исходника

```
ComputeHash - Compute a hash value for X, using TempID to
compute a temporary ID if necessary. The default implementation
just calls Profile and does a regular hash computation.
Implementations can override this to provide more efficient
implementations.
```

<a id="sym-1913331"></a>

## llvm::DefaultContextualFoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 249 · function

```
void llvm::DefaultContextualFoldingSetTrait::Profile(T & X,FoldingSetNodeID & ID,Ctx Context)
```

Передаёт управление X.Profile с аргументами ID, Context. Сам вызов записан как отдельная инструкция.

AST · строки 249–251

```
250 Вызывает X.Profile(ID, Context)
```

<a id="sym-1913332"></a>

## llvm::DefaultContextualFoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 252 · prototype

```
bool llvm::DefaultContextualFoldingSetTrait::Equals(T & X,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID,Ctx Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913333"></a>

## llvm::DefaultContextualFoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 254 · prototype

```
unsigned llvm::DefaultContextualFoldingSetTrait::ComputeHash(T & X,FoldingSetNodeID & TempID,Ctx Context)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913367)

<a id="sym-1913334"></a>

## llvm::FoldingSetNodeIDRef::FoldingSetNodeIDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 273 · function

```
llvm::FoldingSetNodeIDRef::FoldingSetNodeIDRef()
```

AST · строки 273–273

```
273 Инициализирует — : Data(nullptr), Size(0)
273 Пустое тело функции.
```

<a id="sym-1913335"></a>

## llvm::FoldingSetNodeIDRef::FoldingSetNodeIDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 274 · function

```
llvm::FoldingSetNodeIDRef::FoldingSetNodeIDRef(const unsigned * D,size_t S)
```

AST · строки 274–274

```
274 Инициализирует — : Data(D), Size(S)
274 Пустое тело функции.
```

<a id="sym-1913336"></a>

## llvm::FoldingSetNodeIDRef::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 278 · prototype

```
unsigned llvm::FoldingSetNodeIDRef::ComputeHash() const
```

Комментарий исходника

```
ComputeHash - Compute a strong hash value for this FoldingSetNodeIDRef,
used to lookup the node in the FoldingSetImpl.
```

<a id="sym-1913337"></a>

## llvm::FoldingSetNodeIDRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 280 · prototype

```
bool llvm::FoldingSetNodeIDRef::operator ==(FoldingSetNodeIDRef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1913338"></a>

## llvm::FoldingSetNodeIDRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 282 · function

```
bool llvm::FoldingSetNodeIDRef::operator !=(FoldingSetNodeIDRef RHS) const
```

AST · строки 282–282

```
282 Возвращает !(*this == RHS)
```

<a id="sym-1913339"></a>

## llvm::FoldingSetNodeIDRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 286 · prototype

```
bool llvm::FoldingSetNodeIDRef::operator <(FoldingSetNodeIDRef) const
```

Комментарий исходника

```
Used to compare the "ordering" of two nodes as defined by the
profiled bits and their ordering defined by memcmp().
```

<a id="sym-1913340"></a>

## llvm::FoldingSetNodeIDRef::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 288 · function

```
const unsigned * llvm::FoldingSetNodeIDRef::getData() const
```

AST · строки 288–288

```
288 Возвращает Data
```

<a id="sym-1913341"></a>

## llvm::FoldingSetNodeIDRef::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 289 · function

```
size_t llvm::FoldingSetNodeIDRef::getSize() const
```

AST · строки 289–289

```
289 Возвращает Size
```

<a id="sym-1913342"></a>

## llvm::FoldingSetNodeID::FoldingSetNodeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 303 · function

```
llvm::FoldingSetNodeID::FoldingSetNodeID()
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1913343"></a>

## llvm::FoldingSetNodeID::FoldingSetNodeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 305 · function

```
llvm::FoldingSetNodeID::FoldingSetNodeID(FoldingSetNodeIDRef Ref)
```

AST · строки 305–306

```
306 Инициализирует — : Bits(Ref.getData(), Ref.getData() + Ref.getSize())
306 Пустое тело функции.
```

<a id="sym-1913344"></a>

## llvm::FoldingSetNodeID::AddPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 310 · prototype

```
void llvm::FoldingSetNodeID::AddPointer(const void * Ptr)
```

Комментарий исходника

```
Add* - Add various data types to Bit data.
```

<a id="sym-1913345"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 311 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(signed I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913346"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 312 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(unsigned I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913347"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 313 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(long I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913348"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 314 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(unsigned long I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913349"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 315 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(long long I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913350"></a>

## llvm::FoldingSetNodeID::AddInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 316 · prototype

```
void llvm::FoldingSetNodeID::AddInteger(unsigned long long I)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1914.md#sym-1913351)

<a id="sym-1913351"></a>

## llvm::FoldingSetNodeID::AddBoolean

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 317 · function

```
void llvm::FoldingSetNodeID::AddBoolean(bool B)
```

Передаёт управление AddInteger с аргументами B ? 1U : 0U. Сам вызов записан как отдельная инструкция.

AST · строки 317–317

```
317 Вызывает AddInteger(B ? 1U : 0U)
```

<a id="sym-1913352"></a>

## llvm::FoldingSetNodeID::AddString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 318 · prototype

```
void llvm::FoldingSetNodeID::AddString(StringRef String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913353"></a>

## llvm::FoldingSetNodeID::AddNodeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 319 · prototype

```
void llvm::FoldingSetNodeID::AddNodeID(const FoldingSetNodeID & ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913354"></a>

## llvm::FoldingSetNodeID::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 322 · function

```
void llvm::FoldingSetNodeID::Add(const T & x)
```

AST · строки 322–322

```
322 Вызывает FoldingSetTrait<T>::Profile(x, *this)
```

<a id="sym-1913355"></a>

## llvm::FoldingSetNodeID::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 326 · function

```
void llvm::FoldingSetNodeID::clear()
```

Передаёт управление Bits.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 326–326

```
326 Вызывает Bits.clear()
```

<a id="sym-1913356"></a>

## llvm::FoldingSetNodeID::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 330 · prototype

```
unsigned llvm::FoldingSetNodeID::ComputeHash() const
```

Комментарий исходника

```
ComputeHash - Compute a strong hash value for this FoldingSetNodeID, used
to lookup the node in the FoldingSetImpl.
```

<a id="sym-1913357"></a>

## llvm::FoldingSetNodeID::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 334 · prototype

```
bool llvm::FoldingSetNodeID::operator ==(const FoldingSetNodeID & RHS) const
```

Комментарий исходника

```
operator== - Used to compare two nodes to each other.
```

<a id="sym-1913358"></a>

## llvm::FoldingSetNodeID::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 335 · prototype

```
bool llvm::FoldingSetNodeID::operator ==(const FoldingSetNodeIDRef RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1913359"></a>

## llvm::FoldingSetNodeID::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 337 · function

```
bool llvm::FoldingSetNodeID::operator !=(const FoldingSetNodeID & RHS) const
```

AST · строки 337–337

```
337 Возвращает !(*this == RHS)
```

<a id="sym-1913360"></a>

## llvm::FoldingSetNodeID::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 338 · function

```
bool llvm::FoldingSetNodeID::operator !=(const FoldingSetNodeIDRef RHS) const
```

AST · строки 338–338

```
338 Возвращает !(*this ==RHS)
```

<a id="sym-1913361"></a>

## llvm::FoldingSetNodeID::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 342 · prototype

```
bool llvm::FoldingSetNodeID::operator <(const FoldingSetNodeID & RHS) const
```

Комментарий исходника

```
Used to compare the "ordering" of two nodes as defined by the
profiled bits and their ordering defined by memcmp().
```

<a id="sym-1913362"></a>

## llvm::FoldingSetNodeID::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 343 · prototype

```
bool llvm::FoldingSetNodeID::operator <(const FoldingSetNodeIDRef RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1913363"></a>

## llvm::FoldingSetNodeID::Intern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 348 · prototype

```
FoldingSetNodeIDRef llvm::FoldingSetNodeID::Intern(BumpPtrAllocator & Allocator) const
```

Комментарий исходника

```
Intern - Copy this node's data to a memory region allocated from the
given allocator and return a FoldingSetNodeIDRef describing the
interned data.
```

<a id="sym-1913364"></a>

## llvm::DefaultFoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 360 · function

```
bool llvm::DefaultFoldingSetTrait::Equals(T & X,const FoldingSetNodeID & ID,unsigned,FoldingSetNodeID & TempID)
```

AST · строки 360–365

```
363 Вызывает FoldingSetTrait<T>::Profile(X, TempID)
364 Возвращает TempID == ID
```

<a id="sym-1913365"></a>

## llvm::DefaultFoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 368 · function

```
unsigned llvm::DefaultFoldingSetTrait::ComputeHash(T & X,FoldingSetNodeID & TempID)
```

AST · строки 368–371

```
369 Вызывает FoldingSetTrait<T>::Profile(X, TempID)
370 Возвращает TempID.ComputeHash()
```

<a id="sym-1913366"></a>

## llvm::DefaultContextualFoldingSetTrait::Equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 374 · function

```
bool llvm::DefaultContextualFoldingSetTrait::Equals(T & X,const FoldingSetNodeID & ID,unsigned,FoldingSetNodeID & TempID,Ctx Context)
```

AST · строки 374–381

```
379 Вызывает ContextualFoldingSetTrait<T, Ctx>::Profile(X, TempID, Context)
380 Возвращает TempID == ID
```

<a id="sym-1913367"></a>

## llvm::DefaultContextualFoldingSetTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 384 · function

```
unsigned llvm::DefaultContextualFoldingSetTrait::ComputeHash(T & X,FoldingSetNodeID & TempID,Ctx Context)
```

AST · строки 384–389

```
387 Вызывает ContextualFoldingSetTrait<T, Ctx>::Profile(X, TempID, Context)
388 Возвращает TempID.ComputeHash()
```

<a id="sym-1913368"></a>

## llvm::FoldingSet::GetNodeProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 400 · function

```
void llvm::FoldingSet::GetNodeProfile(Node * N,FoldingSetNodeID & ID) const
```

AST · строки 400–403

```
401 Объявляет — T *TN = static_cast<T *>(N);
402 Вызывает FoldingSetTrait<T>::Profile(*TN, ID)
```

<a id="sym-1913369"></a>

## llvm::FoldingSet::NodeEquals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 406 · function

```
bool llvm::FoldingSet::NodeEquals(Node * N,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID) const
```

AST · строки 406–410

```
408 Объявляет — T *TN = static_cast<T *>(N);
409 Возвращает FoldingSetTrait<T>::Equals(*TN, ID, IDHash, TempID)
```

<a id="sym-1913370"></a>

## llvm::FoldingSet::ComputeNodeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 413 · function

```
unsigned llvm::FoldingSet::ComputeNodeHash(Node * N,FoldingSetNodeID & TempID) const
```

AST · строки 413–416

```
414 Объявляет — T *TN = static_cast<T *>(N);
415 Возвращает FoldingSetTrait<T>::ComputeHash(*TN, TempID)
```

<a id="sym-1913371"></a>

## llvm::FoldingSet::FoldingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 419 · function

```
llvm::FoldingSet::FoldingSet(unsigned Log2InitSize=6)
```

AST · строки 419–421

```
420 Инициализирует — : FoldingSetImpl(Log2InitSize)
421 Пустое тело функции.
```

<a id="sym-1913372"></a>

## llvm::FoldingSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 424 · function

```
iterator llvm::FoldingSet::begin()
```

Возвращает результат iterator с аргументами Buckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает iterator(Buckets)
```

<a id="sym-1913373"></a>

## llvm::FoldingSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 425 · function

```
iterator llvm::FoldingSet::end()
```

Возвращает результат iterator с аргументами Buckets+NumBuckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает iterator(Buckets+NumBuckets)
```

<a id="sym-1913374"></a>

## llvm::FoldingSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 428 · function

```
const_iterator llvm::FoldingSet::begin() const
```

Возвращает результат const_iterator с аргументами Buckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает const_iterator(Buckets)
```

<a id="sym-1913375"></a>

## llvm::FoldingSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 429 · function

```
const_iterator llvm::FoldingSet::end() const
```

Возвращает результат const_iterator с аргументами Buckets+NumBuckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–429

```
429 Возвращает const_iterator(Buckets+NumBuckets)
```

<a id="sym-1913376"></a>

## llvm::FoldingSet::bucket_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 433 · function

```
bucket_iterator llvm::FoldingSet::bucket_begin(unsigned hash)
```

AST · строки 433–435

```
434 Возвращает bucket_iterator(Buckets + (hash & (NumBuckets-1)))
```

<a id="sym-1913377"></a>

## llvm::FoldingSet::bucket_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 437 · function

```
bucket_iterator llvm::FoldingSet::bucket_end(unsigned hash)
```

AST · строки 437–439

```
438 Возвращает bucket_iterator(Buckets + (hash & (NumBuckets-1)), true)
```

<a id="sym-1913378"></a>

## llvm::FoldingSet::GetOrInsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 444 · function

```
T * llvm::FoldingSet::GetOrInsertNode(Node * N)
```

AST · строки 444–446

```
445 Возвращает static_cast<T *>(FoldingSetImpl::GetOrInsertNode(N))
```

<a id="sym-1913379"></a>

## llvm::FoldingSet::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 451 · function

```
T * llvm::FoldingSet::FindNodeOrInsertPos(const FoldingSetNodeID & ID,void * & InsertPos)
```

AST · строки 451–453

```
452 Возвращает static_cast<T *>(FoldingSetImpl::FindNodeOrInsertPos(ID, InsertPos))
```

<a id="sym-1913380"></a>

## llvm::ContextualFoldingSet::GetNodeProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 477 · function

```
void llvm::ContextualFoldingSet::GetNodeProfile(FoldingSetImpl::Node * N,FoldingSetNodeID & ID) const
```

AST · строки 477–481

```
479 Объявляет — T *TN = static_cast<T *>(N);
480 Вызывает ContextualFoldingSetTrait<T, Ctx>::Profile(*TN, ID, Context)
```

<a id="sym-1913381"></a>

## llvm::ContextualFoldingSet::NodeEquals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 482 · function

```
bool llvm::ContextualFoldingSet::NodeEquals(FoldingSetImpl::Node * N,const FoldingSetNodeID & ID,unsigned IDHash,FoldingSetNodeID & TempID) const
```

AST · строки 482–487

```
484 Объявляет — T *TN = static_cast<T *>(N);
485 Возвращает ContextualFoldingSetTrait<T, Ctx>::Equals(*TN, ID, IDHash, TempID, Context)
```

<a id="sym-1913382"></a>

## llvm::ContextualFoldingSet::ComputeNodeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 488 · function

```
unsigned llvm::ContextualFoldingSet::ComputeNodeHash(FoldingSetImpl::Node * N,FoldingSetNodeID & TempID) const
```

AST · строки 488–492

```
490 Объявляет — T *TN = static_cast<T *>(N);
491 Возвращает ContextualFoldingSetTrait<T, Ctx>::ComputeHash(*TN, TempID, Context)
```

<a id="sym-1913383"></a>

## llvm::ContextualFoldingSet::ContextualFoldingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 495 · function

```
llvm::ContextualFoldingSet::ContextualFoldingSet(Ctx Context,unsigned Log2InitSize=6)
```

AST · строки 495–497

```
496 Инициализирует — : FoldingSetImpl(Log2InitSize), Context(Context)
497 Пустое тело функции.
```

<a id="sym-1913384"></a>

## llvm::ContextualFoldingSet::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 499 · function

```
Ctx llvm::ContextualFoldingSet::getContext() const
```

AST · строки 499–499

```
499 Возвращает Context
```

<a id="sym-1913385"></a>

## llvm::ContextualFoldingSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 503 · function

```
iterator llvm::ContextualFoldingSet::begin()
```

Возвращает результат iterator с аргументами Buckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает iterator(Buckets)
```

<a id="sym-1913386"></a>

## llvm::ContextualFoldingSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 504 · function

```
iterator llvm::ContextualFoldingSet::end()
```

Возвращает результат iterator с аргументами Buckets+NumBuckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–504

```
504 Возвращает iterator(Buckets+NumBuckets)
```

<a id="sym-1913387"></a>

## llvm::ContextualFoldingSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 507 · function

```
const_iterator llvm::ContextualFoldingSet::begin() const
```

Возвращает результат const_iterator с аргументами Buckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–507

```
507 Возвращает const_iterator(Buckets)
```

<a id="sym-1913388"></a>

## llvm::ContextualFoldingSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 508 · function

```
const_iterator llvm::ContextualFoldingSet::end() const
```

Возвращает результат const_iterator с аргументами Buckets+NumBuckets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает const_iterator(Buckets+NumBuckets)
```

<a id="sym-1913389"></a>

## llvm::ContextualFoldingSet::bucket_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 512 · function

```
bucket_iterator llvm::ContextualFoldingSet::bucket_begin(unsigned hash)
```

AST · строки 512–514

```
513 Возвращает bucket_iterator(Buckets + (hash & (NumBuckets-1)))
```

<a id="sym-1913390"></a>

## llvm::ContextualFoldingSet::bucket_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 516 · function

```
bucket_iterator llvm::ContextualFoldingSet::bucket_end(unsigned hash)
```

AST · строки 516–518

```
517 Возвращает bucket_iterator(Buckets + (hash & (NumBuckets-1)), true)
```

<a id="sym-1913391"></a>

## llvm::ContextualFoldingSet::GetOrInsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 523 · function

```
T * llvm::ContextualFoldingSet::GetOrInsertNode(Node * N)
```

AST · строки 523–525

```
524 Возвращает static_cast<T *>(FoldingSetImpl::GetOrInsertNode(N))
```

<a id="sym-1913392"></a>

## llvm::ContextualFoldingSet::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 530 · function

```
T * llvm::ContextualFoldingSet::FindNodeOrInsertPos(const FoldingSetNodeID & ID,void * & InsertPos)
```

AST · строки 530–532

```
531 Возвращает static_cast<T *>(FoldingSetImpl::FindNodeOrInsertPos(ID, InsertPos))
```

<a id="sym-1913393"></a>

## llvm::FoldingSetVector::FoldingSetVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 546 · function

```
llvm::FoldingSetVector::FoldingSetVector(unsigned Log2InitSize=6)
```

AST · строки 546–548

```
547 Инициализирует — : Set(Log2InitSize)
547 Пустое тело функции.
```

<a id="sym-1913394"></a>

## llvm::FoldingSetVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 551 · function

```
iterator llvm::FoldingSetVector::begin()
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает Vector.begin()
```

<a id="sym-1913395"></a>

## llvm::FoldingSetVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 552 · function

```
iterator llvm::FoldingSetVector::end()
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает Vector.end()
```

<a id="sym-1913396"></a>

## llvm::FoldingSetVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 555 · function

```
const_iterator llvm::FoldingSetVector::begin() const
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–555

```
555 Возвращает Vector.begin()
```

<a id="sym-1913397"></a>

## llvm::FoldingSetVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 556 · function

```
const_iterator llvm::FoldingSetVector::end() const
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает Vector.end()
```

<a id="sym-1913398"></a>

## llvm::FoldingSetVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 559 · function

```
void llvm::FoldingSetVector::clear()
```

AST · строки 559–559

```
559 Вызывает Set.clear()
559 Вызывает Vector.clear()
```

<a id="sym-1913399"></a>

## llvm::FoldingSetVector::FindNodeOrInsertPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 564 · function

```
T * llvm::FoldingSetVector::FindNodeOrInsertPos(const FoldingSetNodeID & ID,void * & InsertPos)
```

Возвращает результат Set.FindNodeOrInsertPos с аргументами ID, InsertPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–566

```
565 Возвращает Set.FindNodeOrInsertPos(ID, InsertPos)
```

<a id="sym-1913400"></a>

## llvm::FoldingSetVector::GetOrInsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 571 · function

```
T * llvm::FoldingSetVector::GetOrInsertNode(T * N)
```

AST · строки 571–575

```
572 Объявляет — T *Result = Set.GetOrInsertNode(N);
573 Если (Result == N)
573   Вызывает Vector.push_back(N)
574 Возвращает Result
```

<a id="sym-1913401"></a>

## llvm::FoldingSetVector::InsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 580 · function

```
void llvm::FoldingSetVector::InsertNode(T * N,void * InsertPos)
```

AST · строки 580–583

```
581 Вызывает Set.InsertNode(N, InsertPos)
582 Вызывает Vector.push_back(N)
```

<a id="sym-1913402"></a>

## llvm::FoldingSetVector::InsertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 587 · function

```
void llvm::FoldingSetVector::InsertNode(T * N)
```

AST · строки 587–590

```
588 Вызывает Set.InsertNode(N)
589 Вызывает Vector.push_back(N)
```

<a id="sym-1913403"></a>

## llvm::FoldingSetVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 593 · function

```
unsigned llvm::FoldingSetVector::size() const
```

Возвращает результат Set.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает Set.size()
```

<a id="sym-1913404"></a>

## llvm::FoldingSetVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 596 · function

```
bool llvm::FoldingSetVector::empty() const
```

Возвращает результат Set.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–596

```
596 Возвращает Set.empty()
```

<a id="sym-1913405"></a>

## llvm::FoldingSetIteratorImpl::FoldingSetIteratorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 605 · prototype

```
llvm::FoldingSetIteratorImpl::FoldingSetIteratorImpl(void ** Bucket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913406"></a>

## llvm::FoldingSetIteratorImpl::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 606 · prototype

```
void llvm::FoldingSetIteratorImpl::advance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913407"></a>

## llvm::FoldingSetIteratorImpl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 609 · function

```
bool llvm::FoldingSetIteratorImpl::operator ==(const FoldingSetIteratorImpl & RHS) const
```

Результат определяет оператор == для левого операнда NodePtr и правого операнда RHS.NodePtr.

AST · строки 609–611

```
610 Возвращает NodePtr == RHS.NodePtr
```

<a id="sym-1913408"></a>

## llvm::FoldingSetIteratorImpl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 612 · function

```
bool llvm::FoldingSetIteratorImpl::operator !=(const FoldingSetIteratorImpl & RHS) const
```

Результат определяет оператор != для левого операнда NodePtr и правого операнда RHS.NodePtr.

AST · строки 612–614

```
613 Возвращает NodePtr != RHS.NodePtr
```

<a id="sym-1913409"></a>

## llvm::FoldingSetIterator::FoldingSetIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 621 · function

```
llvm::FoldingSetIterator::FoldingSetIterator(void ** Bucket)
```

AST · строки 621–621

```
621 Инициализирует — : FoldingSetIteratorImpl(Bucket)
621 Пустое тело функции.
```

<a id="sym-1913410"></a>

## llvm::FoldingSetIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 623 · function

```
T & llvm::FoldingSetIterator::operator *() const
```

Границы Ctags · строки 623–625

```
624 Возвращает *static_cast<T*>(NodePtr)
```

<a id="sym-1913411"></a>

## llvm::FoldingSetIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 627 · function

```
T * llvm::FoldingSetIterator::operator ->() const
```

AST · строки 627–629

```
628 Возвращает static_cast<T*>(NodePtr)
```

<a id="sym-1913412"></a>

## llvm::FoldingSetIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 631 · function

```
FoldingSetIterator & llvm::FoldingSetIterator::operator ++()
```

Границы Ctags · строки 631–634

```
632 Вызывает advance()
633 Возвращает *this
```

<a id="sym-1913413"></a>

## llvm::FoldingSetIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 635 · function

```
FoldingSetIterator llvm::FoldingSetIterator::operator ++(int)
```

AST · строки 635–637

```
636 Объявляет — FoldingSetIterator tmp = *this;
636 Операция — ++*this
636 Возвращает tmp
```

<a id="sym-1913414"></a>

## llvm::FoldingSetBucketIteratorImpl::FoldingSetBucketIteratorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 649 · prototype

```
llvm::FoldingSetBucketIteratorImpl::FoldingSetBucketIteratorImpl(void ** Bucket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1913415"></a>

## llvm::FoldingSetBucketIteratorImpl::FoldingSetBucketIteratorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 651 · function

```
llvm::FoldingSetBucketIteratorImpl::FoldingSetBucketIteratorImpl(void ** Bucket,bool)
```

AST · строки 651–652

```
652 Инициализирует — : Ptr(Bucket)
652 Пустое тело функции.
```

<a id="sym-1913416"></a>

## llvm::FoldingSetBucketIteratorImpl::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 654 · function

```
void llvm::FoldingSetBucketIteratorImpl::advance()
```

AST · строки 654–658

```
655 Объявляет — void *Probe = static_cast<FoldingSetNode*>(Ptr)->getNextInBucket();
656 Объявляет — uintptr_t x = reinterpret_cast<uintptr_t>(Probe) & ~0x1;
657 Записывает в Ptr значение reinterpret_cast<void*>(x)
```

<a id="sym-1913417"></a>

## llvm::FoldingSetBucketIteratorImpl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 661 · function

```
bool llvm::FoldingSetBucketIteratorImpl::operator ==(const FoldingSetBucketIteratorImpl & RHS) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда RHS.Ptr.

AST · строки 661–663

```
662 Возвращает Ptr == RHS.Ptr
```

<a id="sym-1913418"></a>

## llvm::FoldingSetBucketIteratorImpl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 664 · function

```
bool llvm::FoldingSetBucketIteratorImpl::operator !=(const FoldingSetBucketIteratorImpl & RHS) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда RHS.Ptr.

AST · строки 664–666

```
665 Возвращает Ptr != RHS.Ptr
```

<a id="sym-1913419"></a>

## llvm::FoldingSetBucketIterator::FoldingSetBucketIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 673 · function

```
llvm::FoldingSetBucketIterator::FoldingSetBucketIterator(void ** Bucket)
```

AST · строки 673–674

```
673 Инициализирует — : FoldingSetBucketIteratorImpl(Bucket)
674 Пустое тело функции.
```

<a id="sym-1913420"></a>

## llvm::FoldingSetBucketIterator::FoldingSetBucketIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 676 · function

```
llvm::FoldingSetBucketIterator::FoldingSetBucketIterator(void ** Bucket,bool)
```

AST · строки 676–677

```
676 Инициализирует — : FoldingSetBucketIteratorImpl(Bucket, true)
677 Пустое тело функции.
```

<a id="sym-1913421"></a>

## llvm::FoldingSetBucketIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 679 · function

```
T & llvm::FoldingSetBucketIterator::operator *() const
```

Границы Ctags · строки 679–679

```
679 Возвращает *static_cast<T*>(Ptr)
```

<a id="sym-1913422"></a>

## llvm::FoldingSetBucketIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 680 · function

```
T * llvm::FoldingSetBucketIterator::operator ->() const
```

AST · строки 680–680

```
680 Возвращает static_cast<T*>(Ptr)
```

<a id="sym-1913423"></a>

## llvm::FoldingSetBucketIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 682 · function

```
FoldingSetBucketIterator & llvm::FoldingSetBucketIterator::operator ++()
```

Границы Ctags · строки 682–685

```
683 Вызывает advance()
684 Возвращает *this
```

<a id="sym-1913424"></a>

## llvm::FoldingSetBucketIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 686 · function

```
FoldingSetBucketIterator llvm::FoldingSetBucketIterator::operator ++(int)
```

AST · строки 686–688

```
687 Объявляет — FoldingSetBucketIterator tmp = *this;
687 Операция — ++*this
687 Возвращает tmp
```

<a id="sym-1913425"></a>

## llvm::FoldingSetNodeWrapper::FoldingSetNodeWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 699 · function

```
llvm::FoldingSetNodeWrapper::FoldingSetNodeWrapper(Ts &&...Args)
```

AST · строки 699–700

```
700 Инициализирует — : data(std::forward<Ts>(Args)...)
700 Пустое тело функции.
```

<a id="sym-1913426"></a>

## llvm::FoldingSetNodeWrapper::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 702 · function

```
void llvm::FoldingSetNodeWrapper::Profile(FoldingSetNodeID & ID)
```

AST · строки 702–702

```
702 Вызывает FoldingSetTrait<T>::Profile(data, ID)
```

<a id="sym-1913427"></a>

## llvm::FoldingSetNodeWrapper::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 704 · function

```
T & llvm::FoldingSetNodeWrapper::getValue()
```

Границы Ctags · строки 704–704

```
704 Возвращает data
```

<a id="sym-1913428"></a>

## llvm::FoldingSetNodeWrapper::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 705 · function

```
const T & llvm::FoldingSetNodeWrapper::getValue() const
```

Границы Ctags · строки 705–705

```
705 Возвращает data
```

<a id="sym-1913429"></a>

## llvm::FoldingSetNodeWrapper::operator T&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 707 · function

```
llvm::FoldingSetNodeWrapper::operator T&()
```

Границы Ctags · строки 707–707

```
707 Возвращает data
```

<a id="sym-1913430"></a>

## llvm::FoldingSetNodeWrapper::operator const T&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 708 · function

```
llvm::FoldingSetNodeWrapper::operator const T&() const
```

Границы Ctags · строки 708–708

```
708 Возвращает data
```

<a id="sym-1913431"></a>

## llvm::FastFoldingSetNode::FastFoldingSetNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 720 · function

```
llvm::FastFoldingSetNode::FastFoldingSetNode(const FoldingSetNodeID & ID)
```

AST · строки 720–720

```
720 Инициализирует — : FastID(ID)
720 Пустое тело функции.
```

<a id="sym-1913432"></a>

## llvm::FastFoldingSetNode::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 722 · function

```
void llvm::FastFoldingSetNode::Profile(FoldingSetNodeID & ID) const
```

Передаёт управление ID.AddNodeID с аргументами FastID. Сам вызов записан как отдельная инструкция.

AST · строки 722–724

```
723 Вызывает ID.AddNodeID(FastID)
```

<a id="sym-1913433"></a>

## llvm::FoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 731 · function

```
void llvm::FoldingSetTrait::Profile(T * X,FoldingSetNodeID & ID)
```

Передаёт управление ID.AddPointer с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 731–733

```
732 Вызывает ID.AddPointer(X)
```

<a id="sym-1913434"></a>

## llvm::FoldingSetTrait::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/FoldingSet.h, строка 737 · function

```
void llvm::FoldingSetTrait::Profile(const std::pair<T1,T2> & P,llvm::FoldingSetNodeID & ID)
```

AST · строки 737–741

```
739 Вызывает ID.Add(P.first)
740 Вызывает ID.Add(P.second)
```

<a id="sym-1913435"></a>

## llvm::Inverse::Inverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/GraphTraits.h, строка 81 · function

```
llvm::Inverse::Inverse(const GraphType & G)
```

AST · строки 81–81

```
81 Инициализирует — : Graph(G)
81 Пустое тело функции.
```

<a id="sym-1913436"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/GraphTraits.h, строка 91 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Inverse<Inverse<T>> * G)
```

AST · строки 91–93

```
92 Возвращает GraphTraits<T>::getEntryNode(G->Graph.Graph)
```

<a id="sym-1913437"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/GraphTraits.h, строка 95 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

AST · строки 95–97

```
96 Возвращает GraphTraits<T>::child_begin(N)
```

<a id="sym-1913438"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/GraphTraits.h, строка 99 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

AST · строки 99–101

```
100 Возвращает GraphTraits<T>::child_end(N)
```

<a id="sym-1913439"></a>

## llvm::hash_code::hash_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 79 · prototype

```
llvm::hash_code::hash_code()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913440"></a>

## llvm::hash_code::hash_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 82 · function

```
llvm::hash_code::hash_code(size_t value)
```

AST · строки 82–82

```
82 Инициализирует — : value(value)
82 Пустое тело функции.
```

<a id="sym-1913441"></a>

## llvm::hash_code::operator size_t

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 85 · function

```
llvm::hash_code::operator size_t() const
```

Границы Ctags · строки 85–85

```
85 Возвращает value
```

<a id="sym-1913442"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 87 · function

```
bool llvm::operator ==(const hash_code & lhs,const hash_code & rhs)
```

Результат определяет оператор == для левого операнда lhs.value и правого операнда rhs.value.

AST · строки 87–89

```
88 Возвращает lhs.value == rhs.value
```

<a id="sym-1913443"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 90 · function

```
bool llvm::operator !=(const hash_code & lhs,const hash_code & rhs)
```

Результат определяет оператор != для левого операнда lhs.value и правого операнда rhs.value.

AST · строки 90–92

```
91 Возвращает lhs.value != rhs.value
```

<a id="sym-1913444"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 95 · function

```
size_t llvm::hash_value(const hash_code & code)
```

AST · строки 95–95

```
95 Возвращает code.value
```

<a id="sym-1913445"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 107 · prototype

```
std::enable_if<is_integral_or_enum<T>::value,hash_code>::type llvm::hash_value(T value)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913479)

<a id="sym-1913446"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 112 · prototype

```
hash_code llvm::hash_value(const T * ptr)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913480)

Комментарий исходника

```
\brief Compute a hash_code for a pointer's address.

N.B.: This hashes the *address*. Not the value and not the type.
```

<a id="sym-1913447"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 116 · prototype

```
hash_code llvm::hash_value(const std::pair<T,U> & arg)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913481)

Комментарий исходника

```
\brief Compute a hash_code for a pair of objects.
```

<a id="sym-1913448"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 120 · prototype

```
hash_code llvm::hash_value(const std::basic_string<T> & arg)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913482)

Комментарий исходника

```
\brief Compute a hash_code for a standard string.
```

<a id="sym-1913449"></a>

## llvm::set_fixed_execution_hash_seed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 137 · prototype

```
void llvm::set_fixed_execution_hash_seed(size_t fixed_value)
```

Комментарий исходника

```
\brief Override the execution seed with a fixed value.

This hashing library uses a per-execution seed designed to change on each
run with high probability in order to ensure that the hash codes are not
attackable and to ensure that output which is intended to be stable does
not rely on the particulars of the hash codes produced.

That said, there are use cases where it is important to be able to
reproduce *exactly* a specific behavior. To that end, we provide a function
which will forcibly set the seed to a fixed value. This must be done at the
start of the program, before any hashes are computed. Also, it cannot be
undone. This makes it thread-hostile and very hard to use outside of
immediately on start of a simple program designed for reproducible
behavior.
```

<a id="sym-1913450"></a>

## llvm::hashing::detail::fetch64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 146 · function

```
uint64_t llvm::hashing::detail::fetch64(const char * p)
```

AST · строки 146–152

```
147 Объявляет — uint64_t result;
148 Вызывает memcpy(&result, p, sizeof(result))
149 Если (sys::IsBigEndianHost)
150   Вызывает sys::swapByteOrder(result)
151 Возвращает result
```

<a id="sym-1913451"></a>

## llvm::hashing::detail::fetch32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 154 · function

```
uint32_t llvm::hashing::detail::fetch32(const char * p)
```

AST · строки 154–160

```
155 Объявляет — uint32_t result;
156 Вызывает memcpy(&result, p, sizeof(result))
157 Если (sys::IsBigEndianHost)
158   Вызывает sys::swapByteOrder(result)
159 Возвращает result
```

<a id="sym-1913452"></a>

## llvm::hashing::detail::rotate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 171 · function

```
uint64_t llvm::hashing::detail::rotate(uint64_t val,size_t shift)
```

AST · строки 171–174

```
173 Возвращает shift == 0 ? val : ((val >> shift) | (val << (64 - shift)))
```

<a id="sym-1913453"></a>

## llvm::hashing::detail::shift_mix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 176 · function

```
uint64_t llvm::hashing::detail::shift_mix(uint64_t val)
```

AST · строки 176–178

```
177 Возвращает val ^ (val >> 47)
```

<a id="sym-1913454"></a>

## llvm::hashing::detail::hash_16_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 180 · function

```
uint64_t llvm::hashing::detail::hash_16_bytes(uint64_t low,uint64_t high)
```

AST · строки 180–189

```
182 Объявляет — const uint64_t kMul = 0x9ddfea08eb382d69ULL;
183 Объявляет — uint64_t a = (low ^ high) * kMul;
184 Обновляет a операцией ^= с (a >> 47)
185 Объявляет — uint64_t b = (high ^ a) * kMul;
186 Обновляет b операцией ^= с (b >> 47)
187 Обновляет b операцией *= с kMul
188 Возвращает b
```

<a id="sym-1913455"></a>

## llvm::hashing::detail::hash_1to3_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 191 · function

```
uint64_t llvm::hashing::detail::hash_1to3_bytes(const char * s,size_t len,uint64_t seed)
```

AST · строки 191–198

```
192 Объявляет — uint8_t a = s[0];
193 Объявляет — uint8_t b = s[len >> 1];
194 Объявляет — uint8_t c = s[len - 1];
195 Объявляет — uint32_t y = static_cast<uint32_t>(a) + (static_cast<uint32_t>(b) << 8);
196 Объявляет — uint32_t z = len + (static_cast<uint32_t>(c) << 2);
197 Возвращает shift_mix(y * k2 ^ z * k3 ^ seed) * k2
```

<a id="sym-1913456"></a>

## llvm::hashing::detail::hash_4to8_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 200 · function

```
uint64_t llvm::hashing::detail::hash_4to8_bytes(const char * s,size_t len,uint64_t seed)
```

AST · строки 200–203

```
201 Объявляет — uint64_t a = fetch32(s);
202 Возвращает hash_16_bytes(len + (a << 3), seed ^ fetch32(s + len - 4))
```

<a id="sym-1913457"></a>

## llvm::hashing::detail::hash_9to16_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 205 · function

```
uint64_t llvm::hashing::detail::hash_9to16_bytes(const char * s,size_t len,uint64_t seed)
```

AST · строки 205–209

```
206 Объявляет — uint64_t a = fetch64(s);
207 Объявляет — uint64_t b = fetch64(s + len - 8);
208 Возвращает hash_16_bytes(seed ^ a, rotate(b + len, len)) ^ b
```

<a id="sym-1913458"></a>

## llvm::hashing::detail::hash_17to32_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 211 · function

```
uint64_t llvm::hashing::detail::hash_17to32_bytes(const char * s,size_t len,uint64_t seed)
```

AST · строки 211–218

```
212 Объявляет — uint64_t a = fetch64(s) * k1;
213 Объявляет — uint64_t b = fetch64(s + 8);
214 Объявляет — uint64_t c = fetch64(s + len - 8) * k2;
215 Объявляет — uint64_t d = fetch64(s + len - 16) * k0;
216 Возвращает hash_16_bytes(rotate(a - b, 43) + rotate(c ^ seed, 30) + d, a + rotate(b ^ k3, 20) - c + len + seed)
```

<a id="sym-1913459"></a>

## llvm::hashing::detail::hash_33to64_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 220 · function

```
uint64_t llvm::hashing::detail::hash_33to64_bytes(const char * s,size_t len,uint64_t seed)
```

AST · строки 220–241

```
221 Объявляет — uint64_t z = fetch64(s + 24);
222 Объявляет — uint64_t a = fetch64(s) + (len + fetch64(s + len - 16)) * k0;
223 Объявляет — uint64_t b = rotate(a + z, 52);
224 Объявляет — uint64_t c = rotate(a, 37);
225 Обновляет a операцией += с fetch64(s + 8)
226 Обновляет c операцией += с rotate(a, 7)
227 Обновляет a операцией += с fetch64(s + 16)
228 Объявляет — uint64_t vf = a + z;
229 Объявляет — uint64_t vs = b + rotate(a, 31) + c;
230 Записывает в a значение fetch64(s + 16) + fetch64(s + len - 32)
231 Записывает в z значение fetch64(s + len - 8)
232 Записывает в b значение rotate(a + z, 52)
233 Записывает в c значение rotate(a, 37)
234 Обновляет a операцией += с fetch64(s + len - 24)
235 Обновляет c операцией += с rotate(a, 7)
236 Обновляет a операцией += с fetch64(s + len - 16)
237 Объявляет — uint64_t wf = a + z;
238 Объявляет — uint64_t ws = b + rotate(a, 31) + c;
239 Объявляет — uint64_t r = shift_mix((vf + ws) * k2 + (wf + vs) * k0);
240 Возвращает shift_mix((seed ^ (r * k0)) + vs) * k2
```

<a id="sym-1913460"></a>

## llvm::hashing::detail::hash_short

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 243 · function

```
uint64_t llvm::hashing::detail::hash_short(const char * s,size_t length,uint64_t seed)
```

AST · строки 243–256

```
244 Если (length >= 4 && length <= 8)
245   Возвращает hash_4to8_bytes(s, length, seed)
246 Если (length > 8 && length <= 16)
247   Возвращает hash_9to16_bytes(s, length, seed)
248 Если (length > 16 && length <= 32)
249   Возвращает hash_17to32_bytes(s, length, seed)
250 Если (length > 32)
251   Возвращает hash_33to64_bytes(s, length, seed)
252 Если (length != 0)
253   Возвращает hash_1to3_bytes(s, length, seed)
255 Возвращает k2 ^ seed
```

<a id="sym-1913461"></a>

## llvm::hashing::detail::hash_state::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 267 · function

```
hash_state llvm::hashing::detail::hash_state::create(const char * s,uint64_t seed)
```

AST · строки 267–274

```
268 Объявляет — hash_state state = { 0, seed, hash_16_bytes(seed, k1), rotate(seed ^ k1, 49), seed * k1, shift_mix(seed), 0 };
271 Записывает в state.h6 значение hash_16_bytes(state.h4, state.h5)
272 Вызывает state.mix(s)
273 Возвращает state
```

<a id="sym-1913462"></a>

## llvm::hashing::detail::hash_state::mix_32_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 278 · function

```
void llvm::hashing::detail::hash_state::mix_32_bytes(const char * s,uint64_t & a,uint64_t & b)
```

AST · строки 278–286

```
279 Обновляет a операцией += с fetch64(s)
280 Объявляет — uint64_t c = fetch64(s + 24);
281 Записывает в b значение rotate(b + a + c, 21)
282 Объявляет — uint64_t d = a;
283 Обновляет a операцией += с fetch64(s + 8) + fetch64(s + 16)
284 Обновляет b операцией += с rotate(a, 44) + d
285 Обновляет a операцией += с c
```

<a id="sym-1913463"></a>

## llvm::hashing::detail::hash_state::mix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 291 · function

```
void llvm::hashing::detail::hash_state::mix(const char * s)
```

AST · строки 291–304

```
292 Записывает в h0 значение rotate(h0 + h1 + h3 + fetch64(s + 8), 37) * k1
293 Записывает в h1 значение rotate(h1 + h4 + fetch64(s + 48), 42) * k1
294 Обновляет h0 операцией ^= с h6
295 Обновляет h1 операцией += с h3 + fetch64(s + 40)
296 Записывает в h2 значение rotate(h2 + h5, 33) * k1
297 Записывает в h3 значение h4 * k1
298 Записывает в h4 значение h0 + h5
299 Вызывает mix_32_bytes(s, h3, h4)
300 Записывает в h5 значение h2 + h6
301 Записывает в h6 значение h1 + fetch64(s + 16)
302 Вызывает mix_32_bytes(s + 32, h5, h6)
303 Вызывает std::swap(h2, h0)
```

<a id="sym-1913464"></a>

## llvm::hashing::detail::hash_state::finalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 308 · function

```
uint64_t llvm::hashing::detail::hash_state::finalize(size_t length)
```

AST · строки 308–311

```
309 Возвращает hash_16_bytes(hash_16_bytes(h3, h5) + shift_mix(h1) * k1 + h2, hash_16_bytes(h4, h6) + shift_mix(length) * k1 + h0)
```

<a id="sym-1913465"></a>

## llvm::hashing::detail::get_execution_seed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 322 · function

```
size_t llvm::hashing::detail::get_execution_seed()
```

AST · строки 322–333

```
329 Объявляет — const uint64_t seed_prime = 0xff51afd7ed558ccdULL;
330 Объявляет — size_t seed = fixed_seed_override ? fixed_seed_override : (size_t)seed_prime;
332 Возвращает seed
```

<a id="sym-1913466"></a>

## llvm::hashing::detail::get_hashable_data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 367 · function

```
std::enable_if<is_hashable_data<T>::value,T>::type llvm::hashing::detail::get_hashable_data(const T & value)
```

AST · строки 367–369

```
368 Возвращает value
```

<a id="sym-1913467"></a>

## llvm::hashing::detail::get_hashable_data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 375 · function

```
std::enable_if<!is_hashable_data<T>::value,size_t>::type llvm::hashing::detail::get_hashable_data(const T & value)
```

AST · строки 375–378

```
376 Объявляет — using ::llvm::hash_value;
377 Возвращает hash_value(value)
```

<a id="sym-1913468"></a>

## llvm::hashing::detail::store_and_advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 388 · function

```
bool llvm::hashing::detail::store_and_advance(char * & buffer_ptr,char * buffer_end,const T & value,size_t offset=0)
```

AST · строки 388–397

```
390 Объявляет — size_t store_size = sizeof(value) - offset;
391 Если (buffer_ptr + store_size > buffer_end)
392   Возвращает false
393 Объявляет — const char *value_data = reinterpret_cast<const char *>(&value);
394 Вызывает memcpy(buffer_ptr, value_data + offset, store_size)
395 Обновляет buffer_ptr операцией += с store_size
396 Возвращает true
```

<a id="sym-1913469"></a>

## llvm::hashing::detail::hash_combine_range_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 405 · function

```
hash_code llvm::hashing::detail::hash_combine_range_impl(InputIteratorT first,InputIteratorT last)
```

AST · строки 405–437

```
406 Объявляет — const size_t seed = get_execution_seed();
407 Объявляет — char buffer[64], *buffer_ptr = buffer;
408 Объявляет — char *const buffer_end = std::end(buffer);
409 Цикл с условием — while (first != last && store_and_advance(buffer_ptr, buffer_end, get_hashable_data(*first)))
411   Операция — ++first
412 Если (first == last)
413   Возвращает hash_short(buffer, buffer_ptr - buffer, seed)
414 Вызывает assert(buffer_ptr == buffer_end)
416 Объявляет — hash_state state = state.create(buffer, seed);
417 Объявляет — size_t length = 64;
418 Цикл с условием — while (first != last)
421   Записывает в buffer_ptr значение buffer
422   Цикл с условием — while (first != last && store_and_advance(buffer_ptr, buffer_end, get_hashable_data(*first)))
424     Операция — ++first
429   Вызывает std::rotate(buffer, buffer_ptr, buffer_end)
432   Вызывает state.mix(buffer)
433   Обновляет length операцией += с buffer_ptr - buffer
434 Операция — ;
436 Возвращает state.finalize(length)
```

<a id="sym-1913470"></a>

## llvm::hashing::detail::hash_combine_range_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 449 · function

```
std::enable_if<is_hashable_data<ValueT>::value,hash_code>::type llvm::hashing::detail::hash_combine_range_impl(ValueT * first,ValueT * last)
```

AST · строки 449–468

```
450 Объявляет — const size_t seed = get_execution_seed();
451 Объявляет — const char *s_begin = reinterpret_cast<const char *>(first);
452 Объявляет — const char *s_end = reinterpret_cast<const char *>(last);
453 Объявляет — const size_t length = std::distance(s_begin, s_end);
454 Если (length <= 64)
455   Возвращает hash_short(s_begin, length, seed)
457 Объявляет — const char *s_aligned_end = s_begin + (length & ~63);
458 Объявляет — hash_state state = state.create(s_begin, seed);
459 Обновляет s_begin операцией += с 64
460 Цикл с условием — while (s_begin != s_aligned_end)
461   Вызывает state.mix(s_begin)
462   Обновляет s_begin операцией += с 64
464 Если (length & 63)
465   Вызывает state.mix(s_end - 64)
467 Возвращает state.finalize(length)
```

<a id="sym-1913471"></a>

## llvm::hash_combine_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 481 · function

```
hash_code llvm::hash_combine_range(InputIteratorT first,InputIteratorT last)
```

AST · строки 481–483

```
482 Возвращает ::llvm::hashing::detail::hash_combine_range_impl(first, last)
```

<a id="sym-1913472"></a>

## llvm::hashing::detail::hash_combine_recursive_helper::hash_combine_recursive_helper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 507 · function

```
llvm::hashing::detail::hash_combine_recursive_helper::hash_combine_recursive_helper()
```

AST · строки 507–508

```
508 Инициализирует — : seed(get_execution_seed())
508 Пустое тело функции.
```

<a id="sym-1913473"></a>

## llvm::hashing::detail::hash_combine_recursive_helper::combine_data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 517 · function

```
char * llvm::hashing::detail::hash_combine_recursive_helper::combine_data(size_t & length,char * buffer_ptr,char * buffer_end,T data)
```

AST · строки 517–549

```
518 Если (!store_and_advance(buffer_ptr, buffer_end, data))
523   Объявляет — size_t partial_store_size = buffer_end - buffer_ptr;
524   Вызывает memcpy(buffer_ptr, &data, partial_store_size)
530   Если (length == 0)
531     Записывает в state значение state.create(buffer, seed)
532     Записывает в length значение 64
533   Иначе
535     Вызывает state.mix(buffer)
536     Обновляет length операцией += с 64
540   Записывает в buffer_ptr значение buffer
544   Если (!store_and_advance(buffer_ptr, buffer_end, data, partial_store_size))
546     Вызывает abort()
548 Возвращает buffer_ptr
```

<a id="sym-1913474"></a>

## llvm::hashing::detail::hash_combine_recursive_helper::combine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 556 · function

```
hash_code llvm::hashing::detail::hash_combine_recursive_helper::combine(size_t length,char * buffer_ptr,char * buffer_end,const T & arg,const Ts &...args)
```

AST · строки 556–562

```
558 Записывает в buffer_ptr значение combine_data(length, buffer_ptr, buffer_end, get_hashable_data(arg))
561 Возвращает combine(length, buffer_ptr, buffer_end, args...)
```

<a id="sym-1913475"></a>

## llvm::hashing::detail::hash_combine_recursive_helper::combine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 569 · function

```
hash_code llvm::hashing::detail::hash_combine_recursive_helper::combine(size_t length,char * buffer_ptr,char * buffer_end)
```

AST · строки 569–586

```
572 Если (length == 0)
573   Возвращает hash_short(buffer, buffer_ptr - buffer, seed)
579 Вызывает std::rotate(buffer, buffer_ptr, buffer_end)
582 Вызывает state.mix(buffer)
583 Обновляет length операцией += с buffer_ptr - buffer
585 Возвращает state.finalize(length)
```

<a id="sym-1913476"></a>

## llvm::hash_combine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 603 · function

```
hash_code llvm::hash_combine(const Ts &...args)
```

AST · строки 603–607

```
605 Объявляет — ::llvm::hashing::detail::hash_combine_recursive_helper helper;
606 Возвращает helper.combine(0, helper.buffer, helper.buffer + 64, args...)
```

<a id="sym-1913477"></a>

## llvm::hash_short_buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 615 · function

```
hash_code llvm::hash_short_buffer(const void * object,size_t length)
```

AST · строки 615–617

```
616 Возвращает hashing::detail::hash_short(static_cast<const char *>(object), length, hashing::detail::get_execution_seed())
```

<a id="sym-1913478"></a>

## llvm::hashing::detail::hash_integer_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 630 · function

```
hash_code llvm::hashing::detail::hash_integer_value(uint64_t value)
```

AST · строки 630–636

```
632 Объявляет — const uint64_t seed = get_execution_seed();
633 Объявляет — const char *s = reinterpret_cast<const char *>(&value);
634 Объявляет — const uint64_t a = fetch32(s);
635 Возвращает hash_16_bytes(seed + (a << 3), fetch32(s + 4))
```

<a id="sym-1913479"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 645 · function

```
std::enable_if<is_integral_or_enum<T>::value,hash_code>::type llvm::hash_value(T value)
```

AST · строки 645–647

```
646 Возвращает ::llvm::hashing::detail::hash_integer_value(value)
```

<a id="sym-1913480"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 651 · function

```
hash_code llvm::hash_value(const T * ptr)
```

AST · строки 651–654

```
652 Возвращает ::llvm::hashing::detail::hash_integer_value( reinterpret_cast<uintptr_t>(ptr))
```

<a id="sym-1913481"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 659 · function

```
hash_code llvm::hash_value(const std::pair<T,U> & arg)
```

Возвращает результат hash_combine с аргументами arg.first, arg.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–661

```
660 Возвращает hash_combine(arg.first, arg.second)
```

<a id="sym-1913482"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Hashing.h, строка 666 · function

```
hash_code llvm::hash_value(const std::basic_string<T> & arg)
```

AST · строки 666–668

```
667 Возвращает hash_combine_range(arg.begin(), arg.end())
```

<a id="sym-1913483"></a>

## llvm::ImmutableListImpl::ImmutableListImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 31 · function

```
llvm::ImmutableListImpl::ImmutableListImpl(const T & head,const ImmutableListImpl * tail=0)
```

AST · строки 31–32

```
32 Инициализирует — : Head(head), Tail(tail)
32 Пустое тело функции.
```

<a id="sym-1913484"></a>

## llvm::ImmutableListImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 36 · prototype

```
void llvm::ImmutableListImpl::operator =(const ImmutableListImpl &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1913485"></a>

## llvm::ImmutableListImpl::ImmutableListImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 37 · prototype

```
llvm::ImmutableListImpl::ImmutableListImpl(const ImmutableListImpl &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1913486"></a>

## llvm::ImmutableListImpl::getHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 40 · function

```
const T & llvm::ImmutableListImpl::getHead() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Head
```

<a id="sym-1913487"></a>

## llvm::ImmutableListImpl::getTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 41 · function

```
const ImmutableListImpl * llvm::ImmutableListImpl::getTail() const
```

AST · строки 41–41

```
41 Возвращает Tail
```

<a id="sym-1913488"></a>

## llvm::ImmutableListImpl::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 43 · function

```
void llvm::ImmutableListImpl::Profile(FoldingSetNodeID & ID,const T & H,const ImmutableListImpl * L)
```

AST · строки 43–47

```
45 Вызывает ID.AddPointer(L)
46 Вызывает ID.Add(H)
```

<a id="sym-1913489"></a>

## llvm::ImmutableListImpl::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 49 · function

```
void llvm::ImmutableListImpl::Profile(FoldingSetNodeID & ID)
```

Передаёт управление Profile с аргументами ID, Head, Tail. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает Profile(ID, Head, Tail)
```

<a id="sym-1913490"></a>

## llvm::ImmutableList::ImmutableList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 75 · function

```
llvm::ImmutableList::ImmutableList(const ImmutableListImpl<T> * x=0)
```

AST · строки 75–75

```
75 Инициализирует — : X(x)
75 Пустое тело функции.
```

<a id="sym-1913491"></a>

## llvm::ImmutableList::getInternalPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 77 · function

```
const ImmutableListImpl<T> * llvm::ImmutableList::getInternalPointer() const
```

AST · строки 77–79

```
78 Возвращает X
```

<a id="sym-1913492"></a>

## llvm::ImmutableList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 84 · function

```
llvm::ImmutableList::iterator::iterator()
```

AST · строки 84–84

```
84 Инициализирует — : L(0)
84 Пустое тело функции.
```

<a id="sym-1913493"></a>

## llvm::ImmutableList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 85 · function

```
llvm::ImmutableList::iterator::iterator(ImmutableList l)
```

AST · строки 85–85

```
85 Инициализирует — : L(l.getInternalPointer())
85 Пустое тело функции.
```

<a id="sym-1913494"></a>

## llvm::ImmutableList::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 87 · function

```
iterator & llvm::ImmutableList::iterator::operator ++()
```

Границы Ctags · строки 87–87

```
87 Записывает в L значение L->getTail()
87 Возвращает *this
```

<a id="sym-1913495"></a>

## llvm::ImmutableList::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 88 · function

```
bool llvm::ImmutableList::iterator::operator ==(const iterator & I) const
```

Результат определяет оператор == для левого операнда L и правого операнда I.L.

AST · строки 88–88

```
88 Возвращает L == I.L
```

<a id="sym-1913496"></a>

## llvm::ImmutableList::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 89 · function

```
bool llvm::ImmutableList::iterator::operator !=(const iterator & I) const
```

Результат определяет оператор != для левого операнда L и правого операнда I.L.

AST · строки 89–89

```
89 Возвращает L != I.L
```

<a id="sym-1913497"></a>

## llvm::ImmutableList::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 90 · function

```
const value_type & llvm::ImmutableList::iterator::operator *() const
```

Возвращает результат L->getHead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает L->getHead()
```

<a id="sym-1913498"></a>

## llvm::ImmutableList::iterator::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 91 · function

```
ImmutableList llvm::ImmutableList::iterator::getList() const
```

AST · строки 91–91

```
91 Возвращает L
```

<a id="sym-1913499"></a>

## llvm::ImmutableList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 96 · function

```
iterator llvm::ImmutableList::begin() const
```

Возвращает результат iterator с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает iterator(X)
```

<a id="sym-1913500"></a>

## llvm::ImmutableList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 100 · function

```
iterator llvm::ImmutableList::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает iterator()
```

<a id="sym-1913501"></a>

## llvm::ImmutableList::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 103 · function

```
bool llvm::ImmutableList::isEmpty() const
```

Возвращает результат применения оператора ! к X.

AST · строки 103–103

```
103 Возвращает !X
```

<a id="sym-1913502"></a>

## llvm::ImmutableList::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 105 · function

```
bool llvm::ImmutableList::contains(const T & V) const
```

AST · строки 105–111

```
106 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
107   Если (*I == V)
108     Возвращает true
110 Возвращает false
```

<a id="sym-1913503"></a>

## llvm::ImmutableList::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 118 · function

```
bool llvm::ImmutableList::isEqual(const ImmutableList & L) const
```

Результат определяет оператор == для левого операнда X и правого операнда L.X.

AST · строки 118–118

```
118 Возвращает X == L.X
```

<a id="sym-1913504"></a>

## llvm::ImmutableList::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 120 · function

```
bool llvm::ImmutableList::operator ==(const ImmutableList & L) const
```

Возвращает результат isEqual с аргументами L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает isEqual(L)
```

<a id="sym-1913505"></a>

## llvm::ImmutableList::getHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 123 · function

```
const T & llvm::ImmutableList::getHead()
```

Границы Ctags · строки 123–126

```
124 Вызывает assert (!isEmpty() && "Cannot get the head of an empty list.")
125 Возвращает X->getHead()
```

<a id="sym-1913506"></a>

## llvm::ImmutableList::getTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 130 · function

```
ImmutableList llvm::ImmutableList::getTail()
```

AST · строки 130–132

```
131 Возвращает X ? X->getTail() : 0
```

<a id="sym-1913507"></a>

## llvm::ImmutableList::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 134 · function

```
void llvm::ImmutableList::Profile(FoldingSetNodeID & ID) const
```

Передаёт управление ID.AddPointer с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 134–136

```
135 Вызывает ID.AddPointer(X)
```

<a id="sym-1913508"></a>

## llvm::ImmutableListFactory::ownsAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 147 · function

```
bool llvm::ImmutableListFactory::ownsAllocator() const
```

AST · строки 147–149

```
148 Возвращает Allocator & 0x1 ? false : true
```

<a id="sym-1913509"></a>

## llvm::ImmutableListFactory::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 151 · function

```
BumpPtrAllocator & llvm::ImmutableListFactory::getAllocator() const
```

Границы Ctags · строки 151–153

```
152 Возвращает *reinterpret_cast<BumpPtrAllocator*>(Allocator & ~0x1)
```

<a id="sym-1913510"></a>

## llvm::ImmutableListFactory::ImmutableListFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 156 · function

```
llvm::ImmutableListFactory::ImmutableListFactory()
```

AST · строки 156–157

```
157 Инициализирует — : Allocator(reinterpret_cast<uintptr_t>(new BumpPtrAllocator()))
157 Пустое тело функции.
```

<a id="sym-1913511"></a>

## llvm::ImmutableListFactory::ImmutableListFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 159 · function

```
llvm::ImmutableListFactory::ImmutableListFactory(BumpPtrAllocator & Alloc)
```

AST · строки 159–160

```
160 Инициализирует — : Allocator(reinterpret_cast<uintptr_t>(&Alloc) | 0x1)
160 Пустое тело функции.
```

<a id="sym-1913512"></a>

## llvm::ImmutableListFactory::~ImmutableListFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 162 · function

```
llvm::ImmutableListFactory::~ImmutableListFactory()
```

AST · строки 162–164

```
163 Если (ownsAllocator())
163   Операция — delete &getAllocator()
```

<a id="sym-1913513"></a>

## llvm::ImmutableListFactory::concat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 166 · function

```
ImmutableList<T> llvm::ImmutableListFactory::concat(const T & Head,ImmutableList<T> Tail)
```

AST · строки 166–186

```
168 Объявляет — FoldingSetNodeID ID;
169 Объявляет — void* InsertPos;
171 Объявляет — const ListTy* TailImpl = Tail.getInternalPointer();
172 Вызывает ListTy::Profile(ID, Head, TailImpl)
173 Объявляет — ListTy* L = Cache.FindNodeOrInsertPos(ID, InsertPos);
175 Если (!L)
177   Объявляет — BumpPtrAllocator& A = getAllocator();
178   Записывает в L значение (ListTy*) A.Allocate<ListTy>()
179   Операция — new (L) ListTy(Head, TailImpl)
182   Вызывает Cache.InsertNode(L, InsertPos)
185 Возвращает L
```

<a id="sym-1913514"></a>

## llvm::ImmutableListFactory::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 188 · function

```
ImmutableList<T> llvm::ImmutableListFactory::add(const T & D,ImmutableList<T> L)
```

Возвращает результат concat с аргументами D, L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает concat(D, L)
```

<a id="sym-1913515"></a>

## llvm::ImmutableListFactory::getEmptyList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 192 · function

```
ImmutableList<T> llvm::ImmutableListFactory::getEmptyList() const
```

AST · строки 192–194

```
193 Возвращает ImmutableList<T>(0)
```

<a id="sym-1913516"></a>

## llvm::ImmutableListFactory::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 196 · function

```
ImmutableList<T> llvm::ImmutableListFactory::create(const T & X)
```

AST · строки 196–198

```
197 Возвращает Concat(X, getEmptyList())
```

<a id="sym-1913517"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 208 · function

```
ImmutableList<T> llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 208–210

```
209 Возвращает reinterpret_cast<ImmutableListImpl<T>*>(-1)
```

<a id="sym-1913518"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 211 · function

```
ImmutableList<T> llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 211–213

```
212 Возвращает reinterpret_cast<ImmutableListImpl<T>*>(-2)
```

<a id="sym-1913519"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 214 · function

```
unsigned llvm::DenseMapInfo::getHashValue(ImmutableList<T> X)
```

AST с фрагментами · строки 214–218

```
215 Объявляет — uintptr_t PtrVal = reinterpret_cast<uintptr_t>(X.getInternalPointer());
216 Возвращает (unsigned((uintptr_t)PtrVal) >> 4) ^ (unsigned((uintptr_t)PtrVal) >> 9)
```

<a id="sym-1913520"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableList.h, строка 219 · function

```
bool llvm::DenseMapInfo::isEqual(ImmutableList<T> X1,ImmutableList<T> X2)
```

Результат определяет оператор == для левого операнда X1 и правого операнда X2.

AST · строки 219–221

```
220 Возвращает X1 == X2
```

<a id="sym-1913521"></a>

## llvm::ImutKeyValueInfo::KeyOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 33 · function

```
key_type_ref llvm::ImutKeyValueInfo::KeyOfValue(value_type_ref V)
```

AST · строки 33–35

```
34 Возвращает V.first
```

<a id="sym-1913522"></a>

## llvm::ImutKeyValueInfo::DataOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 37 · function

```
data_type_ref llvm::ImutKeyValueInfo::DataOfValue(value_type_ref V)
```

AST · строки 37–39

```
38 Возвращает V.second
```

<a id="sym-1913523"></a>

## llvm::ImutKeyValueInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 41 · function

```
bool llvm::ImutKeyValueInfo::isEqual(key_type_ref L,key_type_ref R)
```

AST · строки 41–43

```
42 Возвращает ImutContainerInfo<T>::isEqual(L,R)
```

<a id="sym-1913524"></a>

## llvm::ImutKeyValueInfo::isLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 44 · function

```
bool llvm::ImutKeyValueInfo::isLess(key_type_ref L,key_type_ref R)
```

AST · строки 44–46

```
45 Возвращает ImutContainerInfo<T>::isLess(L,R)
```

<a id="sym-1913525"></a>

## llvm::ImutKeyValueInfo::isDataEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 48 · function

```
bool llvm::ImutKeyValueInfo::isDataEqual(data_type_ref L,data_type_ref R)
```

AST · строки 48–50

```
49 Возвращает ImutContainerInfo<S>::isEqual(L,R)
```

<a id="sym-1913526"></a>

## llvm::ImutKeyValueInfo::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 52 · function

```
void llvm::ImutKeyValueInfo::Profile(FoldingSetNodeID & ID,value_type_ref V)
```

AST · строки 52–55

```
53 Вызывает ImutContainerInfo<T>::Profile(ID, V.first)
54 Вызывает ImutContainerInfo<S>::Profile(ID, V.second)
```

<a id="sym-1913527"></a>

## llvm::ImmutableMap::ImmutableMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 79 · function

```
llvm::ImmutableMap::ImmutableMap(const TreeTy * R)
```

AST · строки 79–81

```
79 Инициализирует — : Root(const_cast<TreeTy*>(R))
80 Если (Root)
80   Вызывает Root->retain()
```

<a id="sym-1913528"></a>

## llvm::ImmutableMap::ImmutableMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 82 · function

```
llvm::ImmutableMap::ImmutableMap(const ImmutableMap & X)
```

AST · строки 82–84

```
82 Инициализирует — : Root(X.Root)
83 Если (Root)
83   Вызывает Root->retain()
```

<a id="sym-1913529"></a>

## llvm::ImmutableMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 85 · function

```
ImmutableMap & llvm::ImmutableMap::operator =(const ImmutableMap & X)
```

Границы Ctags · строки 85–92

```
86 Если (Root != X.Root)
87   Если (X.Root)
87     Вызывает X.Root->retain()
88   Если (Root)
88     Вызывает Root->release()
89   Записывает в Root значение X.Root
91 Возвращает *this
```

<a id="sym-1913530"></a>

## llvm::ImmutableMap::~ImmutableMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 93 · function

```
llvm::ImmutableMap::~ImmutableMap()
```

AST · строки 93–95

```
94 Если (Root)
94   Вызывает Root->release()
```

<a id="sym-1913531"></a>

## llvm::ImmutableMap::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 102 · function

```
llvm::ImmutableMap::Factory::Factory(bool canonicalize=true)
```

AST · строки 102–103

```
103 Инициализирует — : Canonicalize(canonicalize)
103 Пустое тело функции.
```

<a id="sym-1913532"></a>

## llvm::ImmutableMap::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 105 · function

```
llvm::ImmutableMap::Factory::Factory(BumpPtrAllocator & Alloc,bool canonicalize=true)
```

AST · строки 105–106

```
106 Инициализирует — : F(Alloc), Canonicalize(canonicalize)
106 Пустое тело функции.
```

<a id="sym-1913533"></a>

## llvm::ImmutableMap::Factory::getEmptyMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 108 · function

```
ImmutableMap llvm::ImmutableMap::Factory::getEmptyMap()
```

AST · строки 108–108

```
108 Возвращает ImmutableMap(F.getEmptyTree())
```

<a id="sym-1913534"></a>

## llvm::ImmutableMap::Factory::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 110 · function

```
ImmutableMap llvm::ImmutableMap::Factory::add(ImmutableMap Old,key_type_ref K,data_type_ref D)
```

AST · строки 110–113

```
111 Объявляет — TreeTy *T = F.add(Old.Root, std::pair<key_type,data_type>(K,D));
112 Возвращает ImmutableMap(Canonicalize ? F.getCanonicalTree(T): T)
```

<a id="sym-1913535"></a>

## llvm::ImmutableMap::Factory::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 115 · function

```
ImmutableMap llvm::ImmutableMap::Factory::remove(ImmutableMap Old,key_type_ref K)
```

AST · строки 115–118

```
116 Объявляет — TreeTy *T = F.remove(Old.Root,K);
117 Возвращает ImmutableMap(Canonicalize ? F.getCanonicalTree(T): T)
```

<a id="sym-1913536"></a>

## llvm::ImmutableMap::Factory::getTreeFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 120 · function

```
TreeTy::Factory * llvm::ImmutableMap::Factory::getTreeFactory() const
```

AST · строки 120–122

```
121 Возвращает const_cast<typename TreeTy::Factory *>(&F)
```

<a id="sym-1913537"></a>

## llvm::ImmutableMap::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 125 · prototype

```
llvm::ImmutableMap::Factory::Factory(const Factory & RHS)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1913538"></a>

## llvm::ImmutableMap::Factory::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 126 · prototype

```
void llvm::ImmutableMap::Factory::operator =(const Factory & RHS)
```

Явное объявление · строки 126–126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1913539"></a>

## llvm::ImmutableMap::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 129 · function

```
bool llvm::ImmutableMap::contains(key_type_ref K) const
```

AST · строки 129–131

```
130 Возвращает Root ? Root->contains(K) : false
```

<a id="sym-1913540"></a>

## llvm::ImmutableMap::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 133 · function

```
bool llvm::ImmutableMap::operator ==(const ImmutableMap & RHS) const
```

AST · строки 133–135

```
134 Возвращает Root && RHS.Root ? Root->isEqual(*RHS.Root) : Root == RHS.Root
```

<a id="sym-1913541"></a>

## llvm::ImmutableMap::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 137 · function

```
bool llvm::ImmutableMap::operator !=(const ImmutableMap & RHS) const
```

AST · строки 137–139

```
138 Возвращает Root && RHS.Root ? Root->isNotEqual(*RHS.Root) : Root != RHS.Root
```

<a id="sym-1913542"></a>

## llvm::ImmutableMap::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 141 · function

```
TreeTy * llvm::ImmutableMap::getRoot() const
```

AST · строки 141–144

```
142 Если (Root)
142   Вызывает Root->retain()
143 Возвращает Root
```

<a id="sym-1913543"></a>

## llvm::ImmutableMap::getRootWithoutRetain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 146 · function

```
TreeTy * llvm::ImmutableMap::getRootWithoutRetain() const
```

AST · строки 146–148

```
147 Возвращает Root
```

<a id="sym-1913544"></a>

## llvm::ImmutableMap::manualRetain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 150 · function

```
void llvm::ImmutableMap::manualRetain()
```

AST · строки 150–152

```
151 Если (Root)
151   Вызывает Root->retain()
```

<a id="sym-1913545"></a>

## llvm::ImmutableMap::manualRelease

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 154 · function

```
void llvm::ImmutableMap::manualRelease()
```

AST · строки 154–156

```
155 Если (Root)
155   Вызывает Root->release()
```

<a id="sym-1913546"></a>

## llvm::ImmutableMap::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 158 · function

```
bool llvm::ImmutableMap::isEmpty() const
```

Возвращает результат применения оператора ! к Root.

AST · строки 158–158

```
158 Возвращает !Root
```

<a id="sym-1913547"></a>

## llvm::ImmutableMap::CBWrapper::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 168 · function

```
void llvm::ImmutableMap::CBWrapper::operator ()(value_type_ref V)
```

Передаёт управление C с аргументами V.first,V.second. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает C(V.first,V.second)
```

<a id="sym-1913548"></a>

## llvm::ImmutableMap::CBWrapperRef::CBWrapperRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 174 · function

```
llvm::ImmutableMap::CBWrapperRef::CBWrapperRef(Callback & c)
```

AST · строки 174–174

```
174 Инициализирует — : C(c)
174 Пустое тело функции.
```

<a id="sym-1913549"></a>

## llvm::ImmutableMap::CBWrapperRef::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 176 · function

```
void llvm::ImmutableMap::CBWrapperRef::operator ()(value_type_ref V)
```

Передаёт управление C с аргументами V.first,V.second. Сам вызов записан как отдельная инструкция.

AST · строки 176–176

```
176 Вызывает C(V.first,V.second)
```

<a id="sym-1913550"></a>

## llvm::ImmutableMap::foreach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 181 · function

```
void llvm::ImmutableMap::foreach(Callback & C)
```

AST · строки 181–186

```
182 Если (Root)
183   Объявляет — CBWrapperRef<Callback> CB(C);
184   Вызывает Root->foreach(CB)
```

<a id="sym-1913551"></a>

## llvm::ImmutableMap::foreach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 189 · function

```
void llvm::ImmutableMap::foreach()
```

AST · строки 189–194

```
190 Если (Root)
191   Объявляет — CBWrapper<Callback> CB;
192   Вызывает Root->foreach(CB)
```

<a id="sym-1913552"></a>

## llvm::ImmutableMap::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 200 · function

```
void llvm::ImmutableMap::verify() const
```

AST · строки 200–200

```
200 Если (Root)
200   Вызывает Root->verify()
```

<a id="sym-1913553"></a>

## llvm::ImmutableMap::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 207 · prototype

```
llvm::ImmutableMap::iterator::iterator()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913554"></a>

## llvm::ImmutableMap::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 208 · function

```
llvm::ImmutableMap::iterator::iterator(TreeTy * Tree)
```

AST · строки 208–208

```
208 Инициализирует — : iterator::ImutAVLValueIterator(Tree)
208 Пустое тело функции.
```

<a id="sym-1913555"></a>

## llvm::ImmutableMap::iterator::getKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 212 · function

```
key_type_ref llvm::ImmutableMap::iterator::getKey() const
```

AST · строки 212–212

```
212 Возвращает (*this)->first
```

<a id="sym-1913556"></a>

## llvm::ImmutableMap::iterator::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 213 · function

```
data_type_ref llvm::ImmutableMap::iterator::getData() const
```

AST · строки 213–213

```
213 Возвращает (*this)->second
```

<a id="sym-1913557"></a>

## llvm::ImmutableMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 216 · function

```
iterator llvm::ImmutableMap::begin() const
```

Возвращает результат iterator с аргументами Root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает iterator(Root)
```

<a id="sym-1913558"></a>

## llvm::ImmutableMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 217 · function

```
iterator llvm::ImmutableMap::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает iterator()
```

<a id="sym-1913559"></a>

## llvm::ImmutableMap::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 219 · function

```
data_type * llvm::ImmutableMap::lookup(key_type_ref K) const
```

AST · строки 219–226

```
220 Если (Root)
221   Объявляет — TreeTy* T = Root->find(K);
222   Если (T)
222     Возвращает &T->getValue().second
225 Возвращает nullptr
```

<a id="sym-1913560"></a>

## llvm::ImmutableMap::getMaxElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 231 · function

```
value_type * llvm::ImmutableMap::getMaxElement() const
```

AST · строки 231–233

```
232 Возвращает Root ? &(Root->getMaxElement()->getValue()) : nullptr
```

<a id="sym-1913561"></a>

## llvm::ImmutableMap::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 239 · function

```
unsigned llvm::ImmutableMap::getHeight() const
```

AST · строки 239–239

```
239 Возвращает Root ? Root->getHeight() : 0
```

<a id="sym-1913562"></a>

## llvm::ImmutableMap::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 241 · function

```
void llvm::ImmutableMap::Profile(FoldingSetNodeID & ID,const ImmutableMap & M)
```

Передаёт управление ID.AddPointer с аргументами M.Root. Сам вызов записан как отдельная инструкция.

AST · строки 241–243

```
242 Вызывает ID.AddPointer(M.Root)
```

<a id="sym-1913563"></a>

## llvm::ImmutableMap::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 245 · function

```
void llvm::ImmutableMap::Profile(FoldingSetNodeID & ID) const
```

Возвращает результат Profile с аргументами ID,*this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–247

```
246 Возвращает Profile(ID,*this)
```

<a id="sym-1913564"></a>

## llvm::ImmutableMapRef::ImmutableMapRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 273 · function

```
llvm::ImmutableMapRef::ImmutableMapRef(const TreeTy * R,FactoryTy * F)
```

AST · строки 273–277

```
274 Инициализирует — : Root(const_cast<TreeTy*>(R)), Factory(F)
276 Если (Root)
276   Вызывает Root->retain()
```

<a id="sym-1913565"></a>

## llvm::ImmutableMapRef::ImmutableMapRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 279 · function

```
llvm::ImmutableMapRef::ImmutableMapRef(const ImmutableMap<KeyT,ValT> & X,typename ImmutableMap<KeyT,ValT>::Factory & F)
```

AST · строки 279–284

```
281 Инициализирует — : Root(X.getRootWithoutRetain()), Factory(F.getTreeFactory())
283 Если (Root)
283   Вызывает Root->retain()
```

<a id="sym-1913566"></a>

## llvm::ImmutableMapRef::ImmutableMapRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 286 · function

```
llvm::ImmutableMapRef::ImmutableMapRef(const ImmutableMapRef & X)
```

AST · строки 286–290

```
287 Инициализирует — : Root(X.Root), Factory(X.Factory)
289 Если (Root)
289   Вызывает Root->retain()
```

<a id="sym-1913567"></a>

## llvm::ImmutableMapRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 292 · function

```
ImmutableMapRef & llvm::ImmutableMapRef::operator =(const ImmutableMapRef & X)
```

Границы Ctags · строки 292–304

```
293 Если (Root != X.Root)
294   Если (X.Root)
295     Вызывает X.Root->retain()
297   Если (Root)
298     Вызывает Root->release()
300   Записывает в Root значение X.Root
301   Записывает в Factory значение X.Factory
303 Возвращает *this
```

<a id="sym-1913568"></a>

## llvm::ImmutableMapRef::~ImmutableMapRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 306 · function

```
llvm::ImmutableMapRef::~ImmutableMapRef()
```

AST · строки 306–309

```
307 Если (Root)
308   Вызывает Root->release()
```

<a id="sym-1913569"></a>

## llvm::ImmutableMapRef::getEmptyMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 311 · function

```
ImmutableMapRef llvm::ImmutableMapRef::getEmptyMap(FactoryTy * F)
```

Возвращает результат ImmutableMapRef с аргументами 0, F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–313

```
312 Возвращает ImmutableMapRef(0, F)
```

<a id="sym-1913570"></a>

## llvm::ImmutableMapRef::manualRetain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 315 · function

```
void llvm::ImmutableMapRef::manualRetain()
```

AST · строки 315–317

```
316 Если (Root)
316   Вызывает Root->retain()
```

<a id="sym-1913571"></a>

## llvm::ImmutableMapRef::manualRelease

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 319 · function

```
void llvm::ImmutableMapRef::manualRelease()
```

AST · строки 319–321

```
320 Если (Root)
320   Вызывает Root->release()
```

<a id="sym-1913572"></a>

## llvm::ImmutableMapRef::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 323 · function

```
ImmutableMapRef llvm::ImmutableMapRef::add(key_type_ref K,data_type_ref D) const
```

AST · строки 323–326

```
324 Объявляет — TreeTy *NewT = Factory->add(Root, std::pair<key_type, data_type>(K, D));
325 Возвращает ImmutableMapRef(NewT, Factory)
```

<a id="sym-1913573"></a>

## llvm::ImmutableMapRef::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 328 · function

```
ImmutableMapRef llvm::ImmutableMapRef::remove(key_type_ref K) const
```

AST · строки 328–331

```
329 Объявляет — TreeTy *NewT = Factory->remove(Root, K);
330 Возвращает ImmutableMapRef(NewT, Factory)
```

<a id="sym-1913574"></a>

## llvm::ImmutableMapRef::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 333 · function

```
bool llvm::ImmutableMapRef::contains(key_type_ref K) const
```

AST · строки 333–335

```
334 Возвращает Root ? Root->contains(K) : false
```

<a id="sym-1913575"></a>

## llvm::ImmutableMapRef::asImmutableMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 337 · function

```
ImmutableMap<KeyT,ValT> llvm::ImmutableMapRef::asImmutableMap() const
```

AST · строки 337–339

```
338 Возвращает ImmutableMap<KeyT, ValT>(Factory->getCanonicalTree(Root))
```

<a id="sym-1913576"></a>

## llvm::ImmutableMapRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 341 · function

```
bool llvm::ImmutableMapRef::operator ==(const ImmutableMapRef & RHS) const
```

AST · строки 341–343

```
342 Возвращает Root && RHS.Root ? Root->isEqual(*RHS.Root) : Root == RHS.Root
```

<a id="sym-1913577"></a>

## llvm::ImmutableMapRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 345 · function

```
bool llvm::ImmutableMapRef::operator !=(const ImmutableMapRef & RHS) const
```

AST · строки 345–347

```
346 Возвращает Root && RHS.Root ? Root->isNotEqual(*RHS.Root) : Root != RHS.Root
```

<a id="sym-1913578"></a>

## llvm::ImmutableMapRef::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 349 · function

```
bool llvm::ImmutableMapRef::isEmpty() const
```

Возвращает результат применения оператора ! к Root.

AST · строки 349–349

```
349 Возвращает !Root
```

<a id="sym-1913579"></a>

## llvm::ImmutableMapRef::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 355 · function

```
void llvm::ImmutableMapRef::verify() const
```

AST · строки 355–355

```
355 Если (Root)
355   Вызывает Root->verify()
```

<a id="sym-1913580"></a>

## llvm::ImmutableMapRef::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 362 · prototype

```
llvm::ImmutableMapRef::iterator::iterator()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913581"></a>

## llvm::ImmutableMapRef::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 363 · function

```
llvm::ImmutableMapRef::iterator::iterator(TreeTy * Tree)
```

AST · строки 363–363

```
363 Инициализирует — : iterator::ImutAVLValueIterator(Tree)
363 Пустое тело функции.
```

<a id="sym-1913582"></a>

## llvm::ImmutableMapRef::iterator::getKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 367 · function

```
key_type_ref llvm::ImmutableMapRef::iterator::getKey() const
```

AST · строки 367–367

```
367 Возвращает (*this)->first
```

<a id="sym-1913583"></a>

## llvm::ImmutableMapRef::iterator::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 368 · function

```
data_type_ref llvm::ImmutableMapRef::iterator::getData() const
```

AST · строки 368–368

```
368 Возвращает (*this)->second
```

<a id="sym-1913584"></a>

## llvm::ImmutableMapRef::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 371 · function

```
iterator llvm::ImmutableMapRef::begin() const
```

Возвращает результат iterator с аргументами Root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает iterator(Root)
```

<a id="sym-1913585"></a>

## llvm::ImmutableMapRef::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 372 · function

```
iterator llvm::ImmutableMapRef::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает iterator()
```

<a id="sym-1913586"></a>

## llvm::ImmutableMapRef::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 374 · function

```
data_type * llvm::ImmutableMapRef::lookup(key_type_ref K) const
```

AST · строки 374–381

```
375 Если (Root)
376   Объявляет — TreeTy* T = Root->find(K);
377   Если (T)
377     Возвращает &T->getValue().second
380 Возвращает 0
```

<a id="sym-1913587"></a>

## llvm::ImmutableMapRef::getMaxElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 386 · function

```
value_type * llvm::ImmutableMapRef::getMaxElement() const
```

AST · строки 386–388

```
387 Возвращает Root ? &(Root->getMaxElement()->getValue()) : 0
```

<a id="sym-1913588"></a>

## llvm::ImmutableMapRef::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 394 · function

```
unsigned llvm::ImmutableMapRef::getHeight() const
```

AST · строки 394–394

```
394 Возвращает Root ? Root->getHeight() : 0
```

<a id="sym-1913589"></a>

## llvm::ImmutableMapRef::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 396 · function

```
void llvm::ImmutableMapRef::Profile(FoldingSetNodeID & ID,const ImmutableMapRef & M)
```

Передаёт управление ID.AddPointer с аргументами M.Root. Сам вызов записан как отдельная инструкция.

AST · строки 396–398

```
397 Вызывает ID.AddPointer(M.Root)
```

<a id="sym-1913590"></a>

## llvm::ImmutableMapRef::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableMap.h, строка 400 · function

```
void llvm::ImmutableMapRef::Profile(FoldingSetNodeID & ID) const
```

Возвращает результат Profile с аргументами ID, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–402

```
401 Возвращает Profile(ID, *this)
```

<a id="sym-1913591"></a>

## llvm::ImutAVLTree::getLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 58 · function

```
ImutAVLTree * llvm::ImutAVLTree::getLeft() const
```

AST · строки 58–58

```
58 Возвращает left
```

<a id="sym-1913592"></a>

## llvm::ImutAVLTree::getRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 62 · function

```
ImutAVLTree * llvm::ImutAVLTree::getRight() const
```

AST · строки 62–62

```
62 Возвращает right
```

<a id="sym-1913593"></a>

## llvm::ImutAVLTree::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 66 · function

```
unsigned llvm::ImutAVLTree::getHeight() const
```

AST · строки 66–66

```
66 Возвращает height
```

<a id="sym-1913594"></a>

## llvm::ImutAVLTree::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 69 · function

```
const value_type & llvm::ImutAVLTree::getValue() const
```

Границы Ctags · строки 69–69

```
69 Возвращает value
```

<a id="sym-1913595"></a>

## llvm::ImutAVLTree::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 73 · function

```
ImutAVLTree * llvm::ImutAVLTree::find(key_type_ref K)
```

AST · строки 73–85

```
74 Объявляет — ImutAVLTree *T = this;
75 Цикл с условием — while (T)
76   Объявляет — key_type_ref CurrentKey = ImutInfo::KeyOfValue(T->getValue());
77   Если (ImutInfo::isEqual(K,CurrentKey))
78     Возвращает T
79   Иначе
79     Если (ImutInfo::isLess(K,CurrentKey))
80       Записывает в T значение T->getLeft()
81     Иначе
82       Записывает в T значение T->getRight()
84 Возвращает nullptr
```

<a id="sym-1913596"></a>

## llvm::ImutAVLTree::getMaxElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 89 · function

```
ImutAVLTree * llvm::ImutAVLTree::getMaxElement()
```

AST · строки 89–94

```
90 Объявляет — ImutAVLTree *T = this;
91 Объявляет — ImutAVLTree *Right = T->getRight();
92 Цикл с условием — while (Right)
92   Записывает в T значение Right
92   Записывает в Right значение T->getRight()
93 Возвращает T
```

<a id="sym-1913597"></a>

## llvm::ImutAVLTree::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 98 · function

```
unsigned llvm::ImutAVLTree::size() const
```

AST · строки 98–105

```
99 Объявляет — unsigned n = 1;
100 Если (const ImutAVLTree* L = getLeft())
101   Обновляет n операцией += с L->size()
102 Если (const ImutAVLTree* R = getRight())
103   Обновляет n операцией += с R->size()
104 Возвращает n
```

<a id="sym-1913598"></a>

## llvm::ImutAVLTree::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 110 · function

```
iterator llvm::ImutAVLTree::begin() const
```

Возвращает результат iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает iterator(this)
```

<a id="sym-1913599"></a>

## llvm::ImutAVLTree::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 114 · function

```
iterator llvm::ImutAVLTree::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает iterator()
```

<a id="sym-1913600"></a>

## llvm::ImutAVLTree::isElementEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 116 · function

```
bool llvm::ImutAVLTree::isElementEqual(value_type_ref V) const
```

AST · строки 116–128

```
118 Если (!ImutInfo::isEqual(ImutInfo::KeyOfValue(getValue()), ImutInfo::KeyOfValue(V)))
120   Возвращает false
123 Если (!ImutInfo::isDataEqual(ImutInfo::DataOfValue(getValue()), ImutInfo::DataOfValue(V)))
125   Возвращает false
127 Возвращает true
```

<a id="sym-1913601"></a>

## llvm::ImutAVLTree::isElementEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 130 · function

```
bool llvm::ImutAVLTree::isElementEqual(const ImutAVLTree * RHS) const
```

AST · строки 130–132

```
131 Возвращает isElementEqual(RHS->getValue())
```

<a id="sym-1913602"></a>

## llvm::ImutAVLTree::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 137 · function

```
bool llvm::ImutAVLTree::isEqual(const ImutAVLTree & RHS) const
```

AST · строки 137–159

```
138 Если (&RHS == this)
139   Возвращает true
141 Объявляет — iterator LItr = begin(), LEnd = end();
142 Объявляет — iterator RItr = RHS.begin(), REnd = RHS.end();
144 Цикл с условием — while (LItr != LEnd && RItr != REnd)
145   Если (&*LItr == &*RItr)
146     Вызывает LItr.skipSubTree()
147     Вызывает RItr.skipSubTree()
148     Переходит к следующей итерации — continue;
151   Если (!LItr->isElementEqual(&*RItr))
152     Возвращает false
154   Операция — ++LItr
155   Операция — ++RItr
158 Возвращает LItr == LEnd && RItr == REnd
```

<a id="sym-1913603"></a>

## llvm::ImutAVLTree::isNotEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 163 · function

```
bool llvm::ImutAVLTree::isNotEqual(const ImutAVLTree & RHS) const
```

AST · строки 163–163

```
163 Возвращает !isEqual(RHS)
```

<a id="sym-1913604"></a>

## llvm::ImutAVLTree::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 168 · function

```
bool llvm::ImutAVLTree::contains(key_type_ref K)
```

AST · строки 168–168

```
168 Возвращает (bool) find(K)
```

<a id="sym-1913605"></a>

## llvm::ImutAVLTree::foreach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 174 · function

```
void llvm::ImutAVLTree::foreach(Callback & C)
```

AST · строки 174–182

```
175 Если (ImutAVLTree* L = getLeft())
176   Вызывает L->foreach(C)
178 Вызывает C(value)
180 Если (ImutAVLTree* R = getRight())
181   Вызывает R->foreach(C)
```

<a id="sym-1913606"></a>

## llvm::ImutAVLTree::validateTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 190 · function

```
unsigned llvm::ImutAVLTree::validateTree() const
```

AST · строки 190–214

```
191 Объявляет — unsigned HL = getLeft() ? getLeft()->validateTree() : 0;
192 Объявляет — unsigned HR = getRight() ? getRight()->validateTree() : 0;
193 Операция — (void) HL
194 Операция — (void) HR
196 Вызывает assert(getHeight() == ( HL > HR ? HL : HR ) + 1 && "Height calculation wrong")
199 Вызывает assert((HL > HR ? HL-HR : HR-HL) <= 2 && "Balancing invariant violated")
202 Вызывает assert((!getLeft() || ImutInfo::isLess(ImutInfo::KeyOfValue(getLeft()->getValue()), ImutInfo::KeyOfValue(getValue()))) && "Value in left child is not less that current value")
208 Вызывает assert(!(getRight() || ImutInfo::isLess(ImutInfo::KeyOfValue(getValue()), ImutInfo::KeyOfValue(getRight()->getValue()))) && "Current value is not less that value of right child")
213 Возвращает getHeight()
```

<a id="sym-1913607"></a>

## llvm::ImutAVLTree::ImutAVLTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 243 · function

```
llvm::ImutAVLTree::ImutAVLTree(Factory * f,ImutAVLTree * l,ImutAVLTree * r,value_type_ref v,unsigned height)
```

AST · строки 243–251

```
245 Инициализирует — : factory(f), left(l), right(r), prev(nullptr), next(nullptr), height(height), IsMutable(true), IsDigestCached(false), IsCanonicalized(0), value(v), digest(0), refCount(0)
249 Если (left)
249   Вызывает left->retain()
250 Если (right)
250   Вызывает right->retain()
```

<a id="sym-1913608"></a>

## llvm::ImutAVLTree::isMutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 259 · function

```
bool llvm::ImutAVLTree::isMutable() const
```

AST · строки 259–259

```
259 Возвращает IsMutable
```

<a id="sym-1913609"></a>

## llvm::ImutAVLTree::hasCachedDigest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 263 · function

```
bool llvm::ImutAVLTree::hasCachedDigest() const
```

AST · строки 263–263

```
263 Возвращает IsDigestCached
```

<a id="sym-1913610"></a>

## llvm::ImutAVLTree::markImmutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 278 · function

```
void llvm::ImutAVLTree::markImmutable()
```

AST · строки 278–281

```
279 Вызывает assert(isMutable() && "Mutable flag already removed.")
280 Записывает в IsMutable значение false
```

<a id="sym-1913611"></a>

## llvm::ImutAVLTree::markedCachedDigest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 284 · function

```
void llvm::ImutAVLTree::markedCachedDigest()
```

AST · строки 284–287

```
285 Вызывает assert(!hasCachedDigest() && "NoCachedDigest flag already removed.")
286 Записывает в IsDigestCached значение true
```

<a id="sym-1913612"></a>

## llvm::ImutAVLTree::setHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 291 · function

```
void llvm::ImutAVLTree::setHeight(unsigned h)
```

AST · строки 291–294

```
292 Вызывает assert(isMutable() && "Only a mutable tree can have its height changed.")
293 Записывает в height значение h
```

<a id="sym-1913613"></a>

## llvm::ImutAVLTree::computeDigest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 296 · function

```
uint32_t llvm::ImutAVLTree::computeDigest(ImutAVLTree * L,ImutAVLTree * R,value_type_ref V)
```

AST · строки 296–312

```
298 Объявляет — uint32_t digest = 0;
300 Если (L)
301   Обновляет digest операцией += с L->computeDigest()
304 Объявляет — FoldingSetNodeID ID;
305 Вызывает ImutInfo::Profile(ID,V)
306 Обновляет digest операцией += с ID.ComputeHash()
308 Если (R)
309   Обновляет digest операцией += с R->computeDigest()
311 Возвращает digest
```

<a id="sym-1913614"></a>

## llvm::ImutAVLTree::computeDigest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 314 · function

```
uint32_t llvm::ImutAVLTree::computeDigest()
```

AST · строки 314–324

```
317 Если (hasCachedDigest())
318   Возвращает digest
320 Объявляет — uint32_t X = computeDigest(getLeft(), getRight(), getValue());
321 Записывает в digest значение X
322 Вызывает markedCachedDigest()
323 Возвращает X
```

<a id="sym-1913615"></a>

## llvm::ImutAVLTree::retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 331 · function

```
void llvm::ImutAVLTree::retain()
```

AST · строки 331–331

```
331 Операция — ++refCount
```

<a id="sym-1913616"></a>

## llvm::ImutAVLTree::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 332 · function

```
void llvm::ImutAVLTree::release()
```

AST · строки 332–336

```
333 Вызывает assert(refCount > 0)
334 Если (--refCount == 0)
335   Вызывает destroy()
```

<a id="sym-1913617"></a>

## llvm::ImutAVLTree::destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 337 · function

```
void llvm::ImutAVLTree::destroy()
```

AST · строки 337–356

```
338 Если (left)
339   Вызывает left->release()
340 Если (right)
341   Вызывает right->release()
342 Если (IsCanonicalized)
343   Если (next)
344     Записывает в next->prev значение prev
346   Если (prev)
347     Записывает в prev->next значение next
348   Иначе
349     Записывает в factory->Cache[factory->maskCacheIndex(computeDigest())] значение next
354 Записывает в IsMutable значение false
355 Вызывает factory->freeNodes.push_back(this)
```

<a id="sym-1913618"></a>

## llvm::ImutAVLFactory::ownsAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 377 · function

```
bool llvm::ImutAVLFactory::ownsAllocator() const
```

AST · строки 377–379

```
378 Возвращает Allocator & 0x1 ? false : true
```

<a id="sym-1913619"></a>

## llvm::ImutAVLFactory::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 381 · function

```
BumpPtrAllocator & llvm::ImutAVLFactory::getAllocator() const
```

Границы Ctags · строки 381–383

```
382 Возвращает *reinterpret_cast<BumpPtrAllocator*>(Allocator & ~0x1)
```

<a id="sym-1913620"></a>

## llvm::ImutAVLFactory::ImutAVLFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 390 · function

```
llvm::ImutAVLFactory::ImutAVLFactory()
```

AST · строки 390–391

```
391 Инициализирует — : Allocator(reinterpret_cast<uintptr_t>(new BumpPtrAllocator()))
391 Пустое тело функции.
```

<a id="sym-1913621"></a>

## llvm::ImutAVLFactory::ImutAVLFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 393 · function

```
llvm::ImutAVLFactory::ImutAVLFactory(BumpPtrAllocator & Alloc)
```

AST · строки 393–394

```
394 Инициализирует — : Allocator(reinterpret_cast<uintptr_t>(&Alloc) | 0x1)
394 Пустое тело функции.
```

<a id="sym-1913622"></a>

## llvm::ImutAVLFactory::~ImutAVLFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 396 · function

```
llvm::ImutAVLFactory::~ImutAVLFactory()
```

AST · строки 396–398

```
397 Если (ownsAllocator())
397   Операция — delete &getAllocator()
```

<a id="sym-1913623"></a>

## llvm::ImutAVLFactory::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 400 · function

```
TreeTy * llvm::ImutAVLFactory::add(TreeTy * T,value_type_ref V)
```

AST · строки 400–405

```
401 Записывает в T значение add_internal(V,T)
402 Вызывает markImmutable(T)
403 Вызывает recoverNodes()
404 Возвращает T
```

<a id="sym-1913624"></a>

## llvm::ImutAVLFactory::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 407 · function

```
TreeTy * llvm::ImutAVLFactory::remove(TreeTy * T,key_type_ref V)
```

AST · строки 407–412

```
408 Записывает в T значение remove_internal(V,T)
409 Вызывает markImmutable(T)
410 Вызывает recoverNodes()
411 Возвращает T
```

<a id="sym-1913625"></a>

## llvm::ImutAVLFactory::getEmptyTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 414 · function

```
TreeTy * llvm::ImutAVLFactory::getEmptyTree() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 414–414

```
414 Возвращает nullptr
```

<a id="sym-1913626"></a>

## llvm::ImutAVLFactory::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 425 · function

```
bool llvm::ImutAVLFactory::isEmpty(TreeTy * T) const
```

Возвращает результат применения оператора ! к T.

AST · строки 425–425

```
425 Возвращает !T
```

<a id="sym-1913627"></a>

## llvm::ImutAVLFactory::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 426 · function

```
unsigned llvm::ImutAVLFactory::getHeight(TreeTy * T) const
```

AST · строки 426–426

```
426 Возвращает T ? T->getHeight() : 0
```

<a id="sym-1913628"></a>

## llvm::ImutAVLFactory::getLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 427 · function

```
TreeTy * llvm::ImutAVLFactory::getLeft(TreeTy * T) const
```

Возвращает результат T->getLeft без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает T->getLeft()
```

<a id="sym-1913629"></a>

## llvm::ImutAVLFactory::getRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 428 · function

```
TreeTy * llvm::ImutAVLFactory::getRight(TreeTy * T) const
```

Возвращает результат T->getRight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает T->getRight()
```

<a id="sym-1913630"></a>

## llvm::ImutAVLFactory::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 429 · function

```
value_type_ref llvm::ImutAVLFactory::getValue(TreeTy * T) const
```

AST · строки 429–429

```
429 Возвращает T->value
```

<a id="sym-1913631"></a>

## llvm::ImutAVLFactory::maskCacheIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 432 · function

```
unsigned llvm::ImutAVLFactory::maskCacheIndex(unsigned I)
```

AST · строки 432–432

```
432 Возвращает (I & ~0x02)
```

<a id="sym-1913632"></a>

## llvm::ImutAVLFactory::incrementHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 434 · function

```
unsigned llvm::ImutAVLFactory::incrementHeight(TreeTy * L,TreeTy * R) const
```

AST · строки 434–438

```
435 Объявляет — unsigned hl = getHeight(L);
436 Объявляет — unsigned hr = getHeight(R);
437 Возвращает (hl > hr ? hl : hr) + 1
```

<a id="sym-1913633"></a>

## llvm::ImutAVLFactory::compareTreeWithSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 440 · function

```
bool llvm::ImutAVLFactory::compareTreeWithSection(TreeTy * T,typename TreeTy::iterator & TI,typename TreeTy::iterator & TE)
```

AST · строки 440–449

```
443 Объявляет — typename TreeTy::iterator I = T->begin(), E = T->end();
444 Цикл — for ( ; I!=E ; ++I, ++TI)
445   Если (TI == TE || !I->isElementEqual(&*TI))
446     Возвращает false
448 Возвращает true
```

<a id="sym-1913634"></a>

## llvm::ImutAVLFactory::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 461 · function

```
TreeTy * llvm::ImutAVLFactory::createNode(TreeTy * L,value_type_ref V,TreeTy * R)
```

AST · строки 461–475

```
462 Объявляет — BumpPtrAllocator& A = getAllocator();
463 Объявляет — TreeTy* T;
464 Если (!freeNodes.empty())
465   Записывает в T значение freeNodes.back()
466   Вызывает freeNodes.pop_back()
467   Вызывает assert(T != L)
468   Вызывает assert(T != R)
469 Иначе
470   Записывает в T значение (TreeTy*) A.Allocate<TreeTy>()
472 Операция — new (T) TreeTy(this, L, R, V, incrementHeight(L,R))
473 Вызывает createdNodes.push_back(T)
474 Возвращает T
```

<a id="sym-1913635"></a>

## llvm::ImutAVLFactory::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 477 · function

```
TreeTy * llvm::ImutAVLFactory::createNode(TreeTy * newLeft,TreeTy * oldTree,TreeTy * newRight)
```

AST · строки 477–479

```
478 Возвращает createNode(newLeft, getValue(oldTree), newRight)
```

<a id="sym-1913636"></a>

## llvm::ImutAVLFactory::recoverNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 481 · function

```
void llvm::ImutAVLFactory::recoverNodes()
```

AST · строки 481–488

```
482 Цикл — for (unsigned i = 0, n = createdNodes.size(); i < n; ++i)
483   Объявляет — TreeTy *N = createdNodes[i];
484   Если (N->isMutable() && N->refCount == 0)
485     Вызывает N->destroy()
487 Вызывает createdNodes.clear()
```

<a id="sym-1913637"></a>

## llvm::ImutAVLFactory::balanceTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 492 · function

```
TreeTy * llvm::ImutAVLFactory::balanceTree(TreeTy * L,value_type_ref V,TreeTy * R)
```

AST · строки 492–531

```
493 Объявляет — unsigned hl = getHeight(L);
494 Объявляет — unsigned hr = getHeight(R);
496 Если (hl > hr + 2)
497   Вызывает assert(!isEmpty(L) && "Left tree cannot be empty to have a height >= 2")
499   Объявляет — TreeTy *LL = getLeft(L);
500   Объявляет — TreeTy *LR = getRight(L);
502   Если (getHeight(LL) >= getHeight(LR))
503     Возвращает createNode(LL, L, createNode(LR,V,R))
505   Вызывает assert(!isEmpty(LR) && "LR cannot be empty because it has a height >= 1")
507   Объявляет — TreeTy *LRL = getLeft(LR);
508   Объявляет — TreeTy *LRR = getRight(LR);
510   Возвращает createNode(createNode(LL,L,LRL), LR, createNode(LRR,V,R))
513 Если (hr > hl + 2)
514   Вызывает assert(!isEmpty(R) && "Right tree cannot be empty to have a height >= 2")
516   Объявляет — TreeTy *RL = getLeft(R);
517   Объявляет — TreeTy *RR = getRight(R);
519   Если (getHeight(RR) >= getHeight(RL))
520     Возвращает createNode(createNode(L,V,RL), R, RR)
522   Вызывает assert(!isEmpty(RL) && "RL cannot be empty because it has a height >= 1")
524   Объявляет — TreeTy *RLL = getLeft(RL);
525   Объявляет — TreeTy *RLR = getRight(RL);
527   Возвращает createNode(createNode(L,V,RLL), RL, createNode(RLR,R,RR))
530 Возвращает createNode(L,V,R)
```

<a id="sym-1913638"></a>

## llvm::ImutAVLFactory::add_internal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 536 · function

```
TreeTy * llvm::ImutAVLFactory::add_internal(value_type_ref V,TreeTy * T)
```

AST · строки 536–550

```
537 Если (isEmpty(T))
538   Возвращает createNode(T, V, T)
539 Вызывает assert(!T->isMutable())
541 Объявляет — key_type_ref K = ImutInfo::KeyOfValue(V);
542 Объявляет — key_type_ref KCurrent = ImutInfo::KeyOfValue(getValue(T));
544 Если (ImutInfo::isEqual(K,KCurrent))
545   Возвращает createNode(getLeft(T), V, getRight(T))
546 Иначе
546   Если (ImutInfo::isLess(K,KCurrent))
547     Возвращает balanceTree(add_internal(V, getLeft(T)), getValue(T), getRight(T))
548   Иначе
549     Возвращает balanceTree(getLeft(T), getValue(T), add_internal(V, getRight(T)))
```

<a id="sym-1913639"></a>

## llvm::ImutAVLFactory::remove_internal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 556 · function

```
TreeTy * llvm::ImutAVLFactory::remove_internal(key_type_ref K,TreeTy * T)
```

AST · строки 556–573

```
557 Если (isEmpty(T))
558   Возвращает T
560 Вызывает assert(!T->isMutable())
562 Объявляет — key_type_ref KCurrent = ImutInfo::KeyOfValue(getValue(T));
564 Если (ImutInfo::isEqual(K,KCurrent))
565   Возвращает combineTrees(getLeft(T), getRight(T))
566 Иначе
566   Если (ImutInfo::isLess(K,KCurrent))
567     Возвращает balanceTree(remove_internal(K, getLeft(T)), getValue(T), getRight(T))
569   Иначе
570     Возвращает balanceTree(getLeft(T), getValue(T), remove_internal(K, getRight(T)))
```

<a id="sym-1913640"></a>

## llvm::ImutAVLFactory::combineTrees

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 575 · function

```
TreeTy * llvm::ImutAVLFactory::combineTrees(TreeTy * L,TreeTy * R)
```

AST · строки 575–583

```
576 Если (isEmpty(L))
577   Возвращает R
578 Если (isEmpty(R))
579   Возвращает L
580 Объявляет — TreeTy* OldNode;
581 Объявляет — TreeTy* newRight = removeMinBinding(R,OldNode);
582 Возвращает balanceTree(L, getValue(OldNode), newRight)
```

<a id="sym-1913641"></a>

## llvm::ImutAVLFactory::removeMinBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 585 · function

```
TreeTy * llvm::ImutAVLFactory::removeMinBinding(TreeTy * T,TreeTy * & Noderemoved)
```

AST · строки 585–593

```
586 Вызывает assert(!isEmpty(T))
587 Если (isEmpty(getLeft(T)))
588   Записывает в Noderemoved значение T
589   Возвращает getRight(T)
591 Возвращает balanceTree(removeMinBinding(getLeft(T), Noderemoved), getValue(T), getRight(T))
```

<a id="sym-1913642"></a>

## llvm::ImutAVLFactory::markImmutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 597 · function

```
void llvm::ImutAVLFactory::markImmutable(TreeTy * T)
```

AST · строки 597–603

```
598 Если (!T || !T->isMutable())
599   Завершает вызов без значения
600 Вызывает T->markImmutable()
601 Вызывает markImmutable(getLeft(T))
602 Вызывает markImmutable(getRight(T))
```

<a id="sym-1913643"></a>

## llvm::ImutAVLFactory::getCanonicalTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 606 · function

```
TreeTy * llvm::ImutAVLFactory::getCanonicalTree(TreeTy * TNew)
```

AST · строки 606–640

```
607 Если (!TNew)
608   Возвращает nullptr
610 Если (TNew->IsCanonicalized)
611   Возвращает TNew
615 Объявляет — unsigned digest = TNew->computeDigest();
616 Объявляет — TreeTy *&entry = Cache[maskCacheIndex(digest)];
617 Тело цикла — do
618   Если (!entry)
619     Выходит из ближайшего цикла или switch — break;
620   Цикл — for (TreeTy *T = entry ; T != nullptr; T = T->next)
622     Объявляет — typename TreeTy::iterator TI = T->begin(), TE = T->end();
623     Если (!compareTreeWithSection(TNew, TI, TE))
624       Переходит к следующей итерации — continue;
625     Если (TI != TE)
626       Переходит к следующей итерации — continue;
628     Если (TNew->refCount == 0)
629       Вызывает TNew->destroy()
630     Возвращает T
632   Записывает в entry->prev значение TNew
633   Записывает в TNew->next значение entry
617 Условие продолжения — (false)
637 Записывает в entry значение TNew
638 Записывает в TNew->IsCanonicalized значение true
639 Возвращает TNew
```

<a id="sym-1913644"></a>

## llvm::ImutAVLTreeGenericIterator::ImutAVLTreeGenericIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 662 · function

```
llvm::ImutAVLTreeGenericIterator::ImutAVLTreeGenericIterator()
```

AST · строки 662–662

```
662 Пустое тело функции.
```

<a id="sym-1913645"></a>

## llvm::ImutAVLTreeGenericIterator::ImutAVLTreeGenericIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 663 · function

```
llvm::ImutAVLTreeGenericIterator::ImutAVLTreeGenericIterator(const TreeTy * Root)
```

AST · строки 663–665

```
664 Если (Root)
664   Вызывает stack.push_back(reinterpret_cast<uintptr_t>(Root))
```

<a id="sym-1913646"></a>

## llvm::ImutAVLTreeGenericIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 667 · function

```
TreeTy & llvm::ImutAVLTreeGenericIterator::operator *() const
```

Границы Ctags · строки 667–670

```
668 Вызывает assert(!stack.empty())
669 Возвращает *reinterpret_cast<TreeTy *>(stack.back() & ~Flags)
```

<a id="sym-1913647"></a>

## llvm::ImutAVLTreeGenericIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 671 · function

```
TreeTy * llvm::ImutAVLTreeGenericIterator::operator ->() const
```

AST · строки 671–671

```
671 Возвращает &*this
```

<a id="sym-1913648"></a>

## llvm::ImutAVLTreeGenericIterator::getVisitState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 673 · function

```
uintptr_t llvm::ImutAVLTreeGenericIterator::getVisitState() const
```

AST · строки 673–676

```
674 Вызывает assert(!stack.empty())
675 Возвращает stack.back() & Flags
```

<a id="sym-1913649"></a>

## llvm::ImutAVLTreeGenericIterator::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 679 · function

```
bool llvm::ImutAVLTreeGenericIterator::atEnd() const
```

Возвращает результат stack.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–679

```
679 Возвращает stack.empty()
```

<a id="sym-1913650"></a>

## llvm::ImutAVLTreeGenericIterator::atBeginning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 681 · function

```
bool llvm::ImutAVLTreeGenericIterator::atBeginning() const
```

AST · строки 681–683

```
682 Возвращает stack.size() == 1 && getVisitState() == VisitedNone
```

<a id="sym-1913651"></a>

## llvm::ImutAVLTreeGenericIterator::skipToParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 685 · function

```
void llvm::ImutAVLTreeGenericIterator::skipToParent()
```

AST · строки 685–700

```
686 Вызывает assert(!stack.empty())
687 Вызывает stack.pop_back()
688 Если (stack.empty())
689   Завершает вызов без значения
690 Выбор ветви — switch (getVisitState())
691   Ветка VisitedNone
692     Обновляет stack.back() операцией |= с VisitedLeft
693     Выходит из ближайшего цикла или switch — break;
694   Ветка VisitedLeft
695     Обновляет stack.back() операцией |= с VisitedRight
696     Выходит из ближайшего цикла или switch — break;
697   Ветка default
698     Вызывает llvm_unreachable("Unreachable.")
```

<a id="sym-1913652"></a>

## llvm::ImutAVLTreeGenericIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 702 · function

```
bool llvm::ImutAVLTreeGenericIterator::operator ==(const ImutAVLTreeGenericIterator & x) const
```

Результат определяет оператор == для левого операнда stack и правого операнда x.stack.

AST · строки 702–704

```
703 Возвращает stack == x.stack
```

<a id="sym-1913653"></a>

## llvm::ImutAVLTreeGenericIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 706 · function

```
bool llvm::ImutAVLTreeGenericIterator::operator !=(const ImutAVLTreeGenericIterator & x) const
```

AST · строки 706–708

```
707 Возвращает !(*this == x)
```

<a id="sym-1913654"></a>

## llvm::ImutAVLTreeGenericIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 710 · function

```
ImutAVLTreeGenericIterator & llvm::ImutAVLTreeGenericIterator::operator ++()
```

Границы Ctags · строки 710–734

```
711 Вызывает assert(!stack.empty())
712 Объявляет — TreeTy* Current = reinterpret_cast<TreeTy*>(stack.back() & ~Flags);
713 Вызывает assert(Current)
714 Выбор ветви — switch (getVisitState())
715   Ветка VisitedNone
716     Если (TreeTy* L = Current->getLeft())
717       Вызывает stack.push_back(reinterpret_cast<uintptr_t>(L))
718     Иначе
719       Обновляет stack.back() операцией |= с VisitedLeft
720     Выходит из ближайшего цикла или switch — break;
721   Ветка VisitedLeft
722     Если (TreeTy* R = Current->getRight())
723       Вызывает stack.push_back(reinterpret_cast<uintptr_t>(R))
724     Иначе
725       Обновляет stack.back() операцией |= с VisitedRight
726     Выходит из ближайшего цикла или switch — break;
727   Ветка VisitedRight
728     Вызывает skipToParent()
729     Выходит из ближайшего цикла или switch — break;
730   Ветка default
731     Вызывает llvm_unreachable("Unreachable.")
733 Возвращает *this
```

<a id="sym-1913655"></a>

## llvm::ImutAVLTreeGenericIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 736 · function

```
ImutAVLTreeGenericIterator & llvm::ImutAVLTreeGenericIterator::operator --()
```

Границы Ctags · строки 736–759

```
737 Вызывает assert(!stack.empty())
738 Объявляет — TreeTy* Current = reinterpret_cast<TreeTy*>(stack.back() & ~Flags);
739 Вызывает assert(Current)
740 Выбор ветви — switch (getVisitState())
741   Ветка VisitedNone
742     Вызывает stack.pop_back()
743     Выходит из ближайшего цикла или switch — break;
744   Ветка VisitedLeft
745     Обновляет stack.back() операцией &= с ~Flags
746     Если (TreeTy* L = Current->getLeft())
747       Вызывает stack.push_back(reinterpret_cast<uintptr_t>(L) | VisitedRight)
748     Выходит из ближайшего цикла или switch — break;
749   Ветка VisitedRight
750     Обновляет stack.back() операцией &= с ~Flags
751     Обновляет stack.back() операцией |= с VisitedLeft
752     Если (TreeTy* R = Current->getRight())
753       Вызывает stack.push_back(reinterpret_cast<uintptr_t>(R) | VisitedRight)
754     Выходит из ближайшего цикла или switch — break;
755   Ветка default
756     Вызывает llvm_unreachable("Unreachable.")
758 Возвращает *this
```

<a id="sym-1913656"></a>

## llvm::ImutAVLTreeInOrderIterator::ImutAVLTreeInOrderIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 776 · function

```
llvm::ImutAVLTreeInOrderIterator::ImutAVLTreeInOrderIterator(const TreeTy * Root)
```

AST · строки 776–779

```
776 Инициализирует — : InternalItr(Root)
777 Если (Root)
778   Операция — ++*this
```

<a id="sym-1913657"></a>

## llvm::ImutAVLTreeInOrderIterator::ImutAVLTreeInOrderIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 781 · function

```
llvm::ImutAVLTreeInOrderIterator::ImutAVLTreeInOrderIterator()
```

AST · строки 781–781

```
781 Инициализирует — : InternalItr()
781 Пустое тело функции.
```

<a id="sym-1913658"></a>

## llvm::ImutAVLTreeInOrderIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 783 · function

```
bool llvm::ImutAVLTreeInOrderIterator::operator ==(const ImutAVLTreeInOrderIterator & x) const
```

Результат определяет оператор == для левого операнда InternalItr и правого операнда x.InternalItr.

AST · строки 783–785

```
784 Возвращает InternalItr == x.InternalItr
```

<a id="sym-1913659"></a>

## llvm::ImutAVLTreeInOrderIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 787 · function

```
bool llvm::ImutAVLTreeInOrderIterator::operator !=(const ImutAVLTreeInOrderIterator & x) const
```

AST · строки 787–789

```
788 Возвращает !(*this == x)
```

<a id="sym-1913660"></a>

## llvm::ImutAVLTreeInOrderIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 791 · function

```
TreeTy & llvm::ImutAVLTreeInOrderIterator::operator *() const
```

Границы Ctags · строки 791–791

```
791 Возвращает *InternalItr
```

<a id="sym-1913661"></a>

## llvm::ImutAVLTreeInOrderIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 792 · function

```
TreeTy * llvm::ImutAVLTreeInOrderIterator::operator ->() const
```

AST · строки 792–792

```
792 Возвращает &*InternalItr
```

<a id="sym-1913662"></a>

## llvm::ImutAVLTreeInOrderIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 794 · function

```
ImutAVLTreeInOrderIterator & llvm::ImutAVLTreeInOrderIterator::operator ++()
```

Границы Ctags · строки 794–800

```
795 Тело цикла — do
795   Операция — ++InternalItr
795 Условие продолжения — (!InternalItr.atEnd() && InternalItr.getVisitState() != InternalIteratorTy::VisitedLeft)
799 Возвращает *this
```

<a id="sym-1913663"></a>

## llvm::ImutAVLTreeInOrderIterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 802 · function

```
ImutAVLTreeInOrderIterator & llvm::ImutAVLTreeInOrderIterator::operator --()
```

Границы Ctags · строки 802–808

```
803 Тело цикла — do
803   Операция — --InternalItr
803 Условие продолжения — (!InternalItr.atBeginning() && InternalItr.getVisitState() != InternalIteratorTy::VisitedLeft)
807 Возвращает *this
```

<a id="sym-1913664"></a>

## llvm::ImutAVLTreeInOrderIterator::skipSubTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 810 · function

```
void llvm::ImutAVLTreeInOrderIterator::skipSubTree()
```

AST · строки 810–816

```
811 Вызывает InternalItr.skipToParent()
813 Цикл с условием — while (!InternalItr.atEnd() && InternalItr.getVisitState() != InternalIteratorTy::VisitedLeft)
815   Операция — ++InternalItr
```

<a id="sym-1913665"></a>

## llvm::ImutAVLValueIterator::ImutAVLValueIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 828 · prototype

```
llvm::ImutAVLValueIterator::ImutAVLValueIterator()
```

Явное объявление · строки 828–828

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1913666"></a>

## llvm::ImutAVLValueIterator::ImutAVLValueIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 829 · function

```
llvm::ImutAVLValueIterator::ImutAVLValueIterator(typename T::TreeTy * Tree)
```

AST · строки 829–830

```
830 Инициализирует — : ImutAVLValueIterator::iterator_adaptor_base(Tree)
830 Пустое тело функции.
```

<a id="sym-1913667"></a>

## llvm::ImutAVLValueIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 832 · function

```
ImutAVLValueIterator::reference llvm::ImutAVLValueIterator::operator *() const
```

Возвращает результат this->I->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–834

```
833 Возвращает this->I->getValue()
```

<a id="sym-1913668"></a>

## llvm::ImutProfileInfo::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 849 · function

```
void llvm::ImutProfileInfo::Profile(FoldingSetNodeID & ID,value_type_ref X)
```

AST · строки 849–851

```
850 Вызывает FoldingSetTrait<T>::Profile(X,ID)
```

<a id="sym-1913669"></a>

## llvm::ImutProfileInteger::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 860 · function

```
void llvm::ImutProfileInteger::Profile(FoldingSetNodeID & ID,value_type_ref X)
```

Передаёт управление ID.AddInteger с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 860–862

```
861 Вызывает ID.AddInteger(X)
```

<a id="sym-1913670"></a>

## llvm::ImutProfileInfo::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 887 · function

```
void llvm::ImutProfileInfo::Profile(FoldingSetNodeID & ID,value_type_ref X)
```

Передаёт управление ID.AddBoolean с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 887–889

```
888 Вызывает ID.AddBoolean(X)
```

<a id="sym-1913671"></a>

## llvm::ImutProfileInfo::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 900 · function

```
void llvm::ImutProfileInfo::Profile(FoldingSetNodeID & ID,value_type_ref X)
```

Передаёт управление ID.AddPointer с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 900–902

```
901 Вызывает ID.AddPointer(X)
```

<a id="sym-1913672"></a>

## llvm::ImutContainerInfo::KeyOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 925 · function

```
key_type_ref llvm::ImutContainerInfo::KeyOfValue(value_type_ref D)
```

AST · строки 925–925

```
925 Возвращает D
```

<a id="sym-1913673"></a>

## llvm::ImutContainerInfo::DataOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 926 · function

```
data_type_ref llvm::ImutContainerInfo::DataOfValue(value_type_ref)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 926–926

```
926 Возвращает true
```

<a id="sym-1913674"></a>

## llvm::ImutContainerInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 928 · function

```
bool llvm::ImutContainerInfo::isEqual(key_type_ref LHS,key_type_ref RHS)
```

AST · строки 928–930

```
929 Возвращает std::equal_to<key_type>()(LHS,RHS)
```

<a id="sym-1913675"></a>

## llvm::ImutContainerInfo::isLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 932 · function

```
bool llvm::ImutContainerInfo::isLess(key_type_ref LHS,key_type_ref RHS)
```

AST · строки 932–934

```
933 Возвращает std::less<key_type>()(LHS,RHS)
```

<a id="sym-1913676"></a>

## llvm::ImutContainerInfo::isDataEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 936 · function

```
bool llvm::ImutContainerInfo::isDataEqual(data_type_ref,data_type_ref)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 936–936

```
936 Возвращает true
```

<a id="sym-1913677"></a>

## llvm::ImutContainerInfo::KeyOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 951 · function

```
key_type_ref llvm::ImutContainerInfo::KeyOfValue(value_type_ref D)
```

AST · строки 951–951

```
951 Возвращает D
```

<a id="sym-1913678"></a>

## llvm::ImutContainerInfo::DataOfValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 952 · function

```
data_type_ref llvm::ImutContainerInfo::DataOfValue(value_type_ref)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 952–952

```
952 Возвращает true
```

<a id="sym-1913679"></a>

## llvm::ImutContainerInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 954 · function

```
bool llvm::ImutContainerInfo::isEqual(key_type_ref LHS,key_type_ref RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 954–954

```
954 Возвращает LHS == RHS
```

<a id="sym-1913680"></a>

## llvm::ImutContainerInfo::isLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 956 · function

```
bool llvm::ImutContainerInfo::isLess(key_type_ref LHS,key_type_ref RHS)
```

Результат определяет оператор < для левого операнда LHS и правого операнда RHS.

AST · строки 956–956

```
956 Возвращает LHS < RHS
```

<a id="sym-1913681"></a>

## llvm::ImutContainerInfo::isDataEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 958 · function

```
bool llvm::ImutContainerInfo::isDataEqual(data_type_ref,data_type_ref)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 958–958

```
958 Возвращает true
```

<a id="sym-1913682"></a>

## llvm::ImmutableSet::ImmutableSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 981 · function

```
llvm::ImmutableSet::ImmutableSet(TreeTy * R)
```

AST · строки 981–983

```
981 Инициализирует — : Root(R)
982 Если (Root)
982   Вызывает Root->retain()
```

<a id="sym-1913683"></a>

## llvm::ImmutableSet::ImmutableSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 984 · function

```
llvm::ImmutableSet::ImmutableSet(const ImmutableSet & X)
```

AST · строки 984–986

```
984 Инициализирует — : Root(X.Root)
985 Если (Root)
985   Вызывает Root->retain()
```

<a id="sym-1913684"></a>

## llvm::ImmutableSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 987 · function

```
ImmutableSet & llvm::ImmutableSet::operator =(const ImmutableSet & X)
```

Границы Ctags · строки 987–994

```
988 Если (Root != X.Root)
989   Если (X.Root)
989     Вызывает X.Root->retain()
990   Если (Root)
990     Вызывает Root->release()
991   Записывает в Root значение X.Root
993 Возвращает *this
```

<a id="sym-1913685"></a>

## llvm::ImmutableSet::~ImmutableSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 995 · function

```
llvm::ImmutableSet::~ImmutableSet()
```

AST · строки 995–997

```
996 Если (Root)
996   Вызывает Root->release()
```

<a id="sym-1913686"></a>

## llvm::ImmutableSet::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1004 · function

```
llvm::ImmutableSet::Factory::Factory(bool canonicalize=true)
```

AST · строки 1004–1005

```
1005 Инициализирует — : Canonicalize(canonicalize)
1005 Пустое тело функции.
```

<a id="sym-1913687"></a>

## llvm::ImmutableSet::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1007 · function

```
llvm::ImmutableSet::Factory::Factory(BumpPtrAllocator & Alloc,bool canonicalize=true)
```

AST · строки 1007–1008

```
1008 Инициализирует — : F(Alloc), Canonicalize(canonicalize)
1008 Пустое тело функции.
```

<a id="sym-1913688"></a>

## llvm::ImmutableSet::Factory::getEmptySet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1011 · function

```
ImmutableSet llvm::ImmutableSet::Factory::getEmptySet()
```

AST · строки 1011–1013

```
1012 Возвращает ImmutableSet(F.getEmptyTree())
```

<a id="sym-1913689"></a>

## llvm::ImmutableSet::Factory::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1022 · function

```
ImmutableSet llvm::ImmutableSet::Factory::add(ImmutableSet Old,value_type_ref V)
```

AST · строки 1022–1025

```
1023 Объявляет — TreeTy *NewT = F.add(Old.Root, V);
1024 Возвращает ImmutableSet(Canonicalize ? F.getCanonicalTree(NewT) : NewT)
```

<a id="sym-1913690"></a>

## llvm::ImmutableSet::Factory::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1034 · function

```
ImmutableSet llvm::ImmutableSet::Factory::remove(ImmutableSet Old,value_type_ref V)
```

AST · строки 1034–1037

```
1035 Объявляет — TreeTy *NewT = F.remove(Old.Root, V);
1036 Возвращает ImmutableSet(Canonicalize ? F.getCanonicalTree(NewT) : NewT)
```

<a id="sym-1913691"></a>

## llvm::ImmutableSet::Factory::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1039 · function

```
BumpPtrAllocator & llvm::ImmutableSet::Factory::getAllocator()
```

Возвращает результат F.getAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1039–1039

```
1039 Возвращает F.getAllocator()
```

<a id="sym-1913692"></a>

## llvm::ImmutableSet::Factory::getTreeFactory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1041 · function

```
TreeTy::Factory * llvm::ImmutableSet::Factory::getTreeFactory() const
```

AST · строки 1041–1043

```
1042 Возвращает const_cast<typename TreeTy::Factory *>(&F)
```

<a id="sym-1913693"></a>

## llvm::ImmutableSet::Factory::Factory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1046 · prototype

```
llvm::ImmutableSet::Factory::Factory(const Factory & RHS)
```

Явное объявление · строки 1046–1046

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1913694"></a>

## llvm::ImmutableSet::Factory::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1047 · prototype

```
void llvm::ImmutableSet::Factory::operator =(const Factory & RHS)
```

Явное объявление · строки 1047–1047

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1913695"></a>

## llvm::ImmutableSet::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1053 · function

```
bool llvm::ImmutableSet::contains(value_type_ref V) const
```

AST · строки 1053–1055

```
1054 Возвращает Root ? Root->contains(V) : false
```

<a id="sym-1913696"></a>

## llvm::ImmutableSet::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1057 · function

```
bool llvm::ImmutableSet::operator ==(const ImmutableSet & RHS) const
```

AST · строки 1057–1059

```
1058 Возвращает Root && RHS.Root ? Root->isEqual(*RHS.Root) : Root == RHS.Root
```

<a id="sym-1913697"></a>

## llvm::ImmutableSet::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1061 · function

```
bool llvm::ImmutableSet::operator !=(const ImmutableSet & RHS) const
```

AST · строки 1061–1063

```
1062 Возвращает Root && RHS.Root ? Root->isNotEqual(*RHS.Root) : Root != RHS.Root
```

<a id="sym-1913698"></a>

## llvm::ImmutableSet::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1065 · function

```
TreeTy * llvm::ImmutableSet::getRoot()
```

AST · строки 1065–1068

```
1066 Если (Root)
1066   Вызывает Root->retain()
1067 Возвращает Root
```

<a id="sym-1913699"></a>

## llvm::ImmutableSet::getRootWithoutRetain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1070 · function

```
TreeTy * llvm::ImmutableSet::getRootWithoutRetain() const
```

AST · строки 1070–1072

```
1071 Возвращает Root
```

<a id="sym-1913700"></a>

## llvm::ImmutableSet::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1075 · function

```
bool llvm::ImmutableSet::isEmpty() const
```

Возвращает результат применения оператора ! к Root.

AST · строки 1075–1075

```
1075 Возвращает !Root
```

<a id="sym-1913701"></a>

## llvm::ImmutableSet::isSingleton

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1079 · function

```
bool llvm::ImmutableSet::isSingleton() const
```

AST · строки 1079–1079

```
1079 Возвращает getHeight() == 1
```

<a id="sym-1913702"></a>

## llvm::ImmutableSet::foreach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1082 · function

```
void llvm::ImmutableSet::foreach(Callback & C)
```

AST · строки 1082–1082

```
1082 Если (Root)
1082   Вызывает Root->foreach(C)
```

<a id="sym-1913703"></a>

## llvm::ImmutableSet::foreach

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1085 · function

```
void llvm::ImmutableSet::foreach()
```

AST · строки 1085–1085

```
1085 Если (Root)
1085   Объявляет — Callback C;
1085   Вызывает Root->foreach(C)
```

<a id="sym-1913704"></a>

## llvm::ImmutableSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1093 · function

```
iterator llvm::ImmutableSet::begin() const
```

Возвращает результат iterator с аргументами Root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1093

```
1093 Возвращает iterator(Root)
```

<a id="sym-1913705"></a>

## llvm::ImmutableSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1094 · function

```
iterator llvm::ImmutableSet::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1094

```
1094 Возвращает iterator()
```

<a id="sym-1913706"></a>

## llvm::ImmutableSet::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1100 · function

```
unsigned llvm::ImmutableSet::getHeight() const
```

AST · строки 1100–1100

```
1100 Возвращает Root ? Root->getHeight() : 0
```

<a id="sym-1913707"></a>

## llvm::ImmutableSet::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1102 · function

```
void llvm::ImmutableSet::Profile(FoldingSetNodeID & ID,const ImmutableSet & S)
```

Передаёт управление ID.AddPointer с аргументами S.Root. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1104

```
1103 Вызывает ID.AddPointer(S.Root)
```

<a id="sym-1913708"></a>

## llvm::ImmutableSet::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1106 · function

```
void llvm::ImmutableSet::Profile(FoldingSetNodeID & ID) const
```

Возвращает результат Profile с аргументами ID, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1106

```
1106 Возвращает Profile(ID, *this)
```

<a id="sym-1913709"></a>

## llvm::ImmutableSet::validateTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1112 · function

```
void llvm::ImmutableSet::validateTree() const
```

AST · строки 1112–1112

```
1112 Если (Root)
1112   Вызывает Root->validateTree()
```

<a id="sym-1913710"></a>

## llvm::ImmutableSetRef::ImmutableSetRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1133 · function

```
llvm::ImmutableSetRef::ImmutableSetRef(TreeTy * R,FactoryTy * F)
```

AST · строки 1133–1137

```
1134 Инициализирует — : Root(R), Factory(F)
1136 Если (Root)
1136   Вызывает Root->retain()
```

<a id="sym-1913711"></a>

## llvm::ImmutableSetRef::ImmutableSetRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1138 · function

```
llvm::ImmutableSetRef::ImmutableSetRef(const ImmutableSetRef & X)
```

AST · строки 1138–1142

```
1139 Инициализирует — : Root(X.Root), Factory(X.Factory)
1141 Если (Root)
1141   Вызывает Root->retain()
```

<a id="sym-1913712"></a>

## llvm::ImmutableSetRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1143 · function

```
ImmutableSetRef & llvm::ImmutableSetRef::operator =(const ImmutableSetRef & X)
```

Границы Ctags · строки 1143–1151

```
1144 Если (Root != X.Root)
1145   Если (X.Root)
1145     Вызывает X.Root->retain()
1146   Если (Root)
1146     Вызывает Root->release()
1147   Записывает в Root значение X.Root
1148   Записывает в Factory значение X.Factory
1150 Возвращает *this
```

<a id="sym-1913713"></a>

## llvm::ImmutableSetRef::~ImmutableSetRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1152 · function

```
llvm::ImmutableSetRef::~ImmutableSetRef()
```

AST · строки 1152–1154

```
1153 Если (Root)
1153   Вызывает Root->release()
```

<a id="sym-1913714"></a>

## llvm::ImmutableSetRef::getEmptySet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1156 · function

```
ImmutableSetRef llvm::ImmutableSetRef::getEmptySet(FactoryTy * F)
```

Возвращает результат ImmutableSetRef с аргументами 0, F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1158

```
1157 Возвращает ImmutableSetRef(0, F)
```

<a id="sym-1913715"></a>

## llvm::ImmutableSetRef::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1160 · function

```
ImmutableSetRef llvm::ImmutableSetRef::add(value_type_ref V)
```

AST · строки 1160–1162

```
1161 Возвращает ImmutableSetRef(Factory->add(Root, V), Factory)
```

<a id="sym-1913716"></a>

## llvm::ImmutableSetRef::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1164 · function

```
ImmutableSetRef llvm::ImmutableSetRef::remove(value_type_ref V)
```

AST · строки 1164–1166

```
1165 Возвращает ImmutableSetRef(Factory->remove(Root, V), Factory)
```

<a id="sym-1913717"></a>

## llvm::ImmutableSetRef::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1169 · function

```
bool llvm::ImmutableSetRef::contains(value_type_ref V) const
```

AST · строки 1169–1171

```
1170 Возвращает Root ? Root->contains(V) : false
```

<a id="sym-1913718"></a>

## llvm::ImmutableSetRef::asImmutableSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1173 · function

```
ImmutableSet<ValT> llvm::ImmutableSetRef::asImmutableSet(bool canonicalize=true) const
```

AST · строки 1173–1176

```
1174 Возвращает ImmutableSet<ValT>(canonicalize ? Factory->getCanonicalTree(Root) : Root)
```

<a id="sym-1913719"></a>

## llvm::ImmutableSetRef::getRootWithoutRetain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1178 · function

```
TreeTy * llvm::ImmutableSetRef::getRootWithoutRetain() const
```

AST · строки 1178–1180

```
1179 Возвращает Root
```

<a id="sym-1913720"></a>

## llvm::ImmutableSetRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1182 · function

```
bool llvm::ImmutableSetRef::operator ==(const ImmutableSetRef & RHS) const
```

AST · строки 1182–1184

```
1183 Возвращает Root && RHS.Root ? Root->isEqual(*RHS.Root) : Root == RHS.Root
```

<a id="sym-1913721"></a>

## llvm::ImmutableSetRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1186 · function

```
bool llvm::ImmutableSetRef::operator !=(const ImmutableSetRef & RHS) const
```

AST · строки 1186–1188

```
1187 Возвращает Root && RHS.Root ? Root->isNotEqual(*RHS.Root) : Root != RHS.Root
```

<a id="sym-1913722"></a>

## llvm::ImmutableSetRef::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1191 · function

```
bool llvm::ImmutableSetRef::isEmpty() const
```

Возвращает результат применения оператора ! к Root.

AST · строки 1191–1191

```
1191 Возвращает !Root
```

<a id="sym-1913723"></a>

## llvm::ImmutableSetRef::isSingleton

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1195 · function

```
bool llvm::ImmutableSetRef::isSingleton() const
```

AST · строки 1195–1195

```
1195 Возвращает getHeight() == 1
```

<a id="sym-1913724"></a>

## llvm::ImmutableSetRef::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1203 · function

```
iterator llvm::ImmutableSetRef::begin() const
```

Возвращает результат iterator с аргументами Root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1203

```
1203 Возвращает iterator(Root)
```

<a id="sym-1913725"></a>

## llvm::ImmutableSetRef::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1204 · function

```
iterator llvm::ImmutableSetRef::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1204

```
1204 Возвращает iterator()
```

<a id="sym-1913726"></a>

## llvm::ImmutableSetRef::getHeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1210 · function

```
unsigned llvm::ImmutableSetRef::getHeight() const
```

AST · строки 1210–1210

```
1210 Возвращает Root ? Root->getHeight() : 0
```

<a id="sym-1913727"></a>

## llvm::ImmutableSetRef::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1212 · function

```
void llvm::ImmutableSetRef::Profile(FoldingSetNodeID & ID,const ImmutableSetRef & S)
```

Передаёт управление ID.AddPointer с аргументами S.Root. Сам вызов записан как отдельная инструкция.

AST · строки 1212–1214

```
1213 Вызывает ID.AddPointer(S.Root)
```

<a id="sym-1913728"></a>

## llvm::ImmutableSetRef::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1216 · function

```
void llvm::ImmutableSetRef::Profile(FoldingSetNodeID & ID) const
```

Возвращает результат Profile с аргументами ID, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1216

```
1216 Возвращает Profile(ID, *this)
```

<a id="sym-1913729"></a>

## llvm::ImmutableSetRef::validateTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ImmutableSet.h, строка 1222 · function

```
void llvm::ImmutableSetRef::validateTree() const
```

AST · строки 1222–1222

```
1222 Если (Root)
1222   Вызывает Root->validateTree()
```

<a id="sym-1913730"></a>

## llvm::IndexedMap::IndexedMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 42 · function

```
llvm::IndexedMap::IndexedMap()
```

AST · строки 42–42

```
42 Инициализирует — : nullVal_(T())
42 Пустое тело функции.
```

<a id="sym-1913731"></a>

## llvm::IndexedMap::IndexedMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 44 · function

```
llvm::IndexedMap::IndexedMap(const T & val)
```

AST · строки 44–44

```
44 Инициализирует — : nullVal_(val)
44 Пустое тело функции.
```

<a id="sym-1913732"></a>

## llvm::IndexedMap::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 46 · function

```
StorageT::reference llvm::IndexedMap::operator [](IndexT n)
```

AST · строки 46–49

```
47 Вызывает assert(toIndex_(n) < storage_.size() && "index out of bounds!")
48 Возвращает storage_[toIndex_(n)]
```

<a id="sym-1913733"></a>

## llvm::IndexedMap::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 51 · function

```
StorageT::const_reference llvm::IndexedMap::operator [](IndexT n) const
```

AST · строки 51–54

```
52 Вызывает assert(toIndex_(n) < storage_.size() && "index out of bounds!")
53 Возвращает storage_[toIndex_(n)]
```

<a id="sym-1913734"></a>

## llvm::IndexedMap::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 56 · function

```
void llvm::IndexedMap::reserve(typename StorageT::size_type s)
```

Передаёт управление storage_.reserve с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает storage_.reserve(s)
```

<a id="sym-1913735"></a>

## llvm::IndexedMap::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 60 · function

```
void llvm::IndexedMap::resize(typename StorageT::size_type s)
```

Передаёт управление storage_.resize с аргументами s, nullVal_. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает storage_.resize(s, nullVal_)
```

<a id="sym-1913736"></a>

## llvm::IndexedMap::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 64 · function

```
void llvm::IndexedMap::clear()
```

Передаёт управление storage_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает storage_.clear()
```

<a id="sym-1913737"></a>

## llvm::IndexedMap::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 68 · function

```
void llvm::IndexedMap::grow(IndexT n)
```

AST · строки 68–72

```
69 Объявляет — unsigned NewSize = toIndex_(n) + 1;
70 Если (NewSize > storage_.size())
71   Вызывает resize(NewSize)
```

<a id="sym-1913738"></a>

## llvm::IndexedMap::inBounds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 74 · function

```
bool llvm::IndexedMap::inBounds(IndexT n) const
```

AST · строки 74–76

```
75 Возвращает toIndex_(n) < storage_.size()
```

<a id="sym-1913739"></a>

## llvm::IndexedMap::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IndexedMap.h, строка 78 · function

```
StorageT::size_type llvm::IndexedMap::size() const
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает storage_.size()
```

<a id="sym-1913740"></a>

## llvm::IntEqClasses::IntEqClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 42 · function

```
llvm::IntEqClasses::IntEqClasses(unsigned N=0)
```

AST · строки 42–42

```
42 Инициализирует — : NumClasses(0)
42 Вызывает grow(N)
```

<a id="sym-1913741"></a>

## llvm::IntEqClasses::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 47 · prototype

```
void llvm::IntEqClasses::grow(unsigned N)
```

Комментарий исходника

```
grow - Increase capacity to hold 0 .. N-1, putting new integers in unique
equivalence classes.
This requires an uncompressed map.
```

<a id="sym-1913742"></a>

## llvm::IntEqClasses::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 51 · function

```
void llvm::IntEqClasses::clear()
```

AST · строки 51–54

```
52 Вызывает EC.clear()
53 Записывает в NumClasses значение 0
```

<a id="sym-1913743"></a>

## llvm::IntEqClasses::join

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 59 · prototype

```
void llvm::IntEqClasses::join(unsigned a,unsigned b)
```

Комментарий исходника

```
join - Join the equivalence classes of a and b. After joining classes,
findLeader(a) == findLeader(b).
This requires an uncompressed map.
```

<a id="sym-1913744"></a>

## llvm::IntEqClasses::findLeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 64 · prototype

```
unsigned llvm::IntEqClasses::findLeader(unsigned a) const
```

Комментарий исходника

```
findLeader - Compute the leader of a's equivalence class. This is the
smallest member of the class.
This requires an uncompressed map.
```

<a id="sym-1913745"></a>

## llvm::IntEqClasses::compress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 68 · prototype

```
void llvm::IntEqClasses::compress()
```

Комментарий исходника

```
compress - Compress equivalence classes by numbering them 0 .. M.
This makes the equivalence class map immutable.
```

<a id="sym-1913746"></a>

## llvm::IntEqClasses::getNumClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 72 · function

```
unsigned llvm::IntEqClasses::getNumClasses() const
```

AST · строки 72–72

```
72 Возвращает NumClasses
```

<a id="sym-1913747"></a>

## llvm::IntEqClasses::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 76 · function

```
unsigned llvm::IntEqClasses::operator [](unsigned a) const
```

AST · строки 76–79

```
77 Вызывает assert(NumClasses && "operator[] called before compress()")
78 Возвращает EC[a]
```

<a id="sym-1913748"></a>

## llvm::IntEqClasses::uncompress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntEqClasses.h, строка 83 · prototype

```
void llvm::IntEqClasses::uncompress()
```

Комментарий исходника

```
uncompress - Change back to the uncompressed representation that allows
editing.
```

<a id="sym-1913749"></a>

## llvm::IntervalMapInfo::startLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 142 · function

```
bool llvm::IntervalMapInfo::startLess(const T & x,const T & a)
```

Результат определяет оператор < для левого операнда x и правого операнда a.

AST · строки 142–144

```
143 Возвращает x < a
```

<a id="sym-1913750"></a>

## llvm::IntervalMapInfo::stopLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 148 · function

```
bool llvm::IntervalMapInfo::stopLess(const T & b,const T & x)
```

Результат определяет оператор < для левого операнда b и правого операнда x.

AST · строки 148–150

```
149 Возвращает b < x
```

<a id="sym-1913751"></a>

## llvm::IntervalMapInfo::adjacent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 154 · function

```
bool llvm::IntervalMapInfo::adjacent(const T & a,const T & b)
```

AST · строки 154–156

```
155 Возвращает a+1 == b
```

<a id="sym-1913752"></a>

## llvm::IntervalMapHalfOpenInfo::startLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 164 · function

```
bool llvm::IntervalMapHalfOpenInfo::startLess(const T & x,const T & a)
```

Результат определяет оператор < для левого операнда x и правого операнда a.

AST · строки 164–166

```
165 Возвращает x < a
```

<a id="sym-1913753"></a>

## llvm::IntervalMapHalfOpenInfo::stopLess

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 169 · function

```
bool llvm::IntervalMapHalfOpenInfo::stopLess(const T & b,const T & x)
```

Результат определяет оператор <= для левого операнда b и правого операнда x.

AST · строки 169–171

```
170 Возвращает b <= x
```

<a id="sym-1913754"></a>

## llvm::IntervalMapHalfOpenInfo::adjacent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 174 · function

```
bool llvm::IntervalMapHalfOpenInfo::adjacent(const T & a,const T & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 174–176

```
175 Возвращает a == b
```

<a id="sym-1913755"></a>

## llvm::IntervalMapImpl::NodeBase::copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 232 · function

```
void llvm::IntervalMapImpl::NodeBase::copy(const NodeBase<T1,T2,M> & Other,unsigned i,unsigned j,unsigned Count)
```

AST · строки 232–240

```
234 Вызывает assert(i + Count <= M && "Invalid source range")
235 Вызывает assert(j + Count <= N && "Invalid dest range")
236 Цикл — for (unsigned e = i + Count; i != e; ++i, ++j)
237   Записывает в first[j] значение Other.first[i]
238   Записывает в second[j] значение Other.second[i]
```

<a id="sym-1913756"></a>

## llvm::IntervalMapImpl::NodeBase::moveLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 246 · function

```
void llvm::IntervalMapImpl::NodeBase::moveLeft(unsigned i,unsigned j,unsigned Count)
```

AST · строки 246–249

```
247 Вызывает assert(j <= i && "Use moveRight shift elements right")
248 Вызывает copy(*this, i, j, Count)
```

<a id="sym-1913757"></a>

## llvm::IntervalMapImpl::NodeBase::moveRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 255 · function

```
void llvm::IntervalMapImpl::NodeBase::moveRight(unsigned i,unsigned j,unsigned Count)
```

AST · строки 255–262

```
256 Вызывает assert(i <= j && "Use moveLeft shift elements left")
257 Вызывает assert(j + Count <= N && "Invalid range")
258 Цикл с условием — while (Count--)
259   Записывает в first[j + Count] значение first[i + Count]
260   Записывает в second[j + Count] значение second[i + Count]
```

<a id="sym-1913758"></a>

## llvm::IntervalMapImpl::NodeBase::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 268 · function

```
void llvm::IntervalMapImpl::NodeBase::erase(unsigned i,unsigned j,unsigned Size)
```

Передаёт управление moveLeft с аргументами j, i, Size - j. Сам вызов записан как отдельная инструкция.

AST · строки 268–270

```
269 Вызывает moveLeft(j, i, Size - j)
```

<a id="sym-1913759"></a>

## llvm::IntervalMapImpl::NodeBase::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 275 · function

```
void llvm::IntervalMapImpl::NodeBase::erase(unsigned i,unsigned Size)
```

Передаёт управление erase с аргументами i, i+1, Size. Сам вызов записан как отдельная инструкция.

AST · строки 275–277

```
276 Вызывает erase(i, i+1, Size)
```

<a id="sym-1913760"></a>

## llvm::IntervalMapImpl::NodeBase::shift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 282 · function

```
void llvm::IntervalMapImpl::NodeBase::shift(unsigned i,unsigned Size)
```

Передаёт управление moveRight с аргументами i, i + 1, Size - i. Сам вызов записан как отдельная инструкция.

AST · строки 282–284

```
283 Вызывает moveRight(i, i + 1, Size - i)
```

<a id="sym-1913761"></a>

## llvm::IntervalMapImpl::NodeBase::transferToLeftSib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 291 · function

```
void llvm::IntervalMapImpl::NodeBase::transferToLeftSib(unsigned Size,NodeBase & Sib,unsigned SSize,unsigned Count)
```

AST · строки 291–295

```
293 Вызывает Sib.copy(*this, 0, SSize, Count)
294 Вызывает erase(0, Count, Size)
```

<a id="sym-1913762"></a>

## llvm::IntervalMapImpl::NodeBase::transferToRightSib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 302 · function

```
void llvm::IntervalMapImpl::NodeBase::transferToRightSib(unsigned Size,NodeBase & Sib,unsigned SSize,unsigned Count)
```

AST · строки 302–306

```
304 Вызывает Sib.moveRight(0, Count, SSize)
305 Вызывает Sib.copy(*this, Size-Count, 0, Count)
```

<a id="sym-1913763"></a>

## llvm::IntervalMapImpl::NodeBase::adjustFromLeftSib

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 315 · function

```
int llvm::IntervalMapImpl::NodeBase::adjustFromLeftSib(unsigned Size,NodeBase & Sib,unsigned SSize,int Add)
```

AST · строки 315–327

```
316 Если (Add > 0)
318   Объявляет — unsigned Count = std::min(std::min(unsigned(Add), SSize), N - Size);
319   Вызывает Sib.transferToRightSib(SSize, *this, Size, Count)
320   Возвращает Count
321 Иначе
323   Объявляет — unsigned Count = std::min(std::min(unsigned(-Add), Size), N - SSize);
324   Вызывает transferToLeftSib(Size, Sib, SSize, Count)
325   Возвращает -Count
```

<a id="sym-1913764"></a>

## llvm::IntervalMapImpl::adjustSiblingSizes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 336 · function

```
void llvm::IntervalMapImpl::adjustSiblingSizes(NodeT * Node[],unsigned Nodes,unsigned CurSize[],const unsigned NewSize[])
```

AST · строки 336–375

```
339 Цикл — for (int n = Nodes - 1; n; --n)
340   Если (CurSize[n] == NewSize[n])
341     Переходит к следующей итерации — continue;
342   Цикл — for (int m = n - 1; m != -1; --m)
343     Объявляет — int d = Node[n]->adjustFromLeftSib(CurSize[n], *Node[m], CurSize[m], NewSize[n] - CurSize[n]);
345     Обновляет CurSize[m] операцией -= с d
346     Обновляет CurSize[n] операцией += с d
348     Если (CurSize[n] >= NewSize[n])
349       Выходит из ближайшего цикла или switch — break;
353 Если (Nodes == 0)
354   Завершает вызов без значения
357 Цикл — for (unsigned n = 0; n != Nodes - 1; ++n)
358   Если (CurSize[n] == NewSize[n])
359     Переходит к следующей итерации — continue;
360   Цикл — for (unsigned m = n + 1; m != Nodes; ++m)
361     Объявляет — int d = Node[m]->adjustFromLeftSib(CurSize[m], *Node[n], CurSize[n], CurSize[n] - NewSize[n]);
363     Обновляет CurSize[m] операцией += с d
364     Обновляет CurSize[n] операцией -= с d
366     Если (CurSize[n] >= NewSize[n])
367       Выходит из ближайшего цикла или switch — break;
371 Ветка препроцессора — #ifndef NDEBUG
372   Цикл — for (unsigned n = 0; n != Nodes; n++)
373     Вызывает assert(CurSize[n] == NewSize[n] && "Insufficient element shuffle")
```

<a id="sym-1913765"></a>

## llvm::IntervalMapImpl::distribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 410 · prototype

```
IdxPair llvm::IntervalMapImpl::distribute(unsigned Nodes,unsigned Elements,unsigned Capacity,const unsigned * CurSize,unsigned NewSize[],unsigned Position,bool Grow)
```

Комментарий исходника

```
IntervalMapImpl::distribute - Compute a new distribution of node elements
after an overflow or underflow. Reserve space for a new element at Position,
and compute the node that will hold Position after redistributing node
elements.

It is required that

Elements == sum(CurSize), and
Elements + Grow <= Nodes * Capacity.

NewSize[] will be filled in such that:

sum(NewSize) == Elements, and
NewSize[i] <= Capacity.

The returned index is the node where Position will go, so:

sum(NewSize[0..idx-1]) <= Position
sum(NewSize[0..idx])   >= Position

The last equality, sum(NewSize[0..idx]) == Position, can only happen when
Grow is set and NewSize[idx] == Capacity-1. The index points to the node
before the one holding the Position'th element where there is room for an
insertion.

@param Nodes    The number of nodes.
@param Elements Total elements in all nodes.
@param Capacity The capacity of each node.
@param CurSize  Array[Nodes] of current node sizes, or NULL.
@param NewSize  Array[Nodes] to receive the new node sizes.
@param Position Insert position.
@param Grow     Reserve space for a new element at Position.
@return         (node, offset) for Position.
```

<a id="sym-1913766"></a>

## llvm::IntervalMapImpl::NodeRef::CacheAlignedPointerTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 494 · function

```
void * llvm::IntervalMapImpl::NodeRef::CacheAlignedPointerTraits::getAsVoidPointer(void * P)
```

AST · строки 494–494

```
494 Возвращает P
```

<a id="sym-1913767"></a>

## llvm::IntervalMapImpl::NodeRef::CacheAlignedPointerTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 495 · function

```
void * llvm::IntervalMapImpl::NodeRef::CacheAlignedPointerTraits::getFromVoidPointer(void * P)
```

AST · строки 495–495

```
495 Возвращает P
```

<a id="sym-1913768"></a>

## llvm::IntervalMapImpl::NodeRef::NodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 502 · function

```
llvm::IntervalMapImpl::NodeRef::NodeRef()
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-1913769"></a>

## llvm::IntervalMapImpl::NodeRef::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 505 · function

```
llvm::IntervalMapImpl::NodeRef::operator bool() const
```

Возвращает результат pip.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 505–505

```
505 Возвращает pip.getOpaqueValue()
```

<a id="sym-1913770"></a>

## llvm::IntervalMapImpl::NodeRef::NodeRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 509 · function

```
llvm::IntervalMapImpl::NodeRef::NodeRef(NodeT * p,unsigned n)
```

AST · строки 509–511

```
509 Инициализирует — : pip(p, n - 1)
510 Вызывает assert(n <= NodeT::Capacity && "Size too big for node")
```

<a id="sym-1913771"></a>

## llvm::IntervalMapImpl::NodeRef::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 514 · function

```
unsigned llvm::IntervalMapImpl::NodeRef::size() const
```

AST · строки 514–514

```
514 Возвращает pip.getInt() + 1
```

<a id="sym-1913772"></a>

## llvm::IntervalMapImpl::NodeRef::setSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 517 · function

```
void llvm::IntervalMapImpl::NodeRef::setSize(unsigned n)
```

Передаёт управление pip.setInt с аргументами n - 1. Сам вызов записан как отдельная инструкция.

AST · строки 517–517

```
517 Вызывает pip.setInt(n - 1)
```

<a id="sym-1913773"></a>

## llvm::IntervalMapImpl::NodeRef::subtree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 522 · function

```
NodeRef & llvm::IntervalMapImpl::NodeRef::subtree(unsigned i) const
```

Границы Ctags · строки 522–524

```
523 Возвращает reinterpret_cast<NodeRef*>(pip.getPointer())[i]
```

<a id="sym-1913774"></a>

## llvm::IntervalMapImpl::NodeRef::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 528 · function

```
NodeT & llvm::IntervalMapImpl::NodeRef::get() const
```

Границы Ctags · строки 528–530

```
529 Возвращает *reinterpret_cast<NodeT*>(pip.getPointer())
```

<a id="sym-1913775"></a>

## llvm::IntervalMapImpl::NodeRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 532 · function

```
bool llvm::IntervalMapImpl::NodeRef::operator ==(const NodeRef & RHS) const
```

AST · строки 532–537

```
533 Если (pip == RHS.pip)
534   Возвращает true
535 Вызывает assert(pip.getPointer() != RHS.pip.getPointer() && "Inconsistent NodeRefs")
536 Возвращает false
```

<a id="sym-1913776"></a>

## llvm::IntervalMapImpl::NodeRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 539 · function

```
bool llvm::IntervalMapImpl::NodeRef::operator !=(const NodeRef & RHS) const
```

AST · строки 539–541

```
540 Возвращает !operator==(RHS)
```

<a id="sym-1913777"></a>

## llvm::IntervalMapImpl::LeafNode::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 567 · function

```
const KeyT & llvm::IntervalMapImpl::LeafNode::start(unsigned i) const
```

Границы Ctags · строки 567–567

```
567 Возвращает this->first[i].first
```

<a id="sym-1913778"></a>

## llvm::IntervalMapImpl::LeafNode::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 568 · function

```
const KeyT & llvm::IntervalMapImpl::LeafNode::stop(unsigned i) const
```

Границы Ctags · строки 568–568

```
568 Возвращает this->first[i].second
```

<a id="sym-1913779"></a>

## llvm::IntervalMapImpl::LeafNode::value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 569 · function

```
const ValT & llvm::IntervalMapImpl::LeafNode::value(unsigned i) const
```

Возвращает результат индексирования this->second значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->second.

Границы Ctags · строки 569–569

```
569 Возвращает this->second[i]
```

<a id="sym-1913780"></a>

## llvm::IntervalMapImpl::LeafNode::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 571 · function

```
KeyT & llvm::IntervalMapImpl::LeafNode::start(unsigned i)
```

Границы Ctags · строки 571–571

```
571 Возвращает this->first[i].first
```

<a id="sym-1913781"></a>

## llvm::IntervalMapImpl::LeafNode::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 572 · function

```
KeyT & llvm::IntervalMapImpl::LeafNode::stop(unsigned i)
```

Границы Ctags · строки 572–572

```
572 Возвращает this->first[i].second
```

<a id="sym-1913782"></a>

## llvm::IntervalMapImpl::LeafNode::value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 573 · function

```
ValT & llvm::IntervalMapImpl::LeafNode::value(unsigned i)
```

Возвращает результат индексирования this->second значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->second.

Границы Ctags · строки 573–573

```
573 Возвращает this->second[i]
```

<a id="sym-1913783"></a>

## llvm::IntervalMapImpl::LeafNode::findFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 581 · function

```
unsigned llvm::IntervalMapImpl::LeafNode::findFrom(unsigned i,unsigned Size,KeyT x) const
```

AST · строки 581–587

```
582 Вызывает assert(i <= Size && Size <= N && "Bad indices")
583 Вызывает assert((i == 0 || Traits::stopLess(stop(i - 1), x)) && "Index is past the needed point")
585 Цикл с условием — while (i != Size && Traits::stopLess(stop(i), x))
585   Операция — ++i
586 Возвращает i
```

<a id="sym-1913784"></a>

## llvm::IntervalMapImpl::LeafNode::safeFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 596 · function

```
unsigned llvm::IntervalMapImpl::LeafNode::safeFind(unsigned i,KeyT x) const
```

AST · строки 596–603

```
597 Вызывает assert(i < N && "Bad index")
598 Вызывает assert((i == 0 || Traits::stopLess(stop(i - 1), x)) && "Index is past the needed point")
600 Цикл с условием — while (Traits::stopLess(stop(i), x))
600   Операция — ++i
601 Вызывает assert(i < N && "Unsafe intervals")
602 Возвращает i
```

<a id="sym-1913785"></a>

## llvm::IntervalMapImpl::LeafNode::safeLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 610 · function

```
ValT llvm::IntervalMapImpl::LeafNode::safeLookup(KeyT x,ValT NotFound) const
```

AST · строки 610–613

```
611 Объявляет — unsigned i = safeFind(0, x);
612 Возвращает Traits::startLess(x, start(i)) ? NotFound : value(i)
```

<a id="sym-1913786"></a>

## llvm::IntervalMapImpl::LeafNode::insertFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 615 · prototype

```
unsigned llvm::IntervalMapImpl::LeafNode::insertFrom(unsigned & Pos,unsigned Size,KeyT a,KeyT b,ValT y)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913787)

<a id="sym-1913787"></a>

## llvm::IntervalMapImpl::LeafNode::insertFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 629 · function

```
unsigned llvm::IntervalMapImpl::LeafNode::insertFrom(unsigned & Pos,unsigned Size,KeyT a,KeyT b,ValT y)
```

AST · строки 629–680

```
630 Объявляет — unsigned i = Pos;
631 Вызывает assert(i <= Size && Size <= N && "Invalid index")
632 Вызывает assert(!Traits::stopLess(b, a) && "Invalid interval")
635 Вызывает assert((i == 0 || Traits::stopLess(stop(i - 1), a)))
636 Вызывает assert((i == Size || !Traits::stopLess(stop(i), a)))
637 Вызывает assert((i == Size || Traits::stopLess(b, start(i))) && "Overlapping insert")
640 Если (i && value(i - 1) == y && Traits::adjacent(stop(i - 1), a))
641   Записывает в Pos значение i - 1
643   Если (i != Size && value(i) == y && Traits::adjacent(b, start(i)))
644     Записывает в stop(i - 1) значение stop(i)
645     Вызывает this->erase(i, Size)
646     Возвращает Size - 1
648   Записывает в stop(i - 1) значение b
649   Возвращает Size
653 Если (i == N)
654   Возвращает N + 1
657 Если (i == Size)
658   Записывает в start(i) значение a
659   Записывает в stop(i) значение b
660   Записывает в value(i) значение y
661   Возвращает Size + 1
665 Если (value(i) == y && Traits::adjacent(b, start(i)))
666   Записывает в start(i) значение a
667   Возвращает Size
671 Если (Size == N)
672   Возвращает N + 1
675 Вызывает this->shift(i, Size)
676 Записывает в start(i) значение a
677 Записывает в stop(i) значение b
678 Записывает в value(i) значение y
679 Возвращает Size + 1
```

<a id="sym-1913788"></a>

## llvm::IntervalMapImpl::BranchNode::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 705 · function

```
const KeyT & llvm::IntervalMapImpl::BranchNode::stop(unsigned i) const
```

Возвращает результат индексирования this->second значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->second.

Границы Ctags · строки 705–705

```
705 Возвращает this->second[i]
```

<a id="sym-1913789"></a>

## llvm::IntervalMapImpl::BranchNode::subtree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 706 · function

```
const NodeRef & llvm::IntervalMapImpl::BranchNode::subtree(unsigned i) const
```

Возвращает результат индексирования this->first значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->first.

Границы Ctags · строки 706–706

```
706 Возвращает this->first[i]
```

<a id="sym-1913790"></a>

## llvm::IntervalMapImpl::BranchNode::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 708 · function

```
KeyT & llvm::IntervalMapImpl::BranchNode::stop(unsigned i)
```

Возвращает результат индексирования this->second значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->second.

Границы Ctags · строки 708–708

```
708 Возвращает this->second[i]
```

<a id="sym-1913791"></a>

## llvm::IntervalMapImpl::BranchNode::subtree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 709 · function

```
NodeRef & llvm::IntervalMapImpl::BranchNode::subtree(unsigned i)
```

Возвращает результат индексирования this->first значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->first.

Границы Ctags · строки 709–709

```
709 Возвращает this->first[i]
```

<a id="sym-1913792"></a>

## llvm::IntervalMapImpl::BranchNode::findFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 717 · function

```
unsigned llvm::IntervalMapImpl::BranchNode::findFrom(unsigned i,unsigned Size,KeyT x) const
```

AST · строки 717–723

```
718 Вызывает assert(i <= Size && Size <= N && "Bad indices")
719 Вызывает assert((i == 0 || Traits::stopLess(stop(i - 1), x)) && "Index to findFrom is past the needed point")
721 Цикл с условием — while (i != Size && Traits::stopLess(stop(i), x))
721   Операция — ++i
722 Возвращает i
```

<a id="sym-1913793"></a>

## llvm::IntervalMapImpl::BranchNode::safeFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 731 · function

```
unsigned llvm::IntervalMapImpl::BranchNode::safeFind(unsigned i,KeyT x) const
```

AST · строки 731–738

```
732 Вызывает assert(i < N && "Bad index")
733 Вызывает assert((i == 0 || Traits::stopLess(stop(i - 1), x)) && "Index is past the needed point")
735 Цикл с условием — while (Traits::stopLess(stop(i), x))
735   Операция — ++i
736 Вызывает assert(i < N && "Unsafe intervals")
737 Возвращает i
```

<a id="sym-1913794"></a>

## llvm::IntervalMapImpl::BranchNode::safeLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 743 · function

```
NodeRef llvm::IntervalMapImpl::BranchNode::safeLookup(KeyT x) const
```

AST · строки 743–745

```
744 Возвращает subtree(safeFind(0, x))
```

<a id="sym-1913795"></a>

## llvm::IntervalMapImpl::BranchNode::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 752 · function

```
void llvm::IntervalMapImpl::BranchNode::insert(unsigned i,unsigned Size,NodeRef Node,KeyT Stop)
```

AST · строки 752–758

```
753 Вызывает assert(Size < N && "branch node overflow")
754 Вызывает assert(i <= Size && "Bad insert position")
755 Вызывает this->shift(i, Size)
756 Записывает в subtree(i) значение Node
757 Записывает в stop(i) значение Stop
```

<a id="sym-1913796"></a>

## llvm::IntervalMapImpl::Path::Entry::Entry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 781 · function

```
llvm::IntervalMapImpl::Path::Entry::Entry(void * Node,unsigned Size,unsigned Offset)
```

AST · строки 781–782

```
782 Инициализирует — : node(Node), size(Size), offset(Offset)
782 Пустое тело функции.
```

<a id="sym-1913797"></a>

## llvm::IntervalMapImpl::Path::Entry::Entry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 784 · function

```
llvm::IntervalMapImpl::Path::Entry::Entry(NodeRef Node,unsigned Offset)
```

AST · строки 784–785

```
785 Инициализирует — : node(&Node.subtree(0)), size(Node.size()), offset(Offset)
785 Пустое тело функции.
```

<a id="sym-1913798"></a>

## llvm::IntervalMapImpl::Path::Entry::subtree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 787 · function

```
NodeRef & llvm::IntervalMapImpl::Path::Entry::subtree(unsigned i) const
```

Границы Ctags · строки 787–789

```
788 Возвращает reinterpret_cast<NodeRef*>(node)[i]
```

<a id="sym-1913799"></a>

## llvm::IntervalMapImpl::Path::node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 797 · function

```
NodeT & llvm::IntervalMapImpl::Path::node(unsigned Level) const
```

Границы Ctags · строки 797–799

```
798 Возвращает *reinterpret_cast<NodeT*>(path[Level].node)
```

<a id="sym-1913800"></a>

## llvm::IntervalMapImpl::Path::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 800 · function

```
unsigned llvm::IntervalMapImpl::Path::size(unsigned Level) const
```

AST · строки 800–800

```
800 Возвращает path[Level].size
```

<a id="sym-1913801"></a>

## llvm::IntervalMapImpl::Path::offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 801 · function

```
unsigned llvm::IntervalMapImpl::Path::offset(unsigned Level) const
```

AST · строки 801–801

```
801 Возвращает path[Level].offset
```

<a id="sym-1913802"></a>

## llvm::IntervalMapImpl::Path::offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 802 · function

```
unsigned & llvm::IntervalMapImpl::Path::offset(unsigned Level)
```

Границы Ctags · строки 802–802

```
802 Возвращает path[Level].offset
```

<a id="sym-1913803"></a>

## llvm::IntervalMapImpl::Path::leaf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 805 · function

```
NodeT & llvm::IntervalMapImpl::Path::leaf() const
```

Границы Ctags · строки 805–807

```
806 Возвращает *reinterpret_cast<NodeT*>(path.back().node)
```

<a id="sym-1913804"></a>

## llvm::IntervalMapImpl::Path::leafSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 808 · function

```
unsigned llvm::IntervalMapImpl::Path::leafSize() const
```

AST · строки 808–808

```
808 Возвращает path.back().size
```

<a id="sym-1913805"></a>

## llvm::IntervalMapImpl::Path::leafOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 809 · function

```
unsigned llvm::IntervalMapImpl::Path::leafOffset() const
```

AST · строки 809–809

```
809 Возвращает path.back().offset
```

<a id="sym-1913806"></a>

## llvm::IntervalMapImpl::Path::leafOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 810 · function

```
unsigned & llvm::IntervalMapImpl::Path::leafOffset()
```

Границы Ctags · строки 810–810

```
810 Возвращает path.back().offset
```

<a id="sym-1913807"></a>

## llvm::IntervalMapImpl::Path::valid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 813 · function

```
bool llvm::IntervalMapImpl::Path::valid() const
```

AST · строки 813–815

```
814 Возвращает !path.empty() && path.front().offset < path.front().size
```

<a id="sym-1913808"></a>

## llvm::IntervalMapImpl::Path::height

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 819 · function

```
unsigned llvm::IntervalMapImpl::Path::height() const
```

AST · строки 819–819

```
819 Возвращает path.size() - 1
```

<a id="sym-1913809"></a>

## llvm::IntervalMapImpl::Path::subtree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 824 · function

```
NodeRef & llvm::IntervalMapImpl::Path::subtree(unsigned Level) const
```

Границы Ctags · строки 824–826

```
825 Возвращает path[Level].subtree(path[Level].offset)
```

<a id="sym-1913810"></a>

## llvm::IntervalMapImpl::Path::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 830 · function

```
void llvm::IntervalMapImpl::Path::reset(unsigned Level)
```

AST · строки 830–832

```
831 Записывает в path[Level] значение Entry(subtree(Level - 1), offset(Level))
```

<a id="sym-1913811"></a>

## llvm::IntervalMapImpl::Path::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 837 · function

```
void llvm::IntervalMapImpl::Path::push(NodeRef Node,unsigned Offset)
```

AST · строки 837–839

```
838 Вызывает path.push_back(Entry(Node, Offset))
```

<a id="sym-1913812"></a>

## llvm::IntervalMapImpl::Path::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 842 · function

```
void llvm::IntervalMapImpl::Path::pop()
```

Передаёт управление path.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 842–844

```
843 Вызывает path.pop_back()
```

<a id="sym-1913813"></a>

## llvm::IntervalMapImpl::Path::setSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 850 · function

```
void llvm::IntervalMapImpl::Path::setSize(unsigned Level,unsigned Size)
```

AST · строки 850–854

```
851 Записывает в path[Level].size значение Size
852 Если (Level)
853   Вызывает subtree(Level - 1).setSize(Size)
```

<a id="sym-1913814"></a>

## llvm::IntervalMapImpl::Path::setRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 860 · function

```
void llvm::IntervalMapImpl::Path::setRoot(void * Node,unsigned Size,unsigned Offset)
```

AST · строки 860–863

```
861 Вызывает path.clear()
862 Вызывает path.push_back(Entry(Node, Size, Offset))
```

<a id="sym-1913815"></a>

## llvm::IntervalMapImpl::Path::replaceRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 870 · prototype

```
void llvm::IntervalMapImpl::Path::replaceRoot(void * Root,unsigned Size,IdxPair Offsets)
```

Комментарий исходника

```
replaceRoot - Replace the current root node with two new entries after the
tree height has increased.
@param Root The new root node.
@param Size Number of entries in the new root.
@param Offsets Offsets into the root and first branch nodes.
```

<a id="sym-1913816"></a>

## llvm::IntervalMapImpl::Path::getLeftSibling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 875 · prototype

```
NodeRef llvm::IntervalMapImpl::Path::getLeftSibling(unsigned Level) const
```

Комментарий исходника

```
getLeftSibling - Get the left sibling node at Level, or a null NodeRef.
@param Level Get the sibling to node(Level).
@return Left sibling, or NodeRef().
```

<a id="sym-1913817"></a>

## llvm::IntervalMapImpl::Path::moveLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 880 · prototype

```
void llvm::IntervalMapImpl::Path::moveLeft(unsigned Level)
```

Комментарий исходника

```
moveLeft - Move path to the left sibling at Level. Leave nodes below Level
unaltered.
@param Level Move node(Level).
```

<a id="sym-1913818"></a>

## llvm::IntervalMapImpl::Path::fillLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 884 · function

```
void llvm::IntervalMapImpl::Path::fillLeft(unsigned Height)
```

AST · строки 884–887

```
885 Цикл с условием — while (height() < Height)
886   Вызывает push(subtree(height()), 0)
```

<a id="sym-1913819"></a>

## llvm::IntervalMapImpl::Path::getRightSibling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 892 · prototype

```
NodeRef llvm::IntervalMapImpl::Path::getRightSibling(unsigned Level) const
```

Комментарий исходника

```
getLeftSibling - Get the left sibling node at Level, or a null NodeRef.
@param Level Get the sinbling to node(Level).
@return Left sibling, or NodeRef().
```

<a id="sym-1913820"></a>

## llvm::IntervalMapImpl::Path::moveRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 897 · prototype

```
void llvm::IntervalMapImpl::Path::moveRight(unsigned Level)
```

Комментарий исходника

```
moveRight - Move path to the left sibling at Level. Leave nodes below
Level unaltered.
@param Level Move node(Level).
```

<a id="sym-1913821"></a>

## llvm::IntervalMapImpl::Path::atBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 900 · function

```
bool llvm::IntervalMapImpl::Path::atBegin() const
```

AST · строки 900–905

```
901 Цикл — for (unsigned i = 0, e = path.size(); i != e; ++i)
902   Если (path[i].offset != 0)
903     Возвращает false
904 Возвращает true
```

<a id="sym-1913822"></a>

## llvm::IntervalMapImpl::Path::atLastEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 910 · function

```
bool llvm::IntervalMapImpl::Path::atLastEntry(unsigned Level) const
```

AST · строки 910–912

```
911 Возвращает path[Level].offset == path[Level].size - 1
```

<a id="sym-1913823"></a>

## llvm::IntervalMapImpl::Path::legalizeForInsert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 919 · function

```
void llvm::IntervalMapImpl::Path::legalizeForInsert(unsigned Level)
```

AST · строки 919–924

```
920 Если (valid())
921   Завершает вызов без значения
922 Вызывает moveLeft(Level)
923 Операция — ++path[Level].offset
```

<a id="sym-1913824"></a>

## llvm::IntervalMap::dataAs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 986 · function

```
T & llvm::IntervalMap::dataAs() const
```

Границы Ctags · строки 986–993

```
987 Объявляет — union { const char *d; T *t; } u;
991 Записывает в u.d значение data.buffer
992 Возвращает *u.t
```

<a id="sym-1913825"></a>

## llvm::IntervalMap::rootLeaf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 995 · function

```
const RootLeaf & llvm::IntervalMap::rootLeaf() const
```

Границы Ctags · строки 995–998

```
996 Вызывает assert(!branched() && "Cannot acces leaf data in branched root")
997 Возвращает dataAs<RootLeaf>()
```

<a id="sym-1913826"></a>

## llvm::IntervalMap::rootLeaf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 999 · function

```
RootLeaf & llvm::IntervalMap::rootLeaf()
```

Границы Ctags · строки 999–1002

```
1000 Вызывает assert(!branched() && "Cannot acces leaf data in branched root")
1001 Возвращает dataAs<RootLeaf>()
```

<a id="sym-1913827"></a>

## llvm::IntervalMap::rootBranchData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1003 · function

```
RootBranchData & llvm::IntervalMap::rootBranchData() const
```

Границы Ctags · строки 1003–1006

```
1004 Вызывает assert(branched() && "Cannot access branch data in non-branched root")
1005 Возвращает dataAs<RootBranchData>()
```

<a id="sym-1913828"></a>

## llvm::IntervalMap::rootBranchData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1007 · function

```
RootBranchData & llvm::IntervalMap::rootBranchData()
```

Границы Ctags · строки 1007–1010

```
1008 Вызывает assert(branched() && "Cannot access branch data in non-branched root")
1009 Возвращает dataAs<RootBranchData>()
```

<a id="sym-1913829"></a>

## llvm::IntervalMap::rootBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1011 · function

```
const RootBranch & llvm::IntervalMap::rootBranch() const
```

Границы Ctags · строки 1011–1011

```
1011 Возвращает rootBranchData().node
```

<a id="sym-1913830"></a>

## llvm::IntervalMap::rootBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1012 · function

```
RootBranch & llvm::IntervalMap::rootBranch()
```

Границы Ctags · строки 1012–1012

```
1012 Возвращает rootBranchData().node
```

<a id="sym-1913831"></a>

## llvm::IntervalMap::rootBranchStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1013 · function

```
KeyT llvm::IntervalMap::rootBranchStart() const
```

AST · строки 1013–1013

```
1013 Возвращает rootBranchData().start
```

<a id="sym-1913832"></a>

## llvm::IntervalMap::rootBranchStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1014 · function

```
KeyT & llvm::IntervalMap::rootBranchStart()
```

Границы Ctags · строки 1014–1014

```
1014 Возвращает rootBranchData().start
```

<a id="sym-1913833"></a>

## llvm::IntervalMap::newNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1016 · function

```
NodeT * llvm::IntervalMap::newNode()
```

AST · строки 1016–1018

```
1017 Возвращает new(allocator.template Allocate<NodeT>()) NodeT()
```

<a id="sym-1913834"></a>

## llvm::IntervalMap::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1020 · function

```
void llvm::IntervalMap::deleteNode(NodeT * P)
```

AST · строки 1020–1023

```
1021 Вызывает P->~NodeT()
1022 Вызывает allocator.Deallocate(P)
```

<a id="sym-1913835"></a>

## llvm::IntervalMap::branchRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1025 · prototype

```
IdxPair llvm::IntervalMap::branchRoot(unsigned Position)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913858)

<a id="sym-1913836"></a>

## llvm::IntervalMap::splitRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1026 · prototype

```
IdxPair llvm::IntervalMap::splitRoot(unsigned Position)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913859)

<a id="sym-1913837"></a>

## llvm::IntervalMap::switchRootToBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1028 · function

```
void llvm::IntervalMap::switchRootToBranch()
```

AST · строки 1028–1032

```
1029 Вызывает rootLeaf().~RootLeaf()
1030 Записывает в height значение 1
1031 Операция — new (&rootBranchData()) RootBranchData()
```

<a id="sym-1913838"></a>

## llvm::IntervalMap::switchRootToLeaf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1034 · function

```
void llvm::IntervalMap::switchRootToLeaf()
```

AST · строки 1034–1038

```
1035 Вызывает rootBranchData().~RootBranchData()
1036 Записывает в height значение 0
1037 Операция — new(&rootLeaf()) RootLeaf()
```

<a id="sym-1913839"></a>

## llvm::IntervalMap::branched

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1040 · function

```
bool llvm::IntervalMap::branched() const
```

Результат определяет оператор > для левого операнда height и правого операнда 0.

AST · строки 1040–1040

```
1040 Возвращает height > 0
```

<a id="sym-1913840"></a>

## llvm::IntervalMap::treeSafeLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1042 · prototype

```
ValT llvm::IntervalMap::treeSafeLookup(KeyT x,ValT NotFound) const
```

[Разбор связанной реализации](symbols-1914.md#sym-1913857)

<a id="sym-1913841"></a>

## llvm::IntervalMap::visitNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1043 · prototype

```
void llvm::IntervalMap::visitNodes(void (IntervalMap::* f)(IntervalMapImpl::NodeRef,unsigned Level))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1279](symbols-1914.md#sym-1913862)

<a id="sym-1913842"></a>

## llvm::IntervalMap::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1045 · prototype

```
void llvm::IntervalMap::deleteNode(IntervalMapImpl::NodeRef Node,unsigned Level)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913861)

<a id="sym-1913843"></a>

## llvm::IntervalMap::IntervalMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1048 · function

```
llvm::IntervalMap::IntervalMap(Allocator & a)
```

AST · строки 1048–1052

```
1048 Инициализирует — : height(0), rootSize(0), allocator(a)
1049 Вызывает assert((uintptr_t(data.buffer) & (alignOf<RootLeaf>() - 1)) == 0 && "Insufficient alignment")
1051 Операция — new(&rootLeaf()) RootLeaf()
```

<a id="sym-1913844"></a>

## llvm::IntervalMap::~IntervalMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1054 · function

```
llvm::IntervalMap::~IntervalMap()
```

AST · строки 1054–1057

```
1055 Вызывает clear()
1056 Вызывает rootLeaf().~RootLeaf()
```

<a id="sym-1913845"></a>

## llvm::IntervalMap::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1060 · function

```
bool llvm::IntervalMap::empty() const
```

Результат определяет оператор == для левого операнда rootSize и правого операнда 0.

AST · строки 1060–1062

```
1061 Возвращает rootSize == 0
```

<a id="sym-1913846"></a>

## llvm::IntervalMap::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1065 · function

```
KeyT llvm::IntervalMap::start() const
```

AST · строки 1065–1068

```
1066 Вызывает assert(!empty() && "Empty IntervalMap has no start")
1067 Возвращает !branched() ? rootLeaf().start(0) : rootBranchStart()
```

<a id="sym-1913847"></a>

## llvm::IntervalMap::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1071 · function

```
KeyT llvm::IntervalMap::stop() const
```

AST · строки 1071–1075

```
1072 Вызывает assert(!empty() && "Empty IntervalMap has no stop")
1073 Возвращает !branched() ? rootLeaf().stop(rootSize - 1) : rootBranch().stop(rootSize - 1)
```

<a id="sym-1913848"></a>

## llvm::IntervalMap::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1078 · function

```
ValT llvm::IntervalMap::lookup(KeyT x,ValT NotFound=ValT ()) const
```

AST · строки 1078–1083

```
1079 Если (empty() || Traits::startLess(x, start()) || Traits::stopLess(stop(), x))
1080   Возвращает NotFound
1081 Возвращает branched() ? treeSafeLookup(x, NotFound) : rootLeaf().safeLookup(x, NotFound)
```

<a id="sym-1913849"></a>

## llvm::IntervalMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1088 · function

```
void llvm::IntervalMap::insert(KeyT a,KeyT b,ValT y)
```

AST · строки 1088–1095

```
1089 Если (branched() || rootSize == RootLeaf::Capacity)
1090   Возвращает find(a).insert(a, b, y)
1093 Объявляет — unsigned p = rootLeaf().findFrom(0, rootSize, a);
1094 Записывает в rootSize значение rootLeaf().insertFrom(p, rootSize, a, b, y)
```

<a id="sym-1913850"></a>

## llvm::IntervalMap::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1098 · prototype

```
void llvm::IntervalMap::clear()
```

[Разбор связанной реализации](symbols-1914.md#sym-1913862)

Комментарий исходника

```
clear - Remove all entries.
```

<a id="sym-1913851"></a>

## llvm::IntervalMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1105 · function

```
const_iterator llvm::IntervalMap::begin() const
```

AST · строки 1105–1109

```
1106 Объявляет — const_iterator I(*this);
1107 Вызывает I.goToBegin()
1108 Возвращает I
```

<a id="sym-1913852"></a>

## llvm::IntervalMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1111 · function

```
iterator llvm::IntervalMap::begin()
```

AST · строки 1111–1115

```
1112 Объявляет — iterator I(*this);
1113 Вызывает I.goToBegin()
1114 Возвращает I
```

<a id="sym-1913853"></a>

## llvm::IntervalMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1117 · function

```
const_iterator llvm::IntervalMap::end() const
```

AST · строки 1117–1121

```
1118 Объявляет — const_iterator I(*this);
1119 Вызывает I.goToEnd()
1120 Возвращает I
```

<a id="sym-1913854"></a>

## llvm::IntervalMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1123 · function

```
iterator llvm::IntervalMap::end()
```

AST · строки 1123–1127

```
1124 Объявляет — iterator I(*this);
1125 Вызывает I.goToEnd()
1126 Возвращает I
```

<a id="sym-1913855"></a>

## llvm::IntervalMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1131 · function

```
const_iterator llvm::IntervalMap::find(KeyT x) const
```

AST · строки 1131–1135

```
1132 Объявляет — const_iterator I(*this);
1133 Вызывает I.find(x)
1134 Возвращает I
```

<a id="sym-1913856"></a>

## llvm::IntervalMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1137 · function

```
iterator llvm::IntervalMap::find(KeyT x)
```

AST · строки 1137–1141

```
1138 Объявляет — iterator I(*this);
1139 Вызывает I.find(x)
1140 Возвращает I
```

<a id="sym-1913857"></a>

## llvm::IntervalMap::treeSafeLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1148 · function

```
ValT llvm::IntervalMap::treeSafeLookup(KeyT x,ValT NotFound) const
```

AST · строки 1148–1155

```
1149 Вызывает assert(branched() && "treeLookup assumes a branched root")
1151 Объявляет — IntervalMapImpl::NodeRef NR = rootBranch().safeLookup(x);
1152 Цикл — for (unsigned h = height-1; h; --h)
1153   Записывает в NR значение NR.get<Branch>().safeLookup(x)
1154 Возвращает NR.get<Leaf>().safeLookup(x, NotFound)
```

<a id="sym-1913858"></a>

## llvm::IntervalMap::branchRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1162 · function

```
IntervalMapImpl::IdxPair llvm::IntervalMap::branchRoot(unsigned Position)
```

AST · строки 1162–1197

```
1163 Объявляет — using namespace IntervalMapImpl;
1165 Объявляет — const unsigned Nodes = RootLeaf::Capacity / Leaf::Capacity + 1;
1168 Объявляет — unsigned size[Nodes];
1169 Объявляет — IdxPair NewOffset(0, Position);
1172 Если (Nodes == 1)
1173   Записывает в size[0] значение rootSize
1174 Иначе
1175   Записывает в NewOffset значение distribute(Nodes, rootSize, Leaf::Capacity, nullptr, size, Position, true)
1179 Объявляет — unsigned pos = 0;
1180 Объявляет — NodeRef node[Nodes];
1181 Цикл — for (unsigned n = 0; n != Nodes; ++n)
1182   Объявляет — Leaf *L = newNode<Leaf>();
1183   Вызывает L->copy(rootLeaf(), pos, 0, size[n])
1184   Записывает в node[n] значение NodeRef(L, size[n])
1185   Обновляет pos операцией += с size[n]
1189 Вызывает switchRootToBranch()
1190 Цикл — for (unsigned n = 0; n != Nodes; ++n)
1191   Записывает в rootBranch().stop(n) значение node[n].template get<Leaf>().stop(size[n]-1)
1192   Записывает в rootBranch().subtree(n) значение node[n]
1194 Записывает в rootBranchStart() значение node[0].template get<Leaf>().start(0)
1195 Записывает в rootSize значение Nodes
1196 Возвращает NewOffset
```

<a id="sym-1913859"></a>

## llvm::IntervalMap::splitRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1203 · function

```
IntervalMapImpl::IdxPair llvm::IntervalMap::splitRoot(unsigned Position)
```

AST · строки 1203–1236

```
1204 Объявляет — using namespace IntervalMapImpl;
1206 Объявляет — const unsigned Nodes = RootBranch::Capacity / Branch::Capacity + 1;
1209 Объявляет — unsigned Size[Nodes];
1210 Объявляет — IdxPair NewOffset(0, Position);
1213 Если (Nodes == 1)
1214   Записывает в Size[0] значение rootSize
1215 Иначе
1216   Записывает в NewOffset значение distribute(Nodes, rootSize, Leaf::Capacity, nullptr, Size, Position, true)
1220 Объявляет — unsigned Pos = 0;
1221 Объявляет — NodeRef Node[Nodes];
1222 Цикл — for (unsigned n = 0; n != Nodes; ++n)
1223   Объявляет — Branch *B = newNode<Branch>();
1224   Вызывает B->copy(rootBranch(), Pos, 0, Size[n])
1225   Записывает в Node[n] значение NodeRef(B, Size[n])
1226   Обновляет Pos операцией += с Size[n]
1229 Цикл — for (unsigned n = 0; n != Nodes; ++n)
1230   Записывает в rootBranch().stop(n) значение Node[n].template get<Branch>().stop(Size[n]-1)
1231   Записывает в rootBranch().subtree(n) значение Node[n]
1233 Записывает в rootSize значение Nodes
1234 Операция — ++height
1235 Возвращает NewOffset
```

<a id="sym-1913860"></a>

## llvm::IntervalMap::visitNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1241 · function

```
void llvm::IntervalMap::visitNodes(void (IntervalMap::* f)(IntervalMapImpl::NodeRef,unsigned Height))
```

AST с фрагментами · строки 1241–1264

```
1242 Если (!branched())
1243   Завершает вызов без значения
1244 Объявляет — SmallVector<IntervalMapImpl::NodeRef, 4> Refs, NextRefs;
1247 Цикл — for (unsigned i = 0; i != rootSize; ++i)
1248   Вызывает Refs.push_back(rootBranch().subtree(i))
1251 Цикл — for (unsigned h = height - 1; h; --h)
1252   Цикл — for (unsigned i = 0, e = Refs.size(); i != e; ++i)
1253     Цикл — for (unsigned j = 0, s = Refs[i].size(); j != s; ++j)
1254       Вызывает NextRefs.push_back(Refs[i].subtree(j))
1255     Вызывает (this->*f)(Refs[i], h)
1257   Вызывает Refs.clear()
1258   Вызывает Refs.swap(NextRefs)
1262 Цикл — for (unsigned i = 0, e = Refs.size(); i != e; ++i)
1263   Вызывает (this->*f)(Refs[i], 0)
```

<a id="sym-1913861"></a>

## llvm::IntervalMap::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1268 · function

```
void llvm::IntervalMap::deleteNode(IntervalMapImpl::NodeRef Node,unsigned Level)
```

AST · строки 1268–1273

```
1269 Если (Level)
1270   Вызывает deleteNode(&Node.get<Branch>())
1271 Иначе
1272   Вызывает deleteNode(&Node.get<Leaf>())
```

<a id="sym-1913862"></a>

## llvm::IntervalMap::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1277 · function

```
void llvm::IntervalMap::clear()
```

AST · строки 1277–1283

```
1278 Если (branched())
1279   Вызывает visitNodes(&IntervalMap::deleteNode)
1280   Вызывает switchRootToLeaf()
1282 Записывает в rootSize значение 0
```

<a id="sym-1913863"></a>

## llvm::IntervalMap::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1308 · function

```
llvm::IntervalMap::const_iterator::const_iterator(const IntervalMap & map)
```

AST · строки 1308–1309

```
1308 Инициализирует — : map(const_cast<IntervalMap*>(&map))
1309 Пустое тело функции.
```

<a id="sym-1913864"></a>

## llvm::IntervalMap::const_iterator::branched

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1311 · function

```
bool llvm::IntervalMap::const_iterator::branched() const
```

AST · строки 1311–1314

```
1312 Вызывает assert(map && "Invalid iterator")
1313 Возвращает map->branched()
```

<a id="sym-1913865"></a>

## llvm::IntervalMap::const_iterator::setRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1316 · function

```
void llvm::IntervalMap::const_iterator::setRoot(unsigned Offset)
```

AST · строки 1316–1321

```
1317 Если (branched())
1318   Вызывает path.setRoot(&map->rootBranch(), map->rootSize, Offset)
1319 Иначе
1320   Вызывает path.setRoot(&map->rootLeaf(), map->rootSize, Offset)
```

<a id="sym-1913866"></a>

## llvm::IntervalMap::const_iterator::pathFillFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1323 · prototype

```
void llvm::IntervalMap::const_iterator::pathFillFind(KeyT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913890)

<a id="sym-1913867"></a>

## llvm::IntervalMap::const_iterator::treeFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1324 · prototype

```
void llvm::IntervalMap::const_iterator::treeFind(KeyT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913891)

<a id="sym-1913868"></a>

## llvm::IntervalMap::const_iterator::treeAdvanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1325 · prototype

```
void llvm::IntervalMap::const_iterator::treeAdvanceTo(KeyT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913892)

<a id="sym-1913869"></a>

## llvm::IntervalMap::const_iterator::unsafeStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1328 · function

```
KeyT & llvm::IntervalMap::const_iterator::unsafeStart() const
```

Границы Ctags · строки 1328–1332

```
1329 Вызывает assert(valid() && "Cannot access invalid iterator")
1330 Возвращает branched() ? path.leaf<Leaf>().start(path.leafOffset()) : path.leaf<RootLeaf>().start(path.leafOffset())
```

<a id="sym-1913870"></a>

## llvm::IntervalMap::const_iterator::unsafeStop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1335 · function

```
KeyT & llvm::IntervalMap::const_iterator::unsafeStop() const
```

Границы Ctags · строки 1335–1339

```
1336 Вызывает assert(valid() && "Cannot access invalid iterator")
1337 Возвращает branched() ? path.leaf<Leaf>().stop(path.leafOffset()) : path.leaf<RootLeaf>().stop(path.leafOffset())
```

<a id="sym-1913871"></a>

## llvm::IntervalMap::const_iterator::unsafeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1342 · function

```
ValT & llvm::IntervalMap::const_iterator::unsafeValue() const
```

Границы Ctags · строки 1342–1346

```
1343 Вызывает assert(valid() && "Cannot access invalid iterator")
1344 Возвращает branched() ? path.leaf<Leaf>().value(path.leafOffset()) : path.leaf<RootLeaf>().value(path.leafOffset())
```

<a id="sym-1913872"></a>

## llvm::IntervalMap::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1350 · function

```
llvm::IntervalMap::const_iterator::const_iterator()
```

AST · строки 1350–1350

```
1350 Инициализирует — : map(nullptr)
1350 Пустое тело функции.
```

<a id="sym-1913873"></a>

## llvm::IntervalMap::const_iterator::setMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1354 · function

```
void llvm::IntervalMap::const_iterator::setMap(const IntervalMap & m)
```

AST · строки 1354–1354

```
1354 Записывает в map значение const_cast<IntervalMap*>(&m)
```

<a id="sym-1913874"></a>

## llvm::IntervalMap::const_iterator::valid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1357 · function

```
bool llvm::IntervalMap::const_iterator::valid() const
```

Возвращает результат path.valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1357–1357

```
1357 Возвращает path.valid()
```

<a id="sym-1913875"></a>

## llvm::IntervalMap::const_iterator::atBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1360 · function

```
bool llvm::IntervalMap::const_iterator::atBegin() const
```

Возвращает результат path.atBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1360–1360

```
1360 Возвращает path.atBegin()
```

<a id="sym-1913876"></a>

## llvm::IntervalMap::const_iterator::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1363 · function

```
const KeyT & llvm::IntervalMap::const_iterator::start() const
```

Возвращает результат unsafeStart без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1363–1363

```
1363 Возвращает unsafeStart()
```

<a id="sym-1913877"></a>

## llvm::IntervalMap::const_iterator::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1366 · function

```
const KeyT & llvm::IntervalMap::const_iterator::stop() const
```

Возвращает результат unsafeStop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1366–1366

```
1366 Возвращает unsafeStop()
```

<a id="sym-1913878"></a>

## llvm::IntervalMap::const_iterator::value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1369 · function

```
const ValT & llvm::IntervalMap::const_iterator::value() const
```

Возвращает результат unsafeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1369–1369

```
1369 Возвращает unsafeValue()
```

<a id="sym-1913879"></a>

## llvm::IntervalMap::const_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1371 · function

```
const ValT & llvm::IntervalMap::const_iterator::operator *() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1371–1371

```
1371 Возвращает value()
```

<a id="sym-1913880"></a>

## llvm::IntervalMap::const_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1373 · function

```
bool llvm::IntervalMap::const_iterator::operator ==(const const_iterator & RHS) const
```

AST · строки 1373–1380

```
1374 Вызывает assert(map == RHS.map && "Cannot compare iterators from different maps")
1375 Если (!valid())
1376   Возвращает !RHS.valid()
1377 Если (path.leafOffset() != RHS.path.leafOffset())
1378   Возвращает false
1379 Возвращает &path.template leaf<Leaf>() == &RHS.path.template leaf<Leaf>()
```

<a id="sym-1913881"></a>

## llvm::IntervalMap::const_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1382 · function

```
bool llvm::IntervalMap::const_iterator::operator !=(const const_iterator & RHS) const
```

AST · строки 1382–1384

```
1383 Возвращает !operator==(RHS)
```

<a id="sym-1913882"></a>

## llvm::IntervalMap::const_iterator::goToBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1387 · function

```
void llvm::IntervalMap::const_iterator::goToBegin()
```

AST · строки 1387–1391

```
1388 Вызывает setRoot(0)
1389 Если (branched())
1390   Вызывает path.fillLeft(map->height)
```

<a id="sym-1913883"></a>

## llvm::IntervalMap::const_iterator::goToEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1394 · function

```
void llvm::IntervalMap::const_iterator::goToEnd()
```

Передаёт управление setRoot с аргументами map->rootSize. Сам вызов записан как отдельная инструкция.

AST · строки 1394–1396

```
1395 Вызывает setRoot(map->rootSize)
```

<a id="sym-1913884"></a>

## llvm::IntervalMap::const_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1399 · function

```
const_iterator & llvm::IntervalMap::const_iterator::operator ++()
```

Границы Ctags · строки 1399–1404

```
1400 Вызывает assert(valid() && "Cannot increment end()")
1401 Если (++path.leafOffset() == path.leafSize() && branched())
1402   Вызывает path.moveRight(map->height)
1403 Возвращает *this
```

<a id="sym-1913885"></a>

## llvm::IntervalMap::const_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1407 · function

```
const_iterator llvm::IntervalMap::const_iterator::operator ++(int)
```

AST с фрагментами · строки 1407–1411

```
1408 Объявляет — const_iterator tmp = *this;
1409 Фрагмент с неоднозначным синтаксисом — operator++()
1409 Операция — ;
1410 Возвращает tmp
```

<a id="sym-1913886"></a>

## llvm::IntervalMap::const_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1414 · function

```
const_iterator & llvm::IntervalMap::const_iterator::operator --()
```

Границы Ctags · строки 1414–1420

```
1415 Если (path.leafOffset() && (valid() || !branched()))
1416   Операция — --path.leafOffset()
1417 Иначе
1418   Вызывает path.moveLeft(map->height)
1419 Возвращает *this
```

<a id="sym-1913887"></a>

## llvm::IntervalMap::const_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1423 · function

```
const_iterator llvm::IntervalMap::const_iterator::operator --(int)
```

AST с фрагментами · строки 1423–1427

```
1424 Объявляет — const_iterator tmp = *this;
1425 Фрагмент с неоднозначным синтаксисом — operator--()
1425 Операция — ;
1426 Возвращает tmp
```

<a id="sym-1913888"></a>

## llvm::IntervalMap::const_iterator::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1431 · function

```
void llvm::IntervalMap::const_iterator::find(KeyT x)
```

AST · строки 1431–1436

```
1432 Если (branched())
1433   Вызывает treeFind(x)
1434 Иначе
1435   Вызывает setRoot(map->rootLeaf().findFrom(0, map->rootSize, x))
```

<a id="sym-1913889"></a>

## llvm::IntervalMap::const_iterator::advanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1441 · function

```
void llvm::IntervalMap::const_iterator::advanceTo(KeyT x)
```

AST · строки 1441–1449

```
1442 Если (!valid())
1443   Завершает вызов без значения
1444 Если (branched())
1445   Вызывает treeAdvanceTo(x)
1446 Иначе
1447   Записывает в path.leafOffset() значение map->rootLeaf().findFrom(path.leafOffset(), map->rootSize, x)
```

<a id="sym-1913890"></a>

## llvm::IntervalMap::const_iterator::pathFillFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1457 · function

```
void llvm::IntervalMap::const_iterator::pathFillFind(KeyT x)
```

AST · строки 1457–1465

```
1458 Объявляет — IntervalMapImpl::NodeRef NR = path.subtree(path.height());
1459 Цикл — for (unsigned i = map->height - path.height() - 1; i; --i)
1460   Объявляет — unsigned p = NR.get<Branch>().safeFind(0, x);
1461   Вызывает path.push(NR, p)
1462   Записывает в NR значение NR.subtree(p)
1464 Вызывает path.push(NR, NR.get<Leaf>().safeFind(0, x))
```

<a id="sym-1913891"></a>

## llvm::IntervalMap::const_iterator::treeFind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1471 · function

```
void llvm::IntervalMap::const_iterator::treeFind(KeyT x)
```

AST · строки 1471–1475

```
1472 Вызывает setRoot(map->rootBranch().findFrom(0, map->rootSize, x))
1473 Если (valid())
1474   Вызывает pathFillFind(x)
```

<a id="sym-1913892"></a>

## llvm::IntervalMap::const_iterator::treeAdvanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1481 · function

```
void llvm::IntervalMap::const_iterator::treeAdvanceTo(KeyT x)
```

AST · строки 1481–1513

```
1483 Если (!Traits::stopLess(path.leaf<Leaf>().stop(path.leafSize() - 1), x))
1484   Записывает в path.leafOffset() значение path.leaf<Leaf>().safeFind(path.leafOffset(), x)
1485   Завершает вызов без значения
1489 Вызывает path.pop()
1492 Если (path.height())
1493   Цикл — for (unsigned l = path.height() - 1; l; --l)
1494     Если (!Traits::stopLess(path.node<Branch>(l).stop(path.offset(l)), x))
1496       Записывает в path.offset(l + 1) значение path.node<Branch>(l + 1).safeFind(path.offset(l + 1), x)
1498       Возвращает pathFillFind(x)
1500     Вызывает path.pop()
1503   Если (!Traits::stopLess(map->rootBranch().stop(path.offset(0)), x))
1504     Записывает в path.offset(1) значение path.node<Branch>(1).safeFind(path.offset(1), x)
1505     Возвращает pathFillFind(x)
1510 Вызывает setRoot(map->rootBranch().findFrom(path.offset(0), map->rootSize, x))
1511 Если (valid())
1512   Вызывает pathFillFind(x)
```

<a id="sym-1913893"></a>

## llvm::IntervalMap::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1524 · function

```
llvm::IntervalMap::iterator::iterator(IntervalMap & map)
```

AST · строки 1524–1524

```
1524 Инициализирует — : const_iterator(map)
1524 Пустое тело функции.
```

<a id="sym-1913894"></a>

## llvm::IntervalMap::iterator::setNodeStop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1526 · prototype

```
void llvm::IntervalMap::iterator::setNodeStop(unsigned Level,KeyT Stop)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913917)

<a id="sym-1913895"></a>

## llvm::IntervalMap::iterator::insertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1527 · prototype

```
bool llvm::IntervalMap::iterator::insertNode(unsigned Level,IntervalMapImpl::NodeRef Node,KeyT Stop)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913921)

<a id="sym-1913896"></a>

## llvm::IntervalMap::iterator::overflow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1528 · prototype

```
bool llvm::IntervalMap::iterator::overflow(unsigned Level)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913927)

<a id="sym-1913897"></a>

## llvm::IntervalMap::iterator::treeInsert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1529 · prototype

```
void llvm::IntervalMap::iterator::treeInsert(KeyT a,KeyT b,ValT y)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913923)

<a id="sym-1913898"></a>

## llvm::IntervalMap::iterator::eraseNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1530 · prototype

```
void llvm::IntervalMap::iterator::eraseNode(unsigned Level)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913926)

<a id="sym-1913899"></a>

## llvm::IntervalMap::iterator::treeErase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1531 · prototype

```
void llvm::IntervalMap::iterator::treeErase(bool UpdateRoot=true)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913925)

<a id="sym-1913900"></a>

## llvm::IntervalMap::iterator::canCoalesceLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1532 · prototype

```
bool llvm::IntervalMap::iterator::canCoalesceLeft(KeyT Start,ValT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913915)

<a id="sym-1913901"></a>

## llvm::IntervalMap::iterator::canCoalesceRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1533 · prototype

```
bool llvm::IntervalMap::iterator::canCoalesceRight(KeyT Stop,ValT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913916)

<a id="sym-1913902"></a>

## llvm::IntervalMap::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1537 · function

```
llvm::IntervalMap::iterator::iterator()
```

AST · строки 1537–1537

```
1537 Пустое тело функции.
```

<a id="sym-1913903"></a>

## llvm::IntervalMap::iterator::setStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1542 · prototype

```
void llvm::IntervalMap::iterator::setStart(KeyT a)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913918)

Комментарий исходника

```
setStart - Move the start of the current interval.
This may cause coalescing with the previous interval.
@param a New start key, must not overlap the previous interval.
```

<a id="sym-1913904"></a>

## llvm::IntervalMap::iterator::setStop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1547 · prototype

```
void llvm::IntervalMap::iterator::setStop(KeyT b)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913919)

Комментарий исходника

```
setStop - Move the end of the current interval.
This may cause coalescing with the following interval.
@param b New stop key, must not overlap the following interval.
```

<a id="sym-1913905"></a>

## llvm::IntervalMap::iterator::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1552 · prototype

```
void llvm::IntervalMap::iterator::setValue(ValT x)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913920)

Комментарий исходника

```
setValue - Change the mapped value of the current interval.
This may cause coalescing with the previous and following intervals.
@param x New value.
```

<a id="sym-1913906"></a>

## llvm::IntervalMap::iterator::setStartUnchecked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1558 · function

```
void llvm::IntervalMap::iterator::setStartUnchecked(KeyT a)
```

AST · строки 1558–1558

```
1558 Записывает в this->unsafeStart() значение a
```

<a id="sym-1913907"></a>

## llvm::IntervalMap::iterator::setStopUnchecked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1564 · function

```
void llvm::IntervalMap::iterator::setStopUnchecked(KeyT b)
```

AST · строки 1564–1569

```
1565 Записывает в this->unsafeStop() значение b
1567 Если (this->path.atLastEntry(this->path.height()))
1568   Вызывает setNodeStop(this->path.height(), b)
```

<a id="sym-1913908"></a>

## llvm::IntervalMap::iterator::setValueUnchecked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1574 · function

```
void llvm::IntervalMap::iterator::setValueUnchecked(ValT x)
```

AST · строки 1574–1574

```
1574 Записывает в this->unsafeValue() значение x
```

<a id="sym-1913909"></a>

## llvm::IntervalMap::iterator::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1577 · prototype

```
void llvm::IntervalMap::iterator::insert(KeyT a,KeyT b,ValT y)
```

[Разбор связанной реализации](symbols-1914.md#sym-1913922)

Комментарий исходника

```
insert - Insert mapping [a;b] -> y before the current position.
```

<a id="sym-1913910"></a>

## llvm::IntervalMap::iterator::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1580 · prototype

```
void llvm::IntervalMap::iterator::erase()
```

[Разбор связанной реализации](symbols-1914.md#sym-1913924)

Комментарий исходника

```
erase - Erase the current interval.
```

<a id="sym-1913911"></a>

## llvm::IntervalMap::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1582 · function

```
iterator & llvm::IntervalMap::iterator::operator ++()
```

Границы Ctags · строки 1582–1585

```
1583 Вызывает const_iterator::operator++()
1584 Возвращает *this
```

<a id="sym-1913912"></a>

## llvm::IntervalMap::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1587 · function

```
iterator llvm::IntervalMap::iterator::operator ++(int)
```

AST с фрагментами · строки 1587–1591

```
1588 Объявляет — iterator tmp = *this;
1589 Фрагмент с неоднозначным синтаксисом — operator++()
1589 Операция — ;
1590 Возвращает tmp
```

<a id="sym-1913913"></a>

## llvm::IntervalMap::iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1593 · function

```
iterator & llvm::IntervalMap::iterator::operator --()
```

Границы Ctags · строки 1593–1596

```
1594 Вызывает const_iterator::operator--()
1595 Возвращает *this
```

<a id="sym-1913914"></a>

## llvm::IntervalMap::iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1598 · function

```
iterator llvm::IntervalMap::iterator::operator --(int)
```

AST с фрагментами · строки 1598–1602

```
1599 Объявляет — iterator tmp = *this;
1600 Фрагмент с неоднозначным синтаксисом — operator--()
1600 Операция — ;
1601 Возвращает tmp
```

<a id="sym-1913915"></a>

## llvm::IntervalMap::iterator::canCoalesceLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1613 · function

```
bool llvm::IntervalMap::iterator::canCoalesceLeft(KeyT Start,ValT Value)
```

AST · строки 1613–1632

```
1614 Объявляет — using namespace IntervalMapImpl;
1615 Объявляет — Path &P = this->path;
1616 Если (!this->branched())
1617   Объявляет — unsigned i = P.leafOffset();
1618   Объявляет — RootLeaf &Node = P.leaf<RootLeaf>();
1619   Возвращает i && Node.value(i-1) == Value && Traits::adjacent(Node.stop(i-1), Start)
1623 Если (unsigned i = P.leafOffset())
1624   Объявляет — Leaf &Node = P.leaf<Leaf>();
1625   Возвращает Node.value(i-1) == Value && Traits::adjacent(Node.stop(i-1), Start)
1626 Иначе
1626   Если (NodeRef NR = P.getLeftSibling(P.height()))
1627     Объявляет — unsigned i = NR.size() - 1;
1628     Объявляет — Leaf &Node = NR.get<Leaf>();
1629     Возвращает Node.value(i) == Value && Traits::adjacent(Node.stop(i), Start)
1631 Возвращает false
```

<a id="sym-1913916"></a>

## llvm::IntervalMap::iterator::canCoalesceRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1641 · function

```
bool llvm::IntervalMap::iterator::canCoalesceRight(KeyT Stop,ValT Value)
```

AST · строки 1641–1660

```
1642 Объявляет — using namespace IntervalMapImpl;
1643 Объявляет — Path &P = this->path;
1644 Объявляет — unsigned i = P.leafOffset() + 1;
1645 Если (!this->branched())
1646   Если (i >= P.leafSize())
1647     Возвращает false
1648   Объявляет — RootLeaf &Node = P.leaf<RootLeaf>();
1649   Возвращает Node.value(i) == Value && Traits::adjacent(Stop, Node.start(i))
1652 Если (i < P.leafSize())
1653   Объявляет — Leaf &Node = P.leaf<Leaf>();
1654   Возвращает Node.value(i) == Value && Traits::adjacent(Stop, Node.start(i))
1655 Иначе
1655   Если (NodeRef NR = P.getRightSibling(P.height()))
1656     Объявляет — Leaf &Node = NR.get<Leaf>();
1657     Возвращает Node.value(0) == Value && Traits::adjacent(Stop, Node.start(0))
1659 Возвращает false
```

<a id="sym-1913917"></a>

## llvm::IntervalMap::iterator::setNodeStop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1665 · function

```
void llvm::IntervalMap::iterator::setNodeStop(unsigned Level,KeyT Stop)
```

AST · строки 1665–1678

```
1667 Если (!Level)
1668   Завершает вызов без значения
1669 Объявляет — IntervalMapImpl::Path &P = this->path;
1671 Цикл с условием — while (--Level)
1672   Записывает в P.node<Branch>(Level).stop(P.offset(Level)) значение Stop
1673   Если (!P.atLastEntry(Level))
1674     Завершает вызов без значения
1677 Записывает в P.node<RootBranch>(Level).stop(P.offset(Level)) значение Stop
```

<a id="sym-1913918"></a>

## llvm::IntervalMap::iterator::setStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1682 · function

```
void llvm::IntervalMap::iterator::setStart(KeyT a)
```

AST · строки 1682–1694

```
1683 Вызывает assert(Traits::stopLess(a, this->stop()) && "Cannot move start beyond stop")
1684 Объявляет — KeyT &CurStart = this->unsafeStart();
1685 Если (!Traits::startLess(a, CurStart) || !canCoalesceLeft(a, this->value()))
1686   Записывает в CurStart значение a
1687   Завершает вызов без значения
1690 Операция — --*this
1691 Записывает в a значение this->start()
1692 Вызывает erase()
1693 Вызывает setStartUnchecked(a)
```

<a id="sym-1913919"></a>

## llvm::IntervalMap::iterator::setStop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1698 · function

```
void llvm::IntervalMap::iterator::setStop(KeyT b)
```

AST · строки 1698–1709

```
1699 Вызывает assert(Traits::stopLess(this->start(), b) && "Cannot move stop beyond start")
1700 Если (Traits::startLess(b, this->stop()) || !canCoalesceRight(b, this->value()))
1702   Вызывает setStopUnchecked(b)
1703   Завершает вызов без значения
1706 Объявляет — KeyT a = this->start();
1707 Вызывает erase()
1708 Вызывает setStartUnchecked(a)
```

<a id="sym-1913920"></a>

## llvm::IntervalMap::iterator::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1713 · function

```
void llvm::IntervalMap::iterator::setValue(ValT x)
```

AST · строки 1713–1726

```
1714 Вызывает setValueUnchecked(x)
1715 Если (canCoalesceRight(this->stop(), x))
1716   Объявляет — KeyT a = this->start();
1717   Вызывает erase()
1718   Вызывает setStartUnchecked(a)
1720 Если (canCoalesceLeft(this->start(), x))
1721   Операция — --*this
1722   Объявляет — KeyT a = this->start();
1723   Вызывает erase()
1724   Вызывает setStartUnchecked(a)
```

<a id="sym-1913921"></a>

## llvm::IntervalMap::iterator::insertNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1736 · function

```
bool llvm::IntervalMap::iterator::insertNode(unsigned Level,IntervalMapImpl::NodeRef Node,KeyT Stop)
```

AST · строки 1736–1776

```
1737 Вызывает assert(Level && "Cannot insert next to the root")
1738 Объявляет — bool SplitRoot = false;
1739 Объявляет — IntervalMap &IM = *this->map;
1740 Объявляет — IntervalMapImpl::Path &P = this->path;
1742 Если (Level == 1)
1744   Если (IM.rootSize < RootBranch::Capacity)
1745     Вызывает IM.rootBranch().insert(P.offset(0), IM.rootSize, Node, Stop)
1746     Вызывает P.setSize(0, ++IM.rootSize)
1747     Вызывает P.reset(Level)
1748     Возвращает SplitRoot
1752   Записывает в SplitRoot значение true
1753   Объявляет — IdxPair Offset = IM.splitRoot(P.offset(0));
1754   Вызывает P.replaceRoot(&IM.rootBranch(), IM.rootSize, Offset)
1757   Операция — ++Level
1761 Вызывает P.legalizeForInsert(--Level)
1764 Если (P.size(Level) == Branch::Capacity)
1766   Вызывает assert(!SplitRoot && "Cannot overflow after splitting the root")
1767   Записывает в SplitRoot значение overflow<Branch>(Level)
1768   Обновляет Level операцией += с SplitRoot
1770 Вызывает P.node<Branch>(Level).insert(P.offset(Level), P.size(Level), Node, Stop)
1771 Вызывает P.setSize(Level, P.size(Level) + 1)
1772 Если (P.atLastEntry(Level))
1773   Вызывает setNodeStop(Level, Stop)
1774 Вызывает P.reset(Level + 1)
1775 Возвращает SplitRoot
```

<a id="sym-1913922"></a>

## llvm::IntervalMap::iterator::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1781 · function

```
void llvm::IntervalMap::iterator::insert(KeyT a,KeyT b,ValT y)
```

AST · строки 1781–1802

```
1782 Если (this->branched())
1783   Возвращает treeInsert(a, b, y)
1784 Объявляет — IntervalMap &IM = *this->map;
1785 Объявляет — IntervalMapImpl::Path &P = this->path;
1788 Объявляет — unsigned Size = IM.rootLeaf().insertFrom(P.leafOffset(), IM.rootSize, a, b, y);
1791 Если (Size <= RootLeaf::Capacity)
1792   Вызывает P.setSize(0, IM.rootSize = Size)
1793   Завершает вызов без значения
1797 Объявляет — IdxPair Offset = IM.branchRoot(P.leafOffset());
1798 Вызывает P.replaceRoot(&IM.rootBranch(), IM.rootSize, Offset)
1801 Вызывает treeInsert(a, b, y)
```

<a id="sym-1913923"></a>

## llvm::IntervalMap::iterator::treeInsert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1807 · function

```
void llvm::IntervalMap::iterator::treeInsert(KeyT a,KeyT b,ValT y)
```

AST · строки 1807–1866

```
1808 Объявляет — using namespace IntervalMapImpl;
1809 Объявляет — Path &P = this->path;
1811 Если (!P.valid())
1812   Вызывает P.legalizeForInsert(this->map->height)
1815 Если (P.leafOffset() == 0 && Traits::startLess(a, P.leaf<Leaf>().start(0)))
1817   Если (NodeRef Sib = P.getLeftSibling(P.height()))
1818     Объявляет — Leaf &SibLeaf = Sib.get<Leaf>();
1819     Объявляет — unsigned SibOfs = Sib.size() - 1;
1820     Если (SibLeaf.value(SibOfs) == y && Traits::adjacent(SibLeaf.stop(SibOfs), a))
1827       Объявляет — Leaf &CurLeaf = P.leaf<Leaf>();
1828       Вызывает P.moveLeft(P.height())
1829       Если (Traits::stopLess(b, CurLeaf.start(0)) && (y != CurLeaf.value(0) || !Traits::adjacent(b, CurLeaf.start(0))))
1832         Вызывает setNodeStop(P.height(), SibLeaf.stop(SibOfs) = b)
1833         Завершает вызов без значения
1834       Иначе
1837         Записывает в a значение SibLeaf.start(SibOfs)
1838         Вызывает treeErase(/* UpdateRoot= */false)
1841   Иначе
1843     Записывает в this->map->rootBranchStart() значение a
1848 Объявляет — unsigned Size = P.leafSize();
1849 Объявляет — bool Grow = P.leafOffset() == Size;
1850 Записывает в Size значение P.leaf<Leaf>().insertFrom(P.leafOffset(), Size, a, b, y)
1853 Если (Size > Leaf::Capacity)
1854   Вызывает overflow<Leaf>(P.height())
1855   Записывает в Grow значение P.leafOffset() == P.leafSize()
1856   Записывает в Size значение P.leaf<Leaf>().insertFrom(P.leafOffset(), P.leafSize(), a, b, y)
1857   Вызывает assert(Size <= Leaf::Capacity && "overflow() didn't make room")
1861 Вызывает P.setSize(P.height(), Size)
1864 Если (Grow)
1865   Вызывает setNodeStop(P.height(), b)
```

<a id="sym-1913924"></a>

## llvm::IntervalMap::iterator::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1871 · function

```
void llvm::IntervalMap::iterator::erase()
```

AST · строки 1871–1879

```
1872 Объявляет — IntervalMap &IM = *this->map;
1873 Объявляет — IntervalMapImpl::Path &P = this->path;
1874 Вызывает assert(P.valid() && "Cannot erase end()")
1875 Если (this->branched())
1876   Возвращает treeErase()
1877 Вызывает IM.rootLeaf().erase(P.leafOffset(), IM.rootSize)
1878 Вызывает P.setSize(0, --IM.rootSize)
```

<a id="sym-1913925"></a>

## llvm::IntervalMap::iterator::treeErase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1884 · function

```
void llvm::IntervalMap::iterator::treeErase(bool UpdateRoot)
```

AST · строки 1884–1909

```
1885 Объявляет — IntervalMap &IM = *this->map;
1886 Объявляет — IntervalMapImpl::Path &P = this->path;
1887 Объявляет — Leaf &Node = P.leaf<Leaf>();
1890 Если (P.leafSize() == 1)
1891   Вызывает IM.deleteNode(&Node)
1892   Вызывает eraseNode(IM.height)
1894   Если (UpdateRoot && IM.branched() && P.valid() && P.atBegin())
1895     Записывает в IM.rootBranchStart() значение P.leaf<Leaf>().start(0)
1896   Завершает вызов без значения
1900 Вызывает Node.erase(P.leafOffset(), P.leafSize())
1901 Объявляет — unsigned NewSize = P.leafSize() - 1;
1902 Вызывает P.setSize(IM.height, NewSize)
1904 Если (P.leafOffset() == NewSize)
1905   Вызывает setNodeStop(IM.height, Node.stop(NewSize - 1))
1906   Вызывает P.moveRight(IM.height)
1907 Иначе
1907   Если (UpdateRoot && P.atBegin())
1908     Записывает в IM.rootBranchStart() значение P.leaf<Leaf>().start(0)
```

<a id="sym-1913926"></a>

## llvm::IntervalMap::iterator::eraseNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1917 · function

```
void llvm::IntervalMap::iterator::eraseNode(unsigned Level)
```

AST · строки 1917–1955

```
1918 Вызывает assert(Level && "Cannot erase root node")
1919 Объявляет — IntervalMap &IM = *this->map;
1920 Объявляет — IntervalMapImpl::Path &P = this->path;
1922 Если (--Level == 0)
1923   Вызывает IM.rootBranch().erase(P.offset(0), IM.rootSize)
1924   Вызывает P.setSize(0, --IM.rootSize)
1926   Если (IM.empty())
1927     Вызывает IM.switchRootToLeaf()
1928     Вызывает this->setRoot(0)
1929     Завершает вызов без значения
1931 Иначе
1933   Объявляет — Branch &Parent = P.node<Branch>(Level);
1934   Если (P.size(Level) == 1)
1936     Вызывает IM.deleteNode(&Parent)
1937     Вызывает eraseNode(Level)
1938   Иначе
1940     Вызывает Parent.erase(P.offset(Level), P.size(Level))
1941     Объявляет — unsigned NewSize = P.size(Level) - 1;
1942     Вызывает P.setSize(Level, NewSize)
1944     Если (P.offset(Level) == NewSize)
1945       Вызывает setNodeStop(Level, Parent.stop(NewSize - 1))
1946       Вызывает P.moveRight(Level)
1951 Если (P.valid())
1952   Вызывает P.reset(Level + 1)
1953   Записывает в P.offset(Level + 1) значение 0
```

<a id="sym-1913927"></a>

## llvm::IntervalMap::iterator::overflow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 1966 · function

```
bool llvm::IntervalMap::iterator::overflow(unsigned Level)
```

AST · строки 1966–2040

```
1967 Объявляет — using namespace IntervalMapImpl;
1968 Объявляет — Path &P = this->path;
1969 Объявляет — unsigned CurSize[4];
1970 Объявляет — NodeT *Node[4];
1971 Объявляет — unsigned Nodes = 0;
1972 Объявляет — unsigned Elements = 0;
1973 Объявляет — unsigned Offset = P.offset(Level);
1976 Объявляет — NodeRef LeftSib = P.getLeftSibling(Level);
1977 Если (LeftSib)
1978   Обновляет Offset операцией += с Elements = CurSize[Nodes] = LeftSib.size()
1979   Записывает в Node[Nodes++] значение &LeftSib.get<NodeT>()
1983 Обновляет Elements операцией += с CurSize[Nodes] = P.size(Level)
1984 Записывает в Node[Nodes++] значение &P.node<NodeT>(Level)
1987 Объявляет — NodeRef RightSib = P.getRightSibling(Level);
1988 Если (RightSib)
1989   Обновляет Elements операцией += с CurSize[Nodes] = RightSib.size()
1990   Записывает в Node[Nodes++] значение &RightSib.get<NodeT>()
1994 Объявляет — unsigned NewNode = 0;
1995 Если (Elements + 1 > Nodes * NodeT::Capacity)
1997   Записывает в NewNode значение Nodes == 1 ? 1 : Nodes - 1
1998   Записывает в CurSize[Nodes] значение CurSize[NewNode]
1999   Записывает в Node[Nodes] значение Node[NewNode]
2000   Записывает в CurSize[NewNode] значение 0
2001   Записывает в Node[NewNode] значение this->map->template newNode<NodeT>()
2002   Операция — ++Nodes
2006 Объявляет — unsigned NewSize[4];
2007 Объявляет — IdxPair NewOffset = distribute(Nodes, Elements, NodeT::Capacity, CurSize, NewSize, Offset, true);
2009 Вызывает adjustSiblingSizes(Node, Nodes, CurSize, NewSize)
2012 Если (LeftSib)
2013   Вызывает P.moveLeft(Level)
2016 Объявляет — bool SplitRoot = false;
2017 Объявляет — unsigned Pos = 0;
2018 Цикл — for (;;)
2019   Объявляет — KeyT Stop = Node[Pos]->stop(NewSize[Pos]-1);
2020   Если (NewNode && Pos == NewNode)
2021     Записывает в SplitRoot значение insertNode(Level, NodeRef(Node[Pos], NewSize[Pos]), Stop)
2022     Обновляет Level операцией += с SplitRoot
2023   Иначе
2024     Вызывает P.setSize(Level, NewSize[Pos])
2025     Вызывает setNodeStop(Level, Stop)
2027   Если (Pos + 1 == Nodes)
2028     Выходит из ближайшего цикла или switch — break;
2029   Вызывает P.moveRight(Level)
2030   Операция — ++Pos
2034 Цикл с условием — while(Pos != NewOffset.first)
2035   Вызывает P.moveLeft(Level)
2036   Операция — --Pos
2038 Записывает в P.offset(Level) значение NewOffset.second
2039 Возвращает SplitRoot
```

<a id="sym-1913928"></a>

## llvm::IntervalMapOverlaps::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2069 · function

```
void llvm::IntervalMapOverlaps::advance()
```

AST · строки 2069–2097

```
2070 Если (!valid())
2071   Завершает вызов без значения
2073 Если (Traits::stopLess(posA.stop(), posB.start()))
2075   Вызывает posA.advanceTo(posB.start())
2076   Если (!posA.valid() || !Traits::stopLess(posB.stop(), posA.start()))
2077     Завершает вызов без значения
2078 Иначе
2078   Если (Traits::stopLess(posB.stop(), posA.start()))
2080     Вызывает posB.advanceTo(posA.start())
2081     Если (!posB.valid() || !Traits::stopLess(posA.stop(), posB.start()))
2082       Завершает вызов без значения
2083   Иначе
2085     Завершает вызов без значения
2087 Цикл — for (;;)
2089   Вызывает posA.advanceTo(posB.start())
2090   Если (!posA.valid() || !Traits::stopLess(posB.stop(), posA.start()))
2091     Завершает вызов без значения
2093   Вызывает posB.advanceTo(posA.start())
2094   Если (!posB.valid() || !Traits::stopLess(posA.stop(), posB.start()))
2095     Завершает вызов без значения
```

<a id="sym-1913929"></a>

## llvm::IntervalMapOverlaps::IntervalMapOverlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2101 · function

```
llvm::IntervalMapOverlaps::IntervalMapOverlaps(const MapA & a,const MapB & b)
```

AST · строки 2101–2103

```
2102 Инициализирует — : posA(b.empty() ? a.end() : a.find(b.start())), posB(posA.valid() ? b.find(posA.start()) : b.end())
2103 Вызывает advance()
```

<a id="sym-1913930"></a>

## llvm::IntervalMapOverlaps::valid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2106 · function

```
bool llvm::IntervalMapOverlaps::valid() const
```

AST · строки 2106–2108

```
2107 Возвращает posA.valid() && posB.valid()
```

<a id="sym-1913931"></a>

## llvm::IntervalMapOverlaps::a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2111 · function

```
const typename MapA::const_iterator & llvm::IntervalMapOverlaps::a() const
```

Границы Ctags · строки 2111–2111

```
2111 Возвращает posA
```

<a id="sym-1913932"></a>

## llvm::IntervalMapOverlaps::b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2114 · function

```
const typename MapB::const_iterator & llvm::IntervalMapOverlaps::b() const
```

Границы Ctags · строки 2114–2114

```
2114 Возвращает posB
```

<a id="sym-1913933"></a>

## llvm::IntervalMapOverlaps::start

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2117 · function

```
KeyType llvm::IntervalMapOverlaps::start() const
```

AST · строки 2117–2121

```
2118 Объявляет — KeyType ak = a().start();
2119 Объявляет — KeyType bk = b().start();
2120 Возвращает Traits::startLess(ak, bk) ? bk : ak
```

<a id="sym-1913934"></a>

## llvm::IntervalMapOverlaps::stop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2124 · function

```
KeyType llvm::IntervalMapOverlaps::stop() const
```

AST · строки 2124–2128

```
2125 Объявляет — KeyType ak = a().stop();
2126 Объявляет — KeyType bk = b().stop();
2127 Возвращает Traits::startLess(ak, bk) ? ak : bk
```

<a id="sym-1913935"></a>

## llvm::IntervalMapOverlaps::skipA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2131 · function

```
void llvm::IntervalMapOverlaps::skipA()
```

AST · строки 2131–2134

```
2132 Операция — ++posA
2133 Вызывает advance()
```

<a id="sym-1913936"></a>

## llvm::IntervalMapOverlaps::skipB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2137 · function

```
void llvm::IntervalMapOverlaps::skipB()
```

AST · строки 2137–2140

```
2138 Операция — ++posB
2139 Вызывает advance()
```

<a id="sym-1913937"></a>

## llvm::IntervalMapOverlaps::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2143 · function

```
IntervalMapOverlaps & llvm::IntervalMapOverlaps::operator ++()
```

Границы Ctags · строки 2143–2150

```
2145 Если (Traits::startLess(posB.stop(), posA.stop()))
2146   Вызывает skipB()
2147 Иначе
2148   Вызывает skipA()
2149 Возвращает *this
```

<a id="sym-1913938"></a>

## llvm::IntervalMapOverlaps::advanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntervalMap.h, строка 2154 · function

```
void llvm::IntervalMapOverlaps::advanceTo(KeyType x)
```

AST · строки 2154–2163

```
2155 Если (!valid())
2156   Завершает вызов без значения
2158 Если (Traits::stopLess(posA.stop(), x))
2159   Вызывает posA.advanceTo(x)
2160 Если (Traits::stopLess(posB.stop(), x))
2161   Вызывает posB.advanceTo(x)
2162 Вызывает advance()
```

<a id="sym-1913939"></a>

## llvm::RefCountedBase::RefCountedBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 48 · function

```
llvm::RefCountedBase::RefCountedBase()
```

AST · строки 48–48

```
48 Инициализирует — : ref_cnt(0)
48 Пустое тело функции.
```

<a id="sym-1913940"></a>

## llvm::RefCountedBase::RefCountedBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 49 · function

```
llvm::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

AST · строки 49–49

```
49 Инициализирует — : ref_cnt(0)
49 Пустое тело функции.
```

<a id="sym-1913941"></a>

## llvm::RefCountedBase::Retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 51 · function

```
void llvm::RefCountedBase::Retain() const
```

AST · строки 51–51

```
51 Операция — ++ref_cnt
```

<a id="sym-1913942"></a>

## llvm::RefCountedBase::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 52 · function

```
void llvm::RefCountedBase::Release() const
```

AST · строки 52–55

```
53 Вызывает assert (ref_cnt > 0 && "Reference count is already zero.")
54 Если (--ref_cnt == 0)
54   Операция — delete static_cast<const Derived*>(this)
```

<a id="sym-1913943"></a>

## llvm::RefCountedBaseVPTR::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 68 · prototype

```
void llvm::RefCountedBaseVPTR::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1913944"></a>

## llvm::RefCountedBaseVPTR::RefCountedBaseVPTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 71 · function

```
llvm::RefCountedBaseVPTR::RefCountedBaseVPTR()
```

AST · строки 71–71

```
71 Инициализирует — : ref_cnt(0)
71 Пустое тело функции.
```

<a id="sym-1913945"></a>

## llvm::RefCountedBaseVPTR::RefCountedBaseVPTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 72 · function

```
llvm::RefCountedBaseVPTR::RefCountedBaseVPTR(const RefCountedBaseVPTR &)
```

AST · строки 72–72

```
72 Инициализирует — : ref_cnt(0)
72 Пустое тело функции.
```

<a id="sym-1913946"></a>

## llvm::RefCountedBaseVPTR::~RefCountedBaseVPTR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 74 · function

```
llvm::RefCountedBaseVPTR::~RefCountedBaseVPTR()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1913947"></a>

## llvm::RefCountedBaseVPTR::Retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 76 · function

```
void llvm::RefCountedBaseVPTR::Retain() const
```

AST · строки 76–76

```
76 Операция — ++ref_cnt
```

<a id="sym-1913948"></a>

## llvm::RefCountedBaseVPTR::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 77 · function

```
void llvm::RefCountedBaseVPTR::Release() const
```

AST · строки 77–80

```
78 Вызывает assert (ref_cnt > 0 && "Reference count is already zero.")
79 Если (--ref_cnt == 0)
79   Операция — delete this
```

<a id="sym-1913949"></a>

## llvm::IntrusiveRefCntPtrInfo::retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 88 · function

```
void llvm::IntrusiveRefCntPtrInfo::retain(T * obj)
```

Передаёт управление obj->Retain без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает obj->Retain()
```

<a id="sym-1913950"></a>

## llvm::IntrusiveRefCntPtrInfo::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 89 · function

```
void llvm::IntrusiveRefCntPtrInfo::release(T * obj)
```

Передаёт управление obj->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает obj->Release()
```

<a id="sym-1913951"></a>

## llvm::ThreadSafeRefCountedBase::ThreadSafeRefCountedBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 104 · function

```
llvm::ThreadSafeRefCountedBase::ThreadSafeRefCountedBase()
```

AST · строки 104–104

```
104 Инициализирует — : RefCount(0)
104 Пустое тело функции.
```

<a id="sym-1913952"></a>

## llvm::ThreadSafeRefCountedBase::Retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 107 · function

```
void llvm::ThreadSafeRefCountedBase::Retain() const
```

AST · строки 107–107

```
107 Операция — ++RefCount
```

<a id="sym-1913953"></a>

## llvm::ThreadSafeRefCountedBase::Release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 109 · function

```
void llvm::ThreadSafeRefCountedBase::Release() const
```

AST · строки 109–114

```
110 Объявляет — int NewRefCount = --RefCount;
111 Вызывает assert(NewRefCount >= 0 && "Reference count was already zero.")
112 Если (NewRefCount == 0)
113   Операция — delete static_cast<const Derived*>(this)
```

<a id="sym-1913954"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 141 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr()
```

AST · строки 141–141

```
141 Инициализирует — : Obj(nullptr)
141 Пустое тело функции.
```

<a id="sym-1913955"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 143 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr(T * obj)
```

AST · строки 143–145

```
143 Инициализирует — : Obj(obj)
144 Вызывает retain()
```

<a id="sym-1913956"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 147 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr(const IntrusiveRefCntPtr & S)
```

AST · строки 147–149

```
147 Инициализирует — : Obj(S.Obj)
148 Вызывает retain()
```

<a id="sym-1913957"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 151 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr(IntrusiveRefCntPtr && S)
```

AST · строки 151–153

```
151 Инициализирует — : Obj(S.Obj)
152 Записывает в S.Obj значение nullptr
```

<a id="sym-1913958"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 156 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr(IntrusiveRefCntPtr<X> && S)
```

AST · строки 156–158

```
156 Инициализирует — : Obj(S.get())
157 Записывает в S.Obj значение 0
```

<a id="sym-1913959"></a>

## llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 161 · function

```
llvm::IntrusiveRefCntPtr::IntrusiveRefCntPtr(const IntrusiveRefCntPtr<X> & S)
```

AST · строки 161–164

```
162 Инициализирует — : Obj(S.get())
163 Вызывает retain()
```

<a id="sym-1913960"></a>

## llvm::IntrusiveRefCntPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 166 · function

```
IntrusiveRefCntPtr & llvm::IntrusiveRefCntPtr::operator =(IntrusiveRefCntPtr S)
```

Границы Ctags · строки 166–169

```
167 Вызывает swap(S)
168 Возвращает *this
```

<a id="sym-1913961"></a>

## llvm::IntrusiveRefCntPtr::~IntrusiveRefCntPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 171 · function

```
llvm::IntrusiveRefCntPtr::~IntrusiveRefCntPtr()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает release()
```

<a id="sym-1913962"></a>

## llvm::IntrusiveRefCntPtr::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 173 · function

```
T & llvm::IntrusiveRefCntPtr::operator *() const
```

Границы Ctags · строки 173–173

```
173 Возвращает *Obj
```

<a id="sym-1913963"></a>

## llvm::IntrusiveRefCntPtr::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 175 · function

```
T * llvm::IntrusiveRefCntPtr::operator ->() const
```

AST · строки 175–175

```
175 Возвращает Obj
```

<a id="sym-1913964"></a>

## llvm::IntrusiveRefCntPtr::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 177 · function

```
T * llvm::IntrusiveRefCntPtr::get() const
```

AST · строки 177–177

```
177 Возвращает Obj
```

<a id="sym-1913965"></a>

## llvm::IntrusiveRefCntPtr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 179 · function

```
llvm::IntrusiveRefCntPtr::operator bool() const
```

Результат определяет оператор != для левого операнда Obj и правого операнда nullptr.

Границы Ctags · строки 179–179

```
179 Возвращает Obj != nullptr
```

<a id="sym-1913966"></a>

## llvm::IntrusiveRefCntPtr::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 181 · function

```
void llvm::IntrusiveRefCntPtr::swap(IntrusiveRefCntPtr & other)
```

AST · строки 181–185

```
182 Объявляет — T* tmp = other.Obj;
183 Записывает в other.Obj значение Obj
184 Записывает в Obj значение tmp
```

<a id="sym-1913967"></a>

## llvm::IntrusiveRefCntPtr::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 187 · function

```
void llvm::IntrusiveRefCntPtr::reset()
```

AST · строки 187–190

```
188 Вызывает release()
189 Записывает в Obj значение nullptr
```

<a id="sym-1913968"></a>

## llvm::IntrusiveRefCntPtr::resetWithoutRelease

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 192 · function

```
void llvm::IntrusiveRefCntPtr::resetWithoutRelease()
```

Выполняет присваивание Obj из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–194

```
193 Записывает в Obj значение 0
```

<a id="sym-1913969"></a>

## llvm::IntrusiveRefCntPtr::retain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 197 · function

```
void llvm::IntrusiveRefCntPtr::retain()
```

AST · строки 197–197

```
197 Если (Obj)
197   Вызывает IntrusiveRefCntPtrInfo<T>::retain(Obj)
```

<a id="sym-1913970"></a>

## llvm::IntrusiveRefCntPtr::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 198 · function

```
void llvm::IntrusiveRefCntPtr::release()
```

AST · строки 198–198

```
198 Если (Obj)
198   Вызывает IntrusiveRefCntPtrInfo<T>::release(Obj)
```

<a id="sym-1913971"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 205 · function

```
bool llvm::operator ==(const IntrusiveRefCntPtr<T> & A,const IntrusiveRefCntPtr<U> & B)
```

AST · строки 205–209

```
208 Возвращает A.get() == B.get()
```

<a id="sym-1913972"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 212 · function

```
bool llvm::operator !=(const IntrusiveRefCntPtr<T> & A,const IntrusiveRefCntPtr<U> & B)
```

AST · строки 212–216

```
215 Возвращает A.get() != B.get()
```

<a id="sym-1913973"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 219 · function

```
bool llvm::operator ==(const IntrusiveRefCntPtr<T> & A,U * B)
```

AST · строки 219–223

```
222 Возвращает A.get() == B
```

<a id="sym-1913974"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 226 · function

```
bool llvm::operator !=(const IntrusiveRefCntPtr<T> & A,U * B)
```

AST · строки 226–230

```
229 Возвращает A.get() != B
```

<a id="sym-1913975"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 233 · function

```
bool llvm::operator ==(T * A,const IntrusiveRefCntPtr<U> & B)
```

AST · строки 233–237

```
236 Возвращает A == B.get()
```

<a id="sym-1913976"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 240 · function

```
bool llvm::operator !=(T * A,const IntrusiveRefCntPtr<U> & B)
```

AST · строки 240–244

```
243 Возвращает A != B.get()
```

<a id="sym-1913977"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 247 · function

```
bool llvm::operator ==(std::nullptr_t A,const IntrusiveRefCntPtr<T> & B)
```

Возвращает результат применения оператора ! к B.

AST · строки 247–249

```
248 Возвращает !B
```

<a id="sym-1913978"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 252 · function

```
bool llvm::operator ==(const IntrusiveRefCntPtr<T> & A,std::nullptr_t B)
```

Результат определяет оператор == для левого операнда B и правого операнда A.

AST · строки 252–254

```
253 Возвращает B == A
```

<a id="sym-1913979"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 257 · function

```
bool llvm::operator !=(std::nullptr_t A,const IntrusiveRefCntPtr<T> & B)
```

AST · строки 257–259

```
258 Возвращает !(A == B)
```

<a id="sym-1913980"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 262 · function

```
bool llvm::operator !=(const IntrusiveRefCntPtr<T> & A,std::nullptr_t B)
```

AST · строки 262–264

```
263 Возвращает !(A == B)
```

<a id="sym-1913981"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 275 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(IntrusiveRefCntPtr<T> & Val)
```

Возвращает результат Val.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–277

```
276 Возвращает Val.get()
```

<a id="sym-1913982"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/IntrusiveRefCntPtr.h, строка 282 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const IntrusiveRefCntPtr<T> & Val)
```

Возвращает результат Val.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает Val.get()
```

<a id="sym-1913983"></a>

## llvm::MapVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 44 · function

```
size_type llvm::MapVector::size() const
```

Возвращает результат Vector.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает Vector.size()
```

<a id="sym-1913984"></a>

## llvm::MapVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 46 · function

```
iterator llvm::MapVector::begin()
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Vector.begin()
```

<a id="sym-1913985"></a>

## llvm::MapVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 47 · function

```
const_iterator llvm::MapVector::begin() const
```

Возвращает результат Vector.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Vector.begin()
```

<a id="sym-1913986"></a>

## llvm::MapVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 48 · function

```
iterator llvm::MapVector::end()
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Vector.end()
```

<a id="sym-1913987"></a>

## llvm::MapVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 49 · function

```
const_iterator llvm::MapVector::end() const
```

Возвращает результат Vector.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Vector.end()
```

<a id="sym-1913988"></a>

## llvm::MapVector::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 51 · function

```
reverse_iterator llvm::MapVector::rbegin()
```

Возвращает результат Vector.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Vector.rbegin()
```

<a id="sym-1913989"></a>

## llvm::MapVector::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 52 · function

```
const_reverse_iterator llvm::MapVector::rbegin() const
```

Возвращает результат Vector.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Vector.rbegin()
```

<a id="sym-1913990"></a>

## llvm::MapVector::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 53 · function

```
reverse_iterator llvm::MapVector::rend()
```

Возвращает результат Vector.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Vector.rend()
```

<a id="sym-1913991"></a>

## llvm::MapVector::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 54 · function

```
const_reverse_iterator llvm::MapVector::rend() const
```

Возвращает результат Vector.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает Vector.rend()
```

<a id="sym-1913992"></a>

## llvm::MapVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 56 · function

```
bool llvm::MapVector::empty() const
```

Возвращает результат Vector.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает Vector.empty()
```

<a id="sym-1913993"></a>

## llvm::MapVector::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 60 · function

```
std::pair<KeyT,ValueT> & llvm::MapVector::front()
```

Возвращает результат Vector.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–60

```
60 Возвращает Vector.front()
```

<a id="sym-1913994"></a>

## llvm::MapVector::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 61 · function

```
const std::pair<KeyT,ValueT> & llvm::MapVector::front() const
```

Возвращает результат Vector.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает Vector.front()
```

<a id="sym-1913995"></a>

## llvm::MapVector::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 62 · function

```
std::pair<KeyT,ValueT> & llvm::MapVector::back()
```

Возвращает результат Vector.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает Vector.back()
```

<a id="sym-1913996"></a>

## llvm::MapVector::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 63 · function

```
const std::pair<KeyT,ValueT> & llvm::MapVector::back() const
```

Возвращает результат Vector.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–63

```
63 Возвращает Vector.back()
```

<a id="sym-1913997"></a>

## llvm::MapVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 65 · function

```
void llvm::MapVector::clear()
```

AST · строки 65–68

```
66 Вызывает Map.clear()
67 Вызывает Vector.clear()
```

<a id="sym-1913998"></a>

## llvm::MapVector::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 70 · function

```
void llvm::MapVector::swap(MapVector & RHS)
```

AST · строки 70–73

```
71 Вызывает std::swap(Map, RHS.Map)
72 Вызывает std::swap(Vector, RHS.Vector)
```

<a id="sym-1913999"></a>

## llvm::MapVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 75 · function

```
ValueT & llvm::MapVector::operator [](const KeyT & Key)
```

Границы Ctags · строки 75–84

```
76 Объявляет — std::pair<KeyT, unsigned> Pair = std::make_pair(Key, 0);
77 Объявляет — std::pair<typename MapType::iterator, bool> Result = Map.insert(Pair);
78 Объявляет — unsigned &I = Result.first->second;
79 Если (Result.second)
80   Вызывает Vector.push_back(std::make_pair(Key, ValueT()))
81   Записывает в I значение Vector.size() - 1
83 Возвращает Vector[I].second
```

<a id="sym-1914000"></a>

## llvm::MapVector::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 86 · function

```
ValueT llvm::MapVector::lookup(const KeyT & Key) const
```

AST · строки 86–89

```
87 Объявляет — typename MapType::const_iterator Pos = Map.find(Key);
88 Возвращает Pos == Map.end()? ValueT() : Vector[Pos->second].second
```

